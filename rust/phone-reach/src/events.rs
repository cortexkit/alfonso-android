//! What goes in, and what has to be done.

use std::fmt;

use phone_merge::{ComputerKey, Millis};

/// The operation that answers what this phone may use. It belongs to the service `callosum` and takes `{}`.
pub const READ: &str = "callosum.own_declared_operations_read";
/// The watch that tells when that has changed. It belongs to the service `callosum` and takes `{}`.
pub const WATCH: &str = "callosum.own_declared_operations_watch";

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// What it is.
    pub key: ComputerKey,
    /// The session with it. `None` while it doesn't answer.
    pub session: Option<Session>,
}

/// A session with a computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Session {
    /// Which session it is. A new one gets another number.
    pub number: u64,
    /// The computer offers [`READ`].
    pub reads: bool,
}

/// Something that has happened. One about a page or a reading that is over changes nothing, so the caller needn't sort them out.
#[derive(Clone, Debug)]
pub enum Event<'a> {
    /// All paired computers. To be sent at the start, and whenever a computer or its session changes.
    Computers(Vec<Computer>),
    /// The page of this computer is opened. There is one at a time, and the pages of its services and groups belong to it.
    Open(ComputerKey),
    /// The last of these pages is closed.
    Close,
    /// Read it anew: the app has come to the front with the page.
    Look,
    /// The [watch](Order::Watch) of this computer has opened, again or for the first time, or it has brought a notice. What the notice
    /// says isn't needed.
    Changed(ComputerKey),
    /// How a reading has ended, and the time of day then, in Unix milliseconds. **Each [`Order::Ask`] gets exactly one,** also when
    /// nothing has come.
    Heard(AskId, Came<'a>, Millis),
}

/// How a reading has ended.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Came<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused it with this code.
    Refused(&'a str),
    /// There was no answer.
    NoAnswer,
}

/// Without the answer.
impl fmt::Debug for Came<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answer(body) => write!(to, "Answer({} bytes)", body.len()),
            Self::Refused(code) => write!(to, "Refused({code})"),
            Self::NoAnswer => to.write_str("NoAnswer"),
        }
    }
}

/// Which reading an answer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Ask this computer [`READ`] with `{}`, and bring the answer back in [`Event::Heard`].
    Ask {
        /// For [`Event::Heard`].
        id: AskId,
        /// The computer.
        computer: ComputerKey,
    },
    /// Keep [`WATCH`] open at this computer from now on, in each session in which it's offered. Send [`Event::Changed`] each time that it
    /// has opened, because something can have changed while it wasn't there, and for each notice.
    Watch(ComputerKey),
    /// The watch isn't needed any more.
    StopWatching(ComputerKey),
}
