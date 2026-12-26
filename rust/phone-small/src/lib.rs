//! The rooms of one computer, and ending one of them.
//!
//! **It's no part of the app.** It's the example of `phone-feature/README.md`: a crate of rules as small as one can be that has a
//! watch, a question, a tap, a pause and a choice of the person. The real crates look like it. They have their own events, orders and
//! ids, and know nothing of the core or of the trait. How this one is joined to them stands in `phone-all/src/small.rs`.
//!
//! [`Rooms`] has no connection, clock, thread or file. The watch only says that something has changed, and then the list is read. A
//! room is ended once for each tap, and the list says whether it's gone.

use std::sync::Arc;

use serde::Deserialize;

/// Milliseconds on a clock that only runs forward.
pub type Millis = i64;

/// The pause after something that has brought nothing.
const PAUSE: Millis = 2_000;

/// A question for the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AskId(u64);

/// A watch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WatchId(u64);

/// One try to end a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndId(u64);

/// Something that has happened.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The page was opened.
    Open,
    /// The page was closed. What is known goes with it.
    Close,
    /// There's another session with the computer, or none any more. Everything in the last one is over.
    Session(Option<u64>),
    /// A question has ended: with the body, or with nothing.
    Answer(AskId, Option<Vec<u8>>),
    /// The watch says that something has changed.
    Changed(WatchId),
    /// The watch is over.
    WatchEnded(WatchId),
    /// The person has tapped "End" on this room.
    End(String),
    /// What became of that.
    Ended(EndId, End),
    /// The person wants the list in this order.
    Sort(Order),
    /// The pause is over.
    Tick,
}

/// How ending a room has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// It's done.
    Done,
    /// It wasn't done.
    NotDone,
    /// Nobody knows. The list will say it.
    NotKnown,
}

/// The order of the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    /// As the computer has it.
    #[default]
    AsItCame,
    /// By the title.
    ByTitle,
}

/// Something to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Read the list in this session.
    Ask(AskId, u64),
    /// Nobody waits for this answer any more.
    Forget(AskId),
    /// Watch over the list in this session.
    Watch(WatchId, u64),
    /// Close this watch.
    Unwatch(WatchId),
    /// End this room, once.
    End(EndId, String),
    /// Remember the order for the next start.
    Remember(Order),
}

/// A room.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Room {
    /// Its id.
    pub id: String,
    /// Its title.
    pub title: String,
}

/// The page.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// The rooms. `None` until the computer has said it.
    pub rooms: Option<Arc<[Room]>>,
    /// In this order.
    pub order: Order,
    /// This room is being ended.
    pub ending: Option<String>,
    /// The last one wasn't ended.
    pub not_done: bool,
}

/// The rooms of the computer whose page is open.
#[derive(Clone, Debug, Default)]
pub struct Rooms {
    is_open: bool,
    session: Option<u64>,
    last: u64,
    order: Order,
    rooms: Option<Arc<[Room]>>,
    /// Something has changed since the list was asked for.
    is_old: bool,
    question: Option<AskId>,
    watch: Option<WatchId>,
    ending: Option<(EndId, String)>,
    not_done: bool,
    /// Nothing is ordered before this moment.
    rests_until: Option<Millis>,
}

impl Rooms {
    /// Takes an event, and says what to do.
    pub fn handle(&mut self, event: Event, now: Millis) -> Vec<Action> {
        let mut actions = Vec::new();
        match event {
            Event::Open => {
                self.is_open = true;
                self.is_old = true;
            }
            Event::Close => {
                self.is_open = false;
                self.rooms = None;
                self.not_done = false;
                self.gives_up(&mut actions);
            }
            Event::Session(session) => {
                self.gives_up(&mut actions);
                self.session = session;
                self.is_old = true;
            }
            Event::Answer(id, body) if self.question == Some(id) => {
                self.question = None;
                match body.as_deref().and_then(read) {
                    Some(rooms) => self.rooms = Some(self.sorted(rooms).into()),
                    None => {
                        self.is_old = true;
                        self.rests_until = Some(now + PAUSE);
                    }
                }
            }
            Event::Changed(id) if self.watch == Some(id) => self.is_old = true,
            Event::WatchEnded(id) if self.watch == Some(id) => {
                (self.watch, self.is_old) = (None, true);
                self.rests_until = Some(now + PAUSE);
            }
            Event::End(room) if self.ending.is_none() => {
                let id = EndId(self.next());
                self.not_done = false;
                self.ending = Some((id, room.clone()));
                actions.push(Action::End(id, room));
            }
            Event::Ended(id, end) if self.ending.as_ref().is_some_and(|its| its.0 == id) => {
                self.ending = None;
                self.not_done = end == End::NotDone;
                self.is_old = true;
            }
            Event::Sort(order) => {
                self.order = order;
                let rooms = self.rooms.take();
                self.rooms = rooms.map(|rooms| self.sorted(rooms.to_vec()).into());
                self.is_old |= order == Order::AsItCame;
                actions.push(Action::Remember(order));
            }
            Event::Tick => {}
            // About something that is over.
            _ => {}
        }
        if self.rests_until.is_some_and(|until| until <= now) {
            self.rests_until = None;
        }
        self.orders_what_is_missing(&mut actions);
        actions
    }

    /// Takes the order that was remembered.
    pub fn remembers(&mut self, order: Order) {
        self.order = order;
    }

    /// The page. `None` while none is open.
    pub fn page(&self) -> Option<Page> {
        self.is_open.then(|| Page {
            rooms: self.rooms.clone(),
            order: self.order,
            ending: self.ending.as_ref().map(|(_, room)| room.clone()),
            not_done: self.not_done,
        })
    }

    /// When [`Event::Tick`] is due.
    pub fn wake_at(&self) -> Option<Millis> {
        self.rests_until.filter(|_| self.is_open)
    }

    fn next(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    /// Nobody needs what is under way. A room that is being ended isn't among it.
    fn gives_up(&mut self, actions: &mut Vec<Action>) {
        actions.extend(self.question.take().map(Action::Forget));
        actions.extend(self.watch.take().map(Action::Unwatch));
        self.rests_until = None;
    }

    fn orders_what_is_missing(&mut self, actions: &mut Vec<Action>) {
        let Some(session) = self.session.filter(|_| self.is_open) else {
            return;
        };
        if self.rests_until.is_some() {
            return;
        }
        if self.watch.is_none() {
            let id = WatchId(self.next());
            self.watch = Some(id);
            actions.push(Action::Watch(id, session));
        }
        if self.question.is_none() && std::mem::take(&mut self.is_old) {
            let id = AskId(self.next());
            self.question = Some(id);
            actions.push(Action::Ask(id, session));
        }
    }

    fn sorted(&self, mut rooms: Vec<Room>) -> Vec<Room> {
        if self.order == Order::ByTitle {
            rooms.sort_by(|one, other| one.title.cmp(&other.title));
        }
        rooms
    }
}

fn read(body: &[u8]) -> Option<Vec<Room>> {
    #[derive(Deserialize)]
    struct List {
        rooms: Vec<Room>,
    }
    let list: List = serde_json::from_slice(body).ok()?;
    Some(list.rooms)
}
