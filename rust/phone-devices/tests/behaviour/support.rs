//! A phone around the machine, cards, and small helpers for the tests.
//!
//! **Only the client library can make a card.** So the tests have it read them: a small server on this machine gives the lists,
//! and the library's own client asks for them, checks them and computes the digits. One list may hold the same request in many
//! versions, so a test that needs a whole life of cards asks once.

use std::sync::Mutex;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use cortexkit_fed_client::approvals::{
    Answer, ApprovalClient, ApprovalError, Card, CardNow, EnrollmentView, Outcome, P256PublicKey,
    PendingCards, PhoneRegistration, Refusal, RemovalView, SignerError,
};
use fed_core::{
    identity::PublicKey,
    profile::RendezvousConfig,
    rdv::approval_wire::{PairMachine, target_fingerprint_code},
};
use phone_devices::{
    Action, Button, CallId, CardId, DeletionError, Device, Devices, Ended, Event, KeyLook, Kind,
    Member, Millis, Now, Page, Private, PromptFor, ReadId, State, Tap, Typed, Version,
};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
pub const HOUR: Millis = 60 * MINUTE;

/// Where the time of day stands at first. The phone and the account agree unless a test says otherwise.
pub const START: Millis = 1_900_000_000_000;

pub const ACCOUNT: &str = "01ARZ3NDEKTSV4RRFFQ69G5FAV";
/// This phone.
pub const OWN: &str = "de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f";
/// Two published test keys. Any other text wouldn't be a point on the curve.
pub const ED: &str = "8139770ea87d175f56a35466c34c7ecccb8d8a91b4ee37a25df60f5b8fc9b394";
pub const OTHER_ED: &str = "8a88e3dd7409f195fd52db2d3cba5d72ca6709bf1d94121bf3748801b40f6f5c";
/// The published test key of the recorded registration, and the generator of the curve as another one.
pub const P256: &str = "048e533b6fa0bf7b4625bb30667c01fb607ef9f8b8a80fef5b300628703187b2a373eb1dbde03318366d069f83a6f5900053c73633cb041b21c55e1a86c1f400b4";
pub const OTHER_P256: &str = "046b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c2964fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5";

/// An id in the account's form.
pub fn ulid(number: u64) -> String {
    format!("01ARZ3NDEKTSV4RRFFQ{number:07}")
}

/// A device's X25519 key. Nearly every number is one.
pub fn x25519(number: u64) -> String {
    format!("{:064x}", u128::from(number) + (1_u128 << 100))
}

pub fn device_id(number: u64) -> CardId {
    CardId {
        kind: Kind::Device,
        id: ulid(number),
    }
}

pub fn removal_id(number: u64) -> CardId {
    CardId {
        kind: Kind::Removal,
        id: ulid(number),
    }
}

pub fn key(hex: &str) -> P256PublicKey {
    hex.parse().expect("it's a point")
}

pub fn registration() -> PhoneRegistration {
    PhoneRegistration {
        account: ACCOUNT.to_owned(),
        lifecycle_generation: "0".to_owned(),
        device_id: OWN.to_owned(),
        approval_generation: "1".to_owned(),
        phone_key_id: ulid(1),
        p256_pubkey_hex: P256.to_owned(),
    }
}

/// The fingerprint that belongs to a row's keys, put in its place.
fn seal(mut row: Value, roster: &str, id: &str, place: &str) -> Value {
    let text = |name: &str| row[name].as_str().map(str::to_owned);
    let machine = row.get("machine").map(|machine| PairMachine {
        key_id: machine["key_id"].as_str().unwrap().to_owned(),
        ed25519_pubkey_hex: machine["ed25519_pubkey_hex"].as_str().unwrap().to_owned(),
    });
    let (fingerprint, _) = target_fingerprint_code(
        &text(roster).unwrap(),
        &text(id).unwrap(),
        &text("ed25519_pubkey_hex").unwrap(),
        text("x25519_pubkey_hex").as_deref(),
        machine.as_ref(),
    )
    .expect("the keys are good");
    row[place] = json!(fingerprint);
    row
}

