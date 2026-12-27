//! Everything at once: two computers whose vaults ask, Android, the store, the network and an impatient person, all of them
//! unreliable, with an app that can end after every single step and a time of day that jumps.
//!
//! The world knows what each vault has really made, what was really written, and what this phone has really been given by a
//! passkey. After every event the rules of [`World::check`] are looked at, and every action is judged by itself. In the end
//! the world is well, and a new card has to lead to a saved file as if nothing had happened.

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

use phone_approval::{Millis, NoCheck, NotHere, Now, SignEnd};
use phone_recovery::{
    Action, Body, Call, End, Event, Found, Gave, Kept, LockedFile, Making, Page, PasskeyEnd,
    SaveEnd, SaveId, SendEnd, SendId, SignId, SigningHere, Signs, Stage, Touch, Which,
};
use serde_json::{Value, json};

use crate::secrets::{traces, traces_of_a_key};
use crate::support::{
    MINUTE, Passkey, REAL, Random, SECOND, Vault, attic, b64, card_of, key, public, request,
    served, signature, signs, studio, unb64,
};

/// A card as it really is.
struct Card {
    computer: usize,
    id: String,
    request: String,
    statement: String,
    state: &'static str,
    ends: Millis,
}

/// Something on its way to the phone or away from it.
enum Way {
    ToThePhone(Event),
    /// A call reaches its computer, and whether its answer comes back.
    ToTheComputer(SendId, Call, bool),
    /// The vault takes its card back.
    TakesBack(usize),
}

/// The page of Android that lies over the app.
#[derive(Clone, Debug, PartialEq)]
enum Over {
    Passkey(phone_recovery::PasskeyId),
    Sign(SignId),
    Save(SaveId),
}

struct World {
    making: Making,
    random: Random,
    /// The right time is `REAL` plus this. The phone's steady clock is the same.
    steady: Millis,
    /// How far the phone's time of day is off.
    off: Millis,
    vaults: [Vault; 2],
    cards: Vec<Card>,
    ways: Vec<(Millis, u64, Way)>,
    counter: u64,
    is_well: bool,
    /// Whether this phone may sign for each computer, and whether that one's clock is known.
    sessions: [bool; 2],
    knows_the_clock: [bool; 2],
    over: Option<Over>,
    store: BTreeMap<(String, String), Kept>,
    passkeys: Vec<Passkey>,

    /// What went out for each request.
    params: BTreeMap<String, String>,
    /// The requests for which a no may have arrived, as far as this run of the app can know it.
    declined: BTreeSet<String>,
    /// The requests that were signed and written down.
    signed: BTreeSet<String>,
    /// Which passkey has given its value for which input to this phone.
    given: BTreeSet<(Vec<u8>, Vec<u8>)>,
    /// The files that the vaults have really made, as they are.
    made: BTreeSet<Vec<u8>>,
    /// What each dialog writes, and what is really written.
    saving: BTreeMap<SaveId, Vec<u8>>,
    written: usize,
    /// No text may have one of these.
    secrets: Vec<String>,
    reached: BTreeSet<&'static str>,
    log: Vec<String>,
}

fn computer(place: usize) -> String {
    [studio(), attic()][place].clone()
}

impl World {
    fn new(case: u64) -> Self {
        let vaults = [Vault::new(&studio(), 0x42), Vault::new(&attic(), 0x43)];
        let secrets = vaults
            .iter()
            .flat_map(|vault| traces_of_a_key(&vault.recovery));
        let now = Now {
            steady: 0,
            real: REAL,
        };
        Self {
            making: Making::new(&[], now, now.real),
            random: Random::new(case),
            steady: 0,
            off: 0,
            secrets: secrets.collect(),
            vaults,
            cards: Vec::new(),
            ways: Vec::new(),
            counter: 0,
            is_well: false,
            sessions: [false; 2],
            knows_the_clock: [true; 2],
            over: None,
            store: BTreeMap::new(),
            passkeys: Vec::new(),
            params: BTreeMap::new(),
            declined: BTreeSet::new(),
            signed: BTreeSet::new(),
            given: BTreeSet::new(),
            made: BTreeSet::new(),
            saving: BTreeMap::new(),
            written: 0,
            reached: BTreeSet::new(),
            log: Vec::new(),
        }
    }

