//! The cards that the makers of the tools have drawn for their calls, joined to the chat.
//!
//! `phone-display` decides which card draws which call. One of it serves all chats, and this module stands between the two: `facts` makes what a
//! card is made from, `near` is what a page remembers for them, and [`Drawing`] tells the crate what has happened and does what it
//! wants. Its questions are orders of the chat like all others.
//!
//! **In the back no card is made.** Whatever the crate hears, it also looks at what is to be made. So in the back it hears nothing: what
//! has happened meanwhile is told when the app is in front again.

mod facts;
mod near;

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use phone_display::{
    Action, Body, Cards, ChatId, ComputerKey, Digest, Event, Found, KeptView, Needs, Page, Pin,
    QuestionId, Stored,
};

pub(crate) use self::facts::{arguments_of, of as facts_of};
pub(crate) use self::near::{Near, Seen};
use crate::asking::Calls;
use crate::events::{Address, ComputerId, Failure, Millis, Now, Number, Order, Service};
use crate::rows::Key;
use crate::turn::Turn;

/// Something about the cards for `cache.db`, which has two tables for it: the views, which say what the makers have for a version of a
/// tool, and the templates that these name. **What fails needs no second try,** because everything in there can be asked for again.
#[derive(Clone, Debug, PartialEq)]
pub enum CardJob {
    /// Read these. They count as used just now. [`Event::CardsRead`](crate::Event::CardsRead) brings whatever is there, also when that's
    /// nothing, and nothing else is read before that.
    Read {
        /// Views, by their pins.
        views: Vec<Pin>,
        /// Templates, by their digests.
        templates: Vec<Digest>,
    },
    /// Write a view, in the place of the one that its pin has. It counts as used just now.
    KeepView(KeptView),
    /// Write a template. It never changes.
    KeepTemplate(Digest, std::sync::Arc<[u8]>),
    /// Delete these. One that isn't there is no failure.
    Delete {
        /// Views, by their pins.
        views: Vec<Pin>,
        /// Templates, by their digests.
        templates: Vec<Digest>,
    },
}

/// What the pages have to take in.
#[derive(Debug)]
pub(crate) enum News {
    /// This row looks like this from now on.
    Row(ChatId, Key, phone_display::Row),
    /// The page of the open step looks like this from now on. The names are what the call itself calls the Fonsos on it, by their ids.
    Page(ChatId, Page, BTreeMap<String, String>),
    /// The page of the open step reads these beside the call.
    Needs(ChatId, Needs),
    /// The chat can be drawn.
    Ready(ChatId),
}

pub(crate) struct Drawing {
    cards: Cards,
    asking: Calls<QuestionId>,
    /// The computers that count as answering there.
    up: BTreeSet<ComputerId>,
    is_in_back: bool,
    /// What the storage has read while the app was in the back.
    read: Option<Box<Stored>>,
}

fn now_of(now: Now) -> phone_display::Now {
    phone_display::Now {
        // Whatever is waited for in a chat is counted on the display's clock.
        steady: now.display,
        real: now.real,
    }
}

/// The crate only compares these names.
pub(crate) fn key_of(computer: ComputerId) -> ComputerKey {
    computer.0.to_string().as_str().into()
}

fn number_of(computer: &ComputerKey) -> Option<ComputerId> {
    computer.as_str().parse().ok().map(ComputerId)
}

impl Default for Drawing {
    fn default() -> Self {
        let beginning = phone_display::Now { steady: 0, real: 0 };
        // Nothing is in the store as far as anybody has said, so there's nothing to do either.
        let (cards, _) = Cards::start(Found::default(), beginning);
        Self {
            cards,
            asking: Calls::default(),
            up: BTreeSet::new(),
            is_in_back: false,
            read: None,
        }
    }
}

impl Drawing {
    /// The storage has these. It's said once, before the first page is opened.
    pub fn begins(&mut self, found: Found, turn: &mut Turn) {
        let (cards, actions) = Cards::start(found, now_of(turn.now));
        self.cards = cards;
        let mut news = Vec::new();
        let mut failed = VecDeque::new();
        for action in actions {
            self.does(action, &mut news, &mut failed, turn);
        }
        let there = std::mem::take(&mut self.up).into_iter();
        self.tells(there.map(|its| Event::Answers(key_of(its))).collect(), turn);
    }

    /// Tells what has happened, and does what follows from it. In the back nothing may be told but that a chat was closed.
    pub fn tells(&mut self, events: Vec<Event>, turn: &mut Turn) -> Vec<News> {
        let mut news = Vec::new();
        let mut events = VecDeque::from(events);
        while let Some(event) = events.pop_front() {
            match &event {
                Event::Answers(computer) => self.up.extend(number_of(computer)),
                Event::Silent(computer) => {
                    self.up.retain(|its| key_of(*its) != *computer);
                }
                Event::AllSilent => self.up.clear(),
                _ => {}
            }
            for action in self.cards.handle(event, now_of(turn.now)) {
                self.does(action, &mut news, &mut events, turn);
            }
        }
        news
    }

