//! What goes in and what comes out.

use std::{fmt, sync::Arc};

use phone_merge::ComputerKey;
use phone_wire::services::THALAMUS;

use crate::{
    names::Program,
    show::{Button, PageId},
    wire::Unexpected,
};

/// A moment on a clock that never jumps, in milliseconds. Where it starts doesn't matter.
pub type Millis = i64;

/// A message in a chat, by the id that the app has for it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CardId(pub Arc<str>);

/// One reading, from [`Order::Read`] to [`Event::Read`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReadId(pub(crate) u64);

/// One install, from [`Order::Install`] to [`Event::Ended`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InstallId(pub(crate) u64);

/// Which of the two operations a computer offers to this phone, by its own list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offers {
    /// `harness.status`.
    pub status: bool,
    /// `harness.install`.
    pub install: bool,
}

/// Something on the screen that shows how a program stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    /// The card of a message, see [`Event::Refused`].
    Card(CardId),
    /// The row of a sign-in, for one computer.
    SignIn {
        /// The computer.
        computer: ComputerKey,
        /// The sign-in by the computer's name for it, for example `oauth:anthropic`.
        sign_in: Arc<str>,
    },
}

/// Something that has happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The paired computers. One that is gone takes everything with it that it said.
    Paired(Vec<ComputerKey>),
    /// There is a session with this computer, and it's a new one.
    SessionUp(ComputerKey),
    /// The session is gone.
    SessionDown(ComputerKey),
    /// The computer's list of its operations has come, or a new one. Until the first one nothing is read.
    Offers(ComputerKey, Offers),

    /// A message was refused because the program is missing or broken. To be told each time a message is refused, and for
    /// every message that has stopped so when its chat is opened.
    Refused {
        /// The message.
        card: CardId,
        /// The computer that has refused it.
        computer: ComputerKey,
        /// The program that the refusal names, or the one that the chat runs on if it names none.
        harness: Arc<str>,
        /// There is a copy, and it doesn't work.
        is_broken: bool,
    },
    /// This message has gone out again, or it isn't there any more.
    CardGone(CardId),

    /// What is on the screen now and shows how a program stands: always the whole list, without the sheet. Scrolling a row
    /// into sight counts as looking at it anew, so a page that is a list names all its rows at once.
    InSight(Vec<Shown>),
    /// Whether the app is in front. While it isn't, nobody sees anything. It begins as in front.
    Front(bool),

    /// The person has pressed the button of a line, or wants to see how far it is. The sheet opens, and nothing is installed.
    Open {
        /// The computer.
        computer: ComputerKey,
        /// The program.
        program: Program,
    },
    /// The person has pressed a button of the sheet, or has put the sheet away, which is a [`Button::Close`].
    Press(PageId, Button),

    /// A reading is over. **Each [`Order::Read`] gets exactly one.**
    Read(ReadId, Came),
    /// An install that was asked for is over. **Each [`Order::Install`] gets exactly one.** It doesn't say that anything is
    /// installed, only what became of the request.
    Ended(InstallId, End),

    /// Nothing but the time. To be sent when [`Programs::wake_at`](crate::Programs::wake_at) has come.
    Tick,
}

/// How a reading has ended.
#[derive(Clone, PartialEq, Eq)]
pub enum Came {
    /// With this answer.
    Answer(Vec<u8>),
    /// The computer has refused it with this code.
    Refused(String),
    /// The computer doesn't offer it to this phone.
    NotOffered,
    /// There was no answer.
    Nothing,
}

/// What became of the request for an install.
#[derive(Clone, PartialEq, Eq)]
pub enum End {
    /// The computer has answered.
    Answer(Vec<u8>),
    /// The computer has refused it.
    Refused {
        /// The code.
        code: String,
        /// The message beside it.
        message: Option<String>,
        /// The computer's JSON detail, if provided.
        detail: Option<Vec<u8>>,
    },
    /// The computer doesn't offer it to this phone, so surely nothing was sent.
    NotOffered,
    /// Surely nothing has reached the computer.
    NotSent,
    /// Nobody knows whether it has arrived. Also for an answer that was lost or left out.
    NotKnown,
}

/// Without the bodies, which can have paths with somebody's name in them.
impl fmt::Debug for Came {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answer(body) => write!(to, "Answer({} bytes)", body.len()),
            Self::Refused(code) => write!(to, "Refused({code})"),
            Self::NotOffered => to.write_str("NotOffered"),
            Self::Nothing => to.write_str("Nothing"),
        }
    }
}

/// Without the body and the message, like [`Came`].
impl fmt::Debug for End {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answer(body) => write!(to, "Answer({} bytes)", body.len()),
            Self::Refused { code, .. } => write!(to, "Refused({code})"),
            Self::NotOffered => to.write_str("NotOffered"),
            Self::NotSent => to.write_str("NotSent"),
            Self::NotKnown => to.write_str("NotKnown"),
        }
    }
}

/// One call to a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// The service on the computer.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: String,
}

impl Call {
    /// Reads the programs on a computer without changing them.
    pub fn status() -> Self {
        Self {
            service: THALAMUS,
            operation: "harness.status",
            params: "{}".into(),
        }
    }

    /// `name` is one of [`Program::to_install`], so nothing in it has to be escaped.
    pub(crate) fn install(name: &'static str) -> Self {
        Self {
            service: THALAMUS,
            operation: "harness.install",
            params: format!(r#"{{"harness":"{name}"}}"#),
        }
    }
}

/// Something to be done.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "nothing is read or installed before this is done"]
pub enum Order {
    /// Read how the programs of this computer stand, and answer with [`Event::Read`].
    Read {
        /// The number of this reading.
        id: ReadId,
        /// The computer.
        computer: ComputerKey,
        /// What to call.
        call: Call,
        /// After this time the answer isn't needed any more.
        time: Millis,
    },
    /// Ask this computer for an install, **once and never again by itself,** and answer with [`Event::Ended`]. The computer can
    /// ask first who is there, and gives the person 290 seconds for that.
    Install {
        /// The number of this request.
        id: InstallId,
        /// The computer.
        computer: ComputerKey,
        /// What to call.
        call: Call,
    },
    /// An answer of this computer can't be read. For the record.
    Note(ComputerKey, Unexpected),
}
