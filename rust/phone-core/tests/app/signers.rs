//! What the person does with signed cards in the random worlds, and what has to be true of it.
//!
//! What a vault has granted is what a person has allowed, once. And when a page has said that nothing was allowed, that stays so
//! for ever: each signature that it was said of is dead, and a vault that would still take it ends the test.

use std::collections::BTreeMap;
use std::sync::Mutex;

use phone_core::phone_approval::phone_signed::Facts;
use phone_core::phone_approval::{AtVault, By, Ending, Line, NoYes, Page, SignedLine, State};
use phone_core::{Answer, Call, Millis, OnApproval, View};
use serde_json::Value;

use crate::agree::{any_time, anything};
use crate::doings::{any_manner, ends_well};
use crate::guards::{Sort, decode, digest, signed_text};
use crate::support::{MINUTE, SECOND, cases};
use crate::truth::{At, key_of};
use crate::world::World;

/// How long a signature may wait for its computer when only the card hears it.
const SENT_WITHIN: Millis = 10 * SECOND;

pub fn params_of(call: &Call) -> Value {
    serde_json::from_str(&call.params).expect("it's JSON")
}

/// What a vault says before it looks at anything.
const TROUBLES: [(&str, &str); 4] = [
    ("phone_access_off", "permanent"),
    ("store_error", "transient"),
    ("pairing_unavailable", "transient"),
    ("a_new_code", "permanent"),
];

impl World {
    /// Somebody asks for something that has to be signed. The vault can be that of any computer.
    pub fn asks_for_a_signature(&mut self) {
        let count = self.computers.len();
        let (at, vault) = (self.random.below(count), self.random.below(count));
        let sort = match self.random.below(10) {
            // The smallest and the largest that there can be, and what is in between.
            8 => Sort::Permissions(self.random.one_of(&[2, 2, 3, 6, 31, 32])),
            9 => Sort::Automation(1 + self.random.below(5), 1),
            0..3 => Sort::SavedKeys(1 + self.random.below(3)),
            3 => Sort::FleetKey,
            4 => Sort::Access,
            5 => Sort::Settings,
            6 => Sort::Automation(self.random.below(4), 1 + self.random.below(2)),
            _ => Sort::Automation(1 + self.random.below(6), 0),
        };
        let vault = match sort {
            // These name no other computer's vault.
            Sort::Access | Sort::Automation(1.., 1..) => at,
            _ => vault,
        };
        let id = self.files_a_card(at, vault, sort);
        let key = (at, id);
        if self.truth.cards[&key]
            .signed
            .as_ref()
            .is_some_and(|its| its.vault.is_some())
            && self.random.once_in(5)
        {
            self.truth.refuses_one_of(&key);
        }
        if self.random.once_in(2) {
            self.open_approval(key.0, &key.1);
        }
    }

    /// Something happens to what a computer or its vault knows of the phone.
    pub fn meddles_with_a_guard(&mut self) {
        let at = self.random.below(self.computers.len());
        let which = self.random.below(11);
        let trouble = self.random.one_of(&TROUBLES);
        let guard = self.truth.guards.at(at);
        match which {
            0 => guard.at_the_vault = None,
            1 => guard.trouble = Some(trouble),
            2 | 3 => guard.trouble = None,
            4 => guard.refuses_the_key = Some(("attestation_unavailable", None)),
            5 => guard.refuses_the_key = None,
            // It can't tell just now. Nobody hears of it.
            6 => guard.is_old = true,
            // It was updated, or can tell again. Nobody hears of that either.
            7..10 => {
                guard.is_old = false;
                guard.was_always_old = false;
            }
            _ => {
                // The computer takes its word about the app back, or gives it again. It says so in the next session.
                if self.entrance.proven.remove(&at).is_none() {
                    self.entrance.proven.insert(at, false);
                    guard.key = None;
                    guard.at_the_vault = None;
                }
                self.break_session(at, 0);
            }
        }
    }

