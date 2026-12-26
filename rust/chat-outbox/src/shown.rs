//! What a page shows of a message. A page needs no rule of its own to draw it.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::events::Millis;
use crate::lists::Awaits;
use crate::names::{Address, ComputerId, FileId, MessageId, To};

/// A message as a page shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// Its id.
    pub id: MessageId,
    /// The id under which the person has sent it. It stays when "Send again" or the way of its files gives the message
    /// another one, so the page can tell that it's the same message.
    pub first_id: MessageId,
    /// Whom it's for.
    pub to: To,
    /// The chat that has it or may have it, for a message that was [`Taken`](State::Taken) or has [`Stopped`](State::Stopped)
    /// after that. Only this one can be asked for it by its id: that another computer has never seen it proves nothing. `None`
    /// while it's on its way, and for one that surely never left.
    pub went_to: Option<Address>,
    /// The words. They can always be copied.
    pub text: Arc<str>,
    /// Its files, in their order.
    pub files: Vec<FileId>,
    /// When it was written, in Unix milliseconds.
    pub written: Millis,
    /// How it stands.
    pub state: State,
    /// It still waits at its computer, and the person has asked for it back. It's not known yet whether that has worked, and
    /// until then nothing else is offered. **Say only that it's being taken back.** It can go on after a start of the app.
    pub taking_back: Option<TakingBack>,
    /// What the person can do about it now.
    pub offers: Offers,
}

/// How a message stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// It's on its way, or has waited for less than six seconds.
    OnItsWay,
    /// It waits. It stays like this while the app tries again by itself.
    Waiting {
        /// What for.
        what: WaitsFor,
        /// Since when, in Unix milliseconds.
        since: Millis,
        /// An earlier try may have arrived. The computer recognizes the next one, so the Fonso gets the message once.
        may_have_arrived: bool,
    },
    /// The computer has it. The page takes the message away when the chat shows it.
    Taken {
        /// What the computer itself says that the message waits for there.
        awaits: Option<Awaits>,
    },
    /// It doesn't go by itself any more.
    Stopped {
        /// Why.
        why: Why,
        /// The computer's code for it, for the details. It's no text for a person.
        code: Option<String>,
        /// Since when, in Unix milliseconds.
        since: Millis,
    },
}

/// What a message waits for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaitsFor {
    /// A session with this computer.
    Computer(ComputerId),
    /// The service on this computer. The computer itself is there.
    Service(ComputerId),
    /// The answer of this computer was lost, and it's asked again.
    Answer(ComputerId),
    /// The app has to find out where the Fonso is.
    Place,
    /// The end of the Fonso's move.
    Move,
    /// The Fonso lives on this computer now, and the message was written for another one. The app has to agree. It's
    /// only asked for when the app said so at its start.
    Agreement(ComputerId),
    /// The computer has refused it for now.
    Refusal {
        /// Why.
        by: ForNow,
        /// When it goes again, if the computer has named a time. In Unix milliseconds.
        next: Option<Millis>,
        /// Until when the app goes on trying, in Unix milliseconds. `None` when that isn't sure, because a try may
        /// have arrived.
        until: Option<Millis>,
    },
    /// Its files are on their way to the computer. How far they are is known to whoever brings them.
    Files,
    /// This device can't write at the moment, so the message can't leave.
    Storage,
}

/// Why a computer has refused a message for now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForNow {
    /// The Fonso's account is at its limit.
    AccountLimit,
    /// No account could be chosen just now.
    NoAccountNow,
    /// The Fonso's account is busy with other answers.
    AccountBusy,
    /// Something is wrong with the list of models.
    ModelList(ModelList),
    /// Something on the computer is starting or busy.
    Busy,
}

/// What is wrong with the list of models.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelList {
    /// It isn't trusted any more.
    Withdrawn,
    /// It can't be checked at the moment.
    Unchecked,
    /// It has been replaced by another one.
    Replaced,
    /// The computer names a cause that this version doesn't know.
    Other,
}

