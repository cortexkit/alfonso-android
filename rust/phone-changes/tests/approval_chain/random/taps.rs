//! The phone's second key, which asks nobody: how it's made and introduced, which computer has it, and what it may sign.
//!
//! In most of these worlds many of the permissions are everyday ones, so a tap can be enough for them. In the others each is about an address,
//! and for that it never is. There nobody may ever hear of a second key, whatever the computers say.

use std::collections::BTreeSet;

use phone_approval::{
    Answered, Event, Introduce, Introduced, Line, Millis, NoCheck, Page, SecondKey, SignByTap,
    SignEnd, SignId, SignedLine, State,
};
use serde_json::{Value, json};

use super::lasting::With;
use super::{COMPUTERS, CardKey, Ceremony, Way, World, place_of};
use crate::signed_support::Key;
use crate::support::{Random, SECOND};

/// So long the page waits for the computer after the finger.
const WAITS: Millis = 10 * SECOND;

#[derive(Debug)]
pub(super) struct Taps {
    pub is_everyday: bool,
    /// On each computer, whether a tap is enough there.
    switch: [bool; 2],
    /// The one that Android has, and whether the first key has introduced it.
    key: Option<(u8, bool)>,
    made: u8,
    /// Every second key that there ever was, by its fingerprint.
    all: BTreeSet<String>,
    /// The one that each computer has.
    known: [Option<u8>; 2],
    /// The cards whose computer hasn't taken a tap in this run of the app.
    refused: BTreeSet<CardKey>,
    /// Those for which the second key was asked to sign. If anything went wrong with that, the first one signs them.
    tried: BTreeSet<CardKey>,
}

impl Taps {
    pub fn new(lasts: bool, random: &mut Random) -> Self {
        let is_everyday = lasts && !random.one_in(4);
        let switch = [true, lasts && random.one_in(2)];
        // In half of these worlds an earlier finger has introduced it everywhere.
        let known = (is_everyday && random.one_in(2)).then_some(110);
        let fingerprint = |seed: u8| Key::new(seed).public().fingerprint().as_str().to_owned();
        Self {
            is_everyday,
            switch,
            key: known.map(|seed| (seed, true)),
            made: 0,
            all: known.map(fingerprint).into_iter().collect(),
            known: [known; 2],
            refused: BTreeSet::new(),
            tried: BTreeSet::new(),
        }
    }

    /// What each tick allows in this world.
    pub fn behind_ticks(&self) -> With {
        match self.is_everyday {
            true => With::Account("garden".to_owned()),
            false => With::Address("anna@example.com".to_owned()),
        }
    }
}

/// The code with which a computer hasn't taken an answer.
fn code_of(end: &Answered) -> Option<String> {
    match end {
        Answered::Answered(bytes, _) => {
            let reply: Value = serde_json::from_slice(bytes).expect("it's JSON");
            reply["result"]["code"].as_str().map(str::to_owned)
        }
        Answered::Refused { code, .. } => Some(code.clone()),
        _ => None,
    }
}

impl World {
    /// Whether the next permission behind an option is an everyday one.
    pub(super) fn asks_for_an_everyday_thing(&mut self) -> bool {
        self.taps.is_everyday && !self.random.one_in(4)
    }

    // ---- The computers ----

    /// Says of each permission in a card or a reply whether a tap is enough for it, as this computer's switch stands now. It says so of a
    /// card that asks for the check, too: the phone has to look at that by itself.
    pub(super) fn says_which_key(&self, computer: &str, card: &mut Value) {
        let word = match self.taps.switch[place_of(computer)] {
            true => "tap",
            false => "check",
        };
        for option in card["options"].as_array_mut().into_iter().flatten() {
            if let Some(grant) = option.get_mut("grant") {
                grant["signing"] = json!(word);
            }
        }
        for grant in card["grants"].as_array_mut().into_iter().flatten() {
            grant["signing"] = json!(word);
        }
    }

    /// The second key that an answer was signed with.
    pub(super) fn tapped_with(&self, params: &Value) -> Option<String> {
        let is_one = |signer: &Value| self.taps.all.contains(signer.as_str().unwrap_or_default());
        if let Some(list) = params.get("grantListSignature") {
            assert!(!is_one(&list["signer"]), "it never signs several things");
        }
        let signer = &params.get("grantSignatures")?[0]["signer"];
        is_one(signer).then(|| signer.as_str().expect("a text").to_owned())
    }