    /// No computer refuses the phone or its approval key any more.
    pub fn the_guards_are_well(&mut self) {
        self.entrance.proven.clear();
        for guard in self.truth.guards.all.values_mut() {
            guard.trouble = None;
            guard.refuses_the_key = None;
            guard.is_old = false;
            guard.was_always_old = false;
        }
    }

    /// One thing that the person does on the page of a signed card.
    pub fn does_something_with_a_signed_card(&mut self) {
        if !self.screens.prompts.is_empty() {
            return match self.random.below(12) {
                0..6 => self.gives_the_finger(),
                6 => self.answers_a_prompt(Answer::Cancelled),
                7 => self.answers_a_prompt(Answer::Failed),
                8 => {
                    self.screens.approval_keys.clear();
                    self.answers_a_prompt(Answer::Gone);
                }
                9 => {
                    self.gives_the_finger();
                    self.lock();
                }
                10 => {
                    self.go_back();
                    let span = self.random.between(0, 3 * MINUTE);
                    self.run(span);
                    if !self.screens.prompts.is_empty() {
                        self.gives_the_finger();
                    }
                    self.go_front();
                }
                // Nobody answers it, and the card can change or end meanwhile.
                _ => {}
            };
        }
        match self.random.below(10) {
            0..6 => {
                let span = self.random.between(600, 900);
                self.run(span);
                self.taps_yes();
                self.run(span);
                if self.screens.prompts.is_empty() && self.person_is_on(View::Approval) {
                    self.taps_yes();
                }
            }
            6 => {
                let page = self.approval();
                let version = page.version;
                let things = page.signed.as_ref().map(|signed| &signed.things);
                let thing = things.and_then(|things| things.first().cloned());
                if let Some((id, is_on)) = thing.and_then(|it| Some((it.id?, it.is_on))) {
                    self.on_approval(OnApproval::Switch {
                        version,
                        thing: id,
                        on: !is_on,
                    });
                }
            }
            7 => {
                let page = self.approval();
                let version = page.version;
                let lengths = page.signed.as_ref().map(|signed| signed.lengths.clone());
                if let Some(last) = lengths.unwrap_or_default().last() {
                    let length = last.id.clone();
                    self.on_approval(OnApproval::Length { version, length });
                }
            }
            8 if self.random.once_in(3) => self.tap_option("decline"),
            8 => self.on_approval(OnApproval::LookAgain),
            _ => self.lock(),
        }
    }

    pub fn is_signed_yes(&self, at: At, call: &Call) -> bool {
        let params = params_of(call);
        let id = params["elicitationId"].as_str().expect("an id");
        // The card can be gone by now, for example with its Fonso, while the app still tells its computer of the yes. That the person
        // has signed for it stays true.
        let mut given = self.truth.guards.given.iter();
        let is_signed =
            given.any(|its| its.card == (at, id.to_owned())) || self.truth.filed(at, id).is_some();
        is_signed && params["choiceId"] != "decline"
    }

    /// What was signed for this call. `None` if it carries no signature.
    fn signed_by(&self, call: &Call) -> Option<Vec<u8>> {
        let params = params_of(call);
        if let Some(list) = params.get("grantListSignature") {
            let key = list["signer"].as_str().expect("a key");
            return Some(signed_text(&[], Some(&list["digests"]), key));
        }
        params.get("signature_b64url")?;
        let own = params.get("envelope_b64url").or(params.get("statement"));
        let own = decode(own.expect("what was signed"));
        let says: Value = serde_json::from_slice(&own).unwrap_or_default();
        let key = says["device_fingerprint"].as_str().unwrap_or_default();
        Some(signed_text(&own, params.get("digests"), key))
    }