pub fn with(mut value: Value, change: impl FnOnce(&mut Value)) -> Value {
    change(&mut value);
    value
}

/// A phone that wants to join in two days, as the account lists it. Its keys come from `device`.
pub fn joins(number: u64, device: u64) -> Value {
    let row = json!({
        "enrollment_id": ulid(number), "account": ACCOUNT, "roster": "rendezvous", "device_id": x25519(device),
        "ed25519_pubkey_hex": ED, "x25519_pubkey_hex": x25519(device), "device_name": "Mila’s phone",
        "platform": "android", "signin_method": "email", "created_at_ms": (START - MINUTE).to_string(),
        "activate_after_ms": (START + 48 * HOUR).to_string(), "state": "pending", "state_version": "1",
        "installation_acknowledged": false, "access_ready": false, "automatic_hold": null, "predecessor": null,
        "projection_failure": null,
    });
    seal(row, "roster", "device_id", "fingerprint")
}

/// A computer that wants to join with both of its parts.
pub fn pair_joins(number: u64, device: u64) -> Value {
    let row = with(joins(number, device), |row| {
        row["roster"] = json!("pair");
        row["platform"] = json!("macos");
        row["device_name"] = json!("Office computer");
        row["machine"] = json!({"key_id": ulid(77), "ed25519_pubkey_hex": OTHER_ED});
    });
    seal(row, "roster", "device_id", "fingerprint")
}

/// A device that is being removed in two days.
pub fn removal(number: u64, device: u64) -> Value {
    let row = json!({
        "removal_id": ulid(number), "account": ACCOUNT, "target_roster": "rendezvous", "target_device_id": x25519(device),
        "target_approval_generation": "3", "ed25519_pubkey_hex": ED, "x25519_pubkey_hex": x25519(device),
        "kind": "revoke", "device_name": "Old laptop", "platform": "linux", "signin_method": "github",
        "created_at_ms": (START - HOUR).to_string(), "execute_after_ms": (START + 47 * HOUR).to_string(),
        "state": "pending", "state_version": "1", "automatic_hold": null, "owner_fenced": false,
        "external_cleanup_pending": false,
    });
    seal(
        row,
        "target_roster",
        "target_device_id",
        "target_approval_fingerprint",
    )
}

pub fn rotation(number: u64, device: u64) -> Value {
    with(removal(number, device), |row| {
        row["kind"] = json!("rotate-token");
    })
}

/// Another account that will be linked with this one in a day.
pub fn linked(number: u64) -> Value {
    json!({
        "merge_id": ulid(number), "primary_account": ACCOUNT, "primary_lifecycle_generation": "0",
        "secondary_account": ulid(99), "secondary_lifecycle_generation": "0", "state": "pending",
        "state_version": "1", "created_at_ms": (START - 2 * MINUTE).to_string(),
        "execute_after_ms": (START + 24 * HOUR).to_string(), "automatic_hold": null, "owner_fenced": false,
        "external_cleanup_pending": false,
    })
}

pub fn link_id(number: u64) -> CardId {
    CardId {
        kind: Kind::Link,
        id: ulid(number),
    }
}

/// This phone, joining or being removed.
pub fn is_about_this_phone(row: Value) -> Value {
    let is_join = row.get("enrollment_id").is_some();
    let (roster, id, place) = if is_join {
        ("roster", "device_id", "fingerprint")
    } else {
        (
            "target_roster",
            "target_device_id",
            "target_approval_fingerprint",
        )
    };
    let row = with(row, |row| {
        row[id] = json!(OWN);
        row["x25519_pubkey_hex"] = json!(OWN);
    });
    seal(row, roster, id, place)
}

pub fn version(row: Value, version: u64) -> Value {
    with(row, |row| row["state_version"] = json!(version.to_string()))
}