    /// Whether the computer takes a yes by this second key.
    pub(super) fn takes_a_tap(&self, computer: &str, signer: &str, asks: bool) -> bool {
        let place = place_of(computer);
        let known = self.taps.known[place].map(|seed| Key::new(seed).public());
        let is_known = known.is_some_and(|key| key.fingerprint().as_str() == signer);
        is_known && self.taps.switch[place] && !asks
    }

    /// Something happens that is about taps alone.
    pub(super) fn taps_change(&mut self) {
        match self.random.below(4) {
            0 | 1 => {
                // The person changes the switch on a computer.
                let place = self.random.below(2) as usize;
                self.changes_the_switch(place);
            }
            2 => {
                // The phone is locked.
                if let Some(ceremony) = &self.ceremony {
                    let event = Event::Signed(ceremony.prompt, SignEnd::Cancelled, self.now());
                    self.happens(event);
                }
            }
            _ => {
                self.is_in_back = !self.is_in_back;
                self.happens(Event::InFront(!self.is_in_back));
            }
        }
    }

    /// The person decides on a computer that a tap is enough there, or isn't any more. The cards that wait there are told again.
    pub(super) fn changes_the_switch(&mut self, place: usize) {
        self.taps.switch[place] = !self.taps.switch[place];
        let waits = self
            .truths
            .iter()
            .filter(|(key, truth)| key.0 == COMPUTERS[place] && truth.card["state"] == "pending");
        let waits: Vec<CardKey> = waits.map(|(key, _)| key.clone()).collect();
        for key in waits {
            self.tells(&key);
        }
    }

    // ---- The phone around the page ----

    /// A computer hears of the second key in each new session, if the first key has introduced it.
    pub(super) fn hears_of_the_second_key(&mut self, place: usize) {
        if let Some((seed, true)) = self.taps.key
            && (self.is_well || !self.random.one_in(4))
        {
            self.taps.known[place] = Some(seed);
        }
    }

    pub(super) fn first_key_is_gone(&mut self) {
        self.taps.key = None;
        self.taps.known = [None; 2];
    }

    pub(super) fn second_key_is_gone(&mut self) {
        self.taps.key = None;
    }

    pub(super) fn app_forgets_refused_taps(&mut self) {
        self.taps.refused.clear();
        self.taps.tried.clear();
    }

    /// Android makes a second key when one would be of use.
    pub(super) fn makes_a_second_key(&mut self) {
        let could = self.phone.approval.could_take_a_tap();
        assert!(
            self.taps.is_everyday || !could,
            "nothing is an everyday thing here"
        );
        if could && self.taps.key.is_none() && self.cannot.is_none() && !self.random.one_in(3) {
            self.taps.made += 1;
            let seed = 110 + self.taps.made % 100;
            let fingerprint = Key::new(seed).public().fingerprint().as_str().to_owned();
            self.taps.all.insert(fingerprint);
            self.taps.key = Some((seed, false));
        }
    }

    /// The finger has introduced it, and the page was told last that nobody has.
    pub(super) fn still_thinks_the_second_key_is_new(&self) -> bool {
        let told = self.told.as_ref().map(|told| &told.second);
        matches!(told, Some(SecondKey::New(_))) && matches!(self.taps.key, Some((_, true)))
    }

    pub(super) fn second_key(&self, place: usize) -> SecondKey {
        let key = |seed: u8| Key::new(seed).public();
        match self.taps.key {
            Some((seed, false)) => SecondKey::New(key(seed)),
            Some((seed, true)) if self.taps.known[place] == Some(seed) => {
                SecondKey::Known(key(seed))
            }
            _ => SecondKey::Not,
        }
    }

    /// What the finger has introduced gets to the computer, which takes it or not.
    pub(super) fn is_introduced_there(&mut self, id: SignId, place: usize, seed: u8) {
        let is_taken = self.sessions[place].is_some() && !self.is_lost(4);
        if is_taken {
            self.taps.known[place] = Some(seed);
        }
        self.tells_who_signs();
        let end = match is_taken {
            true => Introduced::Taken,
            false => Introduced::NotTaken,
        };
        self.happens(Event::Introduced(id, end));
    }

