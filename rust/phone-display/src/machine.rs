//! The state machine: takes an event, applies it, and then looks at what has to be done.

use std::collections::HashSet;

use phone_merge::{ComputerKey, Millis};
use phone_views::Now;
use serde_json::Value;

use crate::asks::{About, Asked, Asks};
use crate::events::{Action, Body, ChatId, Event, Opening, Pin, QuestionId};
use crate::facts::PageCall;
use crate::limits::{BESIDE_IN_A_TURN, MEMORY, STORE};
use crate::reply::{read_template, read_views};
use crate::rows::{OpenPage, Portion, Rows};
use crate::shelf::{Found, Lacks, Shelf, summary};
use crate::template::Side;
use crate::turn::Turn;

/// An open chat.
#[derive(Debug)]
struct Chat {
    computer: Option<ComputerKey>,
    /// The pins of its calls, in the order in which they were named.
    pins: Vec<Pin>,
    /// Those for which the computer has to be asked since the chat was opened.
    due: HashSet<Pin>,
    /// Those for which it has given no answer.
    failed: HashSet<Pin>,
    previews: bool,
    rows: Rows,
    page: Option<OpenPage>,
    /// So long the chat waits for the store before it's drawn. `None` once it may be drawn.
    waits_until: Option<Millis>,
}

impl Chat {
    fn name(&mut self, pins: impl IntoIterator<Item = Pin>) {
        for pin in pins {
            if !self.pins.contains(&pin) {
                self.due.insert(pin.clone());
                self.pins.push(pin);
            }
        }
    }
}

/// Decides which card draws which call, and what of it is asked for, kept and made. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Cards {
    turn: Turn,
    shelf: Shelf,
    asks: Asks,
    /// The open chats, the last opened one at the end.
    chats: Vec<(ChatId, Chat)>,
    /// More was in memory than there should be, so only what a row or a page needs is read.
    is_tight: bool,
    /// How many cards were made since the start.
    made: u64,
}

