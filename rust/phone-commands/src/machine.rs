//! The state machine: takes an event, applies it, and then looks at what has to be done.

use std::collections::BTreeSet;

use phone_wire::Json;
use phone_wire::services::MAGIC_CONTEXT;

use crate::card::{Card, Heard, Place, ended_with};
use crate::events::{Chat, Event, Kept, Millis, Now, Order, PressId, RunEnd};
use crate::limits::{END_IS_KEPT, LOOKING};
use crate::list::{matching, wanted};
use crate::open::{Draft, Offers, Open};
use crate::page::{Ended, OpenRun, Page};
use crate::reply::Reply;
use crate::summary::{Section, Summary, read};
use crate::turn::Turn;

/// Everything about the commands of all chats. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Commands {
    turn: Turn,
    /// The decimal sign of the phone's language.
    decimal: char,
    in_front: bool,
    /// The computers with a connection.
    here: BTreeSet<String>,
    open: Option<Open>,
    /// Runs that are out and have no card on the screen.
    away: Vec<Away>,
    ends: Vec<EndOfRun>,
}

/// A run whose chat the person has left, or one from before the start.
#[derive(Debug)]
struct Away {
    kept: Kept,
    /// It comes back with the chat. One from before the start has none.
    card: Option<Card>,
    /// Only for one from before the start: until then somebody says what became of it.
    until: Option<Millis>,
}

/// The end of a run.
#[derive(Debug)]
struct EndOfRun {
    press: PressId,
    chat: Chat,
    ended: Ended,
    /// Nobody has to hear of it any more after this moment, unless it's on the screen already.
    until: Millis,
    is_seen: bool,
}

impl Commands {
    /// Begins with the runs that were still out when the app has ended. `decimal` is the decimal sign of the phone's language.
    pub fn start(kept: Vec<Kept>, decimal: char, now: Now) -> (Self, Vec<Order>) {
        let mut commands = Self {
            turn: Turn::new(now),
            decimal,
            in_front: true,
            here: BTreeSet::new(),
            open: None,
            away: Vec::new(),
            ends: Vec::new(),
        };
        for kept in kept {
            commands.turn.act(Order::Look(kept.press));
            commands.away.push(Away {
                kept,
                card: None,
                until: Some(commands.turn.after(LOOKING)),
            });
        }
        commands.settle();
        let orders = std::mem::take(&mut commands.turn.orders);
        (commands, orders)
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the last one
    /// counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Order> {
        self.turn.now = Now {
            steady: self.turn.now.steady.max(now.steady),
            real: now.real,
        };
        self.turn.wake = None;
        self.turn.is_tick = event == Event::Tick;
        self.take(event);
        self.settle();
        std::mem::take(&mut self.turn.orders)
    }

