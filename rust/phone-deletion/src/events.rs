//! What goes in and what comes out.

use phone_devices::{DeletionError, DeletionReadReply, DeletionRequestReply, DeletionView};
use phone_join::{
    AndroidAnswer, Answer, Ask, AskId, Record, Request, RequestId, Secret, SignInWith,
};

/// A call to the account about the deletion, from its action to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub(crate) u64);

/// One button that can be held, from its appearance on the page. It's another one each time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HoldId(pub u64);

/// Something that has happened.
///
/// What comes for a step or a number that is over changes nothing, so the caller needn't sort it out.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    // ---- What the person does ----
    /// The row in the settings was tapped.
    Open,
    /// "Continue", below what is deleted and what stays.
    Continue,
    /// The person has chosen a way to sign in. On the page after the request it's the second step, and only Apple's counts there.
    SignIn(SignInWith),
    /// The code from the mail.
    EnterCode(Secret),
    /// The person wants another mail.
    SendAgain,
    /// **The person has held the button for its whole time.** Only this sends the request.
    Held(HoldId),
    /// "Check again", when nobody knows what has become of the request.
    LookAgain,
    /// One step back.
    Back,
    /// The page is left. A request that is out goes on.
    Leave,

    // ---- What the caller knows ----
    /// Whether a deletion of the account waits, as `phone-devices` has it. To be said when it changes.
    Pending(bool),
    /// The phone belongs to no account any more.
    SignedOut,

    // ---- What has become of the actions ----
    /// Android has answered.
    Android(AskId, AndroidAnswer),
    /// The browser has opened the app's return address.
    Returned(Secret),
    /// The account service has answered a request of the sign-in.
    Answered(RequestId, Answer),
    /// It hasn't.
    NotAnswered(RequestId),
    /// The end of [`Action::Request`].
    Requested(CallId, Result<DeletionRequestReply, DeletionError>),
    /// The end of [`Action::Look`].
    Looked(CallId, Result<DeletionReadReply, DeletionError>),
    /// Nothing but the time. To be sent when [`Asking::wake_at`](crate::Asking::wake_at) has come, and only when no other event waits.
    Tick,
}

/// With what the account is asked for the deletion. It's wiped from memory when the last copy is dropped, and no `Debug` shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pass {
    /// The token of the sign-in that was made for this. **It isn't the phone's own.**
    pub token: Secret,
    /// The proof, for the header `CK-Step-Up`.
    pub proof: Secret,
    /// What this proof authorizes at the deletion endpoint.
    pub target: Target,
}

/// Creating a deletion and adding a sign-in to an existing one are different requests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// Begin a deletion.
    New,
    /// Add Apple's sign-in only to the named deletion.
    Apple(String),
}

impl Target {
    /// The JSON sent to the service. Only a new deletion has an empty object.
    pub fn body(&self) -> Vec<u8> {
        match self {
            Self::New => b"{}".to_vec(),
            Self::Apple(id) => serde_json::json!({"attach_to": id})
                .to_string()
                .into_bytes(),
        }
    }
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Send this to the account service, once. Answered with [`Event::Answered`] or [`Event::NotAnswered`]. Its number has nothing to do
    /// with those of [`phone_join::Joining`].
    Send(Request),
    /// Something that only Android can do for the sign-in. Answered with [`Event::Android`], or, by the browser, with
    /// [`Event::Returned`].
    Ask(AskId, Ask),
    /// Keep the open sign-in, sealed, beside the one of the phone's own. Before everything that stands behind it here.
    Keep(Record),
    /// Nothing is open any more.
    Forget,
    /// **Ask the account for its deletion,** once. Answered with [`Event::Requested`].
    Request(CallId, Pass),
    /// Ask how it stands, with the token of the sign-in. Answered with [`Event::Looked`].
    Look(CallId, Secret),
    /// The account has taken the request. From now on it's a deletion like any other, and everybody has to see it.
    Pending(Box<DeletionView>),
    /// The account no longer has the named deletion pending. It may also name the last cancellation.
    NoLongerPending(String, Option<Box<DeletionView>>),
    /// The account is gone. It's the same as if its connection had said so.
    AccountEnded,
}