    fn now(&self) -> Now {
        Now {
            steady: self.steady,
            real: REAL + self.steady + self.off,
        }
    }

    fn count(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }

    fn fails(&mut self, one_in: u64) -> bool {
        !self.is_well && self.random.one_in(one_in)
    }

    fn sends(&mut self, way: Way) {
        let slow = self.fails(10);
        let most = if slow { 40_000 } else { 900 };
        let delay = 1 + Millis::try_from(self.random.below(most)).expect("small");
        let count = self.count();
        self.ways.push((self.steady + delay, count, way));
    }

    // The computers

    fn asks(&mut self, computer_: usize) {
        let number = self.count();
        let request = request(number);
        let statement = self.vaults[computer_].asks(&request, REAL + self.steady);
        self.cards.push(Card {
            computer: computer_,
            id: format!("el_{number}"),
            request,
            statement,
            state: "pending",
            ends: self.steady + 10 * MINUTE,
        });
    }

    fn card(&self, place: usize) -> phone_recovery::Served {
        let card = &self.cards[place];
        let json = card_of(&card.id, card.state, &card.statement);
        served(&computer(card.computer), &json)
    }

    fn ends(&mut self, place: usize, state: &'static str) {
        if self.cards[place].state == "pending" {
            self.cards[place].state = state;
            if !self.fails(4) {
                let served = self.card(place);
                self.sends(Way::ToThePhone(Event::Came(served)));
            }
        }
    }

    fn card_of_request(&self, request: &str) -> usize {
        let its = self.cards.iter().position(|card| card.request == request);
        its.expect("a card")
    }

    /// Takes a call as the contract says, and gives what comes back.
    fn takes(&mut self, call: &Call) -> SendEnd {
        let place = usize::from(call.computer == attic());
        let reply = if call.operation == "consent.answer" {
            let params: Value = serde_json::from_str(&call.params).expect("JSON");
            let is_it = |card: &Card| card.computer == place && params["elicitationId"] == *card.id;
            let card = self.cards.iter().position(is_it).expect("a card");
            match self.cards[card].state {
                "pending" => {
                    self.ends(card, "answered:decline");
                    self.reached.insert("a no has counted");
                    json!({"result": {"ok": true}})
                }
                state => {
                    let elicitation = card_of("", state, "");
                    json!({"result": {"ok": false, "code": "conflict", "elicitation": elicitation}})
                }
            }
        } else {
            let params: Value = serde_json::from_str(&call.params).expect("JSON");
            let envelope: Value =
                serde_json::from_slice(&unb64(&params["envelope_b64url"])).expect("JSON");
            let request = envelope["request_id"].as_str().expect("an id").to_owned();
            let card = self.card_of_request(&request);
            let is_known = self.vaults[place].knows.is_some();
            // The vault has forgotten a request that ended without it, and one whose answer is ten minutes old.
            let has_made = self.made_for(&request);
            let is_forgotten = match has_made {
                false => self.cards[card].state != "pending",
                true => self.steady >= self.cards[card].ends + 10 * MINUTE,
            };
            let strange = ["store_error", "pairing_unavailable", "request_in_progress"];
            let reply = if is_known && is_forgotten {
                crate::support::refusal("request_unknown")
            } else if self.fails(9) {
                let code = *self.random.of(&strange);
                crate::support::refusal(code)
            } else {
                self.vaults[place].seals(&call.params, REAL + self.steady)
            };
            if let Some(file) = reply["result"]["file_b64url"].as_str() {
                if self.made.insert(unb64(&file.into())) {
                    self.sends(Way::TakesBack(card));
                } else {
                    self.reached.insert("the same file came again");
                }
            }
            let mut reply = reply;
            if reply["result"]["file_b64url"].is_string() && self.fails(12) {
                let mut bytes = unb64(&reply["result"]["file_b64url"]);
                let place = usize::try_from(self.random.below(bytes.len() as u64)).expect("small");
                bytes[place] ^= 0x10;
                reply["result"]["file_b64url"] = b64(&bytes).into();
                self.reached.insert("a changed file came");
            }
            reply
        };
        SendEnd::Replied(Body(reply.to_string().into_bytes()))
    }

