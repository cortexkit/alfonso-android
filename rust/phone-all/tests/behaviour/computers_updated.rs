//! Updating several computers with one signature: what is signed, what each computer gets, and what may leave the phone.

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use cortexkit_approval_statement::ApprovalKey;
use cortexkit_approval_statement::update::{Asked, Statement, verify_approval};
use p256::ecdsa::signature::Signer as _;
use p256::ecdsa::{Signature, SigningKey};
use phone_all::{AllComputers, OnAllComputers};
use phone_approval::phone_signed::PublicKey;
use phone_computers::{ACCEPT, At, MAIN, OnUpdate, Page, READ, STANDING, START, UpdatesAll};
use phone_feature::world::computer;
use phone_feature::{
    Change, Computer, ComputerKey, Dispatch, Event, Facts, Feature, Key, Now, Number, Order,
    Random, SignEnd, SigningHere, Tap, TapEnd,
};
use phone_wire::operations::{Kind, kind_of};
use sentences::text;
use serde_json::{Value, json};

use crate::verify::{sign, signing};

const DEVICE: &str = "75877bb41d393b5fb8455ce60ecd8dda";
const PAGE: u64 = 7;

/// What Connected Devices has recorded: the request, what it asks the service then, and what the phone gets.
const CASES: &str = include_str!("../fixtures/computer-update-v1/cases.json");

type Orders = Vec<Order<(), Page>>;

fn pairing_id(computer: &ComputerKey) -> String {
    format!("pairing-{}", &computer.as_str()[60..])
}

fn ready(number: u32, name: &str) -> Computer {
    let its = computer(number, name, Some(u64::from(number) + 40));
    Computer {
        signing: signing(&its.key),
        pairing_id: Some(pairing_id(&its.key).into()),
        ..its
    }
}

fn plan(computer: &ComputerKey) -> String {
    let end = &computer.as_str()[60..];
    end.repeat(16)
}

/// What a computer says of itself: one update with this plan, the yes that it keeps, and how its last run is (`apply`).
fn says(plan: &str, yes: Option<Value>, apply: Value) -> Vec<u8> {
    let mut from_here = json!({"possible": true});
    if let Some(yes) = yes {
        from_here["approvals"] = json!([yes]);
    }
    json!({"computer": {
        "schema": "ck.computer/v1", "read_at_ms": 1_798_816_500_000_i64,
        "cortexkit": {"version": "0.25.82"}, "parts": [],
        "updates": {"report": {
            "schema": "ck.upgrade.check/v1", "index": {"state": "ok"}, "plan_digest": plan,
            "updates": [{"id": "aft", "name": "aft", "from": "1.0.0", "to": "2.0.0"}],
        }, "apply": apply},
        "update_from_here": from_here,
    }})
    .to_string()
    .into_bytes()
}

/// The feature with a few computers, each of which answers at once.
struct Phone {
    feature: AllComputers,
    facts: Arc<Facts>,
    now: Now,
    /// Those that keep a yes, with the moment of it.
    kept: Vec<(ComputerKey, Value)>,
    page: Option<Page>,
    /// Everything that was ordered and isn't answered here.
    orders: Orders,
    plan: Option<String>,
}

impl Phone {
    fn new(computers: Vec<Computer>) -> Self {
        let facts = Facts {
            computers: computers.into(),
            in_front: true,
            on_top: Some(PAGE),
            own_device: Some(DEVICE.into()),
            ..Facts::default()
        };
        let mut phone = Self {
            feature: AllComputers::new(Random::system()),
            facts: Arc::new(facts),
            now: Now {
                steady: 1_000_000,
                real: 1_798_816_500_000,
            },
            kept: Vec::new(),
            page: None,
            orders: Vec::new(),
            plan: None,
        };
        phone.hears(Event::Facts);
        phone.hears(Event::Opened(PAGE, ()));
        phone.hears(Event::Input(PAGE, OnAllComputers::Comes(At::Updates)));
        phone
    }

    fn plan_of(&self, computer: &ComputerKey) -> String {
        self.plan.clone().unwrap_or_else(|| plan(computer))
    }

