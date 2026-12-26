//! A phone around the machine, and the answers that a real account gives.

use phone_deletion::{Action, Asking, CallId, Event, HoldId, Page, Pass, Step};
use phone_devices::{
    AppleRevocation, DeletionError, DeletionReadReply, DeletionRequestReply, DeletionRequestStatus,
    DeletionView,
};
use phone_join::{Address, Answer, Millis, Now, RandomBytes, Record, Request, Secret, SignInWith};
use serde_json::{Value, json};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;

/// This phone's account, and another one.
pub const OWN: &str = "01OWN";
pub const OTHER: &str = "01OTHER";
pub const HANDLE: &str = "handle-Aa0_handle-Aa0_handle-Aa0_handle-Aa0";

/// The claims `{"account_id":"01OWN"}` and `{"account_id":"01OTHER"}` in base64url.
pub fn token(account: &str) -> String {
    let claims = match account {
        OWN => "eyJhY2NvdW50X2lkIjoiMDFPV04ifQ",
        _ => "eyJhY2NvdW50X2lkIjoiMDFPVEhFUiJ9",
    };
    format!("head.{claims}.signature")
}

pub fn view(number: u64, state: &str) -> DeletionView {
    let reason = match state {
        "cancelled" => json!("requested"),
        _ => Value::Null,
    };
    let view = json!({
        "deletion_id": format!("01ARZ3NDEKTSV4RRFFQ{number:07}"), "account": "01ARZ3NDEKTSV4RRFFQ69G5FAV",
        "state": state, "state_version": "1", "created_at_ms": "1800000000000",
        "execute_after_ms": "1800172800000", "automatic_hold": null, "requested_method": "email",
        "cancel_reason": reason,
    });
    serde_json::from_value(view).expect("it's a deletion")
}

pub fn taken(apple: AppleRevocation) -> Result<DeletionRequestReply, DeletionError> {
    Ok(DeletionRequestReply {
        status: DeletionRequestStatus::Pending,
        deletion: view(1, "pending"),
        apple_revocation: apple,
    })
}

pub fn stands(deletion: Option<DeletionView>) -> Result<DeletionReadReply, DeletionError> {
    Ok(DeletionReadReply {
        deletion,
        apple_revocation: AppleRevocation::None,
    })
}

pub fn answer(body: &Value) -> Answer {
    Answer {
        status: 200,
        retry_after: None,
        clock_ahead: None,
        body: Secret::new(body.to_string()),
    }
}

pub fn mail() -> SignInWith {
    SignInWith::Email(Address::new("somebody@example.test"))
}

pub fn apple() -> SignInWith {
    SignInWith::Apple(RandomBytes::new([7; 32]))
}

pub struct Phone {
    pub asking: Asking,
    pub now: Now,
    pub stored: Option<Record>,
    /// Every request that went out, with the proof in it.
    pub requests: Vec<(CallId, Pass)>,
}

impl Phone {
    pub fn new() -> Self {
        let now = Now {
            steady: 5_000_000,
            real: 1_800_000_000_000,
        };
        let (asking, actions) = Asking::new(OWN.to_owned(), None, now);
        assert_eq!(actions, []);
        Self {
            asking,
            now,
            stored: None,
            requests: Vec::new(),
        }
    }

    /// Android ends the app, and the person opens it again.
    pub fn starts_again(&mut self) {
        self.waits(MINUTE);
        let (asking, actions) = Asking::new(OWN.to_owned(), self.stored.clone(), self.now);
        self.asking = asking;
        self.keeps(&actions);
    }

    pub fn does(&mut self, event: Event) -> Vec<Action> {
        let actions = self.asking.handle(event, self.now);
        self.keeps(&actions);
        actions
    }