    fn made_for(&self, request: &str) -> bool {
        self.vaults.iter().any(|vault| {
            let its = vault.requests.get(request);
            its.is_some_and(|its| its.is_taken())
        })
    }

    // Android

    fn is_over_the_app(&mut self, over: Over) {
        assert_eq!(self.over, None, "one page of Android's at a time");
        self.over = Some(over);
    }

    fn answers_for_a_passkey(&mut self, ask: &phone_recovery::AskPasskey) -> PasskeyEnd {
        if self.fails(7) {
            return PasskeyEnd::Cancelled;
        }
        if self.fails(20) {
            return PasskeyEnd::Failed;
        }
        let found = match &ask.which {
            Which::AnyHere => match self.passkeys.is_empty() || self.fails(3) {
                true => None,
                false => Some(self.random.of(&self.passkeys).clone()),
            },
            Which::This { credential, .. } => self
                .passkeys
                .iter()
                .find(|its| its.id == *credential)
                .cloned(),
            Which::New { .. } => {
                let number = self.count();
                let mut new = Passkey::new(1);
                new.id = number.to_be_bytes().to_vec();
                new.locks = !self.fails(5);
                self.passkeys.push(new.clone());
                self.reached.insert("a passkey was made");
                if self.random.one_in(2) {
                    // It only says that it can, or not even that.
                    return PasskeyEnd::Passkey {
                        credential: new.id,
                        gave: Gave::Nothing,
                    };
                }
                Some(new)
            }
        };
        let Some(passkey) = found else {
            return PasskeyEnd::NoneThere;
        };
        if passkey.locks {
            self.given.insert((passkey.id.clone(), ask.input.to_vec()));
            self.secrets.extend(traces(&passkey.value(&ask.input)));
        }
        passkey.gives(&ask.input)
    }

    // The phone

    /// One event, all that follows from it, and perhaps the end of the app in the middle of that.
    fn happens(&mut self, event: Event) {
        let mut events = vec![event];
        while let Some(event) = events.pop() {
            self.log.push(format!("{} {event:?}", self.steady));
            let page = self.making.page();
            let actions = self.making.handle(event, self.now());
            for action in actions {
                self.log.push(format!("{}     {action:?}", self.steady));
                if self.fails(250) {
                    self.reached.insert("the app ended between two actions");
                    return self.starts_again();
                }
                if let Some(next) = self.does(action, page.as_ref()) {
                    events.push(next);
                }
            }
            self.check();
        }
    }

