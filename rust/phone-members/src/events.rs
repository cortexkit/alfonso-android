//! What goes in, and what has to be done.

use std::{fmt, sync::Arc};

use phone_changes::{Tap, Words};
use phone_merge::{ComputerKey, FonsoId, RoomId};
use phone_rooms::OpenRoom;

use crate::page::{Draft, Joins, Look};

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// What it is.
    pub key: ComputerKey,
    /// It answers now.
    pub answers: bool,
    /// What it offers this phone.
    pub offers: Offers,
}

/// Whether a computer offers each of the changes. `None` while nobody can say it, and then its last word counts: a connection that is
/// lost for a moment takes no button away.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offers {
    /// `rooms.create`
    pub create: Option<bool>,
    /// `rooms.invite`
    pub invite: Option<bool>,
    /// `rooms.remove`
    pub remove: Option<bool>,
    /// `rooms.leave`
    pub leave: Option<bool>,
    /// `rooms.adjourn`
    pub end: Option<bool>,
    /// `rooms.repair`
    pub repair: Option<bool>,
}

/// A Fonso that some computer names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonso {
    /// Its id.
    pub id: FonsoId,
    /// Its name. One without a name can't be chosen.
    pub name: Option<Arc<str>>,
    /// The computer that it lives on, if that is paired.
    pub on: Option<ComputerKey>,
    /// The program that it runs in, and its session there. Some rooms name a member only by these.
    pub session: Option<(String, String)>,
}

/// What is known around the pages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Around {
    /// The paired computers, in the order of pairing.
    pub computers: Vec<Computer>,
    /// All Fonsos.
    pub fonsos: Arc<[Fonso]>,
    /// The room whose page is open, as it was read last.
    pub room: Option<Arc<OpenRoom>>,
}

/// Which page is opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Open {
    /// The sheet "New room", with what stood in it before if Android or a new core has closed it. An empty [`Draft`] otherwise.
    NewRoom(Draft),
    /// Everything about changing this room. **It opens together with the room's own page and stays open with it,** because "Repair" stands
    /// there. The members are a sheet over it, see [`Did::Look`].
    Room(RoomId),
}

/// What the person does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Did {
    /// New room: the title has changed. The whole text.
    Title(Words),
    /// New room: who can join.
    Joins(Joins),
    /// New room: this Fonso comes along, or doesn't any more.
    Choose(FonsoId),
    /// New room: this computer makes it.
    On(ComputerKey),
    /// New room: "Create room".
    Create,

    /// In either list of Fonsos: the text in the search has changed.
    Search(Words),

    /// Room: which sheet is open over it.
    Look(Look),
    /// Room: invites this Fonso, from the list of those who aren't in it.
    Invite(FonsoId),
    /// Room: removes this Fonso. The person has said yes to the question.
    Remove(FonsoId),
    /// Room: leaves it, after the question.
    Leave,
    /// Room: ends it for everybody, after the question.
    End,
    /// Room: has it repaired, after the question.
    Repair,
    /// Room: "Dismiss" on a change that was refused, by its [`send_id`](crate::RefusedChange::send_id).
    Dismiss(Arc<str>),
}

/// Something that has happened.
#[derive(Clone, Debug)]
pub enum Event<'a> {
    /// Something of this is another thing now. It's also the first event of all.
    Around(Around),
    /// A page is opened. One that was open is closed.
    Open(Open),
    /// The page is closed. What was tapped goes on.
    Close,
    /// The person has done something on the open page.
    Did(Did),
    /// How a tap has ended. **Each [`Order::Tap`] and [`Order::Repair`] gets exactly one.**
    Ended(TapId, End<'a>),
    /// The moment of [`wake_at`](crate::Members::wake_at) has come.
    Tick,
}

/// How a tap has ended.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum End<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused it.
    Refused {
        /// The code.
        code: &'a str,
        /// What belongs to it, as JSON.
        detail: Option<&'a [u8]>,
    },
    /// Surely nothing has reached the computer.
    NotSent,
    /// The phone's storage couldn't write it down, so nothing has left.
    NotStored {
        /// It's full.
        is_full: bool,
    },
    /// Nobody knows whether it was done.
    NotKnown,
}

/// Without the answer.
impl fmt::Debug for End<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answer(body) => write!(to, "Answer({} bytes)", body.len()),
            Self::Refused { code, .. } => write!(to, "Refused({code})"),
            Self::NotSent => to.write_str("NotSent"),
            Self::NotStored { is_full } => write!(to, "NotStored(full: {is_full})"),
            Self::NotKnown => to.write_str("NotKnown"),
        }
    }
}

/// Which tap an end belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TapId(pub(crate) u64);

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// Make this change. `phone-changes` knows how often it may go: each carries an id, under which the computer does it once.
    Tap {
        /// For [`Event::Ended`].
        id: TapId,
        /// The computer.
        computer: ComputerKey,
        /// The change.
        tap: Box<Tap>,
    },
    /// Call `rooms.repair` with these parameters, **once, and never again by itself:** it has no id, and one of its ends keeps a room on one
    /// computer for good.
    Repair {
        /// For [`Event::Ended`].
        id: TapId,
        /// The computer.
        computer: ComputerKey,
        /// The room. Two repairs of the same room mustn't overtake each other.
        room: RoomId,
        /// As JSON.
        params: String,
    },
    /// The person has read that a change was refused. The computer has to hear it some time, as something owed.
    Dismiss {
        /// The computer.
        computer: ComputerKey,
        /// The room.
        room: RoomId,
        /// The id under which the change was sent.
        send_id: Arc<str>,
    },
    /// Have the open room read once more. [`OpenRoom::looked`] has the mark when an answer is here that was asked for after this.
    Read {
        /// The room.
        room: RoomId,
        /// Higher each time.
        mark: u64,
    },
}