    /// An answer that was signed by the second key has an end.
    pub(super) fn notes_a_refused_tap(&mut self, key: CardKey, end: &Answered) {
        let codes = [
            "elicitation_presence_required",
            "elicitation_invalid_answer",
        ];
        if code_of(end).is_some_and(|code| codes.contains(&code.as_str())) {
            self.reached.insert("a tap refused");
            self.taps.refused.insert(key);
        }
    }

    // ---- The rules ----

    /// Whether these bytes are the statement with which the first key introduces the second one. It's written by hand here.
    pub(super) fn is_an_introduction(&self, bytes: &[u8]) -> bool {
        let says: Value = serde_json::from_slice(bytes).unwrap_or_default();
        if says["v"] != "ck-tap-key/v1" {
            return false;
        }
        let Some((seed, false)) = self.taps.key else {
            panic!("there's nothing to introduce\n{}", self.story())
        };
        let first = Key::new(self.key).public();
        let second = crate::signed_support::encode(&Key::new(seed).public().to_bytes());
        let expected = format!(
            r#"{{"approval_key_fingerprint":"{}","tap_public_key_b64url":{second},"v":"ck-tap-key/v1"}}"#,
            first.fingerprint().as_str()
        );
        assert_eq!(std::str::from_utf8(bytes), Ok(expected.as_str()));
        true
    }

    /// The finger was given for the introduction. Nothing has left yet.
    pub(super) fn introduces(&mut self, its: &Introduce, event: &Event) {
        assert!(matches!(event, Event::Signed(id, SignEnd::Signature(_), _) if *id == its.id));
        let now = self.now();
        let (Some(ceremony), Some((seed, false))) = (&mut self.ceremony, self.taps.key) else {
            panic!("nobody has given a finger for it");
        };
        assert!(ceremony.introduces && ceremony.is_right);
        assert_eq!(its.key, Key::new(seed).public());
        assert_eq!(its.statement, ceremony.bytes);
        assert!(Key::new(self.key).fits(&its.statement, &its.signature));
        ceremony.finger = Some(now);
        self.taps.key = Some((seed, true));
        self.reached.insert("a second key introduced");
        let place = place_of(&self.open.as_ref().expect("a page is open").0);
        if !self.is_lost(12) {
            self.sends(Way::Introduces(its.id, place, seed, self.run));
        }
    }

    /// The second key is asked to sign. It's one everyday permission that is on the screen, and the person has pressed for it.
    pub(super) fn signs_by_tap(&mut self, sign: &SignByTap, event: &Event, before: &Page) {
        let story = self.story();
        assert!(self.taps.is_everyday, "{story}");
        assert!(!self.is_in_back, "its card isn't on the screen\n{story}");
        let card = self.open.clone().expect("a page is open");
        assert!(!self.taps.refused.contains(&card), "in vain again\n{story}");
        self.taps.tried.insert(card);
        let Some((seed, true)) = self.taps.key else {
            panic!("nobody has introduced it\n{story}")
        };
        assert_eq!(sign.key, Key::new(seed).public());
        let (option, page, finger) = match event {
            Event::Tap(tap) => {
                self.judge_the_choice(tap, before);
                (tap.option.clone(), before.clone(), None)
            }
            Event::Introduced(_, Introduced::Taken) | Event::InFront(true) => {
                let ceremony = self.ceremony.take().expect("a finger was given");
                let finger = ceremony.finger.expect("it was given");
                assert!(self.now() < finger + WAITS, "it's too old\n{story}");
                let State::Signing { length } = &before.state else {
                    panic!("{:?}", before.state)
                };
                (length.clone(), ceremony.page, Some(finger))
            }
            other => panic!("{other:?} is no reason to sign\n{story}"),
        };
        let mut offers = before.options.iter();
        let offer = offers.find(|offer| offer.id == option).expect("offered");
        assert!(finger.is_some() || !offer.needs_check, "{story}");
        let says: Value = serde_json::from_slice(&sign.bytes).unwrap_or_default();
        let record = says["record_digest"].as_str().expect("it's one record");
        assert!(
            self.meant[record].is_everyday,
            "it needs the finger\n{story}"
        );
        self.judge_what_is_signed(&sign.bytes, &option, &page);

        let own = Key::new(seed);
        let (end, is_right) = match self.random.below(12) {
            _ if self.is_well => (SignEnd::Signature(own.sign(&sign.bytes)), true),
            0 => (SignEnd::NotPossible(NoCheck::Other), false),
            1 => (SignEnd::KeyGone, false),
            2 => (SignEnd::Signature(Key::new(99).sign(&sign.bytes)), false),
            _ => (SignEnd::Signature(own.sign(&sign.bytes)), true),
        };
        self.ceremony = Some(Ceremony {
            prompt: sign.id,
            is_right,
            bytes: sign.bytes.clone(),
            by: seed,
            finger,
            is_tapped: true,
            ..self.ceremony_for(sign.id, page)
        });
        if self.is_well || !self.random.one_in(12) {
            self.sends(Way::Signed(sign.id, end));
        }
    }