/// Has the library read these rows from a server of its own.
pub fn listed_for(account: &str, rows: &[Value]) -> PendingCards {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    runtime.block_on(async {
        let server = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let address = server.local_addr().expect("an address");
        let config = RendezvousConfig {
            control_url: format!("ws://{address}/v1/ws"),
            relay_base_url: format!("ws://{address}"),
            allow_insecure_relay: true,
            allow_insecure_enrollment: true,
        };
        let own = PublicKey::from_hex(OWN).expect("a key");
        let client = ApprovalClient::new(&config, own).expect("a client");
        let claims = json!({
            "account_id": account, "x25519_pubkey_hex": OWN, "token_id": ulid(9), "token_version": "1",
            "expires_at_ms": "4000000000000",
        });
        let token = format!("{}.seal", URL_SAFE_NO_PAD.encode(claims.to_string()));
        tokio::select! {
            () = serve(&server, rows) => unreachable!("it serves for ever"),
            list = client.list(&token) => list.expect("the lists are well-formed"),
        }
    })
}

pub fn listed(rows: &[Value]) -> PendingCards {
    listed_for(ACCOUNT, rows)
}

/// The one card of a row.
pub fn card(row: Value) -> Card {
    let mut pending = listed(&[row]);
    assert!(pending.unreadable.is_empty(), "the row is a good one");
    pending.cards.pop().expect("a card")
}

/// Answers the three lists, the removals 50 at a time.
async fn serve(server: &TcpListener, rows: &[Value]) {
    let with = |id: &str| -> Vec<&Value> {
        let its = rows.iter().filter(|row| row.get(id).is_some());
        its.collect()
    };
    let (devices, removals) = (with("enrollment_id"), with("removal_id"));
    let links = with("merge_id");
    loop {
        let (mut stream, _) = server.accept().await.expect("a connection");
        let mut request = Vec::new();
        while !request.windows(4).any(|end| end == b"\r\n\r\n") {
            let mut some = [0; 4096];
            let count = stream.read(&mut some).await.expect("a request");
            assert!(count > 0, "the request is whole");
            request.extend_from_slice(&some[..count]);
        }
        let request = String::from_utf8(request).expect("text");
        let path = request.split(' ').nth(1).expect("a path");
        let body = if path.starts_with("/v1/device/approvals") {
            json!({"enrollments": devices, "cursor": null})
        } else if path.starts_with("/v1/device/merges") {
            json!({"merges": links, "cursor": null})
        } else {
            let from = (path.split("cursor=").nth(1)).map_or(0, |at| at.parse().expect("ours"));
            let to = removals.len().min(from + 50);
            let cursor = (to < removals.len()).then(|| to.to_string());
            json!({"removals": removals[from..to], "cursor": cursor})
        };
        let body = body.to_string();
        let head = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            body.len()
        );
        stream
            .write_all(format!("{head}{body}").as_bytes())
            .await
            .expect("it's sent");
    }
}

/// A card as the account answers with it after a decision.
pub fn decided(card: &Card, state: &str) -> Outcome {
    match card {
        Card::Device(device) => {
            let view = device.view().clone();
            let state_version = (view.state_version.parse::<u64>().unwrap() + 1).to_string();
            Outcome::DeviceDecided(EnrollmentView {
                state: state.to_owned(),
                state_version,
                ..view
            })
        }
        Card::Removal(removal) => {
            let view = removal.view().clone();
            let state_version = (view.state_version.parse::<u64>().unwrap() + 1).to_string();
            Outcome::RemovalDecided(RemovalView {
                state: state.to_owned(),
                state_version,
                ..view
            })
        }
        Card::Link(link) => {
            let mut view = link.view().clone();
            view.state_version = (view.state_version.parse::<u64>().unwrap() + 1).to_string();
            state.clone_into(&mut view.state);
            Outcome::LinkStopped(view)
        }
    }
}

pub fn refused(code: &'static str) -> ApprovalError {
    ApprovalError::Refused(Refusal {
        code,
        status: 409,
        retry_after_s: None,
    })
}

