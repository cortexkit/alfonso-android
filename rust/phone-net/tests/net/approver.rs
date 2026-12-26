//! A phone that answers for new devices, and the person with it. The rules are the real ones of `phone-devices`, so the driver
//! gets the orders that it will get in the app.
//!
//! After everything that comes in or goes out, it looks whether the code of a device that wants to join stands in the text
//! that a record would show of it.

use cortexkit_fed_client::approvals::{P256PublicKey, SignerError};
use p256::ecdsa::signature::Signer as _;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use phone_core::{Order, Report};
use phone_devices::{
    Action, Button, CallId, CardId, Devices, Event, KeyLook, Kind, Mark, Member, Now, Page,
    Private, State, Tap, TerminalReason, Typed,
};
use phone_net::fakes::Waiting;

use crate::scene::Scene;

/// The approval key in Android's Keystore, as every phone here has it.
pub fn key() -> SigningKey {
    SigningKey::from_slice(&[9; 32]).unwrap()
}

/// Its public half.
pub fn public() -> P256PublicKey {
    public_of(&key())
}

fn public_of(key: &SigningKey) -> P256PublicKey {
    let point = VerifyingKey::from(key).to_encoded_point(false);
    P256PublicKey::from_sec1(point.as_bytes()).unwrap()
}

/// The same as Android encodes it.
pub fn encoded() -> Vec<u8> {
    let point = VerifyingKey::from(&key()).to_encoded_point(false);
    let x509 = [
        0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01, 0x06, 0x08,
        0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00,
    ];
    [&x509[..], point.as_bytes()].concat()
}

/// What Android's prompt gives for this message.
pub fn signature_of(message: &[u8]) -> Vec<u8> {
    sign(&key(), message)
}

/// The public half of another one.
pub fn another_public() -> P256PublicKey {
    public_of(&SigningKey::from_slice(&[8; 32]).unwrap())
}

/// A signature as Android may give it. Of the two that are right it's always the one with the larger number `s`, which the service
/// refuses. So an answer that arrives was brought into the other form on its way.
pub fn sign(key: &SigningKey, message: &[u8]) -> Vec<u8> {
    let one: Signature = key.sign(message);
    let small = one.normalize_s().unwrap_or(one);
    let large = Signature::from_scalars(small.r().to_bytes(), (-*small.s()).to_bytes());
    large.unwrap().to_der().as_bytes().to_vec()
}

pub struct Approver {
    pub devices: Devices,
    now: Now,
    /// The call for which Android's prompt is open.
    pub prompt: Option<CallId>,
    /// What the library wants signed for each call.
    messages: Vec<(CallId, Vec<u8>)>,
    /// How often a prompt was opened.
    pub prompts: usize,
    /// Everything that the driver was ordered, except what it's told about notices.
    pub orders: Vec<Action>,
    /// The notices that were confirmed.
    pub words: Vec<Mark>,
    /// What the driver has told beside the reports about devices.
    pub others: Vec<Report>,
    /// What the rules have said about the end of the account.
    pub ends: Vec<TerminalReason>,
    /// The driver isn't told any more what the rules say about notices.
    pub is_mute: bool,
    secrets: Vec<String>,
}

impl Approver {
    /// Opens the app. Its connection to the account isn't open yet.
    pub fn new(scene: &mut Scene) -> Self {
        scene.hears_devices = true;
        let now = Now {
            steady: 0,
            real: 1_798_020_000_000,
        };
        let mut approver = Self {
            devices: Devices::new(now),
            now,
            prompt: None,
            messages: Vec::new(),
            prompts: 0,
            orders: Vec::new(),
            words: Vec::new(),
            others: Vec::new(),
            ends: Vec::new(),
            is_mute: false,
            secrets: Vec::new(),
        };
        let store = &scene.phone.store;
        let seen = store.seen_notices().unwrap().into_iter().map(|its| Mark {
            notice_id: its.notice_id,
            version: its.version,
        });
        let member = Member {
            own_device: scene.phone.key().to_hex(),
            registration: store.approval_key().unwrap(),
            seen: seen.collect(),
            deletion: None,
        };
        approver.does(scene, Event::SignedIn(member));
        approver.does(scene, Event::Front);
        approver
    }

    /// The same with an approval key that was set up long ago.
    pub fn ready(scene: &mut Scene) -> Self {
        let registration = scene.service.knows_key(scene.phone.key(), &public());
        scene.phone.store.keep_approval_key(&registration).unwrap();
        Self::new(scene)
    }

    /// The same, and the connection to the account is open and has announced what this phone can do.
    pub fn connected(scene: &mut Scene) -> Self {
        let mut approver = Self::ready(scene);
        scene.order(Order::Account(true));
        let phone = scene.phone.key();
        scene.until(async {
            while scene.service.capabilities(phone).is_empty() {
                tokio::task::yield_now().await;
            }
        });
        approver.until(scene, |its| its.devices.section().nothing_waits);
        approver
    }

