//! What goes in and what comes out beside the page.

use std::fmt;
use std::sync::Arc;

use phone_views::{ComputerKey, ComputerName, FonsoId, Millis, Reach, WhereNow};

/// The list of the computers that a Fonso can move to.
pub const TARGETS: &str = "agent.archive_targets";
/// The start.
pub const MOVE: &str = "agent.move";
/// All moves that a computer knows.
pub const MOVES: &str = "agent.moves";
/// The state of one.
pub const STATUS: &str = "agent.move_status";
/// The stop.
pub const ABORT: &str = "agent.move_abort";

/// A question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// A change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TapId(pub(crate) u64);

/// Names the choice in the sheet together with what it will cost. **A tap on the button brings back the one that was on the screen,** and
/// when the choice or its cost is another one by now, the tap does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stamp(pub u64);

/// A paired computer, as it is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// Its key.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// The id with which the computers speak about each other. A move names its target by it.
    pub member: Option<Arc<str>>,
    /// Whether it answers.
    pub reach: Reach,
    /// The session, while there is one. Another number is another session.
    pub session: Option<u64>,
    /// Whether it offers this phone everything for a move except the stop. `None` as long as it hasn't said it in this session.
    pub moves: Option<bool>,
    /// Whether it offers the stop.
    pub stops: bool,
}

/// The Fonso of the open page, as the lists have it now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonso {
    /// The paired computer that it's on, by the last word about it.
    pub on: Option<ComputerKey>,
    /// Where it is for sure, and whether it's moving.
    pub now: WhereNow,
    /// It's moving to another harness, or is stuck on the way. It can do one move at a time.
    pub changes_harness: bool,
}

/// Something that has happened.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The paired computers are these now, always all of them.
    Computers(Vec<Computer>),
    /// The Fonso of the open page is this now. `None` when no computer names it.
    Fonso(Option<Fonso>),
    /// What was kept about this computer, after an [`Order::Find`].
    Kept(ComputerKey, Option<Vec<u8>>),

    /// The page of this Fonso was opened.
    Open(FonsoId),
    /// It was closed.
    Close,
    /// The person sees the page, or doesn't any more. **A page that was just opened isn't seen yet.** Nothing is read for one that isn't.
    Shown(bool),
    /// They tap "Move to another computer…".
    OpenSheet,
    /// They close the sheet. What has left goes on.
    CloseSheet,
    /// "Try again" below a list that couldn't be read.
    ReadAgain,
    /// They choose this computer, by its [`member`](crate::Target::member).
    Pick(Arc<str>),
    /// They tap "Move to home-pc".
    Start {
        /// What was on the screen.
        stamp: Stamp,
        /// A key that nobody has ever used. It's taken only if there's none yet for this very move.
        key: String,
    },
    /// They tap "Stop the move".
    Stop {
        /// The [`cut`](crate::Card::cut) of the card.
        cut: Arc<str>,
        /// As for a start.
        key: String,
    },

    /// A question has ended.
    Read(AskId, Came),
    /// A change has ended.
    Ended(TapId, End),
    /// The moment has come that [`wake_at`](crate::Journey::wake_at) has named.
    Tick,
}

/// What a question has brought.
#[derive(Clone, PartialEq, Eq)]
pub enum Came {
    /// The answer, whole.
    Answer(Vec<u8>),
    /// The computer has refused it with this code.
    Refused(String),
    /// Nothing: it was lost, or it took too long.
    Nothing,
}

/// Without the answer, which has names in it.
impl fmt::Debug for Came {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answer(body) => write!(f, "Answer({} bytes)", body.len()),
            Self::Refused(code) => write!(f, "Refused({code})"),
            Self::Nothing => f.write_str("Nothing"),
        }
    }
}

/// How a change has ended.
#[derive(Clone, PartialEq, Eq)]
pub enum End {
    /// The computer has answered. The whole body.
    Done(Vec<u8>),
    /// It has refused it.
    Refused {
        /// The code.
        code: String,
        /// What belongs to it, as JSON.
        detail: Option<Vec<u8>>,
        /// The computer's own sentence, for "Details".
        message: Option<String>,
    },
    /// It surely never left.
    NotSent,
    /// The phone couldn't write it down, and so it never left.
    NotStored {
        /// The storage is full. Otherwise it has failed for another reason.
        is_full: bool,
    },
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// Without what has names in it.
impl fmt::Debug for End {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Done(body) => write!(f, "Done({} bytes)", body.len()),
            Self::Refused { code, .. } => write!(f, "Refused({code})"),
            Self::NotSent => f.write_str("NotSent"),
            Self::NotStored { is_full } => write!(f, "NotStored(full: {is_full})"),
            Self::NotKnown => f.write_str("NotKnown"),
        }
    }
}

/// A call of the service `entorhinal`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// Which operation.
    pub operation: &'static str,
    /// Its parameters, as JSON.
    pub params: String,
}

/// Something to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Say what is kept about this computer, with [`Event::Kept`]. It comes once for each computer.
    Find(ComputerKey),
    /// Keep this about this computer in the place of what is there, or nothing any more. **When a tap stands behind it, the tap may leave only
    /// if this was written.**
    Keep(ComputerKey, Option<Vec<u8>>),
    /// Ask this computer, in its present session.
    Ask {
        /// For the answer.
        id: AskId,
        /// Whom.
        computer: ComputerKey,
        /// What.
        call: Call,
    },
    /// Nobody waits for this question any more.
    Forget(AskId),
    /// Change something, once. **It never goes again by itself.** The computer asks the person whether it's them before it answers, and
    /// that can take [`LIVES`](crate::LIVES).
    Tap {
        /// For the end.
        id: TapId,
        /// Where.
        computer: ComputerKey,
        /// What.
        call: Call,
        /// On the steady clock: after this moment it must not leave any more.
        until: Millis,
    },
    /// The answer to this operation can't be read. A line for the record.
    Unreadable(&'static str),
}
