//! What goes in and what comes out.

use std::fmt;

use phone_wire::Json;
use serde::{Deserialize, Serialize};

/// A moment or a span in milliseconds.
pub type Millis = i64;

/// The time on two clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that never jumps and goes on while the phone sleeps. All waits count on it.
    pub steady: Millis,
    /// The time of day in Unix milliseconds. It says when a run was pressed.
    pub real: Millis,
}

/// A chat, as the app knows it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Chat {
    /// The computer that has it.
    pub computer: String,
    /// What runs it, as the computer calls it.
    pub harness: String,
    /// The chat on that computer.
    pub session: String,
}

/// A command. Its id is only unique within its service.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CommandKey {
    /// The service that has it, by the name that the computers use.
    pub service: String,
    /// The command.
    pub id: String,
}

/// The random number that the app has given one press on "Run". The service recognizes a repeated run by it, so a number is never used
/// for two presses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PressId(pub u64);

/// One reading, from [`Order::Ask`] to [`Event::Heard`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// One preview on the screen. A press names it, so a press on another one does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PreviewId(pub u64);

/// Something that has happened.
///
/// An event about a reading or a run that is over changes nothing, so the caller needn't sort them out.
#[derive(Clone, PartialEq)]
pub enum Event {
    /// The person has opened this chat. An earlier one is closed with it.
    Open(Chat),
    /// The Fonso of the open chat has another program or another computer, and this is where its chat is now.
    Moved(Chat),
    /// The chat's page has everything that it was waiting for. The commands are read only from then on, so that they never hold up the
    /// chat itself.
    Quiet,
    /// The person has left the chat. A run that is out goes on.
    Close,
    /// Whether the app is in front with the chat. It's true at the start.
    Front(bool),
    /// Whether there's a connection to this computer.
    Session(String, bool),
    /// This computer isn't paired any more.
    Unpaired(String),

    /// What stands in the message field now.
    Draft {
        /// The text.
        text: String,
        /// There's also a quote, a file or a photo, and no command takes those.
        has_more: bool,
    },
    /// The person has chosen a command from the list.
    Pick(CommandKey),
    /// The person has taken the command out of the field. While its run is out it stays.
    Drop,
    /// The person has changed a value.
    Set {
        /// The value's [key](crate::Row::key).
        key: String,
        /// What stands there now.
        given: Given,
    },
    /// The person has pressed "Run".
    Press {
        /// The number of this press.
        id: PressId,
        /// The preview that was on the screen.
        seen: PreviewId,
        /// They have held the button for its whole time.
        held: bool,
    },
    /// The end of the check that [`Order::Check`] has asked for.
    Checked(PressId, Checked),
    /// The person has read how a run has ended, and it goes from the page.
    Dismiss,

    /// The end of a reading. **Each [`Order::Ask`] gets exactly one,** also when there's no connection to ask over, unless it was
    /// [forgotten](Order::Forget).
    Heard(AskId, Came),
    /// Whether the answer to this run was lost and it's being found out what became of it.
    InDoubt(PressId, bool),
    /// How a run has ended. **Each [`Order::Run`] and each [`Order::Look`] gets exactly one.**
    Ended(PressId, RunEnd),
    /// The section `summarizer` of this chat, as Magic Context has sent it. See [`Commands::wants_summary`](crate::Commands::wants_summary).
    Summary {
        /// The chat that it's about.
        chat: Chat,
        /// When it was asked for, on the steady clock. An older one never takes the place of a newer one.
        asked: Millis,
        /// The body of the answer.
        body: Vec<u8>,
    },

    /// Nothing but the time. To be sent when [`Commands::wake_at`](crate::Commands::wake_at) has come, after everything else that waits.
    Tick,
}

/// What the person has put in the place of a value.
#[derive(Clone, PartialEq, Eq)]
pub enum Given {
    /// The text of a field, also of one for a number.
    Text(String),
    /// The value of the option that they have chosen.
    Choice(String),
    /// A switch.
    Switch(bool),
}

/// How the check of the person has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checked {
    /// It's the person who the phone belongs to.
    Yes,
    /// They have cancelled it, or it was somebody else.
    No,
    /// This phone can't check anybody, for example because it has no lock.
    NotPossible,
}

/// What a reading has brought.
#[derive(Clone, PartialEq, Eq)]
pub enum Came {
    /// The body of the answer, bare or inside `{"result": ...}`.
    Answer(Vec<u8>),
    /// The computer has refused.
    Refused {
        /// Its code.
        code: String,
        /// Its detail as JSON, if there is one.
        detail: Option<Vec<u8>>,
    },
    /// Nothing has come, or there was no connection.
    Nothing,
}