    fn hears(&mut self, event: Event<(), OnAllComputers>) {
        let mut events = vec![event];
        while let Some(event) = events.pop() {
            for order in self.feature.hears(event, &self.facts.clone(), self.now) {
                match order {
                    Order::Find(key) => {
                        events.push(Event::Found(key, phone_feature::Found::Nothing));
                    }
                    Order::Shows(PAGE, page) => self.page = Some(page),
                    Order::Ask {
                        number,
                        session,
                        call,
                        ..
                    } => {
                        let its = self.facts.computer_in(session).expect("a session");
                        let body = match call.operation {
                            READ => {
                                let mut kept = self.kept.iter();
                                let kept = kept.find(|(key, _)| *key == its.key);
                                let kept = kept.map(|(_, kept)| kept.clone());
                                says(&self.plan_of(&its.key), kept, Value::Null)
                            }
                            STANDING => {
                                let SigningHere::Ready(signer) = &its.signing else {
                                    panic!("it's asked without a key");
                                };
                                let key = signer.key.fingerprint().as_str();
                                json!({"approving": "counts", "fingerprint": key})
                                    .to_string()
                                    .into_bytes()
                            }
                            MAIN => br#"{"main": null}"#.to_vec(),
                            other => panic!("{other}"),
                        };
                        events.push(Event::Answered(number, Ok(body)));
                    }
                    other => self.orders.push(other),
                }
            }
        }
    }

    fn does(&mut self, what: OnUpdate) {
        self.hears(Event::Input(PAGE, OnAllComputers::Update(what)));
    }

    fn updates(&self) -> &phone_computers::UpdatesPage {
        let page = self.page.as_ref().and_then(|page| page.updates.as_ref());
        page.expect("the computers have told")
    }

    /// From the button to Android's check: its number, the bytes and both lines.
    fn presses(&mut self) -> (Number, Vec<u8>, String) {
        self.does(OnUpdate::Opens);
        let sheet = self.updates().sheet.clone().expect("the sheet is open");
        self.orders.clear();
        self.does(OnUpdate::Presses {
            sheet: sheet.id,
            stamp: sheet.stamp,
        });
        let [Order::SignAbout(signs)] = &self.orders[..] else {
            panic!("{:?}", self.orders);
        };
        let approval_words::CheckTitle::App(title) = &signs.words.title else {
            panic!("the title is the app's own");
        };
        let words = format!("{} | {}", text(title), text(&signs.words.line));
        let its = (signs.number, signs.bytes.clone(), words);
        self.orders.clear();
        its
    }

    fn taps(&self) -> Vec<&Tap> {
        let taps = self.orders.iter().filter_map(|order| match order {
            Order::TapOnce(tap) => Some(tap),
            _ => None,
        });
        taps.collect()
    }
}

fn call(tap: &Tap) -> (&'static str, Value) {
    let Change::Call { call, expects, .. } = &tap.change else {
        panic!("it's a call");
    };
    assert!(expects.is_empty());
    assert_eq!(call.service, "callosum");
    (
        call.operation,
        serde_json::from_str(&call.params).expect("it's JSON"),
    )
}

fn bytes(text: &Value) -> Vec<u8> {
    let text = text.as_str().expect("it's text");
    URL_SAFE_NO_PAD.decode(text).expect("it's base64")
}

fn approval_key() -> ApprovalKey {
    let SigningHere::Ready(signer) = signing(&computer(1, "", None).key) else {
        panic!("it can sign");
    };
    ApprovalKey::parse(&signer.key.to_bytes()).expect("a key")
}

/// Each computer gets one and the same approval, and finds its own plan in it, as the service looks for it.
#[test]
fn one_signature_counts_on_each_computer() {
    let mut phone = Phone::new(vec![ready(1, "Oak"), ready(2, "Birch")]);
    let (number, statement, words) = phone.presses();
    assert_eq!(words, "Update 2 computers | Birch and Oak");
    phone.hears(Event::Signed(number, SignEnd::Signature(sign(&statement))));
    let taps = phone.taps();
    assert_eq!(taps.len(), 2);
    for (tap, number) in taps.into_iter().zip([2, 1]) {
        let its = phone.facts.computer(tap.computer).expect("it's paired");
        assert_eq!(its.key, computer(number, "", None).key);
        let (operation, params) = call(tap);
        assert_eq!(operation, ACCEPT);
        let plan = plan(&its.key);
        // Connected Devices says itself who asks, and refuses everybody who wants to say it.
        let members: Vec<_> = params.as_object().expect("an object").keys().collect();
        assert_eq!(members, ["plan_digest", "approval"]);
        assert_eq!(params["plan_digest"], plan);
        let id = pairing_id(&its.key);
        let asked = Asked::new(
            its.key.as_str(),
            &id,
            &plan,
            DEVICE,
            Some(1_798_816_501_000),
        );
        let approval = verify_approval(
            &bytes(&params["approval"]["statement"]),
            &bytes(&params["approval"]["signature"]),
            &asked,
            &approval_key(),
        );
        assert_eq!(approval.expect("it counts").issued_at_ms, 1_798_816_500_000);
        assert_eq!(bytes(&params["approval"]["statement"]), statement);
    }
}