    fn does(&mut self, action: Action, _page: Option<&Page>) -> Option<Event> {
        match action {
            Action::AskPasskey(ask) => {
                self.is_over_the_app(Over::Passkey(ask.id));
                let end = self.answers_for_a_passkey(&ask);
                self.sends(Way::ToThePhone(Event::Passkey(ask.id, end)));
            }
            Action::EndPasskey(id) => {
                assert_eq!(self.over.take(), Some(Over::Passkey(id)));
                self.reached.insert("a page for a passkey was closed");
            }
            Action::Sign(sign) => {
                self.is_over_the_app(Over::Sign(sign.id));
                let envelope: Value = serde_json::from_slice(&sign.bytes).expect("JSON");
                let request = envelope["request_id"].as_str().expect("an id");
                assert!(!self.signed.contains(request), "a second approval");
                assert!(!self.declined.contains(request), "an approval after a no");
                let card = &self.cards[self.card_of_request(request)];
                assert_eq!(sign.computer, computer(card.computer));
                assert_eq!(sign.facts.key, self.vaults[card.computer].key_id());
                let end = match self.fails(5) {
                    true => SignEnd::Cancelled,
                    false if self.fails(20) => SignEnd::NotPossible(NoCheck::Other),
                    false => SignEnd::Signature(signature(&key(7), &sign.bytes)),
                };
                self.sends(Way::ToThePhone(Event::Signed(sign.id, end)));
            }
            Action::EndSign(id) => {
                assert_eq!(self.over.take(), Some(Over::Sign(id)));
                self.reached.insert("a check was closed");
            }
            Action::Keep(id, kept) => {
                let is_written = !self.fails(12);
                if is_written {
                    self.signed.insert(kept.request.clone());
                    self.store
                        .insert((kept.computer.clone(), kept.request.clone()), kept);
                }
                return Some(Event::Stored(id, is_written));
            }
            Action::Forget {
                computer: its,
                request,
            } => {
                let card = &self.cards[self.card_of_request(&request)];
                assert!(self.steady >= card.ends, "it can still be answered");
                self.store.remove(&(its, request));
            }
            Action::Register(its) => {
                self.reached.insert("the key was registered again");
                let place = usize::from(its == attic());
                let is_done = !self.fails(4);
                if is_done {
                    self.vaults[place].knows = Some(public(&key(7)));
                }
                self.sends(Way::ToThePhone(Event::Registered(its, is_done)));
            }
            Action::Send { id, call, until } => {
                self.judge(&call, until);
                let place = usize::from(call.computer == attic());
                if !self.sessions[place] || self.fails(8) {
                    self.sends(Way::ToThePhone(Event::Sent(id, SendEnd::NotSent)));
                    return None;
                }
                if call.operation == "consent.answer" {
                    let params: Value = serde_json::from_str(&call.params).expect("JSON");
                    let is_it = |card: &&Card| {
                        card.computer == place && params["elicitationId"] == *card.id
                    };
                    let card = self.cards.iter().find(is_it).expect("a card");
                    self.declined.insert(card.request.clone());
                }
                if self.fails(8) {
                    self.reached.insert("a call was lost on its way");
                    self.sends(Way::ToThePhone(Event::Sent(id, SendEnd::NotKnown)));
                } else {
                    let comes_back = !self.fails(5);
                    self.sends(Way::ToTheComputer(id, call, comes_back));
                }
            }
            Action::Save { id, name, file } => {
                self.is_over_the_app(Over::Save(id));
                assert!(name.starts_with("cortexkit-recovery-") && name.ends_with(".ckrec"));
                self.judge_the_file(&file);
                self.saving.insert(id, file.bytes().to_vec());
                let end = match self.random.below(4) {
                    0 if !self.is_well => SaveEnd::Closed,
                    1 if !self.is_well => SaveEnd::Failed,
                    _ => SaveEnd::Written,
                };
                self.sends(Way::ToThePhone(Event::Saved(id, end)));
            }
        }
        None
    }

    fn judge(&mut self, call: &Call, until: Millis) {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        assert!(until <= self.steady + 20 * SECOND);
        if call.operation == "consent.answer" {
            assert_eq!(params["choiceId"], "decline");
            let is_it = |card: &&Card| {
                computer(card.computer) == call.computer && params["elicitationId"] == *card.id
            };
            let card = self.cards.iter().find(is_it).expect("a card");
            let request = card.request.clone();
            // A no after a request that may have arrived would say two things.
            let may_have_arrived = self.params.contains_key(&request) && self.made_for(&request);
            assert!(!may_have_arrived, "a no after a yes that has arrived");
            return;
        }
        let envelope: Value =
            serde_json::from_slice(&unb64(&params["envelope_b64url"])).expect("JSON");
        let request = envelope["request_id"].as_str().expect("an id").to_owned();
        // What leaves is written down, and it's always the same.
        let line = self.store.get(&(call.computer.clone(), request.clone()));
        let line = line.expect("it was written down before");
        let kept: Value = serde_json::from_str(&line.content).expect("JSON");
        assert_eq!(kept["params"], call.params, "exactly this");
        assert!(!self.declined.contains(&request), "a yes after a no");
        let card = &self.cards[self.card_of_request(&request)];
        let place = card.computer;
        if self.knows_the_clock[place] && self.sessions[place] {
            assert!(self.steady < card.ends + 10 * MINUTE, "it's too late");
        }
        let old = self.params.insert(request, call.params.clone());
        if let Some(old) = old {
            self.reached.insert("the same request went again");
            assert_eq!(old, call.params, "exactly the same bytes");
        }
    }

    /// Only a file that a vault has really made, and that this phone could open with what a passkey has given it.
    fn judge_the_file(&mut self, file: &LockedFile) {
        assert!(
            self.made.contains(file.bytes()),
            "a file that nobody has made"
        );
        let read = cortexkit_recovery_file::PasskeyFile::from_bytes(file.bytes().to_vec());
        let read = read.expect("a file");
        let gave = (read.credential_id().to_vec(), read.prf_input().to_vec());
        assert!(
            self.given.contains(&gave),
            "this phone can't have opened it"
        );
    }

