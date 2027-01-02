//! What the rules hear, and what they order.

use std::sync::Arc;

use phone_views::{ComputerKey, ComputerName, Millis, Reach};
use sentences::{Language, Sentence};

/// Names one question. It's never used twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QuestionId(pub u64);

/// One of the four pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum At {
    /// The list of the computers.
    List,
    /// The page of one computer.
    Computer(ComputerKey),
    /// The page with the parts of one computer.
    Parts(ComputerKey),
    /// The page with the updates.
    Updates,
}

/// Whether a computer offers something to this phone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Offered {
    /// It does.
    Yes,
    /// Its Connected Devices is too old for it.
    TooOld,
    /// It's new enough, and the person has switched that off for this phone.
    SwitchedOff,
    /// Nobody can say it yet, because its services are still starting.
    #[default]
    NotKnownYet,
}

/// A connection to a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// Which one. Each new connection has another number.
    pub session: u64,
    /// Whether it tells about itself.
    pub read: Offered,
    /// Whether it tells what a new version brings.
    pub notes: Offered,
    /// Whether this phone may update it.
    pub update: Offered,
    /// Whether it tells how this phone's approval key stands there.
    pub standing: Offered,
    /// Whether it says which one is the account's main computer.
    pub names_main: bool,
    /// With what this phone signs there. `None` while the phone can't sign, or while the computer hasn't said how it calls the pairing.
    pub signs: Option<SignsAs>,
}

/// With what this phone signs for one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignsAs {
    /// The fingerprint of the phone's approval key.
    pub key: Arc<str>,
    /// How the computer calls its pairing with this phone.
    pub pairing_id: Arc<str>,
}

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// Its key, which stays the same for ever.
    pub key: ComputerKey,
    /// By which fingerprint the computers name each other, if it's known.
    pub fingerprint: Option<Arc<str>>,
    /// Another number for each pairing. What a computer said before it was paired anew doesn't count any more.
    pub pairing: u32,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// Whether it answers, as every page of the app says it.
    pub reach: Reach,
    /// The connection, while there is one.
    pub link: Option<Link>,
}

/// What became of a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came<'a> {
    /// The body of the answer.
    Answer(&'a [u8]),
    /// The computer has refused it, with this code.
    Refused(&'a str),
    /// Nothing has come.
    Nothing,
}

/// Names one signature. It's never used twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignId(pub u64);

/// Names one change at a computer. It's never used twice, also when the same is asked for once more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChangeId(pub u64);

/// How Android's check has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signed {
    /// There's a signature. Whoever has asked for it keeps it, and it never comes here.
    Yes,
    /// The person has closed the check, or it was closed.
    Cancelled,
    /// This phone can't sign at the moment.
    NotPossible,
}