fn cases() -> Vec<Value> {
    let cases: Value = serde_json::from_str(CASES).expect("it's JSON");
    assert_eq!(cases["version"], 1);
    cases["cases"].as_array().expect("a list").clone()
}

/// Oak as the recording has it, and Willow beside it, whose box isn't ticked when `is_alone`.
fn recorded(is_alone: bool) -> (Phone, Vec<u8>) {
    let case = cases().remove(0);
    let asked = &case["service_request"];
    let text_of = |value: &Value| value.as_str().expect("it's text").to_owned();
    let statement = Statement::parse(&bytes(&asked["approval"]["statement"])).expect("it's one");
    let key: ComputerKey = statement.computers()[0].computer().into();
    let oak = Computer {
        pairing_id: Some(text_of(&asked["pairing_id"]).into()),
        signing: signing(&key),
        key,
        ..ready(1, "Oak")
    };
    assert_eq!(asked["device"], DEVICE);
    let mut phone = Phone::new(vec![oak, ready(2, "Willow")]);
    phone.plan = Some(text_of(&asked["plan_digest"]));
    phone.hears(Event::Input(PAGE, OnAllComputers::Refresh));
    phone.does(OnUpdate::Opens);
    if is_alone {
        let sheet = phone.updates().sheet.as_ref().expect("it's open").id;
        phone.does(OnUpdate::Ticks {
            sheet,
            computer: computer(2, "", None).key,
            is_ticked: false,
        });
    }
    let (number, statement, _) = phone.presses();
    let signature = sign(&statement);
    phone.hears(Event::Signed(number, SignEnd::Signature(signature)));
    (phone, statement)
}

/// The statement is byte by byte the recorded one, and so is the call around it.
#[test]
fn the_recorded_statement() {
    let (phone, statement) = recorded(true);
    for case in &cases()[..2] {
        let request = &case["request"];
        let approval = &request["params"]["approval"];
        assert_eq!(statement, bytes(&approval["statement"]));
        let (operation, mut params) = call(phone.taps()[0]);
        assert_eq!(request["method"], operation);
        // The phone of this test has another key than the one in the recording.
        params["approval"]["signature"] = approval["signature"].clone();
        assert_eq!(request["params"], params);
    }
}

#[test]
fn approver_waiting_retries_the_exact_recorded_accept() {
    let (mut phone, _) = recorded(true);
    let (number, original) = {
        let [tap] = phone.taps()[..] else {
            panic!("one accept")
        };
        (tap.number, call(tap))
    };
    assert_eq!(original.0, ACCEPT);
    phone.orders.clear();
    phone.hears(Event::Tapped(
        number,
        TapEnd::Refused {
            code: "approver_waiting".to_owned(),
            detail: None,
            message: Some("Approval is waiting for permission on this computer".to_owned()),
        },
    ));
    let oak = &phone.updates().computers[0];
    assert_eq!(
        oak.below.as_ref().map(text).as_deref(),
        Some("Allow this device on Oak first. The question is on its screen now.")
    );
    assert!(!oak.is_asked && !oak.needs_attention && oak.refusal.is_none());
    assert!(phone.taps().is_empty());

    phone.now.steady += 9_999;
    phone.now.real += 9_999;
    phone.hears(Event::Wakes);
    assert!(phone.taps().is_empty());
    phone.now.steady += 1;
    phone.now.real += 1;
    phone.hears(Event::Wakes);
    let [retry] = phone.taps()[..] else {
        panic!("one retry: {:?}", phone.orders)
    };
    assert_ne!(retry.number, number);
    assert_eq!(call(retry), original);
}