    /// Something signed leaves the phone. It's what the person has signed, and nobody has locked the phone since.
    pub fn watch_a_signature(&mut self, at: At, call: &Call) {
        let params = params_of(call);
        let Some(text) = self.signed_by(call) else {
            let id = params["elicitationId"].as_str().expect("an id");
            let filed = self.truth.filed(at, id);
            if let Some(filed) = filed.filter(|filed| filed.vault.is_some()) {
                assert!(self.truth.guards.is_allowed(filed), "{id} isn't allowed");
            } else {
                let signed = self.truth.guards.given.iter();
                let mut signed = signed.filter(|its| its.card == (at, id.to_owned()));
                assert!(signed.any(|its| its.is_dead.is_none()), "{id} isn't signed");
            }
            return;
        };
        let guards = &self.truth.guards;
        let its = guards.given(&text);
        assert_eq!(its.is_dead, None, "{its:?} leaves with {}", call.operation);
        let is_first = !guards.out.contains(&text);
        if is_first && its.run == guards.run {
            let locked = self.person.locked_at.unwrap_or(Millis::MIN);
            assert!(locked < its.at, "the phone was locked since");
            if call.operation == "consent.answer" {
                assert!(self.now() <= its.at + SENT_WITHIN, "the finger is too old");
            }
        }
        self.truth.guards.out.insert(text);
    }

    /// Whether the person's last tap on the open card was a yes.
    fn is_about_a_yes(&self) -> bool {
        let Some(phone_core::OpenPage::Approval(key)) = &self.person.open else {
            return false;
        };
        let said_no = self.truth.guards.said_no.iter();
        let mut its = said_no
            .filter(|(at, id)| key_of(*at) == key.computer.as_str() && *id == key.id.to_string());
        its.next().is_none()
    }

    /// The page says that nothing came of the last signature. From now on that has to stay true.
    pub fn marks_what_is_dead(&mut self) {
        if !self.person_is_on(View::Approval) {
            return;
        }
        let Some((_, page)) = &self.screens.approval else {
            return;
        };
        let says_so = match &page.line {
            Some(Line::NotSent) => self.is_about_a_yes(),
            Some(Line::Signed(line)) => match line {
                SignedLine::VaultRefused(_) | SignedLine::VaultNotReached => true,
                SignedLine::VaultNotAllowed { granted, .. } => granted.is_empty(),
                _ => false,
            },
            _ => false,
        };
        if !says_so || !matches!(page.state, State::Open { .. }) {
            return;
        }
        let Some(phone_core::OpenPage::Approval(key)) = &self.person.open else {
            return;
        };
        let at = (0..self.computers.len()).find(|at| key_of(*at) == key.computer.as_str());
        let card = (at.expect("it's of this world"), key.id.to_string());
        let given = self.truth.guards.given.iter_mut();
        if let Some(last) = given.rev().find(|given| given.card == card) {
            let now = self.clock.time().steady;
            last.is_dead
                .get_or_insert_with(|| format!("{now}: {:?}", page.line));
        }
    }

    /// The page of a signed card says nothing that isn't so.
    pub fn check_a_signed_page(&self, page: &Page) {
        let Some(phone_core::OpenPage::Approval(key)) = &self.person.open else {
            return;
        };
        let at = (0..self.computers.len()).find(|at| key_of(*at) == key.computer.as_str());
        let at = at.expect("it's of this world");
        let Some(filed) = self.truth.filed(at, &page.id) else {
            return;
        };
        let granted = self.truth.guards.granted(filed);
        let is_recorded = |is_yes: bool| {
            let done = self.truth.asked.done.iter();
            let mut its = done.filter(|(its, operation, params)| {
                *its == at && *operation == "consent.answer" && params["elicitationId"] == *page.id
            });
            its.any(|(_, _, params)| (params["choiceId"] != "decline") == is_yes)
        };
        match &page.state {
            State::Settled(settled) if settled.by == By::ThisPhone => match &settled.how {
                Ending::Allowed(_) if filed.vault.is_some() => {
                    assert!(self.truth.guards.is_allowed(filed), "{page:?}");
                }
                Ending::Allowed(_) => assert!(is_recorded(true), "{page:?}"),
                Ending::Declined(_) => assert!(is_recorded(false), "{page:?}"),
                other => panic!("this phone can't have done {other:?}"),
            },
            State::AtTheVault(AtVault::Telling | AtVault::NotHeard) => {
                assert!(!granted.is_empty(), "nothing is allowed: {page:?}");
            }
            _ => {}
        }
        if let Some(Line::Signed(SignedLine::VaultNotAllowed { granted: its, .. })) = &page.line {
            let is_right = its.iter().all(|id| granted.contains(id));
            assert!(is_right, "{its:?} isn't {granted:?}");
        }
        let is_dead = self
            .truth
            .guards
            .given
            .iter()
            .filter(|given| given.is_dead.is_some() && given.card == (at, page.id.clone()));
        for given in is_dead {
            let granted = self.truth.guards.has_granted_by(&given.bytes);
            assert!(!granted, "it's allowed all the same: {page:?}");
        }
    }