    fn check(&mut self) {
        let page = self.making.page();
        if let Some(page) = &page {
            match &page.stage {
                Stage::Saved { .. } => {
                    assert!(self.written > 0, "nothing was written");
                    self.reached.insert("a file was saved");
                }
                Stage::CannotLock => {
                    self.reached.insert("a passkey couldn't lock");
                }
                Stage::Over(End::WrongFile) => {
                    self.reached.insert("a changed file was refused");
                }
                Stage::Over(End::Withdrawn) => {
                    self.reached.insert("a card was withdrawn");
                }
                Stage::Over(End::AnsweredElsewhere) => {
                    self.reached.insert("another device was faster");
                }
                Stage::Over(End::NoAnswer) => {
                    self.reached.insert("no answer came in time");
                }
                Stage::Over(End::WasApproved) => {
                    self.reached
                        .insert("an approved card was opened after a restart");
                }
                _ => {}
            }
            if page.passkey_is_left {
                assert!(!page.may_exist, "it can't say both");
                self.reached.insert("a passkey was left");
            }
        }
        // What was asked of Android and what the page says belong together.
        let is_covered = page.as_ref().is_some_and(|page| {
            matches!(
                page.stage,
                Stage::Passkey | Stage::Approval | Stage::Saving { .. }
            )
        });
        assert!(
            !is_covered || self.over.is_some(),
            "the page waits for nothing"
        );
        let mut texts = vec![
            format!("{page:?}"),
            format!("{:?}", self.making.unfinished()),
        ];
        texts.extend(self.store.values().map(|kept| kept.content.clone()));
        texts.extend(self.log[self.log.len().saturating_sub(8)..].iter().cloned());
        for text in texts {
            let found = self.secrets.iter().find(|secret| text.contains(*secret));
            assert!(found.is_none(), "a secret in {text}");
        }
    }

    fn starts_again(&mut self) {
        self.log
            .push(format!("{} the app starts again", self.steady));
        self.reached.insert("the app was started again");
        self.over = None;
        self.declined.clear();
        self.ways
            .retain(|(_, _, way)| !matches!(way, Way::ToThePhone(_)));
        // What a computer still answers finds nobody.
        for (_, _, way) in &mut self.ways {
            if let Way::ToTheComputer(_, _, comes_back) = way {
                *comes_back = false;
            }
        }
        if self.fails(3) {
            self.jumps();
        }
        let kept: Vec<Found> = self.store.values().cloned().map(Into::into).collect();
        self.making = Making::new(&kept, self.now(), REAL + self.steady);
        self.sessions = [false; 2];
    }

    fn jumps(&mut self) {
        let offs = [
            0,
            0,
            3 * MINUTE,
            -3 * MINUTE,
            90 * MINUTE,
            -90 * MINUTE,
            -2_000 * MINUTE,
            2_000 * MINUTE,
        ];
        self.off = *self.random.of(&offs);
        self.reached.insert("the time of day jumped");
    }

    fn session(&mut self, place: usize, is_there: bool) {
        self.sessions[place] = is_there;
        if is_there {
            self.knows_the_clock[place] = !self.fails(4);
        }
        let clock = self.knows_the_clock[place].then_some(REAL);
        let signs = match is_there {
            true => signs(&key(7), clock),
            false => Signs {
                here: SigningHere::Not(NotHere::VaultIsAway),
                clock,
            },
        };
        self.happens(Event::Signs(computer(place), signs));
        // The app may have ended by now.
        if is_there && self.sessions[place] {
            self.happens(Event::Connected(computer(place)));
        }
    }

    // The person

    fn person(&mut self) {
        if self.over.is_some() {
            // Android's page lies over the app. Only an alert can still bring another card.
            if self.random.one_in(6) {
                self.opens_a_card();
            }
            return;
        }
        let Some(page) = self.making.page() else {
            let unfinished = self.making.unfinished();
            if !unfinished.is_empty() && !self.random.one_in(3) {
                let its = self.random.of(&unfinished).clone();
                self.reached.insert("somebody went on");
                return self.happens(Event::GoOn {
                    computer: its.computer,
                    card: its.card,
                });
            }
            return self.opens_a_card();
        };
        if self.random.one_in(15) {
            return self.opens_a_card();
        }
        let touches = [
            Touch::Make,
            Touch::Make,
            Touch::Make,
            Touch::AnotherManager,
            Touch::TryAgain,
            Touch::TryAgain,
            Touch::Save,
            Touch::Save,
            Touch::Stay,
            Touch::Leave,
            Touch::Close,
            Touch::Decline,
        ];
        let touch = *self.random.of(&touches);
        if touch == Touch::Decline && !self.random.one_in(4) {
            return;
        }
        self.happens(Event::Tap(page.id, touch));
    }