/// Each recorded case: what the phone asks is what was recorded, and what stands at the computer after the answer.
#[test]
fn every_recorded_case() {
    let cases = cases();
    for case in &cases {
        let name = case["name"].as_str().expect("a name");
        // `None`: it's being asked, or nobody knows yet whether it has taken that.
        let says = match name {
            "accept" | "accept_again" => None,
            "approval_expired" | "accept_after_its_withdrawal" => {
                Some("More time has passed than one confirmation allows. Confirm once more.")
            }
            "bad_approval" => Some("Oak couldn’t accept your confirmation, so it wasn’t updated."),
            "not_an_approver" => Some("Oak doesn’t count what you confirm here yet."),
            "clocks_differ" => Some(
                "The clocks of this device and Oak differ too much. Check the time on both, then confirm once more.",
            ),
            "start" | "start_again" | "not_ready" => Some("Starting…"),
            "not_accepted" => {
                Some("Oak doesn’t have your confirmation any more. Confirm once more.")
            }
            "plan_stale"
            | "start_after_the_plan_changed"
            | "accept_again_after_the_plan_changed" => {
                Some("Oak has different updates now. Look at them and confirm once more.")
            }
            "not_detached" | "service_too_old" => {
                Some("The update couldn’t be started from here. Start it there.")
            }
            "withdraw_empty" | "nothing_to_withdraw" | "withdrawn_before_it_arrived" => {
                // This version has no Stop, so it's never sent. Only its kind is known.
                let method = case["request"]["method"].as_str().expect("a method");
                assert_eq!(kind_of("callosum", method), Some(Kind::Change));
                continue;
            }
            "device_in_params" => {
                // Whoever names the device is refused. The start of this phone names nothing but the plan.
                let params = &case["request"]["params"];
                let (phone, _) = started();
                let mut start = phone.taps().into_iter().map(call);
                let (_, mut start) = start.next_back().expect("one begins");
                assert!(start.get("device").is_none());
                start["device"] = params["device"].clone();
                start["plan_digest"] = params["plan_digest"].clone();
                assert_eq!(start, *params);
                continue;
            }
            other => panic!("{other} is new"),
        };
        let end = match case["error"]["code"].as_str() {
            None => TapEnd::Done(case["reply"].to_string().into_bytes()),
            Some(code) => TapEnd::Refused {
                code: code.to_owned(),
                detail: None,
                message: case["error"]["message"].as_str().map(str::to_owned),
            },
        };
        let (mut phone, _) = recorded(false);
        let oak = phone.facts.computers[0].key.clone();
        let willow = phone.facts.computers[1].key.clone();
        let accepted = json!({
            "plan_digest": phone.plan, "issued_at_ms": "1798816500000", "by": DEVICE,
            "good_until_ms": 1_798_823_700_000_i64,
        });
        let accepts: Vec<Number> = phone.taps().iter().map(|tap| tap.number).collect();
        phone.orders.clear();
        let method = case["request"]["method"].as_str().expect("a method");
        if method == ACCEPT {
            if says.is_none() {
                phone.kept.push((oak, accepted));
            }
            phone.hears(Event::Tapped(accepts[0], end));
        } else {
            phone.kept = vec![(oak, accepted.clone()), (willow.clone(), accepted)];
            for number in accepts {
                let reply = cases[0]["reply"].to_string().into_bytes();
                phone.hears(Event::Tapped(number, TapEnd::Done(reply)));
            }
            let (number, (operation, params)) = {
                let [tap] = phone.taps()[..] else {
                    panic!("one begins: {:?}", phone.orders);
                };
                (tap.number, call(tap))
            };
            assert_eq!(operation, method);
            assert_eq!(params, case["request"]["params"], "{name}");
            phone.orders.clear();
            phone.hears(Event::Tapped(number, end));
            // Oak was read anew at once. If it has refused for certain, it's Willow's turn, and otherwise nothing begins.
            let has_refused = case["error"].is_object() && name != "not_ready";
            let next = phone.taps().into_iter().map(|tap| tap.computer);
            let next = next.filter_map(|id| Some(phone.facts.computer(id)?.key.clone()));
            let next: Vec<ComputerKey> = next.collect();
            let willow = [willow].into_iter().filter(|_| has_refused);
            assert_eq!(next, willow.collect::<Vec<_>>(), "{name}");
        }
        let its = &phone.updates().computers[0];
        // Why it has refused stands below its line, and once it's known that nothing begins there, the line says so.
        let why = its.refusal.as_ref().map(text);
        let line: String = its.end.iter().chain(&its.below).map(text).collect();
        let words = why.clone().unwrap_or(line);
        assert_eq!(its.is_asked, says.is_none(), "{name}: {words}");
        assert_eq!(words, says.unwrap_or_default(), "{name}");
        let is_refusal = case["error"].is_object() && name != "not_ready";
        assert_eq!(why.is_some(), is_refusal, "{name}");
    }
    assert_eq!(cases.len(), 20);
}