    /// A yes has ended before its answer. If a finger was given for it, there has to be a reason why another one is needed.
    pub(super) fn judge_the_end_of(&mut self, ceremony: &Ceremony, event: &Event) {
        let Some(finger) = ceremony.finger else {
            return;
        };
        self.reached.insert("a finger for nothing");
        let Some(page) = self.phone.approval.page() else {
            return;
        };
        if !matches!(page.state, State::Open { .. }) {
            return;
        }
        match &page.line {
            Some(Line::Signed(SignedLine::TapNotSetUp)) => {
                let is_told = matches!(
                    event,
                    Event::Introduced(_, Introduced::NotTaken)
                        | Event::Signed(_, SignEnd::NotPossible(_) | SignEnd::KeyGone, _)
                );
                let is_late = self.now() >= finger + WAITS;
                assert!(is_told || is_late, "{event:?}\n{}", self.story());
            }
            Some(
                Line::Signed(SignedLine::ChangedMeanwhile | SignedLine::WrongSignature)
                | Line::NothingApproved,
            ) => {}
            // Another card has been opened meanwhile.
            None if matches!(event, Event::Open(_)) => {}
            line => panic!("{line:?} after {event:?}\n{}", self.story()),
        }
    }

    /// Everything is told by now. So a tap is enough for a yes exactly where its computer would take one.
    pub(super) fn check_that_the_key_is_right(&self, page: &Page) {
        let key = self.open.as_ref().expect("a page is open");
        let Some(truth) = self.truths.get(key) else {
            return;
        };
        let card = &truth.card;
        let switch = self.taps.switch[place_of(&key.0)];
        for offer in page.options.iter().filter(|offer| offer.signs.is_some()) {
            let mut options = card["options"].as_array().expect("a list").iter();
            let own = options.find(|option| option["id"] == offer.id.as_str());
            let own = own.expect("it's on the card");
            let asks = card["requirePresence"] == true || own["require_presence"] == true;
            assert!(offer.needs_check || switch && !asks, "{}", self.story());
            let is_known = matches!(self.second_key(place_of(&key.0)), SecondKey::Known(_));
            let count = Self::count_of_everyday(offer, page);
            let is_enough = switch && !asks && is_known && count == Some(1);
            if is_enough && !self.taps.tried.contains(key) && offer.pale.is_none() {
                assert!(!offer.needs_check, "{}", self.story());
            }
        }
    }

    /// What the options say about the finger.
    pub(super) fn check_the_taps(&self, page: &Page) {
        let told = self.told.as_ref().map(|told| &told.second);
        for offer in &page.options {
            let is_signed = offer.signs.is_some();
            if is_signed && !offer.needs_check {
                assert!(self.taps.is_everyday && !offer.then_a_tap_is_enough);
                assert!(matches!(told, Some(SecondKey::Known(_))), "{told:?}");
            }
            if offer.then_a_tap_is_enough {
                assert!(self.taps.is_everyday && is_signed && offer.needs_check);
                assert!(matches!(told, Some(SecondKey::New(_))), "{told:?}");
            }
        }
    }
}