/// What became of a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Became<'a> {
    /// The body of the answer.
    Done(&'a [u8]),
    /// The computer has refused it, with this code.
    Refused(&'a str),
    /// It has surely never left the phone.
    NotSent,
    /// The same, because this phone couldn't write something down first.
    NotStored {
        /// Its storage is full.
        is_full: bool,
    },
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// What the person does where several computers are updated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnUpdate {
    /// They have pressed the button that opens the sheet.
    Opens,
    /// They want this computer among those that are updated, or not any more.
    Ticks {
        /// Which [sheet](crate::UpdateSheet::id) they saw.
        sheet: u64,
        /// The computer.
        computer: ComputerKey,
        /// What they want.
        is_ticked: bool,
    },
    /// They have pressed the button of the sheet.
    Presses {
        /// Which sheet they saw.
        sheet: u64,
        /// [What stood in it](crate::UpdateSheet::stamp) when the finger came down. **With any other number than the newest one nothing is
        /// signed.**
        stamp: u64,
    },
    /// They have closed the sheet.
    Cancels(u64),
    /// "Update Birch all the same", with both computers that stood in the question and its number.
    GoesOn {
        /// The one in the way.
        about: ComputerKey,
        /// The one that begins then.
        then: ComputerKey,
        /// [Which question](crate::UpdatesAll::AsksToGoOn::stamp) they saw. **An older one changes nothing:** a computer that was away then can be back
        /// and broken by now, and nobody has asked about that.
        stamp: u64,
    },
}

/// Something that has happened.
#[derive(Clone, Debug, PartialEq)]
pub enum Event<'a> {
    /// These computers are paired now, always all of them.
    Computers(Vec<Computer>),
    /// The pages speak this language.
    Speaks(Language),
    /// The fingerprint by which the computers know this phone, or `None` while nobody knows it.
    IsCalled(Option<Arc<str>>),
    /// Whether the app is in front.
    InFront(bool),
    /// The phone was locked. Whoever opens it again may be somebody else.
    Locked,
    /// The pages are open. Which of them is in front, [`Comes`](Self::Comes) says.
    Opened,
    /// None of them is open any more.
    Closed,
    /// This page is in front of the person now.
    Comes(At),
    /// It isn't any more. When another one of them has come already, this says nothing.
    Leaves(At),
    /// The person has pulled the page down.
    Pulled,
    /// They want the row of this part open, or closed. At most one is open.
    Unfolds {
        /// The part's id.
        part: &'a str,
        /// What they want.
        is_open: bool,
    },
    /// The end of an [`Order::Ask`].
    Ended(QuestionId, Came<'a>),
    /// The answer to an [`Order::Find`]. `None` when nothing was kept.
    Found(ComputerKey, Option<&'a [u8]>),
    /// The person does something where several computers are updated.
    Updates(OnUpdate),
    /// The end of an [`Order::Sign`].
    Signed(SignId, Signed),
    /// The end of an [`Order::Accept`] or an [`Order::Start`].
    Changed(ChangeId, Became<'a>),
    /// The answer to an [`Order::FindRun`]. `None` when nothing was kept. Something that can't be read isn't the same: as long as a run from then
    /// could go on, no new one is offered.
    FoundRun(Option<&'a [u8]>),
    /// The moment has come that [`wake_at`](crate::Computers::wake_at) has named.
    Tick,
}

/// What a computer is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// Everything about itself: [`READ`](crate::READ).
    Itself,
    /// What the new versions of the part with this id bring: [`NOTES`](crate::NOTES).
    Notes(String),
    /// Whether what the person confirms on this phone counts there: [`STANDING`](crate::STANDING).
    Standing,
    /// Which one is the account's main computer: [`MAIN`](crate::MAIN).
    Main,
}

/// One computer in what the person signs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signs {
    /// The computer.
    pub computer: ComputerKey,
    /// How it calls its pairing with this phone.
    pub pairing_id: Arc<str>,
    /// The plan that the person has seen.
    pub plan: String,
}

/// Something to do.
#[derive(Clone, PartialEq, Eq)]
pub enum Order {
    /// Ask this computer. It always ends with an [`Event::Ended`], unless it was forgotten.
    Ask {
        /// For the end.
        id: QuestionId,
        /// Whom.
        computer: ComputerKey,
        /// What.
        what: What,
    },
    /// Nobody waits for this question any more.
    Forget(QuestionId),
    /// Say what was kept of this computer.
    Find(ComputerKey),
    /// Keep this answer of a computer in the place of the last one.
    Keep {
        /// Whose.
        computer: ComputerKey,
        /// As it came.
        answer: Vec<u8>,
    },
    /// Have the person sign this. It always ends with an [`Event::Signed`], unless it was ended before.
    Sign {
        /// For the end.
        id: SignId,
        /// Each computer with its plan, in the order in which they're updated.
        computers: Vec<Signs>,
        /// The phone's time at the press, which is signed, too.
        issued_at_ms: Millis,
        /// The title of Android's check: how many computers, or which one.
        title: Sentence,
        /// Below it: their names.
        names: Sentence,
    },
    /// Close Android's check. Its end counts for nothing any more.
    EndSign(SignId),
    /// Hand what was signed to this computer. It always ends with an [`Event::Changed`]. **It mustn't leave before the
    /// [`KeepRun`](Self::KeepRun) directly in front of it is surely written,** and ends with [`Became::NotStored`] when that can't be done.
    Accept {
        /// For the end.
        id: ChangeId,
        /// What was signed.
        signed: SignId,
        /// Whom.
        computer: ComputerKey,
        /// Its plan.
        plan: String,
    },
    /// Nobody needs this signature any more. Overwrite it.
    ForgetSigned(SignId),
    /// Have this computer begin the update that it has accepted. It always ends with an [`Event::Changed`]. **It mustn't leave before the
    /// [`KeepRun`](Self::KeepRun) directly in front of it is surely written,** and ends with [`Became::NotStored`] when that can't be done.
    Start {
        /// For the end.
        id: ChangeId,
        /// Whom.
        computer: ComputerKey,
        /// Its plan.
        plan: String,
    },
    /// This change needn't leave any more. If it hasn't yet, it ends with [`Became::NotSent`].
    TakeBack(ChangeId),
    /// Keep the run where it outlives the app, in the place of the last one, or with `None` nothing any more. When it can't be written, a change
    /// directly behind it mustn't leave. Otherwise the app goes on, and the next start of the app finds an earlier state.
    KeepRun(Option<Vec<u8>>),
    /// Say what was kept of that.
    FindRun,
    /// A line for the app's record. It quotes nothing.
    Note(String),
}

/// Without the answers, and without what is signed.
impl std::fmt::Debug for Order {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ask { id, computer, what } => {
                write!(to, "Ask({id:?}, {computer:?}, {what:?})")
            }
            Self::Forget(id) => write!(to, "Forget({id:?})"),
            Self::Find(computer) => write!(to, "Find({computer:?})"),
            Self::Keep { computer, answer } => {
                write!(to, "Keep({computer:?}, {} bytes)", answer.len())
            }
            Self::Sign { id, computers, .. } => {
                write!(to, "Sign({id:?}, {} computers)", computers.len())
            }
            Self::EndSign(id) => write!(to, "EndSign({id:?})"),
            Self::Accept { id, computer, .. } => write!(to, "Accept({id:?}, {computer:?})"),
            Self::ForgetSigned(id) => write!(to, "ForgetSigned({id:?})"),
            Self::Start { id, computer, .. } => write!(to, "Start({id:?}, {computer:?})"),
            Self::TakeBack(id) => write!(to, "TakeBack({id:?})"),
            Self::KeepRun(value) => write!(to, "KeepRun({})", value.is_some()),
            Self::FindRun => to.write_str("FindRun"),
            Self::Note(text) => write!(to, "Note({text})"),
        }
    }
}

impl Computer {
    /// Whether it can be asked now, in which connection, and whether it says that it can.
    pub(crate) fn can_tell(&self) -> Option<u64> {
        let link = self.link.as_ref()?;
        (link.read == Offered::Yes && self.is_there()).then_some(link.session)
    }

    /// Whether it's there for a page: it answers, or it's back in a moment.
    pub(crate) fn is_there(&self) -> bool {
        match self.reach {
            Reach::Answering | Reach::Updating => true,
            Reach::Connecting { .. } => self.link.is_some(),
            Reach::Silent { .. }
            | Reach::Refused { .. }
            | Reach::NotPaired { .. }
            | Reach::TooOld { .. } => false,
        }
    }

    /// When it was there last, if somebody knows.
    pub(crate) fn last_answer(&self) -> Option<Millis> {
        match self.reach {
            Reach::Answering | Reach::Updating => None,
            Reach::Connecting { last_answer }
            | Reach::Silent { last_answer, .. }
            | Reach::Refused { last_answer }
            | Reach::NotPaired { last_answer }
            | Reach::TooOld { last_answer, .. } => last_answer,
        }
    }
}