/// How a run has ended, by the one who has sent it.
#[derive(Clone, PartialEq, Eq)]
pub enum RunEnd {
    /// The service has answered with this body, and the answer holds.
    Answered(Vec<u8>),
    /// The service, or the computer, has refused it, and nothing ran.
    Refused {
        /// Its code.
        code: String,
        /// Its detail as JSON, if there is one.
        detail: Option<Vec<u8>>,
    },
    /// Surely nothing has run, because it couldn't be brought there.
    NotSent,
    /// Nothing has run, because the phone's storage couldn't take it.
    NotStored,
    /// Nobody can say whether it ran.
    Open {
        /// The body of the last answer, if it was an answer and no refusal. It can have a word that this app doesn't know, and then the
        /// page says that instead.
        body: Option<Vec<u8>>,
    },
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// Read something from a computer.
    Ask(Ask),
    /// The answer to this reading isn't needed any more.
    Forget(AskId),
    /// The command stands beside the field now, so its text goes.
    EmptyField,
    /// Let Android check that it's the person, and answer with [`Event::Checked`].
    Check(PressId),
    /// Write this down in place of an older one for the same press. **It has to be on the storage before the [`Order::Run`] that
    /// follows it goes out,** so that a new start knows of the run.
    Keep(Kept),
    /// This run needn't be known any more after a start: the person has seen its end, or it's too late for it. If something else counts
    /// it as one that the person hasn't heard of, it's told now.
    Unkeep(PressId),
    /// Run a command: write it down, send it, and send the same again by the rules for changes.
    Run(Run),
    /// Find out what became of a run from before the start, once and without sending it again. Answered with [`Event::Ended`].
    Look(PressId),
}

/// One reading.
#[derive(Clone, PartialEq, Eq)]
pub struct Ask {
    /// Its number.
    pub id: AskId,
    /// The computer.
    pub computer: String,
    /// The service. All of them are questions, see [`phone_wire::operations`].
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters as JSON.
    pub params: String,
}

/// A run, exactly as the person has seen it in the preview.
#[derive(Clone, PartialEq, Eq)]
pub struct Run {
    /// The press. The service gets it as the run's id.
    pub press: PressId,
    /// The computer.
    pub computer: String,
    /// The command.
    pub command: CommandKey,
    /// What it's about, in the words of the computer.
    pub subject: Json,
    /// The values that the person has changed: a JSON object.
    pub args: Json,
    /// The version of the preview that was on the screen.
    pub preview: String,
}

/// What a new start has to know about a run that was out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    /// The press.
    pub press: PressId,
    /// The chat that it was made in.
    pub chat: Chat,
    /// The command.
    pub command: CommandKey,
    /// Its title, for a line about it.
    pub title: String,
    /// When it was pressed, in Unix milliseconds.
    pub pressed: Millis,
}

// What the person has typed never gets into a log, and neither does an answer, which can hold names.

impl fmt::Debug for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open(chat) => write!(f, "Open({chat:?})"),
            Self::Moved(chat) => write!(f, "Moved({chat:?})"),
            Self::Quiet => f.write_str("Quiet"),
            Self::Close => f.write_str("Close"),
            Self::Front(is) => write!(f, "Front({is})"),
            Self::Session(computer, is) => write!(f, "Session({computer}, {is})"),
            Self::Unpaired(computer) => write!(f, "Unpaired({computer})"),
            Self::Draft { has_more, .. } => write!(f, "Draft(has_more: {has_more})"),
            Self::Pick(key) => write!(f, "Pick({key:?})"),
            Self::Drop => f.write_str("Drop"),
            Self::Set { key, .. } => write!(f, "Set({key})"),
            Self::Press { id, seen, held } => write!(f, "Press({id:?}, {seen:?}, held: {held})"),
            Self::Checked(id, checked) => write!(f, "Checked({id:?}, {checked:?})"),
            Self::Dismiss => f.write_str("Dismiss"),
            Self::Heard(id, came) => write!(f, "Heard({id:?}, {came:?})"),
            Self::InDoubt(id, is) => write!(f, "InDoubt({id:?}, {is})"),
            Self::Ended(id, end) => write!(f, "Ended({id:?}, {end:?})"),
            Self::Summary { asked, .. } => write!(f, "Summary(asked: {asked})"),
            Self::Tick => f.write_str("Tick"),
        }
    }
}

impl fmt::Debug for Given {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Text(_) => "Text(..)",
            Self::Choice(_) => "Choice(..)",
            Self::Switch(_) => "Switch(..)",
        })
    }
}

impl fmt::Debug for Came {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answer(body) => write!(f, "Answer({} bytes)", body.len()),
            Self::Refused { code, .. } => write!(f, "Refused({code})"),
            Self::Nothing => f.write_str("Nothing"),
        }
    }
}

impl fmt::Debug for RunEnd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answered(body) => write!(f, "Answered({} bytes)", body.len()),
            Self::Refused { code, .. } => write!(f, "Refused({code})"),
            Self::NotSent => f.write_str("NotSent"),
            Self::NotStored => f.write_str("NotStored"),
            Self::Open { .. } => f.write_str("Open"),
        }
    }
}

impl fmt::Debug for Ask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Ask({:?} {})", self.id, self.operation)
    }
}

impl fmt::Debug for Run {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Run({:?} {:?})", self.press, self.command)
    }
}