/// The machine with a clock that a test moves. After every event it looks whether the code of a device that wants to join has
/// got out.
pub struct Phone {
    pub devices: Devices,
    pub now: Now,
    secrets: Vec<String>,
    /// The reading that has no end yet.
    under_way: Option<ReadId>,
}

impl Phone {
    /// A phone before anything.
    pub fn new() -> Self {
        let now = Now {
            steady: 5_000_000,
            real: START,
        };
        Self {
            devices: Devices::new(now),
            now,
            secrets: Vec::new(),
            under_way: None,
        }
    }

    /// A phone whose key is registered, with these rows listed and the page of the first closed.
    pub fn ready(rows: &[Value]) -> Self {
        let mut phone = Self::signed_in(Some(registration()));
        phone.does(Event::KeyLooked(KeyLook::There(key(P256))));
        phone.reads(Ok(listed(rows)));
        phone
    }

    /// The same with one card.
    pub fn with_card(row: &Value) -> Self {
        Self::ready(std::slice::from_ref(row))
    }

    /// A phone in front that has just joined or started. A reading is under way.
    pub fn signed_in(registration: Option<PhoneRegistration>) -> Self {
        let mut phone = Self::new();
        phone.does(Event::SignedIn(Member {
            own_device: OWN.to_owned(),
            registration,
            seen: Vec::new(),
            deletion: None,
        }));
        phone.does(Event::Front);
        phone
    }

    pub fn does(&mut self, event: Event) -> Vec<Action> {
        if let Event::Read(_, Private(Ok(pending)), _) = &event {
            for card in &pending.cards {
                self.knows(card);
            }
        }
        if let Event::Answered(_, Private(end)) = &event
            && let Ok(
                Outcome::Changed {
                    now: CardNow::Waiting(card),
                }
                | Outcome::Unconfirmed {
                    now: CardNow::Waiting(card),
                    ..
                },
            ) = &**end
        {
            self.knows(card);
        }
        let said = format!("{event:?}");
        if let Event::Read(number, _, _) = event
            && self.under_way == Some(number)
        {
            self.under_way = None;
        }
        let actions = self.devices.handle(event, self.now);
        self.under_way = read_in(&actions).or(self.under_way);
        let shown = format!(
            "{said} {actions:?} {:?} {:?} {:?} {:?} {:?}",
            self.devices,
            self.devices.section(),
            self.devices.page(),
            self.devices.arrival(),
            self.devices.approvals(),
        );
        // Without its separators, so that no way of writing it gets by.
        let digits: String = shown
            .chars()
            .filter(|sign| !matches!(sign, '-' | ' '))
            .collect();
        for secret in &self.secrets {
            assert!(!digits.contains(secret), "the code of a join got out");
        }
        actions
    }