/// What holds back a start that the storage refuses is the order in which the two are given.
#[test]
fn a_start_is_ordered_behind_the_word_about_it() {
    let (phone, _) = started();
    let at = |is: &dyn Fn(&Order<(), Page>) -> bool| phone.orders.iter().position(is);
    let starts = at(&|order| matches!(order, Order::TapOnce(tap) if call(tap).0 == START));
    let starts = starts.expect("it starts");
    keeps_the_run(&phone.orders[starts - 1], "under_way");
}

/// The same for each yes. Of several changes behind one write that fails, the storage holds back only the first.
#[test]
fn each_yes_is_ordered_behind_the_run() {
    let mut phone = Phone::new(vec![ready(1, "Oak"), ready(2, "Birch")]);
    let (number, statement, _) = phone.presses();
    phone.hears(Event::Signed(number, SignEnd::Signature(sign(&statement))));
    let is_tap = |at: &usize| matches!(phone.orders[*at], Order::TapOnce(_));
    let taps: Vec<usize> = (0..phone.orders.len()).filter(is_tap).collect();
    assert_eq!(taps.len(), 2);
    for at in taps {
        keeps_the_run(&phone.orders[at - 1], "not_sent");
    }
}

/// This order writes the run down, and in it Birch's start stands like this.
fn keeps_the_run(order: &Order<(), Page>, start: &str) {
    let Order::Keep {
        key,
        about: None,
        value: Some(value),
    } = order
    else {
        panic!("{order:?}");
    };
    assert_eq!(*key, Key::lasting("run"));
    let value: Value = serde_json::from_slice(value).expect("it's JSON");
    let run = value["run"].as_str().expect("the run is a text");
    let run: Value = serde_json::from_str(run).expect("it's JSON");
    let birch = computer(2, "", None).key;
    let mut all = run["computers"].as_array().expect("a list").iter();
    let its = all.find(|one| one["id"] == birch.as_str());
    assert_eq!(its.expect("it's in the run")["start"], start);
}

/// Two computers that have taken the yes, and the start of the first one.
fn started() -> (Phone, Number) {
    let mut phone = Phone::new(vec![ready(1, "Oak"), ready(2, "Birch")]);
    let (number, statement, _) = phone.presses();
    phone.hears(Event::Signed(number, SignEnd::Signature(sign(&statement))));
    let accepts: Vec<_> = phone.taps().iter().map(|tap| tap.number).collect();
    for (accept, at) in accepts.into_iter().zip([2, 1]) {
        let key = computer(at, "", None).key;
        let plan = plan(&key);
        let yes = json!({"plan_digest": plan, "issued_at_ms": "1798816500000", "by": DEVICE,
            "good_until_ms": 1_798_823_700_000_i64});
        phone.kept.push((key, yes));
        let reply = json!({"accepted": true, "plan_digest": plan, "good_until_ms": 1});
        let end = TapEnd::Done(reply.to_string().into_bytes());
        phone.hears(Event::Tapped(accept, end));
    }
    let starts = phone.taps().into_iter().filter(|tap| call(tap).0 == START);
    let [start] = starts.collect::<Vec<_>>()[..] else {
        panic!("one begins: {:?}", phone.orders);
    };
    let number = start.number;
    (phone, number)
}