    fn keeps(&mut self, actions: &[Action]) {
        for (at, action) in actions.iter().enumerate() {
            match action {
                Action::Keep(record) => {
                    assert_eq!(at, 0, "it comes first");
                    self.stored = Some(record.clone());
                }
                Action::Forget => assert!(self.stored.take().is_some(), "there's nothing"),
                Action::Request(call, pass) => self.requests.push((*call, pass.clone())),
                _ => {}
            }
        }
    }

    pub fn waits(&mut self, span: Millis) {
        self.now.steady += span;
        self.now.real += span;
    }

    /// Lets the time pass and wakes the machine whenever it wants to be woken.
    pub fn passes(&mut self, span: Millis) -> Vec<Action> {
        let end = self.now.steady + span;
        let mut actions = Vec::new();
        while let Some(at) = self.asking.wake_at().filter(|at| *at <= end) {
            self.waits((at - self.now.steady).max(0));
            actions.extend(self.does(Event::Tick));
        }
        self.waits(end - self.now.steady);
        actions
    }

    pub fn page(&self) -> Page {
        self.asking.page().expect("it's open")
    }

    pub fn step(&self) -> Step {
        self.page().step
    }

    pub fn hold(&self) -> HoldId {
        match self.step() {
            Step::Hold { hold, .. } => hold,
            other => panic!("{other:?} has no button"),
        }
    }

    /// From the row in the settings to the ways to sign in.
    pub fn opens(&mut self) {
        self.does(Event::Open);
        assert_eq!(self.step(), Step::Overview);
        self.does(Event::Continue);
    }

    /// The account service says this to the request that is in these actions.
    pub fn says(&mut self, actions: &[Action], body: &Value) -> Vec<Action> {
        let number = sent(actions).number;
        self.does(Event::Answered(number, answer(body)))
    }

    /// Signs in by mail to this account, with this proof.
    pub fn signs_in(&mut self, account: &str, proof: &str) -> Vec<Action> {
        let actions = self.does(Event::SignIn(mail()));
        let begun = json!({"status": "sent", "login_handle": HANDLE, "expires_in": 600});
        self.says(&actions, &begun);
        let actions = self.does(Event::EnterCode(Secret::new("04711234")));
        self.says(&actions, &done(account, proof))
    }

    /// The same with Apple, in the browser.
    pub fn signs_in_with_apple(&mut self, proof: &str) -> Vec<Action> {
        let actions = self.does(Event::SignIn(apple()));
        let begun = json!({
            "login_handle": HANDLE, "authorize_url": "https://appleid.example.test/", "expires_in": 600,
        });
        self.says(&actions, &begun);
        let address = format!(
            "https://account.cortexkit.io/v1/login/app-return?login_handle={HANDLE}&code=code"
        );
        let actions = self.does(Event::Returned(Secret::new(address)));
        self.says(&actions, &done(OWN, proof))
    }

    /// A phone on which the button can be held.
    pub fn ready() -> Self {
        let mut phone = Self::new();
        phone.opens();
        phone.signs_in(OWN, "proof-1");
        phone.hold();
        phone
    }

    /// Holds the button for its whole time.
    pub fn holds(&mut self) -> CallId {
        let hold = self.hold();
        let before = self.requests.len();
        self.does(Event::Held(hold));
        assert_eq!(self.requests.len(), before + 1);
        self.requests[before].0
    }

    pub fn is_told(
        &mut self,
        call: CallId,
        end: Result<DeletionRequestReply, DeletionError>,
    ) -> Vec<Action> {
        self.does(Event::Requested(call, end))
    }
}

pub fn done(account: &str, proof: &str) -> Value {
    json!({"status": "complete", "account_jwt": token(account), "attestation": proof})
}

pub fn sent(actions: &[Action]) -> Request {
    let mut sent = actions.iter().filter_map(|action| match action {
        Action::Send(request) => Some(request.clone()),
        _ => None,
    });
    sent.next().expect("something is sent")
}

pub fn look_in(actions: &[Action]) -> Option<CallId> {
    actions.iter().find_map(|action| match action {
        Action::Look(call, _) => Some(*call),
        _ => None,
    })
}