    fn knows(&mut self, card: &Card) {
        if let Card::Device(device) = card {
            let digits = device.code().replace('-', "");
            if !self.secrets.contains(&digits) {
                self.secrets.push(digits);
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
        while let Some(at) = self.devices.wake_at().filter(|at| *at <= end) {
            self.waits((at - self.now.steady).max(0));
            actions.extend(self.does(Event::Tick));
        }
        self.waits(end - self.now.steady);
        actions
    }

    /// Has the lists read anew, whatever the ten seconds say, and gives them this end.
    pub fn reads(&mut self, end: Result<PendingCards, ApprovalError>) -> Vec<Action> {
        let number = self.begins_reading();
        self.does(Event::Read(number, Private(end), Box::new(Ok(None))))
    }

    /// The number of a reading that has just begun. One that is under way fails before, in both halves.
    pub fn begins_reading(&mut self) -> ReadId {
        if let Some(number) = self.under_way {
            self.does(Event::Read(
                number,
                Private(Err(ApprovalError::Transport)),
                Box::new(Err(DeletionError::Transport)),
            ));
        }
        if self.under_way.is_none() {
            self.does(Event::LookAgain);
        }
        self.under_way.expect("a reading begins")
    }

    pub fn page(&self) -> Page {
        self.devices.page().expect("a page is open")
    }

    pub fn state(&self) -> State {
        self.page().state
    }

    pub fn opens(&mut self, id: CardId) -> Page {
        self.does(Event::Open(id));
        self.waits(SECOND);
        self.page()
    }

    pub fn taps(&mut self, button: Button) -> Vec<Action> {
        self.waits(SECOND);
        let version = self.page().version;
        self.does(Event::Tap(Tap { version, button }))
    }

    pub fn types(&mut self, text: &str) {
        let version = self.page().version;
        self.does(Event::Typed(version, Typed::new(text)));
    }

    pub fn confirms(&mut self) -> Vec<Action> {
        self.waits(SECOND);
        let version = self.page().version;
        self.does(Event::Confirm(version))
    }

    /// The person says yes on the open page, with this card's code.
    pub fn says_yes(&mut self, card: &Card) -> CallId {
        self.taps(Button::Yes);
        self.types(card.code().unwrap());
        answer_in(&self.confirms()).expect("the answer goes out").0
    }

    pub fn says_no(&mut self) -> CallId {
        answer_in(&self.taps(Button::No))
            .expect("the answer goes out")
            .0
    }

    /// The person signs in Android's prompt.
    pub fn signs(&mut self, call: CallId) {
        let actions = self.does(Event::AskedToSign(call));
        assert!(matches!(actions[..], [Action::OpenPrompt(of, _)] if of == call));
        let actions = self.does(Event::Signed(call, Private(Ok(vec![1, 2, 3]))));
        let given = Action::GiveSignature(call, Private(Ok(vec![1, 2, 3])));
        assert_eq!(actions, [given]);
    }

    pub fn ends(&mut self, call: CallId, end: Result<Outcome, ApprovalError>) -> Vec<Action> {
        self.does(Event::Answered(call, Private(Box::new(end))))
    }
}

pub fn read_in(actions: &[Action]) -> Option<ReadId> {
    actions.iter().find_map(|action| match action {
        Action::Read(number) => Some(*number),
        _ => None,
    })
}

pub fn answer_in(actions: &[Action]) -> Option<(CallId, Answer)> {
    actions.iter().find_map(|action| match action {
        Action::Answer(answer) => Some((answer.call, answer.answer)),
        _ => None,
    })
}

pub fn ended(page: &Page) -> Ended {
    match page.state {
        State::Ended(ended) => ended,
        state => panic!("it hasn't ended: {state:?}"),
    }
}

/// Numbers that look random and are the same in every run of a case.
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
        &some[self.below(some.len() as u64) as usize]
    }
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `PHONE_DEVICES_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_DEVICES_CASE={} cargo test --offline -p phone-devices {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let text = std::env::var(name).ok()?;
        text.parse::<u64>().ok()
    };
    if let Some(case) = number("PHONE_DEVICES_CASE") {
        let _repeat = Repeat(test, case);
        run(case);
        return;
    }
    let count = number("PHONE_DEVICES_CASES").unwrap_or(count);
    let next = Mutex::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let case = {
                        let mut next = next.lock().unwrap();
                        *next += 1;
                        *next - 1
                    };
                    if case >= count {
                        return;
                    }
                    let _repeat = Repeat(test, case);
                    run(case);
                }
            });
        }
    });
}

/// A device of the account's signed list.
pub fn named(number: u64, name: &str) -> Device {
    Device {
        x25519_hex: x25519(number),
        ed25519_hex: ED.to_owned(),
        name: name.to_owned(),
    }
}

pub const CANCELLED: ApprovalError = ApprovalError::Signer(SignerError::Cancelled);

/// What a prompt was asked for, if one opens.
pub fn prompt_in(actions: &[Action]) -> Option<PromptFor> {
    actions.iter().find_map(|action| match action {
        Action::OpenPrompt(_, what) => Some(*what),
        _ => None,
    })
}

/// A version that no page has.
pub const NO_VERSION: Version = Version(u64::MAX);
