//! What the page of a card shows. All of it is facts and codes: the sentences are the screen's, and "studio" in them stands
//! for the computer's name.

use phone_approval::phone_signed::Clock;
use phone_approval::{Millis, NoCheck, NotHere};

use crate::wire::Refusal;

/// One opening of a page. Each touch names it. A screen only gives it back, and never makes one up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PageId(pub u64);

/// "Make a recovery passkey file", as it stands now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// Its number.
    pub id: PageId,
    /// The computer that asks, by its public key. The name beside it is this phone's own.
    pub computer: String,
    /// The card's id there.
    pub card: String,
    /// What the card asks. `None`: this phone can't read it, and it can only be declined.
    pub facts: Option<Facts>,
    /// When the request runs out, on the steady clock. `None` if that's over, or doesn't matter any more.
    pub ends_at: Option<Millis>,
    /// How far it is.
    pub stage: Stage,
    /// "Make it with your fingerprint", and at [`CannotLock`](Stage::CannotLock) "Try another password manager".
    pub make: Make,
    /// Whether "Decline" is there and works.
    pub declines: bool,
    /// What has gone wrong last.
    pub line: Option<Line>,
    /// A passkey was made on the way, or may have been, and there's no file for it: "No file was made. The passkey "CortexKit recovery
    /// 3f9ca1d2" may still be in your password manager. You can delete it there." It isn't said while
    /// [`may_exist`](Self::may_exist) is true.
    pub passkey_is_left: bool,
    /// The vault may have made a file that never came here. Nobody knows.
    pub may_exist: bool,
    /// "Leave without saving? studio has to ask again." Only [`Leave`](crate::Touch::Leave) and [`Stay`](crate::Touch::Stay)
    /// count now.
    pub asks_to_leave: bool,
    /// No touch counts before this moment on the steady clock, going back included.
    pub works_from: Millis,
}

/// What a card says, all of it from its statement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    /// The id of the recovery key, 32 hex digits.
    pub key: String,
    /// When it was asked, in Unix milliseconds by the computer's clock.
    pub asked_at_ms: Millis,
}

impl Facts {
    /// "3f9c a1d2", as the computer shows it.
    pub fn short_key(&self) -> String {
        short_key(&self.key)
    }

    /// "CortexKit recovery 3f9ca1d2": what the password manager calls a passkey that is made for this key.
    pub fn passkey(&self) -> String {
        format!("CortexKit recovery {}", &self.key[..8])
    }
}

/// The first eight digits of a key's id in two groups.
pub(crate) fn short_key(key: &str) -> String {
    format!("{} {}", &key[..4], &key[4..8])
}

/// How far a card is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The person can answer.
    Asked,
    /// Android's page for the passkey is open. The first of the three steps.
    Passkey,
    /// "This passkey can't lock a recovery file." With "Try another password manager".
    CannotLock,
    /// Android's check for the approval is open. The second step.
    Approval,
    /// "Sealing the file on studio". The third step.
    Sealing,
    /// Nothing goes on by itself any more, and "Try again" is there. It sends the same bytes, and needs no second approval.
    Again,
    /// The app was ended meanwhile, so what the passkey had given is gone. The file is there, and nobody knows whether it opens: "Your
    /// file is here. Use its passkey once more to check it." [`Touch::TryAgain`](crate::Touch::TryAgain) opens Android's page for that.
    NeedsPasskey,
    /// The file is there, and this phone has opened it. "Save the file".
    Unsaved {
        /// The name that it gets.
        name: String,
        /// Android's dialog was closed: "Not saved yet. The file is only on this screen until you save it."
        was_closed: bool,
    },
    /// Android's dialog is open, or the file is being written.
    Saving {
        /// The name that it gets.
        name: String,
    },
    /// "Saved. Keep it with your important files."
    Saved {
        /// The name that the dialog began with. The person may have changed it.
        name: String,
    },
    /// The no is on its way.
    Declining,
    /// Nothing more comes of it.
    Over(End),
}

/// Why nothing more comes of a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// It has run out.
    Expired,
    /// The computer doesn't ask any more.
    Withdrawn,
    /// Another device has answered it.
    AnsweredElsewhere,
    /// This phone has declined it.
    Declined,
    /// It isn't open any more, and nobody says why.
    NoLongerOpen,
    /// The vault has refused to make the file.
    Refused(Refusal),
    /// What came back isn't the file that was asked for: it can't be read, this phone couldn't open it, or it holds another
    /// key.
    WrongFile,
    /// The vault hasn't answered in time.
    NoAnswer,
    /// The person has left without saving, or a day has passed.
    Left,
    /// This phone has approved it once, and what became of that isn't known any more. It never approves the same card twice.
    WasApproved,
}

/// The button that asks for a passkey.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Make {
    /// It works.
    Works,
    /// It isn't there, for this reason.
    Not(NoMake),
    /// The page is past it.
    Past,
}

/// Why this phone can't make the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoMake {
    /// The card can't be read whole, or it doesn't fit the computer that it came from.
    CannotBeRead,
    /// The time is over, by this clock. If it's only the phone's own, that one may be wrong.
    Over(Clock),
    /// A no may have arrived.
    MayBeDeclined,
    /// This phone has no passkeys.
    NoPasskeys,
    /// This phone can't sign for this vault, or not yet. The words are those of the approvals that are answered with a
    /// signature.
    NotHere(NotHere),
}

/// What has gone wrong last. Nothing was sent, unless it says so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// Android couldn't ask for a passkey.
    PasskeyFailed,
    /// What the passkey gave couldn't be locked for the vault.
    CouldNotLock,
    /// The approval was cancelled, or it took too long.
    NotApproved,
    /// Android can't check the person, for this reason.
    NoCheck(NoCheck),
    /// The signature isn't one of these bytes, or the key has changed meanwhile.
    WrongSignature,
    /// The approval is there and couldn't be written down, so it hasn't gone out. "Try again" writes it again.
    NotStored,
    /// The vault hasn't given the file yet. With what it has said last, if it has said anything.
    NoFileYet(Option<Refusal>),
    /// The no hasn't counted, or nobody knows.
    NotDeclined,
}