    fn opens_a_card(&mut self) {
        if self.cards.is_empty() {
            return;
        }
        // Mostly one of the newest.
        let newest = self.cards.len() as u64;
        let back = self.random.below(newest.min(3));
        let place = usize::try_from(newest - 1 - back).expect("small");
        let served = self.card(place);
        self.happens(Event::Open(served));
    }

    // The time

    fn passes(&mut self, span: Millis) {
        let until = self.steady + span;
        for _ in 0..100_000 {
            let next = self.ways.iter().map(|(at, ..)| *at).min();
            let ends = (self.cards.iter())
                .filter(|card| card.state == "pending")
                .map(|card| card.ends)
                .min();
            let wake = self.making.wake_at();
            let at = [next, ends, wake].into_iter().flatten().min();
            let at = at.filter(|at| *at <= until).unwrap_or(until);
            self.steady = self.steady.max(at);
            let over = |card: &Card| card.state == "pending" && card.ends <= self.steady;
            if let Some(place) = self.cards.iter().position(over) {
                self.ends(place, "expired");
            } else if let Some(way) = self.arrives() {
                self.goes(way);
            } else if self
                .making
                .wake_at()
                .is_some_and(|wake| wake <= self.steady)
            {
                self.happens(Event::Tick);
            } else if self.steady == until {
                return;
            }
        }
        panic!("it wants to be woken without an end");
    }

    fn arrives(&mut self) -> Option<Way> {
        let due = self.ways.iter().enumerate();
        let first = due
            .filter(|(_, (at, ..))| *at <= self.steady)
            .min_by_key(|(_, (at, count, _))| (*at, *count))?;
        let place = first.0;
        Some(self.ways.remove(place).2)
    }

    fn goes(&mut self, way: Way) {
        match way {
            Way::ToThePhone(event) => {
                match &event {
                    Event::Passkey(id, _) if self.over == Some(Over::Passkey(*id)) => {
                        self.over = None;
                    }
                    Event::Signed(id, _) if self.over == Some(Over::Sign(*id)) => self.over = None,
                    Event::Saved(id, end) => {
                        self.over = None;
                        if *end == SaveEnd::Written {
                            self.written += 1;
                        }
                        assert!(self.saving.contains_key(id));
                    }
                    _ => {}
                }
                self.happens(event);
            }
            Way::ToTheComputer(id, call, comes_back) => {
                let end = self.takes(&call);
                let end = if comes_back { end } else { SendEnd::NotKnown };
                if !comes_back {
                    self.reached.insert("an answer was lost");
                }
                self.sends(Way::ToThePhone(Event::Sent(id, end)));
            }
            Way::TakesBack(card) => {
                self.ends(card, "withdrawn");
            }
        }
    }

    fn lives(&mut self) {
        match self.random.below(30) {
            0 | 1 => {
                let place = usize::from(self.random.one_in(2));
                self.asks(place);
            }
            2 => self.starts_again(),
            3 | 4 => {
                let place = usize::from(self.random.one_in(2));
                let is_there = !self.sessions[place];
                self.session(place, is_there);
            }
            5 => {
                let pending = (self.cards.iter()).position(|card| card.state == "pending");
                if let Some(place) = pending
                    && !self.made_for(&self.cards[place].request.clone())
                {
                    let states = ["withdrawn", "answered:allow", "answered:decline"];
                    let state = *self.random.of(&states);
                    self.ends(place, state);
                }
            }
            6 => {
                let place = usize::from(self.random.one_in(2));
                self.vaults[place].knows = None;
            }
            7 if self.random.one_in(4) => self.jumps(),
            _ => {
                for place in 0..2 {
                    if !self.sessions[place] && self.random.one_in(3) {
                        self.session(place, true);
                    }
                }
                self.person();
            }
        }
        let spans = [10, 300, 800, 800, 800, 2_500, 9_000, 100_000];
        let span = *self.random.of(&spans);
        self.passes(span);
    }