    /// Everything that a vault has allowed is known at its card, as long as the card has waited, nobody was unpaired, and the card's
    /// computer hasn't refused to hear of it.
    pub fn check_that_the_cards_have_heard(&self) {
        let guards = &self.truth.guards;
        if self.started_over > 0 {
            return;
        }
        for ((at, id), card) in &self.truth.cards {
            let Some(filed) = &card.signed else {
                continue;
            };
            let Some(vault) = filed.vault else {
                continue;
            };
            let is_over = card.ends_at.is_some_and(|end| end <= self.real());
            let was_left = guards.left.contains(at) || guards.left.contains(&vault);
            let is_deaf = guards.deaf.contains(&(*at, id.clone()));
            if !is_over && !was_left && !is_deaf {
                assert!(
                    !guards.is_allowed(filed),
                    "{id} is allowed, and nobody told its card"
                );
            }
        }
    }
}

/// One thing that happens in a world of signed cards, most often one that the person does.
fn something_with_signatures(world: &mut World) {
    if world.is_stopped() || world.random.once_in(12) {
        return anything(world);
    }
    let at = world.random.below(world.computers.len());
    match world.random.below(20) {
        0 | 1 => world.asks_for_a_signature(),
        2 => world.meddles_with_a_guard(),
        3 => {
            let manner = any_manner(&mut world.random);
            world.manners.insert(at, manner);
        }
        4 | 5 => {
            world.manners.remove(&at);
        }
        6 => {
            // The app ends in the middle of whatever it has to do.
            let steps = world.random.below(12);
            world.half_settle(steps);
            world.end_core();
            world.go_front_unopened();
            world.open();
            let steps = world.random.below(8);
            world.half_settle(steps);
        }
        7 => {
            let known_after = world.random.between(0, 3 * SECOND);
            world.break_session(at, known_after);
        }
        8 => {
            // Somebody else decides, or takes it back.
            let how = world.random.below(3);
            let signed: Vec<_> = world.truth.cards.keys().cloned().collect();
            if !signed.is_empty() && world.random.once_in(3) {
                let key = signed[world.random.below(signed.len())].clone();
                let card = world.truth.cards.remove(&key).expect("it was just there");
                world.truth.asked.card_ends_elsewhere(key, card, how);
                world.tell_truth();
            }
        }
        9 | 10 => {
            let keys: Vec<_> = world.truth.cards.keys().cloned().collect();
            if !keys.is_empty() {
                let (at, id) = keys[world.random.below(keys.len())].clone();
                world.open_approval(at, &id);
            }
        }
        _ if world.person_is_on(View::Approval)
            && (world.approval().signed.is_some() || !world.screens.prompts.is_empty()) =>
        {
            world.does_something_with_a_signed_card();
        }
        _ => {}
    }
}