/// Why a message has stopped.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// It may have arrived. It isn't sent again, not even by the person, unless its computer says that it has never seen it.
    MayHaveArrived,
    /// It was refused for now, for ten minutes or at its turn in the chat, or until a time that is too far away.
    Refused {
        /// Why.
        by: ForNow,
        /// The time that the computer has named, if it's still to come. In Unix milliseconds.
        until: Option<Millis>,
    },
    /// The person has taken it back with [`Event::Edit`](crate::Event::Edit) while it waited at its computer. It surely never
    /// reaches the Fonso, and its words and files are still here.
    ///
    /// **Whoever draws the chat gives the same `Edit` once more, by itself:** as soon as the first one is answered with
    /// [`Answer::Done`](crate::Answer::Done), and also when a chat is opened that has a message like this. Only that puts the
    /// words into the field. Minutes can lie between the two, and in them the field belongs to what the person writes by then:
    /// words that came there unasked would be overwritten by the next letter.
    TakenBack,
    /// It couldn't leave for seven days.
    TooLong,
    /// The Fonso is out of reach, or its new address didn't become known in time. Or a chat with a fixed address isn't
    /// there any more.
    Moved,
    /// Its computer isn't paired any more.
    NotPaired,
    /// The chat isn't running.
    ChatNotRunning,
    /// The Fonso is paused.
    Paused,
    /// No account may be used for this Fonso.
    NoAccount,
    /// The Fonso's program isn't on this computer, or the only copy of it doesn't run. The computer has recorded nothing, so the
    /// same message goes through once the program is installed.
    NoProgram {
        /// The program by the computer's name for it, for example `claude-code`. Without it, it's the one that the chat runs on.
        harness: Option<String>,
        /// There is a copy, and it's known not to work.
        is_broken: bool,
    },
    /// The folder that the chat works in isn't there any more. The computer has recorded nothing, so the same message goes through
    /// once the folder is back.
    NoFolder {
        /// The folder, when the refusal names it. A message that the computer had kept for a while comes back without it.
        path: Option<String>,
    },
    /// The model that the Fonso is set to can't answer any more. The person can choose another one, and then send the message
    /// again.
    ModelGone {
        /// What has become of it.
        end: ModelEnd,
        /// The provider's id, when the computer has named the model whole. The Fonso can be set to another one by now.
        provider: Option<String>,
        /// The model's own id. It's there exactly when the provider's is.
        model: Option<String>,
    },
    /// It surely never reached the Fonso. This is the computer's word for the reason, for example `runner_unavailable`.
    /// New words can come at any time.
    NotDelivered(Option<String>),
    /// The Fonso's program has refused it for good. This is the computer's word for the cause.
    HostRefused(Option<String>),
    /// The Fonso is archived.
    Archived,
    /// The chat ends and takes nothing any more.
    Released {
        /// When it's deleted, in Unix milliseconds.
        deleted_at: Option<Millis>,
    },
    /// This device may not send this to this Fonso or room.
    NotAllowed,
    /// The Fonso's runner has refused it for good.
    RunnerRefused,
    /// The computer can't take these words.
    Invalid,
    /// It's too large.
    TooLarge,
    /// Its JSON request was too long for the computer.
    RequestTooLong(crate::RequestTooLong),
    /// Another message has gone under this id.
    IdConflict,
    /// It was refused because of its files.
    Files,
    /// One of its files can't go, or all of them together can't.
    File(FileTrouble),
    /// The room has ended.
    RoomEnded,
    /// The person isn't in the room any more.
    NotInRoom,
    /// The computer has refused it with a code that this version doesn't know.
    Unknown,
}

/// Why the model of a Fonso can't answer any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelEnd {
    /// No key or sign-in is left that it could run on.
    NotSignedIn,
    /// The model itself is gone, for example because its provider has retired it.
    Unknown,
}

impl ModelEnd {
    /// What the code of a runner says about the model. `None` for every other code.
    pub(crate) fn of(code: &str) -> Option<Self> {
        match code {
            "provider_not_signed_in" => Some(Self::NotSignedIn),
            "model_unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

/// Why a message has stopped because of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileTrouble {
    /// The computer takes no file of this size.
    TooLarge {
        /// The largest that it takes, in bytes.
        limit: Option<u64>,
    },
    /// The computer has too little space.
    NoSpace,
    /// The Fonso's model can't take a file of this type, and the chat has no project to put it in.
    NotTaken,
    /// It arrived with other bytes, again and again.
    Damaged,
    /// The computer didn't have the finished uploads any more when the message came, again and again.
    Lost,
    /// The computer's owner has to allow it first that files are written into the project's folder.
    NotPermitted,
    /// The chat's project has another folder now.
    FolderChanged,
    /// The computer doesn't write into the project's folder, because the folder isn't safe.
    FolderUnsafe,
    /// It can't be read on this device any more.
    NotOnThisDevice,
    /// The message has more files than the chat takes.
    TooMany,
    /// The files are too large together.
    TooLargeTogether {
        /// How much they may have together, in bytes.
        limit: Option<u64>,
    },
}

/// What the person wants with a message that they take back from its computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TakingBack {
    /// Its words and files, by [`Event::Edit`](crate::Event::Edit).
    Edit,
    /// That it ends, by [`Event::Delete`](crate::Event::Delete).
    Delete,
    /// That its words go again as a new message of this device, by [`Event::TakeOver`](crate::Event::TakeOver). Only for one that
    /// another device has sent.
    SendAgain,
}

/// What the person can do about a message now. A command that isn't offered is answered with
/// [`Answer::NotNow`](crate::Answer::NotNow).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offers {
    /// [`Event::TryNow`](crate::Event::TryNow). Behind another message it tries that one.
    pub try_now: bool,
    /// [`Event::SendAgain`](crate::Event::SendAgain).
    pub send_again: bool,
    /// [`Event::Edit`](crate::Event::Edit).
    pub edit: bool,
    /// [`Event::Delete`](crate::Event::Delete).
    pub delete: bool,
    /// [`Event::Agree`](crate::Event::Agree).
    pub agree: bool,
}
