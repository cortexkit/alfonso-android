//! What goes in, and what has to be done.

use std::fmt;

use phone_merge::ComputerKey;

use crate::fields::Change;

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// What it is.
    pub key: ComputerKey,
    /// The session with it. `None` while it doesn't answer.
    pub session: Option<Session>,
}

/// A session with a computer, and what the computer offers in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Session {
    /// Which session it is. A new one gets another number.
    pub number: u64,
    /// The computer offers `user.get`.
    pub reads: bool,
    /// The computer offers `user.set`.
    pub saves: bool,
    /// The computer offers `enumerate`, with its workspaces and projects.
    pub lists: bool,
}

/// Something that has happened. One about a reading or a save that is over changes nothing, so the caller needn't sort them out.
#[derive(Clone, Debug)]
pub enum Event<'a> {
    /// All paired computers, in the order of pairing. To be sent at the start, and whenever a computer or its session changes.
    Computers(Vec<Computer>),
    /// Read the profile: the app has started, it has come to the front, or the page is opened.
    Look,
    /// The list "What you know" is shown now, or it isn't any more. While it's shown, each computer is asked for its workspaces and
    /// projects, once in each session and each time that this says `true`.
    ListShown(bool),
    /// Ask once more for what a question hasn't brought. To be sent a while after [`Profile::wants_again`](crate::Profile::wants_again)
    /// has said yes.
    Again,
    /// The person has tapped "Save" on a sheet.
    Save(SaveId, Change),
    /// How a reading has ended. **Each [`Order::Ask`] gets exactly one,** also when nothing has come.
    Heard(AskId, Came<'a>),
    /// How a save has ended. **Each [`Order::Save`] gets exactly one.**
    Ended(SaveId, End<'a>),
}

/// How a reading has ended.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Came<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// There was none, or the computer has refused it.
    Nothing,
}

/// How a save has ended.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum End<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused it with this code.
    Refused(&'a str),
    /// Surely nothing has reached the computer.
    NotSent,
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// Without the answer, which is about the person.
impl fmt::Debug for Came<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answer(body) => write!(to, "Answer({} bytes)", body.len()),
            Self::Nothing => to.write_str("Nothing"),
        }
    }
}

/// Without the answer, which is about the person.
impl fmt::Debug for End<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answer(body) => write!(to, "Answer({} bytes)", body.len()),
            Self::Refused(code) => write!(to, "Refused({code})"),
            Self::NotSent => to.write_str("NotSent"),
            Self::NotKnown => to.write_str("NotKnown"),
        }
    }
}

/// Which reading an answer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// One tap on "Save".
///
/// **The caller gives a random number that never comes twice,** also not after a new start of the app: the computer gets it as the key
/// of the request, and does nothing for a key that it has seen before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SaveId(pub u64);

/// What is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question {
    /// `user.get`
    Profile,
    /// `enumerate`
    Places,
}

impl Question {
    /// The operation of the service `entorhinal`.
    pub fn operation(self) -> &'static str {
        match self {
            Self::Profile => "user.get",
            Self::Places => "enumerate",
        }
    }
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Ask a computer, and bring the answer back in [`Event::Heard`].
    Ask {
        /// For [`Event::Heard`].
        id: AskId,
        /// The computer.
        computer: ComputerKey,
        /// What for.
        question: Question,
        /// The parameters, as JSON.
        params: String,
    },
    /// Send this change once, and never again by itself. Bring the end back in [`Event::Ended`].
    Save(Call),
    /// Keep these bytes on the disk in the place of the earlier ones, for [`Profile::new`](crate::Profile::new) at the next start. They
    /// are about the person. `None` if nothing is to be kept any more, because no computer is paired.
    Keep(Option<Vec<u8>>),
}

/// A `user.set` to be sent.
#[derive(Clone, PartialEq, Eq)]
pub struct Call {
    /// The tap that it belongs to.
    pub id: SaveId,
    /// The computer that it goes to.
    pub computer: ComputerKey,
    /// The parameters, as JSON.
    pub params: String,
}

/// Without the parameters, which hold words of the person.
impl fmt::Debug for Call {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "Call({:?})", self.id)
    }
}