    /// Everything works again. A new card of each computer leads to a saved file, and after that nothing is left.
    fn gets_well(&mut self) {
        self.is_well = true;
        self.off = 0;
        self.passes(2 * MINUTE);
        for place in 0..2 {
            self.vaults[place].knows = Some(public(&key(7)));
            self.session(place, true);
        }
        self.passes(MINUTE);
        // Android's own pages have all come to an end by now.
        assert_eq!(self.over, None);
        // A passkey that can't lock isn't found any more.
        self.passkeys.retain(|its| its.locks);
        self.closes();
        for place in 0..2 {
            self.asks(place);
            let card = self.card(self.cards.len() - 1);
            self.happens(Event::Open(card));
            let written = self.written;
            for touch in [Touch::Make, Touch::Save] {
                self.passes(SECOND);
                let page = self.making.page().expect("the page");
                self.happens(Event::Tap(page.id, touch));
                self.passes(10 * SECOND);
            }
            let stage = self.making.page().map(|page| page.stage);
            assert!(matches!(stage, Some(Stage::Saved { .. })), "{stage:?}");
            assert_eq!(self.written, written + 1);
            self.closes();
        }
        // What was never saved goes after a day.
        self.passes(25 * 60 * MINUTE);
        assert!(self.making.unfinished().is_empty());
        assert!(self.store.is_empty(), "nothing stays forever");
        assert_eq!(self.making.wake_at(), None);
    }

    fn closes(&mut self) {
        // Something that comes in between can make the wait for new buttons begin again, and then a touch doesn't count.
        for touch in [Touch::Stay, Touch::Close, Touch::Leave].repeat(3) {
            self.passes(SECOND);
            if let Some(page) = self.making.page() {
                self.happens(Event::Tap(page.id, touch));
            }
        }
        assert!(self.making.page().is_none());
    }
}

fn lives(case: u64) -> BTreeSet<&'static str> {
    let mut world = World::new(case);
    let result = catch_unwind(AssertUnwindSafe(|| {
        for place in 0..2 {
            world.session(place, true);
        }
        for _ in 0..150 {
            world.lives();
        }
        world.gets_well();
    }));
    if let Err(panic) = result {
        let from = world.log.len().saturating_sub(120);
        for line in &world.log[from..] {
            eprintln!("{}", line.chars().take(200).collect::<String>());
        }
        eprintln!(
            "repeat this case: PHONE_RECOVERY_CASE={case} cargo test -p phone-recovery a_random_world"
        );
        resume_unwind(panic);
    }
    world.reached
}

/// `PHONE_RECOVERY_CASES` asks for another number of worlds, for a longer search than fits into every test run.
#[test]
fn a_random_world() {
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_RECOVERY_CASE") {
        lives(only);
        return;
    }
    let count = number("PHONE_RECOVERY_CASES").unwrap_or(300);
    const THREADS: u64 = 4;
    let reached: BTreeSet<&str> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..THREADS)
            .map(|first| {
                scope.spawn(move || {
                    let cases = (first..count).step_by(THREADS as usize);
                    cases.flat_map(lives).collect::<BTreeSet<_>>()
                })
            })
            .collect();
        let joined = threads.into_iter().map(|thread| thread.join());
        joined
            .flat_map(|reached| reached.unwrap_or_else(|panic| resume_unwind(panic)))
            .collect()
    });
    // A world in which one of these never happens proves nothing about it.
    for thing in [
        "a no has counted",
        "the same file came again",
        "a changed file came",
        "a changed file was refused",
        "a passkey was made",
        "the app ended between two actions",
        "a page for a passkey was closed",
        "a check was closed",
        "the key was registered again",
        "a call was lost on its way",
        "an answer was lost",
        "the same request went again",
        "a file was saved",
        "a passkey couldn't lock",
        "a card was withdrawn",
        "another device was faster",
        "no answer came in time",
        "an approved card was opened after a restart",
        "a passkey was left",
        "the app was started again",
        "the time of day jumped",
        "somebody went on",
    ] {
        assert!(reached.contains(thing), "it never happened: {thing}");
    }
}
