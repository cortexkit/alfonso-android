//! A phone with its machine, its password manager and its store, and a vault that follows the contract. Every name and key in
//! here is invented.

use std::collections::BTreeMap;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cortexkit_recovery_file::{
    Answer, DecapsulationKey, Envelope, PrfOutput, RecoveryKey, Statement, evaluated_prf_input,
    recovery_key_id, seal_passkey_file, statement_sha256,
};
use p256::ecdsa::{Signature, SigningKey, signature::Signer as _};
use phone_approval::phone_signed::{Pairing, PublicKey};
use phone_approval::{Millis, Now, SignEnd};
use phone_recovery::{
    Action, AskPasskey, Body, Call, Event, Found, Gave, Kept, LockedFile, LockingValue, Making,
    Page, PasskeyEnd, PasskeyId, SaveEnd, SaveId, SendEnd, SendId, Served, Sign, SigningHere,
    Signs, Stage, Touch, Which,
};
use phone_wire::Json;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
/// The time of day at the start of every test.
pub const REAL: Millis = 1_800_000_000_000;
/// The steady time at the start of every test.
const FIRST: Millis = 5 * MINUTE;
/// The fingerprint under which the computers know this phone.
pub const PHONE: &str = "11111111111111111111111111111111";

pub fn studio() -> String {
    "01".repeat(32)
}

pub fn attic() -> String {
    "02".repeat(32)
}