    /// When [`Event::Tick`] is to be sent, on the steady clock, unless something else happens before. `None` if there is nothing to
    /// wait for. Every call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    fn take(&mut self, event: Event) {
        match event {
            Event::Open(chat) => {
                if self.open.as_ref().is_none_or(|open| open.chat != chat) {
                    self.close();
                    let mut open = Open::new(chat);
                    let its = self
                        .away
                        .iter()
                        .position(|away| away.kept.chat == open.chat && away.card.is_some());
                    if let Some(place) = its {
                        open.card = self.away.remove(place).card;
                    }
                    self.open = Some(open);
                }
            }
            Event::Moved(chat) => self.moved(chat),
            Event::Close => self.close(),
            Event::Quiet => {
                if let Some(open) = &mut self.open {
                    open.is_quiet = true;
                }
            }
            Event::Front(in_front) => {
                if in_front == self.in_front {
                    return;
                }
                self.in_front = in_front;
                let Some(open) = &mut self.open else {
                    return;
                };
                open.may_ask |= in_front;
                if let Some(card) = &mut open.card {
                    match in_front {
                        true => card.reads_again(false, &mut self.turn),
                        false => card.leaves_the_front(&mut self.turn),
                    }
                }
            }
            Event::Session(computer, is_here) => {
                if let Some(open) = &mut self.open
                    && open.chat.computer == computer
                    && is_here
                {
                    open.may_ask = true;
                    if let Some(card) = &mut open.card {
                        card.reads_again(true, &mut self.turn);
                    }
                }
                match is_here {
                    true => self.here.insert(computer),
                    false => self.here.remove(&computer),
                };
            }
            Event::Unpaired(computer) => self.unpaired(&computer),
            Event::Dismiss => {
                let open = self.open.as_ref().map(|open| &open.chat);
                self.ends
                    .retain(|end| !end.is_seen || Some(&end.chat) != open);
            }
            Event::InDoubt(press, is) => {
                if let Some(card) = self.card_of(press) {
                    card.is_in_doubt(is);
                }
            }
            Event::Ended(press, end) => self.ended(press, &end),
            Event::Tick => {}
            event => self.take_in_chat(event),
        }
    }

    /// Everything that is about the open chat alone.
    fn take_in_chat(&mut self, event: Event) {
        let Self {
            turn,
            open: Some(open),
            decimal,
            in_front,
            here,
            ends,
            ..
        } = self
        else {
            return;
        };
        if let Event::Heard(id, came) = event {
            if open.waits_for(id) {
                open.heard(came);
            } else if let Some(card) = open.card.as_mut().filter(|card| card.waits_for(id)) {
                let place = place_of(&open.chat, open.heard.as_ref(), here, *in_front, *decimal);
                card.heard(came, &place, turn);
            }
            return;
        }
        match event {
            Event::Draft { text, has_more } => {
                let was_wanted = wanted(&open.draft.text).is_some();
                open.may_ask |= !was_wanted && wanted(&text).is_some();
                open.draft = Draft { text, has_more };
            }
            Event::Pick(key) => {
                let is_free = open.card.is_none();
                if let Offers::Known(subject, commands) = &open.offers
                    && is_free
                    && let Some(command) = commands.iter().find(|command| command.key == key)
                {
                    open.card = Some(Card::new(command.clone(), subject.clone(), turn));
                    open.draft = Draft::default();
                    turn.act(Order::EmptyField);
                    ends.retain(|end| !end.is_seen || end.chat != open.chat);
                }
            }
            Event::Drop => {
                if let Some(mut card) = open.card.take_if(|card| card.run().is_none()) {
                    card.goes(turn);
                }
            }
            Event::Set { key, given } => {
                if let Some(card) = &mut open.card {
                    card.set(&key, given, turn);
                }
            }
            Event::Press { id, seen, held } => {
                if let Some(card) = &mut open.card {
                    let place =
                        place_of(&open.chat, open.heard.as_ref(), here, *in_front, *decimal);
                    card.press(id, seen, held, &place, turn);
                }
            }
            Event::Checked(id, checked) => {
                if let Some(card) = &mut open.card {
                    let place =
                        place_of(&open.chat, open.heard.as_ref(), here, *in_front, *decimal);
                    card.checked(id, checked, &place, turn);
                }
            }
            Event::Summary { chat, asked, body } => {
                let is_newer = open.heard.as_ref().is_none_or(|heard| heard.asked <= asked);
                if chat == open.chat
                    && is_newer
                    && let Some(section) = read(&body)
                {
                    let heard = Heard { asked, section };
                    if let Some(card) = &mut open.card {
                        card.hears_summary(&heard);
                    }
                    open.heard = Some(heard);
                }
            }
            _ => {}
        }
    }

    fn card_of(&mut self, press: PressId) -> Option<&mut Card> {
        let open = self.open.iter_mut().filter_map(|open| open.card.as_mut());
        let away = self.away.iter_mut().filter_map(|away| away.card.as_mut());
        open.chain(away)
            .find(|card| card.run().is_some_and(|kept| kept.press == press))
    }

    /// The person leaves the chat.
    fn close(&mut self) {
        let Some(mut open) = self.open.take() else {
            return;
        };
        open.forget_question(&mut self.turn);
        if let Some(mut card) = open.card {
            match card.run().cloned() {
                Some(kept) => self.away.push(Away {
                    kept,
                    card: Some(card),
                    until: None,
                }),
                None => card.goes(&mut self.turn),
            }
        }
        self.ends
            .retain(|end| !end.is_seen || end.chat != open.chat);
    }

    /// The Fonso of the open chat runs somewhere else now. What the old place has offered is worth nothing. A run that is out goes on
    /// there, and the person hears of it in the chat that they're looking at.
    fn moved(&mut self, chat: Chat) {
        let Some(mut old) = self.open.take_if(|open| open.chat != chat) else {
            return;
        };
        old.forget_question(&mut self.turn);
        let mut new = Open::new(chat);
        new.is_quiet = old.is_quiet;
        new.draft = old.draft;
        if let Some(mut card) = old.card {
            if let Some(kept) = card.run_mut() {
                kept.chat = new.chat.clone();
                self.turn.act(Order::Keep(kept.clone()));
                card.is_left_behind();
                new.card = Some(card);
            } else {
                card.goes(&mut self.turn);
            }
        }
        for away in self
            .away
            .iter_mut()
            .filter(|away| away.kept.chat == old.chat)
        {
            away.kept.chat = new.chat.clone();
            self.turn.act(Order::Keep(away.kept.clone()));
        }
        for end in self.ends.iter_mut().filter(|end| end.chat == old.chat) {
            end.chat = new.chat.clone();
        }
        self.open = Some(new);
    }

    /// Nothing of this computer is known any more, and nobody can say how its runs end.
    fn unpaired(&mut self, computer: &str) {
        self.here.remove(computer);
        if self
            .open
            .as_ref()
            .is_some_and(|open| open.chat.computer == computer)
        {
            self.close();
        }
        let turn = &mut self.turn;
        for away in self
            .away
            .extract_if(.., |away| away.kept.chat.computer == computer)
        {
            turn.act(Order::Unkeep(away.kept.press));
        }
        for end in self
            .ends
            .extract_if(.., |end| end.chat.computer == computer)
        {
            turn.act(Order::Unkeep(end.press));
        }
    }

    fn ended(&mut self, press: PressId, end: &RunEnd) {
        let reply = Reply::read(end);
        let its = |card: &Card| card.run().is_some_and(|kept| kept.press == press);
        if let Some(open) = &mut self.open
            && let Some(card) = open.card.as_mut().filter(|card| its(card))
        {
            if let Some(ended) = card.ended(reply, &mut self.turn) {
                open.card = None;
                let chat = open.chat.clone();
                self.has_ended(press, chat, ended);
            }
            return;
        }
        let away = self.away.iter().position(|away| away.kept.press == press);
        if let Some(place) = away {
            let kept = self.away.remove(place).kept;
            let ended = ended_with(&kept.command, &kept.title, reply);
            self.has_ended(press, kept.chat, ended);
        }
    }

    fn has_ended(&mut self, press: PressId, chat: Chat, ended: Ended) {
        self.ends.push(EndOfRun {
            press,
            chat,
            ended,
            until: self.turn.after(END_IS_KEPT),
            is_seen: false,
        });
    }

    /// Looks at everything and does what is due. A second look at the same moment finds nothing.
    fn settle(&mut self) {
        let overdue = self
            .away
            .iter()
            .filter_map(|away| Some((away.kept.press, away.until?)));
        let overdue: Vec<_> = overdue.collect();
        for (press, until) in overdue {
            if self.turn.is_overdue(until) {
                self.ended(press, &RunEnd::Open { body: None });
            }
        }
        let turn = &mut self.turn;
        if let Some(open) = &mut self.open {
            let is_here = self.here.contains(&open.chat.computer);
            open.settle(is_here, self.in_front, turn);
            if let Some(card) = &mut open.card {
                let heard = open.heard.as_ref();
                let place = place_of(&open.chat, heard, &self.here, self.in_front, self.decimal);
                card.settle(&place, turn);
            }
        }
        let looks_at = self.open.as_ref().map(|open| &open.chat);
        // Only one end stands on the page. The next one comes after it.
        let first = self.ends.iter().find(|end| looks_at == Some(&end.chat));
        let on_the_page = first.map(|end| end.press).filter(|_| self.in_front);
        self.ends.retain_mut(|end| {
            if end.is_seen {
                return true;
            }
            let is_late = turn.has_come(end.until);
            end.is_seen = !is_late && on_the_page == Some(end.press);
            if is_late || end.is_seen {
                turn.act(Order::Unkeep(end.press));
            }
            !is_late
        });
    }

    /// Whether it still waits for the end of an [`Order::Look`]. When nobody has found it out in time, the run counts as open.
    pub fn is_looking(&self, press: PressId) -> bool {
        let is_it = |away: &Away| away.kept.press == press && away.until.is_some();
        self.away.iter().any(is_it)
    }

    /// What the open chat shows of all this.
    pub fn page(&self) -> Page {
        let Some(open) = &self.open else {
            return Page::default();
        };
        let place = place_of(
            &open.chat,
            open.heard.as_ref(),
            &self.here,
            self.in_front,
            self.decimal,
        );
        let is_open = open.card.is_none() && !open.draft.has_more;
        let shows_summary = open.card.as_ref().is_some_and(Card::is_summary);
        let found = |away: &&Away| away.card.is_none() && away.kept.chat == open.chat;
        Page {
            list: match is_open {
                true => matching(&open.draft.text, open.commands()),
                false => Vec::new(),
            },
            card: open.card.as_ref().map(|card| card.page(&place)),
            end: (self.ends.iter().find(|end| end.chat == open.chat)).map(|end| end.ended.clone()),
            open_run: self.away.iter().find(found).map(|away| OpenRun {
                key: away.kept.command.clone(),
                title: away.kept.title.clone(),
            }),
            summary: self
                .summary()
                .filter(|summary| summary.is_active() && !shows_summary),
        }
    }

    /// How far the summary of the open chat is, for the page behind the chat. That one also shows how it has ended.
    pub fn summary(&self) -> Option<Summary> {
        let heard = self.open.as_ref()?.heard.as_ref()?;
        heard.section.as_ref().and_then(Section::summary)
    }

    /// The section `summarizer` that this wants to know. It's read when this becomes something else, and each time that
    /// `context.watch` names the chat. `None` as long as nobody looks at a chat that Magic Context has commands for.
    pub fn wants_summary(&self) -> Option<SummaryWish<'_>> {
        let open = self.open.as_ref().filter(|_| self.in_front)?;
        let Offers::Known(subject, commands) = &open.offers else {
            return None;
        };
        let is_its = commands
            .iter()
            .any(|command| command.key.service == MAGIC_CONTEXT);
        is_its.then_some(SummaryWish {
            chat: &open.chat,
            names: subject.names(),
            since: open.card.as_ref().and_then(Card::summarizes_since),
        })
    }
}

/// What is to be read of Magic Context, see [`Commands::wants_summary`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SummaryWish<'a> {
    /// The chat, for [`Event::Summary`].
    pub chat: &'a Chat,
    /// Its three names, as `session_data.read` and `context.watch` take them.
    pub names: &'a Json,
    /// The person has asked for a summary at this moment, on the steady clock. What was asked for before doesn't tell anything of it.
    pub since: Option<Millis>,
}

fn place_of<'a>(
    chat: &'a Chat,
    heard: Option<&'a Heard>,
    here: &BTreeSet<String>,
    in_front: bool,
    decimal: char,
) -> Place<'a> {
    Place {
        chat,
        is_here: here.contains(&chat.computer),
        in_front,
        decimal,
        heard,
    }
}