/// **What a vault has allowed is what the person has allowed, once, and no page says otherwise.** The rules are looked at after
/// every step: by the vaults, at everything that leaves the phone, and on the page.
#[test]
fn whatever_happens_to_a_signed_yes_it_counts_once_or_never_and_the_page_knows() {
    let seen = Mutex::new(BTreeMap::<String, u32>::new());
    cases("whatever_happens_to_a_signed_yes", 160, |case| {
        let count = 1 + (case % 2) as usize;
        let mut world = World::new(count, case);
        // In some worlds a computer hasn't been updated yet.
        if case % 3 == 0 {
            let guard = world.truth.guards.at(count - 1);
            guard.is_old = true;
            guard.was_always_old = true;
        }
        world.open();
        world.run(5 * SECOND);
        for _ in 0..4 {
            world.asks_for_a_signature();
        }
        for _ in 0..150 {
            something_with_signatures(&mut world);
            let span = any_time(&mut world.random).min(MINUTE);
            world.run(span);
            let mut seen = seen.lock().expect("nobody panics with it");
            if world.person_is_on(View::Approval) && world.has_a_core() {
                let page = world.approval();
                let word = |text: String| {
                    text.split(['{', '('])
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_owned()
                };
                let state = match &page.state {
                    State::AtTheVault(at) => format!("AtTheVault {at:?}"),
                    State::Settled(it) => format!("{} {:?}", word(format!("{:?}", it.how)), it.by),
                    state => word(format!("{state:?}")),
                };
                *seen.entry(state).or_insert(0) += 1;
                if page
                    .signed
                    .as_ref()
                    .is_some_and(|its| its.no_yes == Some(NoYes::ComputerTooOld))
                {
                    *seen.entry("ComputerTooOld".to_owned()).or_insert(0) += 1;
                }
                let all = page.signed.as_ref().and_then(|its| its.facts.as_deref());
                if let Some(Facts::Permissions(all)) = all {
                    let count = format!("{} permissions", all.len());
                    *seen.entry(count).or_insert(0) += 1;
                }
                if let Some(Line::Signed(line)) = &page.line {
                    *seen.entry(word(format!("{line:?}"))).or_insert(0) += 1;
                }
            }
        }
        ends_well(&mut world);
        let mut seen = seen.lock().expect("nobody panics with it");
        for (_, operation) in &world.truth.guards.calls {
            *seen.entry((*operation).to_owned()).or_insert(0) += 1;
        }
        for (_, operation, params) in &world.truth.asked.done {
            let is_list = params.get("grantListSignature").is_some();
            let what = match params.get("signature_b64url") {
                _ if is_list => "one signature for several things",
                Some(_) => "a signed yes for the card alone",
                None => operation,
            };
            *seen.entry(what.to_owned()).or_insert(0) += 1;
        }
    });
    let seen = seen.into_inner().expect("nobody panics with it");
    println!("{seen:#?}");
    if std::env::var_os("PHONE_CORE_CASE").is_some() {
        return;
    }
    // A world in which one of these never happened would prove nothing about it.
    for what in [
        "Signing",
        "AtTheVault Asking",
        "AtTheVault Unsure",
        "AtTheVault MayBeAllowed",
        "Allowed ThisPhone",
        "ChangedMeanwhile",
        "VaultNotAllowed",
        "VaultRefused",
        "ComputerTooOld",
        "2 permissions",
        "32 permissions",
        "one signature for several things",
        "a signed yes for the card alone",
        "callosum.consent_key_register",
        "secret.phone_keys_register",
        "secret.approve",
        "access.approve",
    ] {
        assert!(seen.contains_key(what), "{what} never happened");
    }
}

/// So that a digest in this file means the same as in the guards.
#[test]
fn a_list_of_the_toy_is_the_text_of_the_contract() {
    let one = digest(b"one");
    let two = digest(b"two");
    let mut digests = [one, two];
    digests.sort_unstable();
    let list = signed_text(b"", Some(&serde_json::json!(digests)), "ab");
    let expected = format!(
        r#"{{"digests":["{}","{}"],"kind":"signature-list/v1","signer":{{"fingerprint":"ab","key":"device"}}}}"#,
        digests[0], digests[1]
    );
    assert_eq!(String::from_utf8(list).expect("a text"), expected);
}