impl Cards {
    /// Begins with what the phone's store holds. No computer counts as answering before the first
    /// [`Answers`](Event::Answers).
    pub fn start(found: Found, now: Now) -> (Self, Vec<Action>) {
        let mut cards = Self {
            turn: Turn::new(now),
            shelf: Shelf::new(found),
            asks: Asks::default(),
            chats: Vec::new(),
            is_tight: false,
            made: 0,
        };
        cards.settle();
        let actions = std::mem::take(&mut cards.turn.actions);
        (cards, actions)
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the
    /// last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        self.turn.now = Now {
            steady: self.turn.now.steady.max(now.steady),
            real: now.real,
        };
        self.turn.wake = None;
        self.turn.is_tick = event == Event::Tick;
        self.take(event);
        self.settle();
        std::mem::take(&mut self.turn.actions)
    }

    /// When [`Event::Tick`] is to be sent, on the steady clock, unless something else happens before. It's now when there are
    /// more cards to be made beside the screen. `None` if there is nothing to wait for. Every call of
    /// [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// How the maker of a tool words its calls in one line (`summary`), for the shared rules that put many calls into one
    /// line of the chat. Only for a pin of an open chat.
    pub fn summary(&self, pin: &str) -> Option<&Value> {
        summary(self.shelf.view(pin)?)
    }

    /// How many cards were made since the start. For tests, which count the work.
    #[doc(hidden)]
    pub fn made(&self) -> u64 {
        self.made
    }

    /// How many templates were checked since the start.
    #[doc(hidden)]
    pub fn checked(&self) -> u64 {
        self.shelf.checked
    }

    /// How many bytes the templates in memory have.
    #[doc(hidden)]
    pub fn bytes_in_memory(&self) -> usize {
        self.shelf.bytes()
    }

    fn chat(&mut self, chat: &ChatId) -> Option<&mut Chat> {
        let mut chats = self.chats.iter_mut();
        chats.find(|(its, _)| its == chat).map(|(_, chat)| chat)
    }

    fn take(&mut self, event: Event) {
        match event {
            Event::Opened(opening) => self.opened(opening),
            Event::Moved(chat, computer) => {
                if let Some(chat) = self.chat(&chat)
                    && chat.computer.as_ref() != Some(&computer)
                {
                    chat.computer = Some(computer);
                    let failed = std::mem::take(&mut chat.failed);
                    chat.due.extend(failed);
                }
            }
            Event::Previews(chat, previews) => {
                if let Some(chat) = self.chat(&chat)
                    && chat.previews != previews
                {
                    chat.previews = previews;
                    chat.rows.begin_anew();
                }
            }
            Event::Rows(chat, wants) => {
                if let Some(chat) = self.chat(&chat) {
                    chat.rows.take(wants);
                    let pins: Vec<Pin> = chat.rows.pins().cloned().collect();
                    chat.name(pins);
                }
            }
            Event::Page(chat, page) => self.page(&chat, page),
            Event::Closed(chat) => {
                self.chats.retain(|(its, _)| *its != chat);
                self.is_tight = false;
            }

            Event::Answers(computer) => {
                for (_, chat) in &mut self.chats {
                    if chat.computer.as_ref() == Some(&computer) {
                        let failed = std::mem::take(&mut chat.failed);
                        chat.due.extend(failed);
                    }
                }
                self.asks.answers(computer);
            }
            Event::Silent(computer) => self.asks.silent(&computer),
            Event::AllSilent => self.asks.all_silent(),
            Event::Answered(question, body) => self.answered(question, body),

            Event::Read(stored) => {
                for pin in self.shelf.was_read(*stored) {
                    // It may have been asked for as something that the phone has, and then nothing was said about it.
                    for (_, chat) in &mut self.chats {
                        if chat.pins.contains(&pin) {
                            chat.due.insert(pin.clone());
                        }
                    }
                }
            }
            Event::Tick => {
                for asked in self.asks.overdue(&mut self.turn) {
                    self.failed(asked);
                }
            }
        }
    }

    fn opened(&mut self, opening: Opening) {
        let Opening {
            chat: id,
            computer,
            pins,
            previews,
        } = opening;
        let mut chat = Chat {
            computer: computer.clone(),
            pins: Vec::new(),
            due: HashSet::new(),
            failed: HashSet::new(),
            previews,
            rows: Rows::default(),
            page: None,
            waits_until: Some(self.turn.after(STORE)),
        };
        chat.name(pins);
        self.shelf.ask_anew(&chat.pins);
        if let Some(computer) = &computer {
            self.asks.ask_anew(computer);
        }
        self.chats.retain(|(its, _)| *its != id);
        self.chats.push((id, chat));
        self.is_tight = false;
    }

    fn page(&mut self, chat: &ChatId, page: Option<Box<PageCall>>) {
        let until = self.turn.after(STORE);
        let Some(chat) = self.chat(chat) else {
            return;
        };
        let Some(page) = page else {
            chat.page = None;
            return;
        };
        match &mut chat.page {
            Some(open) if open.is_of(&page) => open.take(page),
            open => *open = Some(OpenPage::new(page, until, open.as_ref())),
        }
        let pin = chat.page.as_ref().and_then(OpenPage::pin).cloned();
        chat.name(pin);
    }

    fn answered(&mut self, question: QuestionId, body: Option<Body>) {
        let Some(asked) = self.asks.takes(question) else {
            return;
        };
        match &asked.about {
            About::Views { pins, held } => {
                let Some(said) = body.and_then(|body| read_views(&body, pins)) else {
                    return self.failed(asked);
                };
                for pin in pins {
                    // The store has lost it since the question. Nothing was said about it, because the phone had it then.
                    let is_lost = held.contains(pin)
                        && self.shelf.revision(pin).is_none()
                        && said.iter().all(|(its, _)| its != pin);
                    if is_lost {
                        continue;
                    }
                    for (_, chat) in &mut self.chats {
                        chat.due.remove(pin);
                        chat.failed.remove(pin);
                    }
                }
                for (pin, said) in said {
                    self.shelf.said(&pin, said, &mut self.turn);
                }
            }
            About::Template(digest) => {
                let Some(template) = body.and_then(|body| read_template(&body, digest)) else {
                    return self.failed(asked);
                };
                self.shelf.came(digest, template, &mut self.turn);
            }
        }
    }

    /// There's no answer. This computer isn't asked for the same again before its next session or the next opening of a chat.
    fn failed(&mut self, asked: Asked) {
        match asked.about {
            About::Views { pins, .. } => {
                for (_, chat) in &mut self.chats {
                    if chat.computer.as_ref() != Some(&asked.computer) {
                        continue;
                    }
                    for pin in &pins {
                        if chat.due.remove(pin) {
                            chat.failed.insert(pin.clone());
                        }
                    }
                }
            }
            About::Template(digest) => self.asks.gave_no_template(asked.computer, digest),
        }
    }

    /// What has to be in memory, the most urgent first: the rows on a screen and near it, an open page, and then all other
    /// calls of the open chats.
    fn needed(&self) -> Vec<(Pin, Side)> {
        let mut needed = Vec::new();
        let mut named = HashSet::new();
        let mut need = |pin: &Pin, side: Side| {
            if named.insert((pin.clone(), side)) {
                needed.push((pin.clone(), side));
            }
        };
        for (_, chat) in self.chats.iter().rev() {
            chat.rows.pins().for_each(|pin| need(pin, Side::Row));
            if let Some(pin) = chat.page.as_ref().and_then(OpenPage::pin) {
                need(pin, Side::Page);
            }
        }
        if !self.is_tight {
            for (_, chat) in self.chats.iter().rev() {
                chat.pins.iter().for_each(|pin| need(pin, Side::Row));
            }
        }
        needed
    }

    /// Looks at everything and does what is due. A second look at the same moment finds nothing but the next portion of cards.
    fn settle(&mut self) {
        self.shelf.put_better(&mut self.turn);
        let mut needed = self.needed();
        self.shelf.read(&needed, &mut self.turn);
        self.ask();
        self.make();

        if self.shelf.bytes() > MEMORY {
            self.is_tight = true;
            needed = self.needed();
        }
        self.shelf.let_go(&needed.into_iter().collect());
        let open = self.chats.iter().flat_map(|(_, chat)| &chat.pins);
        let open = open.cloned().collect();
        self.shelf.tidy(&open, &mut self.turn);
        self.asks.wait(&mut self.turn);
    }

    fn ask(&mut self) {
        // Several chats can be at the same computer, and have the same pins.
        let mut computers: Vec<(&ComputerKey, Vec<&Chat>)> = Vec::new();
        for (_, chat) in self.chats.iter().rev() {
            let Some(computer) = &chat.computer else {
                continue;
            };
            match computers.iter_mut().find(|(its, _)| *its == computer) {
                Some((_, chats)) => chats.push(chat),
                None => computers.push((computer, vec![chat])),
            }
        }
        for (computer, chats) in computers {
            let mut due = Vec::new();
            let mut pins = Vec::new();
            for chat in chats {
                let rows = chat.rows.pins();
                let page = chat.page.as_ref().and_then(OpenPage::pin);
                for pin in rows.chain(page).chain(&chat.pins) {
                    if chat.due.contains(pin) && !due.contains(pin) {
                        due.push(pin.clone());
                    }
                    if !pins.contains(pin) {
                        pins.push(pin.clone());
                    }
                }
            }
            let shelf = &self.shelf;
            let held = |pin: &Pin| shelf.revision(pin);
            let turn = &mut self.turn;
            self.asks.ask_views(computer, due.into_iter(), held, turn);
            let missing = shelf.missing(&pins).into_iter();
            self.asks.ask_templates(computer, missing, turn);
        }
    }

    fn make(&mut self) {
        let mut portion = Portion {
            left: BESIDE_IN_A_TURN,
            made: 0,
        };
        let turn = &mut self.turn;
        for (id, chat) in self.chats.iter_mut().rev() {
            let mut is_ready = false;
            if let Some(until) = chat.waits_until {
                let is_tight = self.is_tight;
                let pins = chat
                    .rows
                    .pins()
                    .chain(chat.pins.iter().filter(|_| !is_tight));
                let mut unread = pins.filter(|pin| self.shelf.is_unread(pin, Side::Row));
                if unread.next().is_some() && !turn.has_come(until) {
                    continue;
                }
                chat.waits_until = None;
                is_ready = true;
            }
            let shelf = &mut self.shelf;
            (chat.rows).make(id, chat.previews, shelf, &mut portion, turn);
            if let Some(page) = &mut chat.page {
                let due = &chat.due;
                let up = (chat.computer.as_ref()).filter(|its| self.asks.is_up(its));
                let maker_comes = page.pin().is_some_and(|pin| {
                    // What isn't on its way won't come soon either: nobody answers, or the answer was no.
                    match shelf.lacks_of_a_page(pin) {
                        Lacks::Nothing => false,
                        Lacks::Reading => true,
                        Lacks::View => up.is_some() && due.contains(pin),
                        Lacks::Template(digest) => {
                            up.is_some_and(|up| !self.asks.is_without(up, &digest))
                        }
                    }
                });
                page.make(id, maker_comes, shelf, &mut portion, turn);
            }
            if is_ready {
                turn.act(Action::Ready(id.clone()));
            }
        }
        self.made += portion.made;
    }
}