    fn does(
        &mut self,
        action: Action,
        news: &mut Vec<News>,
        events: &mut VecDeque<Event>,
        turn: &mut Turn,
    ) {
        let job = match action {
            Action::Show { chat, call, row } => return news.push(News::Row(chat, call, row)),
            Action::ShowPage { chat, page, names } => {
                return news.push(News::Page(chat, page, names));
            }
            Action::PageNeeds { chat, needs } => return news.push(News::Needs(chat, needs)),
            Action::Ready(chat) => return news.push(News::Ready(chat)),
            Action::Ask {
                question,
                computer,
                ask,
                time,
            } => {
                let at = Address {
                    computer: number_of(&computer),
                    harness: String::new(),
                    session: String::new(),
                };
                let params = serde_json::from_str(&ask.params).unwrap_or_default();
                let what = (Service::Occipital, ask.operation);
                let is_asked =
                    (self.asking).ask(question, Some(&at), what, params, Some(time), turn);
                if !is_asked {
                    events.push_back(Event::Answered(question, None));
                }
                return;
            }
            Action::Read { views, templates } => CardJob::Read { views, templates },
            Action::KeepTemplate(digest, bytes) => CardJob::KeepTemplate(digest, bytes),
            Action::KeepView(view) => CardJob::KeepView(view),
            Action::Delete { views, templates } => CardJob::Delete { views, templates },
        };
        turn.out.orders.push(Order::Cards(job));
    }

    /// The chat was left. What is still on its way for it is given up, so that it takes no place from the next one.
    pub fn closes(&mut self, chat: ChatId, turn: &mut Turn) {
        let mut events = vec![Event::Closed(chat)];
        let given_up = self.asking.give_up(turn).into_iter();
        events.extend(given_up.map(|question| Event::Answered(question, None)));
        self.tells(events, turn);
    }

    /* ------------------------------------------------------- the connection */

    /// The last session with a computer is over, and `is_there` says whether there's a new one.
    pub fn session(&mut self, computer: ComputerId, is_there: bool, turn: &mut Turn) -> Vec<News> {
        self.asking.session_is_over(computer);
        if self.is_in_back {
            return Vec::new();
        }
        let mut events = Vec::new();
        if self.up.contains(&computer) {
            events.push(Event::Silent(key_of(computer)));
        }
        if is_there {
            events.push(Event::Answers(key_of(computer)));
        }
        self.tells(events, turn)
    }

    /// The app goes to the back. Nothing is asked from now on, and nothing made.
    pub fn back(&mut self, turn: &mut Turn) {
        self.is_in_back = true;
        // They stay asked as far as the crate knows, until it hears in `front` that all sessions are new.
        self.asking.give_up(turn);
    }

    pub fn front(&mut self, turn: &mut Turn) -> Vec<News> {
        if !std::mem::take(&mut self.is_in_back) {
            return Vec::new();
        }
        let mut events = vec![Event::AllSilent];
        events.extend(self.read.take().map(Event::Read));
        let there = turn.computers.iter();
        let there = there.filter(|(_, computer)| computer.session.is_some());
        events.extend(there.map(|(id, _)| Event::Answers(key_of(*id))));
        self.tells(events, turn)
    }

    /* -------------------------------------------------------------- answers */

    /// The storage has read something.
    pub fn was_read(&mut self, stored: Box<Stored>, turn: &mut Turn) -> Vec<News> {
        if self.is_in_back {
            self.read = Some(stored);
            return Vec::new();
        }
        self.tells(vec![Event::Read(stored)], turn)
    }

    /// `None` when it was no question of this module.
    pub fn answer(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        turn: &mut Turn,
    ) -> Option<Vec<News>> {
        let question = self.asking.answered(number, turn)?;
        let body = result.as_ref().ok().map(|body| Body(body.clone()));
        Some(self.tells(vec![Event::Answered(question, body)], turn))
    }

    pub fn too_slow(&mut self, number: Number, turn: &mut Turn) -> Option<Vec<News>> {
        let question = self.asking.too_slow(number, turn)?;
        Some(self.tells(vec![Event::Answered(question, None)], turn))
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let cards = self.cards.wake_at().filter(|_| !self.is_in_back);
        cards.into_iter().chain(self.asking.wake_at()).min()
    }

    pub fn tick(&mut self, turn: &mut Turn) -> Vec<News> {
        self.asking.tick(turn);
        let is_due = (self.cards.wake_at()).is_some_and(|at| at <= turn.now.display);
        if !is_due || self.is_in_back {
            return Vec::new();
        }
        self.tells(vec![Event::Tick], turn)
    }

    /// How many cards were made since the start. For the tests, which count the work.
    pub fn made(&self) -> u64 {
        self.cards.made()
    }
}