/// The id of a computer's vault. The real one is a digest of the key, and nothing in the crate knows how it's made.
pub fn vault_of(computer: &str) -> String {
    format!("fed-computer:{}", &computer[..32])
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn unhex(text: &str) -> Vec<u8> {
    let digit = |sign: u8| char::from(sign).to_digit(16).expect("hex") as u8;
    let pairs = text.as_bytes().chunks(2);
    pairs
        .map(|two| digit(two[0]) << 4 | digit(two[1]))
        .collect()
}

pub fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn unb64(value: &Value) -> Vec<u8> {
    let text = value.as_str().expect("a text");
    URL_SAFE_NO_PAD.decode(text).expect("base64url")
}

pub fn json_of(value: &Value) -> Json {
    let text = value.to_string();
    let raw: Box<serde_json::value::RawValue> = serde_json::from_str(&text).expect("JSON");
    Json::from(raw)
}

pub fn key(number: u8) -> SigningKey {
    SigningKey::from_slice(&[number; 32]).expect("a key")
}

pub fn public(key: &SigningKey) -> PublicKey {
    let bytes = key.verifying_key().to_encoded_point(false);
    PublicKey::new(bytes.as_bytes()).expect("a key")
}

pub fn signature(key: &SigningKey, bytes: &[u8]) -> Vec<u8> {
    let signature: Signature = key.sign(bytes);
    signature.to_der().as_bytes().to_vec()
}

/// This phone may sign, and the computer's clock is so far ahead of the steady one.
pub fn signs(key: &SigningKey, clock: Option<Millis>) -> Signs {
    Signs {
        here: SigningHere::Ready {
            key: public(key),
            phone: Pairing::new(PHONE).expect("a fingerprint"),
        },
        clock,
    }
}

// The vault

/// The card of a statement, as Approvals serves it.
pub fn card_of(id: &str, state: &str, statement: &str) -> Value {
    let mut card = json!({
        "createdAtMs": REAL, "default": "decline", "elicitationId": id, "expiresAtMs": REAL + 10 * MINUTE,
        "facts": [], "kind": "vault_recovery_passkey", "title": "Make a recovery passkey file",
        "options": [{"effect": "grant", "id": "allow", "label": "Allow"},
            {"effect": "decline", "id": "decline", "label": "Decline"}],
        "state": state, "vaultRecoveryPasskey": {"statement_b64url": statement},
    });
    if let Some(choice) = state.strip_prefix("answered:") {
        card["state"] = "answered".into();
        card["answeredChoiceId"] = choice.into();
    }
    card
}

/// What a vault knows of one request.
pub struct Request {
    pub statement: Vec<u8>,
    pub issued: Millis,
    lock: Option<DecapsulationKey>,
    /// The envelope and the payload that were taken, with the answer to them. `None` as answer: it's being made.
    taken: Option<(Vec<u8>, Option<Value>)>,
}

impl Request {
    /// The vault has made a file for it.
    pub fn is_taken(&self) -> bool {
        self.taken.is_some()
    }
}

/// A vault that takes a request as the contract says.
pub struct Vault {
    pub computer: String,
    pub recovery: RecoveryKey,
    pub requests: BTreeMap<String, Request>,
    /// The key that it checks signatures with. `None`: the phone isn't registered.
    pub knows: Option<PublicKey>,
    /// How many files it has made.
    pub made: usize,
}

pub fn refusal(code: &str) -> Value {
    json!({"result": {"error": {"class": "permanent", "code": code}}})
}

impl Vault {
    pub fn new(computer: &str, number: u8) -> Self {
        Self {
            computer: computer.to_owned(),
            recovery: RecoveryKey::new([number; 32]),
            requests: BTreeMap::new(),
            knows: Some(public(&key(7))),
            made: 0,
        }
    }

    pub fn key_id(&self) -> String {
        recovery_key_id(&self.recovery)
    }

    /// Files a request at this time of its own clock, and gives the statement as it stands on the card.
    pub fn asks(&mut self, request: &str, time: Millis) -> String {
        let (lock, public) = DecapsulationKey::generate().expect("a key");
        let input: [u8; 32] = Sha256::digest(request.as_bytes()).into();
        let vault = vault_of(&self.computer);
        let statement =
            Statement::new(request, &vault, &self.key_id(), &input, &public, time).expect("right");
        let bytes = statement.encode().expect("right");
        let text = b64(&bytes);
        let request_ = Request {
            statement: bytes,
            issued: time,
            lock: Some(lock),
            taken: None,
        };
        self.requests.insert(request.to_owned(), request_);
        text
    }

    /// Takes the parameters of a request at this time of its own clock.
    pub fn seals(&mut self, params: &str, time: Millis) -> Value {
        let Some(knows) = &self.knows else {
            return refusal("phone_not_registered");
        };
        let params: Value = serde_json::from_str(params).expect("JSON");
        assert_eq!(params.as_object().expect("an object").len(), 5);
        let part = |name: &str| unb64(&params[name]);
        let bytes = part("envelope_b64url");
        let answer = Answer::from_parts(
            part("credential_id_b64url"),
            part("kem_ciphertext_b64url").try_into().expect("its size"),
            part("sealed_prf_b64url").try_into().expect("its size"),
        )
        .expect("right parts");
        let envelope = Envelope::from_bytes(&bytes, PHONE).expect("a right envelope");
        if !knows.has_signed(&bytes, &part("signature_b64url"))
            || envelope.payload_sha256 != hex(&answer.payload_sha256())
        {
            return refusal("approval_invalid");
        }
        let Some(request) = self.requests.get_mut(&envelope.request_id) else {
            return refusal("request_unknown");
        };
        if let Some((taken, reply)) = &request.taken {
            return match (taken == &bytes, reply) {
                (true, Some(reply)) => reply.clone(),
                (true, None) => refusal("request_in_progress"),
                (false, _) => refusal("request_unknown"),
            };
        }
        let said = Millis::try_from(envelope.issued_at_ms).expect("small");
        let hash = statement_sha256(&request.statement);
        let is_in_time = (time - said).abs() <= 2 * MINUTE
            && (request.issued..request.issued + 10 * MINUTE).contains(&said);
        if !is_in_time || envelope.statement_sha256 != hex(&hash) {
            return refusal("approval_invalid");
        }
        let lock = request.lock.take().expect("it's taken once");
        let output = lock
            .open(&hash, &answer)
            .expect("it was locked for this one");
        let statement = Statement::from_bytes(&request.statement).expect("right");
        let input = statement.evaluated_prf_input().expect("right");
        let raw = unb64(&statement.prf_input_b64url.into());
        let raw: [u8; 32] = raw.try_into().expect("32 bytes");
        assert_eq!(input, evaluated_prf_input(&vault_of(&self.computer), &raw));
        let file = seal_passkey_file(&self.recovery, answer.credential_id(), &input, &output);
        let id = recovery_key_id(&self.recovery);
        let name = format!("cortexkit-recovery-{}-0a1b2c3d.ckrec", &id[..8]);
        let reply = json!({"result": {
            "file_b64url": b64(&file.expect("right")), "file_name": name, "recovery_key_id": id,
        }});
        request.taken = Some((bytes, Some(reply.clone())));
        self.made += 1;
        reply
    }
}

// The password manager

/// A passkey for the recovery files.
#[derive(Clone, Debug, PartialEq)]
pub struct Passkey {
    pub id: Vec<u8>,
    /// Whether it can lock files.
    pub locks: bool,
}

impl Passkey {
    pub fn new(number: u8) -> Self {
        Self {
            id: vec![number; 20],
            locks: true,
        }
    }

    /// What it gives for an input: always the same.
    pub fn value(&self, input: &[u8; 32]) -> Vec<u8> {
        let mut hash = Sha256::new();
        hash.update(b"a secret of this passkey");
        hash.update(&self.id);
        hash.update(input);
        hash.finalize().to_vec()
    }

    pub fn gives(&self, input: &[u8; 32]) -> PasskeyEnd {
        PasskeyEnd::Passkey {
            credential: self.id.clone(),
            gave: match self.locks {
                true => Gave::Value(LockingValue::new(self.value(input))),
                false => Gave::Nothing,
            },
        }
    }
}

pub fn output(bytes: &[u8]) -> PrfOutput {
    PrfOutput::new(bytes.try_into().expect("32 bytes"))
}

// The phone

/// A phone with its machine and its clock.
pub struct Phone {
    pub making: Making,
    pub now: Now,
    pub key: SigningKey,
    /// Everything that was to be done and hasn't been looked at yet. The store does its part at once.
    pub actions: Vec<Action>,
    /// The lines in the store, by computer and request.
    pub store: BTreeMap<(String, String), Kept>,
    /// Whether the store can write.
    pub writes: bool,
}

impl Phone {
    pub fn new() -> Self {
        Self::starts(
            BTreeMap::new(),
            Now {
                steady: FIRST,
                real: REAL,
            },
        )
    }

    pub fn starts(store: BTreeMap<(String, String), Kept>, now: Now) -> Self {
        // An empty line stands for one whose seal the store can't open any more.
        let found = |kept: &Kept| Found {
            content: (!kept.content.is_empty()).then(|| kept.content.clone()),
            ..kept.clone().into()
        };
        let kept: Vec<Found> = store.values().map(found).collect();
        Self {
            // Only the date is ever set, so the time since the first start goes on.
            making: Making::new(&kept, now, REAL + now.steady - FIRST),
            now,
            key: key(7),
            actions: Vec::new(),
            store,
            writes: true,
        }
    }

    /// The app ends here, and is started again after this span.
    pub fn restarts(&mut self, after: Millis) {
        let store = std::mem::take(&mut self.store);
        let now = Now {
            steady: self.now.steady + after,
            real: self.now.real + after,
        };
        *self = Self::starts(store, now);
        self.may_sign(&studio());
    }

    pub fn does(&mut self, event: Event) {
        let mut events = vec![event];
        while let Some(event) = events.pop() {
            for action in self.making.handle(event, self.now) {
                match &action {
                    Action::Keep(id, kept) => {
                        if self.writes {
                            let place = (kept.computer.clone(), kept.request.clone());
                            self.store.insert(place, kept.clone());
                        }
                        events.push(Event::Stored(*id, self.writes));
                    }
                    Action::Forget { computer, request } => {
                        self.store.remove(&(computer.clone(), request.clone()));
                    }
                    _ => {}
                }
                self.actions.push(action);
            }
        }
    }

    /// Lets the time go by, with a tick whenever the machine wants to be woken.
    pub fn passes(&mut self, span: Millis) {
        let until = self.now.steady + span;
        for _ in 0..10_000 {
            let wake = self.making.wake_at().filter(|at| *at <= until);
            let at = wake.unwrap_or(until).max(self.now.steady);
            self.now.real += at - self.now.steady;
            self.now.steady = at;
            self.does(Event::Tick);
            if self.now.steady == until && self.making.wake_at().is_none_or(|at| at > until) {
                return;
            }
        }
        panic!("it wants to be woken without an end");
    }

    pub fn may_sign(&mut self, computer: &str) {
        let clock = self.now.real - self.now.steady;
        let signs = signs(&self.key, Some(clock));
        self.does(Event::Signs(computer.to_owned(), signs));
    }

    pub fn opens(&mut self, computer: &str, card: &Value) {
        self.does(Event::Open(served(computer, card)));
    }

    pub fn hears(&mut self, computer: &str, card: &Value) {
        self.does(Event::Came(served(computer, card)));
    }

    pub fn page(&self) -> Page {
        self.making.page().expect("a page is open")
    }

    pub fn stage(&self) -> Stage {
        self.page().stage
    }

    /// Touches the open page as soon as it can be touched.
    pub fn touches(&mut self, touch: Touch) {
        let page = self.page();
        let wait = page.works_from - self.now.steady;
        if wait > 0 {
            self.passes(wait);
        }
        self.does(Event::Tap(page.id, touch));
    }

    pub fn take(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// The one thing of this sort that is to be done now.
    fn one<T>(&mut self, of: impl Fn(Action) -> Option<T>) -> T {
        let mut found: Vec<T> = self.take().into_iter().filter_map(of).collect();
        assert_eq!(found.len(), 1, "exactly one");
        found.remove(0)
    }

    pub fn asked_for(&mut self) -> AskPasskey {
        self.one(|action| match action {
            Action::AskPasskey(ask) => Some(ask),
            _ => None,
        })
    }

    pub fn is_to_sign(&mut self) -> Sign {
        self.one(|action| match action {
            Action::Sign(sign) => Some(sign),
            _ => None,
        })
    }

    pub fn sent(&mut self) -> Vec<(SendId, Call)> {
        let all = self.take().into_iter().filter_map(|action| match action {
            Action::Send { id, call, .. } => Some((id, call)),
            _ => None,
        });
        all.collect()
    }

    pub fn sent_once(&mut self) -> (SendId, Call) {
        self.one(|action| match action {
            Action::Send { id, call, .. } => Some((id, call)),
            _ => None,
        })
    }

    pub fn is_to_save(&mut self) -> (SaveId, String, LockedFile) {
        self.one(|action| match action {
            Action::Save { id, name, file } => Some((id, name, file)),
            _ => None,
        })
    }

    pub fn answers(&mut self, id: PasskeyId, end: PasskeyEnd) {
        self.does(Event::Passkey(id, end));
    }

    pub fn is_answered(&mut self, id: SendId, reply: &Value) {
        let body = Body(reply.to_string().into_bytes());
        self.does(Event::Sent(id, SendEnd::Replied(body)));
    }

    /// The person's finger for what is to be signed.
    pub fn approves(&mut self) {
        let sign = self.is_to_sign();
        let made = signature(&self.key, &sign.bytes);
        self.does(Event::Signed(sign.id, SignEnd::Signature(made)));
    }

    /// From the open card to the signature, with a new passkey that gives its value at once.
    pub fn makes_and_approves(&mut self, passkey: &Passkey) {
        self.makes(passkey);
        self.approves();
    }

    /// From the open card to the question for the signature.
    pub fn makes(&mut self, passkey: &Passkey) {
        self.take();
        self.touches(Touch::Make);
        let look = self.asked_for();
        assert_eq!(look.which, Which::AnyHere);
        self.answers(look.id, PasskeyEnd::NoneThere);
        let new = self.asked_for();
        assert!(matches!(new.which, Which::New { .. }));
        assert_eq!(new.input, look.input);
        self.answers(new.id, passkey.gives(&new.input));
    }

    /// "Save the file", and Android has written it.
    pub fn saves(&mut self) -> (String, LockedFile) {
        self.take();
        self.touches(Touch::Save);
        let (id, name, file) = self.is_to_save();
        assert!(matches!(self.stage(), Stage::Saving { .. }));
        self.does(Event::Saved(id, SaveEnd::Written));
        (name, file)
    }
}

pub fn served(computer: &str, card: &Value) -> Served {
    Served {
        computer: computer.to_owned(),
        vault: Some(vault_of(computer)),
        card: json_of(card),
    }
}

pub fn request(number: u64) -> String {
    format!("{number:032x}")
}

/// A phone with the page of a card of `studio`, and its vault.
pub fn asked() -> (Phone, Vault, Value) {
    let mut phone = Phone::new();
    let mut vault = Vault::new(&studio(), 0x42);
    phone.may_sign(&studio());
    let card = card_of("el_1", "pending", &vault.asks(&request(1), phone.now.real));
    phone.opens(&studio(), &card);
    (phone, vault, card)
}

/// The same, and the request has just gone out for the first time.
pub fn sent(passkey: &Passkey) -> (Phone, Vault, Value, SendId, Call) {
    let (mut phone, vault, card) = asked();
    phone.makes_and_approves(passkey);
    let (id, call) = phone.sent_once();
    (phone, vault, card, id, call)
}

pub fn withdrawn(card: &Value) -> Value {
    let mut card = card.clone();
    card["state"] = "withdrawn".into();
    card
}

/// A small source of random numbers, the same for the same case on every computer.
pub struct Random(u64);

impl Random {
    pub fn new(case: u64) -> Self {
        Self(case.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// From 0 up to and without `end`.
    pub fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }

    pub fn one_in(&mut self, count: u64) -> bool {
        self.below(count) == 0
    }

    pub fn of<'a, T>(&mut self, some: &'a [T]) -> &'a T {
        &some[usize::try_from(self.below(some.len() as u64)).expect("small")]
    }
}