/// The last look, when the connection takes the change.
#[test]
fn a_change_leaves_only_in_the_session_and_the_pairing_that_was_signed() {
    let with = |facts: &dyn Fn(&mut Facts)| {
        let mut phone = Phone::new(vec![ready(1, "Oak"), ready(2, "Birch")]);
        let (number, statement, _) = phone.presses();
        phone.hears(Event::Signed(number, SignEnd::Signature(sign(&statement))));
        let accept = phone.taps()[0].number;
        let mut new = Facts::clone(&phone.facts);
        facts(&mut new);
        phone.facts = Arc::new(new);
        phone.hears(Event::Facts);
        phone.feature.begin_dispatch(accept, phone.now)
    };
    let birch = |facts: &mut Facts, change: &dyn Fn(&mut Computer)| {
        let mut computers = facts.computers.to_vec();
        change(&mut computers[1]);
        facts.computers = computers.into();
    };
    assert_eq!(with(&|_| {}), Dispatch::Only(42));
    assert_eq!(with(&|facts| facts.in_front = false), Dispatch::Refuse);
    let another = |its: &mut Computer| its.pairing_id = Some("another".into());
    assert_eq!(with(&|facts| birch(facts, &another)), Dispatch::Refuse);
    let none = |its: &mut Computer| its.pairing_id = None;
    assert_eq!(with(&|facts| birch(facts, &none)), Dispatch::Refuse);
    let gone = |its: &mut Computer| its.session = None;
    assert_eq!(with(&|facts| birch(facts, &gone)), Dispatch::Refuse);

    let (mut phone, start) = started();
    assert_eq!(
        phone.feature.begin_dispatch(start, phone.now),
        Dispatch::Only(42)
    );
    let mut new = Facts::clone(&phone.facts);
    new.in_front = false;
    phone.facts = Arc::new(new);
    phone.hears(Event::Facts);
    assert_eq!(
        phone.feature.begin_dispatch(start, phone.now),
        Dispatch::Refuse
    );
    // Somebody else's number.
    assert_eq!(
        phone.feature.begin_dispatch(Number(9_999), phone.now),
        Dispatch::Refuse
    );
}

/// A signature of another key is none. The phone's key can have been replaced while Android was asking.
#[test]
fn a_signature_of_another_key_is_never_sent() {
    let mut phone = Phone::new(vec![ready(1, "Oak"), ready(2, "Birch")]);
    let (number, statement, _) = phone.presses();
    let another = SigningKey::from_slice(&[9; 32]).expect("a key");
    let signature: Signature = another.sign(&statement);
    let end = SignEnd::Signature(signature.to_der().as_bytes().to_vec());
    phone.hears(Event::Signed(number, end));
    assert!(phone.taps().is_empty());
    let sheet = phone.updates().sheet.as_ref().expect("it's still open");
    assert!(sheet.couldnt_sign);
    let public = another.verifying_key().to_encoded_point(false);
    assert!(PublicKey::new(public.as_bytes()).is_some());
}

/// Neither what is signed nor the signature gets into the storage or into a line for the record.
#[test]
fn what_is_signed_stays_in_the_memory() {
    let mut phone = Phone::new(vec![ready(1, "Oak"), ready(2, "Birch")]);
    let (number, statement, _) = phone.presses();
    let signature = sign(&statement);
    let forms = |bytes: &[u8]| {
        [
            URL_SAFE_NO_PAD.encode(bytes),
            format!("{bytes:?}").trim_matches(['[', ']']).to_owned(),
            String::from_utf8_lossy(bytes).into_owned(),
        ]
    };
    let secrets: Vec<String> = [forms(&statement), forms(&signature)].concat();
    let holds = |text: &str| secrets.iter().any(|secret| text.contains(secret.as_str()));
    assert!(!holds(&format!("{:?}", phone.feature)));
    phone.hears(Event::Signed(number, SignEnd::Signature(signature)));
    assert!(!holds(&format!("{:?} {:?}", phone.feature, phone.orders)));
    let (phone, _) = started();
    for order in &phone.orders {
        if let Order::Keep {
            value: Some(value), ..
        } = order
        {
            let value = String::from_utf8_lossy(value);
            assert!(!value.contains("ck-update-consent") && !value.contains("signature"));
            assert!(!holds(&value));
        }
    }
    assert!(!holds(&format!("{:?}", phone.feature)));
}

/// Nobody can be asked for a yes that wouldn't count, whatever else a computer offers.
#[test]
fn nothing_is_offered_without_what_is_signed_for_it() {
    let offers = |change: &dyn Fn(&mut Computer, &mut Facts)| {
        let mut birch = ready(2, "Birch");
        let mut facts = Facts {
            own_device: Some(DEVICE.into()),
            ..Facts::default()
        };
        change(&mut birch, &mut facts);
        let mut phone = Phone::new(vec![ready(1, "Oak"), birch]);
        let mut new = Facts::clone(&phone.facts);
        new.own_device = facts.own_device;
        phone.facts = Arc::new(new);
        phone.hears(Event::Facts);
        !matches!(phone.updates().for_all, UpdatesAll::Nothing)
    };
    assert!(offers(&|_, _| {}));
    assert!(!offers(&|its, _| its.pairing_id = None));
    assert!(!offers(
        &|its, _| its.signing = computer(2, "", None).signing
    ));
}
