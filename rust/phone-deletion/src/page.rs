//! What the page shows: codes and values, always whole. The sentences are Kotlin's.

use phone_join::{AccountWays, AgainPage, Millis, Way};

use crate::events::HoldId;

/// The page on which the person asks for the deletion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// How far it is.
    pub step: Step,
    /// What the last step came to, if there's something to say.
    pub line: Option<Line>,
}

/// What the page is waiting for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// "Delete your CortexKit account?" What is deleted, what stays, and that it can be cancelled.
    Overview,
    /// "Confirm it's you."
    SignIn {
        /// The ways, or the field for the code. Every way is offered: the phone doesn't know which ones the account has.
        page: AgainPage,
        /// What it's for. For Apple's second step, only Apple is offered.
        what: For,
    },
    /// "Hold to delete account". Nothing was sent yet.
    Hold {
        /// Names this button. [`Event::Held`](crate::Event::Held) gives it back.
        hold: HoldId,
        /// How the person has signed in for it.
        way: Way,
        /// Until when the button can be held, on the steady clock. After that the person signs in once more.
        until: Millis,
        /// What it's for.
        what: For,
    },
    /// The request is out. It can't be called back.
    Sending {
        /// What it's for.
        what: For,
    },
    /// Nobody knows whether the account has taken the request. "Check again".
    Unsure {
        /// The account is being asked.
        is_checking: bool,
    },
    /// The person is the only admin of an organization that has other members. It has to be dissolved, or its members removed, first.
    OnlyAdmin,
    /// The account has taken it. What is known of it stands where every deletion stands.
    Asked {
        /// How it stands with the sign-in with Apple.
        apple: Apple,
    },
    /// A deletion that Apple was signing in for is no longer pending.
    Finished,
}

/// What a sign-in and a hold are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum For {
    /// The deletion.
    Deletion,
    /// That Apple hears of the end of the account, too. The deletion waits already.
    Apple,
}

/// How it stands with the sign-in with Apple.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apple {
    /// There's nothing to do about it, or it can't be done any more.
    Nothing,
    /// The person can sign in with Apple once more, so that Apple ends its part, too. It isn't needed.
    Offered,
    /// Apple will hear of it when the deletion begins.
    Ready,
}

/// What a step came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// The person has signed in to another account than the one of this phone. Nothing was sent.
    OtherAccount,
    /// The person has signed in by a way that no account has, with an address that has one: "This address already has a CortexKit account.
    /// Sign in with GitHub, as you did before." These ways lead to it. Nothing was opened, and nothing was sent. **No second account is
    /// offered here.**
    AddressHasAccount(AccountWays),
    /// The five minutes after the sign-in are over. Nothing was sent.
    TookTooLong,
    /// The account wants another sign-in. Nothing has happened.
    SignInAgain,
    /// The request didn't reach the account, and the account has said so. It can be held once more.
    NotArrived,
    /// Another device cancelled the deletion before this step could finish.
    CancelledMeanwhile,
    /// "Deleting an account isn't available right now." The way isn't open to this account.
    NotAvailable,
    /// The account was asked too often today.
    TooManyRequests {
        /// When it can be asked again, as the time of day in Unix milliseconds by the phone's clock.
        again_at: Millis,
    },
    /// The account can't decide it just now. Nothing has happened, and the button can be held once more.
    NotNow {
        /// After so many seconds it's worth another try.
        wait_s: u32,
    },
    /// This app is too old for the account.
    AppTooOld,
    /// The account has refused it for another reason. Nothing has happened.
    Refused,
}