    pub fn does(&mut self, scene: &mut Scene, event: Event) {
        self.shows(&format!("{event:?}"));
        // Longer than the rules wait between two readings, so that nobody has to wake them.
        self.now.steady += 11_000;
        self.now.real += 11_000;
        let actions = self.devices.handle(event, self.now);
        self.shows(&format!("{actions:?} {:?}", self.devices.page()));
        for action in actions {
            match action {
                Action::LookAtKey => {
                    self.does(scene, Event::KeyLooked(KeyLook::There(public())));
                }
                Action::MakeKey(call) => self.does(scene, Event::KeyMade(call, Ok(public()))),
                Action::KeepRegistration(registration) => {
                    scene.phone.store.keep_approval_key(&registration).unwrap();
                }
                Action::OpenPrompt(call, _) => {
                    assert_eq!(self.prompt.replace(call), None, "two prompts");
                    self.prompts += 1;
                }
                Action::ClosePrompt(call) => assert_eq!(self.prompt.take(), Some(call)),
                Action::Confirm(ref mark) => {
                    self.words.push(mark.clone());
                    if !self.is_mute {
                        scene.order(Order::Devices(action));
                    }
                }
                Action::Read(_)
                | Action::Renew
                | Action::Register(..)
                | Action::Answer(_)
                | Action::CancelDeletion(_)
                | Action::GiveSignature(..)
                | Action::Abandon(_) => {
                    self.orders.push(action.clone());
                    scene.order(Order::Devices(action));
                }
                Action::AccountEnded(reason) => self.ends.push(reason),
                // These are for the screens.
                _ => {}
            }
        }
    }

    /// The next report, and what the work loop does with it.
    pub fn hears(&mut self, scene: &mut Scene) {
        let report = scene.next();
        self.shows(&format!("{report:?}"));
        match report {
            Report::Devices(event) => self.does(scene, event),
            Report::SignatureWanted {
                call,
                message: Private(message),
            } => {
                self.messages.push((call, message));
                self.does(scene, Event::AskedToSign(call));
            }
            other => self.others.push(other),
        }
    }

    pub fn until(&mut self, scene: &mut Scene, is_so: impl Fn(&Self) -> bool) {
        while !is_so(self) {
            self.hears(scene);
        }
    }

    // ---- The person ----

    pub fn page(&self) -> Page {
        self.devices.page().expect("a page is open")
    }

    /// Goes on until the lists have this request, and opens its page.
    pub fn opens(&mut self, scene: &mut Scene, kind: Kind, waiting: &Waiting) {
        self.keeps_secret(waiting);
        let id = CardId {
            kind,
            id: waiting.id.clone(),
        };
        self.does(scene, Event::LookAgain);
        loop {
            self.does(scene, Event::Open(id.clone()));
            if self.devices.page().is_some() {
                return;
            }
            self.hears(scene);
        }
    }

    pub fn taps(&mut self, scene: &mut Scene, button: Button) {
        let version = self.page().version;
        self.does(scene, Event::Tap(Tap { version, button }));
    }

    /// Reads the code from the other device, types it here, and says yes. Goes on until the prompt is open.
    pub fn says_yes(&mut self, scene: &mut Scene, waiting: &Waiting) -> CallId {
        self.taps(scene, Button::Yes);
        let version = self.page().version;
        self.does(
            scene,
            Event::Typed(version, Typed::new(waiting.code.clone())),
        );
        self.does(scene, Event::Confirm(version));
        self.is_asked(scene)
    }

    /// Goes on until the prompt is open.
    pub fn is_asked(&mut self, scene: &mut Scene) -> CallId {
        self.until(scene, |its| its.prompt.is_some());
        self.prompt.expect("it's open")
    }

    /// The finger on the sensor.
    pub fn signs(&mut self, scene: &mut Scene) {
        let call = self.prompt.take().expect("a prompt is open");
        let signature = self.signature(call);
        self.does(scene, Event::Signed(call, Private(Ok(signature))));
    }

    /// The signature for this call, as Android would make it.
    pub fn signature(&self, call: CallId) -> Vec<u8> {
        sign(&key(), self.message(call))
    }

    /// Android signs with another key, or something else.
    pub fn signs_wrongly(&mut self, scene: &mut Scene) {
        let call = self.prompt.take().expect("a prompt is open");
        let signature = sign(&key(), b"something else");
        self.does(scene, Event::Signed(call, Private(Ok(signature))));
    }

    /// The prompt ends without a signature.
    pub fn doesnt_sign(&mut self, scene: &mut Scene, why: SignerError) {
        let call = self.prompt.take().expect("a prompt is open");
        self.does(scene, Event::Signed(call, Private(Err(why))));
    }

    /// Goes on until the answer has an end.
    pub fn ends(&mut self, scene: &mut Scene) -> State {
        let is_over = |its: &Self| !matches!(its.page().state, State::Answering { .. });
        self.until(scene, is_over);
        self.page().state
    }

    // ---- What was seen ----

    pub fn message(&self, call: CallId) -> &[u8] {
        let its = self.messages.iter().find(|(its, _)| *its == call);
        &its.expect("the library has asked").1
    }

    /// How often this was ordered.
    pub fn ordered(&self, is_one: impl Fn(&Action) -> bool) -> usize {
        self.orders.iter().filter(|action| is_one(action)).count()
    }

    pub fn keeps_secret(&mut self, waiting: &Waiting) {
        // A link has none.
        if !waiting.code.is_empty() {
            self.secrets.push(waiting.code.replace('-', ""));
        }
    }

    /// Fails if this text has the code of a request, however it's written.
    pub fn shows(&self, text: &str) {
        let digits: String = text
            .chars()
            .filter(|sign| !matches!(sign, '-' | ' '))
            .collect();
        for secret in &self.secrets {
            assert!(!digits.contains(secret), "a code has got out");
        }
    }
}
