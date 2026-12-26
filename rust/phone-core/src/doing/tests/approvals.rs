//! The page of an approval, and the check of the person.

use phone_approval::{By, Checked, Line, State};

use super::*;
use crate::driver::{NotRun, UnknownCause};

fn card(needs_check: bool) -> Value {
    json!({
        "elicitationId": "el-1", "kind": "consent", "state": "pending", "title": "Allow it",
        "prompt": "May I?", "createdAtMs": 1_799_999_000_000_i64, "requirePresence": needs_check,
        "requesterLabel": "reserved:example", "requesterName": "Garden Helper",
        "subject": {"agentId": "ada", "headAgentId": "ada"},
        "options": [
            {"id": "allow", "label": "Allow once", "effect": "grant"},
            {"id": "deny", "label": "Not now", "effect": "decline"},
        ],
    })
}

fn ended(choice: &str, device: &str) -> Value {
    let mut card = card(false);
    card["state"] = "answered".into();
    card["answeredChoiceId"] = choice.into();
    card["answeredAtMs"] = 1_800_000_000_000_i64.into();
    card["answeredDevice"] = device.into();
    card
}

fn allowed() -> ChangeEnd {
    ran(&json!({"ok": true, "alreadyAnswered": false, "elicitation": ended("allow", "own")}))
}

/// The page of the card, open and ready to be tapped.
fn on_a_card(needs_check: bool) -> (Bench, PageNumber) {
    let mut bench = Bench::new();
    bench.lists_cards(&[card(needs_check)]);
    let number = bench.opens_card("el-1");
    while !bench.looks.is_empty() {
        bench.look_ends(Some(&card(needs_check)));
    }
    bench.waits(SECOND);
    bench.said();
    (bench, number)
}

fn checks(bench: &mut Bench, checked: Checked) {
    bench.does(|doing, now| doing.checked(checked, now.steady, now));
}

fn is_ours(bench: &Bench) -> bool {
    matches!(bench.card_page().state, State::Settled(settled) if settled.by == By::ThisPhone)
}

#[test]
fn a_yes_leaves_after_its_line_and_ends_on_the_page() {
    let (mut bench, number) = on_a_card(false);
    bench.stores = false;
    bench.taps_option(number, "allow");
    assert_eq!(bench.said(), ["line consent.answer"]);
    bench.storage_says(&Ok(()));
    assert_eq!(bench.said(), ["change consent.answer"]);
    let (_, _, params) = &bench.changes[0];
    assert_eq!(params["choiceId"], "allow");
    let features = json!(phone_approval::CLIENT_FEATURES);
    assert_eq!(params["clientFeatures"], features);
    bench.stores = true;
    bench.change_ends(allowed());
    assert!(is_ours(&bench));
    assert!(bench.said().contains(&"settled el-1@0".into()));
}

#[test]
fn without_its_line_no_answer_leaves() {
    let (mut bench, number) = on_a_card(false);
    bench.stores = false;
    bench.taps_option(number, "allow");
    bench.storage_says(&Err(phone_store::Error::Full));
    assert!(bench.changes.is_empty());
    assert_eq!(bench.card_page().line, Some(Line::NotSent));
}

/// After nobody knows, the card itself is read. The answer never goes a second time.
#[test]
fn a_yes_whose_end_nobody_knows_is_looked_for_and_not_repeated() {
    let (mut bench, number) = on_a_card(false);
    bench.taps_option(number, "allow");
    bench.said();
    bench.change_ends(ChangeEnd::Unknown(UnknownCause::ConnectionEnded));
    assert_eq!(bench.card_page().state, State::Unsure);
    assert!(bench.said().contains(&"look consent.get".into()));
    bench.look_ends(Some(&ended("allow", "own")));
    assert!(is_ours(&bench));
    bench.waits(300 * SECOND);
    assert!(bench.changes.is_empty());
}

#[test]
fn only_a_verified_check_lets_a_yes_out() {
    for checked in [Checked::Cancelled, Checked::Verified] {
        let (mut bench, number) = on_a_card(true);
        bench.taps_option(number, "allow");
        assert_eq!(bench.said(), ["check the person"]);
        assert!(bench.doing.is_checking());
        checks(&mut bench, checked);
        assert!(!bench.doing.is_checking());
        assert_eq!(
            bench.changes.len(),
            usize::from(checked == Checked::Verified)
        );
        // A second answer of Android changes nothing.
        checks(&mut bench, Checked::Verified);
        assert_eq!(
            bench.changes.len(),
            usize::from(checked == Checked::Verified)
        );
    }
    // A no needs none.
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "deny");
    assert!(bench.said().contains(&"change consent.answer".into()));
}

#[test]
fn a_page_that_is_closed_takes_its_check_back() {
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "allow");
    bench.said();
    bench.does(Doing::closes);
    assert_eq!(bench.said(), ["take the check back"]);
    checks(&mut bench, Checked::Verified);
    assert!(bench.changes.is_empty());
}

/// Ten seconds after the check nothing begins any more, and a phone that was locked in between ends it at once. Both also
/// while the answer waits for a session.
#[test]
fn a_yes_behind_a_check_leaves_soon_or_never() {
    // No session comes.
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "allow");
    bench.hear(Fact::SessionDown(1));
    checks(&mut bench, Checked::Verified);
    bench.waits(11 * SECOND);
    assert_eq!(bench.card_page().line, Some(Line::NotSent));
    bench.hear(Fact::SessionUp(1));
    bench.waits(60 * SECOND);
    assert!(bench.changes.is_empty(), "it's too late");

    // It comes in time.
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "allow");
    bench.hear(Fact::SessionDown(1));
    checks(&mut bench, Checked::Verified);
    bench.waits(5 * SECOND);
    bench.hear(Fact::SessionUp(1));
    assert_eq!(bench.changes.len(), 1);
    // This session breaks before anything has left, and the next one is there within the ten seconds.
    bench.hear(Fact::SessionDown(1));
    bench.change_ends(ChangeEnd::DidNotRun(NotRun::NoConnection));
    bench.waits(2 * SECOND);
    bench.hear(Fact::SessionUp(1));
    assert_eq!(bench.changes.len(), 1, "without a second check");

    // The phone was locked while it waited.
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "allow");
    bench.hear(Fact::SessionDown(1));
    checks(&mut bench, Checked::Verified);
    bench.does(Doing::was_locked);
    assert_eq!(bench.card_page().line, Some(Line::NotSent));
    bench.hear(Fact::SessionUp(1));
    bench.waits(5 * SECOND);
    assert!(bench.changes.is_empty(), "the phone was locked");

    // It was locked after the answer had left. Then its end counts, and only another try is stopped.
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "allow");
    checks(&mut bench, Checked::Verified);
    bench.does(Doing::was_locked);
    bench.change_ends(allowed());
    assert!(is_ours(&bench));
    let (mut bench, number) = on_a_card(true);
    bench.taps_option(number, "allow");
    checks(&mut bench, Checked::Verified);
    bench.does(Doing::was_locked);
    bench.hear(Fact::SessionDown(1));
    bench.change_ends(ChangeEnd::DidNotRun(NotRun::NoConnection));
    bench.hear(Fact::SessionUp(1));
    bench.waits(5 * SECOND);
    assert!(bench.changes.is_empty(), "the phone was locked");
}

#[test]
fn a_no_and_a_yes_without_a_check_do_not_care_about_the_lock() {
    let (mut bench, number) = on_a_card(false);
    bench.stores = false;
    bench.taps_option(number, "allow");
    bench.does(Doing::was_locked);
    bench.storage_says(&Ok(()));
    assert_eq!(bench.changes.len(), 1);
}

#[test]
fn that_a_card_has_ended_waits_for_the_end_of_our_own_answer() {
    let (mut bench, number) = on_a_card(false);
    bench.taps_option(number, "allow");
    let came = Fact::Came(STUDIO.into(), json(&ended("allow", "own")));
    bench.hear(came);
    assert!(matches!(bench.card_page().state, State::Sending { .. }));
    bench.change_ends(allowed());
    assert!(is_ours(&bench));

    // Of a card that nobody answers from here it counts at once, also when it's told a second time with more in it.
    let (mut bench, _) = on_a_card(false);
    bench.hear(Fact::Came(STUDIO.into(), json(&ended("allow", "other"))));
    let State::Settled(settled) = bench.card_page().state else {
        panic!("it has ended");
    };
    assert_eq!(settled.by, By::AnotherDevice);
    assert_eq!(settled.outcome, None);
    let mut done = ended("allow", "other");
    done["execution"] = "succeeded".into();
    bench.hear(Fact::Came(STUDIO.into(), json(&done)));
    let State::Settled(settled) = bench.card_page().state else {
        panic!("it has ended");
    };
    assert!(settled.outcome.is_some(), "only the notice says it");
}

/// The card isn't in the list and couldn't be read. A new session, a return to the front and the person each try again.
#[test]
fn a_card_that_could_not_be_read_is_read_again() {
    type Again = fn(&mut Bench, PageNumber);
    let ways: [Again; 3] = [
        |bench, _| {
            bench.hear(Fact::SessionDown(1));
            bench.hear(Fact::SessionUp(1));
        },
        |bench, _| {
            bench.does(Doing::front);
        },
        |bench, number| {
            let again = PageInput::Approval(OnApproval::LookAgain);
            bench.does(|doing, now| doing.on_page(number, again, now));
        },
    ];
    for again in ways {
        let mut bench = Bench::new();
        let number = bench.opens_card("el-1");
        while !bench.looks.is_empty() {
            bench.look_ends(None);
        }
        bench.said();
        again(&mut bench, number);
        assert_eq!(bench.said(), ["look consent.get"]);
        bench.look_ends(Some(&card(false)));
        assert!(matches!(bench.card_page().state, State::Open { .. }));
    }
}

/// An answer without an end from before the start is told as something that may have run, unless its card has the word.
#[test]
fn the_card_has_the_last_word_about_an_answer_from_before_the_start() {
    let (mut bench, number) = on_a_card(false);
    bench.stores = false;
    bench.taps_option(number, "allow");
    let Some(Job::StartCommand { id, kind, .. }) = bench.jobs.pop() else {
        panic!("a line");
    };
    for (device, stays) in [("own", 0), ("other", 1)] {
        let line = phone_store::Unfinished {
            id: crate::replies::text_of(id),
            kind: kind.into(),
            computer: Some(STUDIO.into()),
            started_at: 1_800_000_000_000,
        };
        let mut bench = Bench::with(Found {
            lines: vec![line],
            ..Found::default()
        });
        bench.hear(Fact::SessionUp(1));
        assert_eq!(bench.app().untold.len(), 1);
        bench.opens_card("el-1");
        assert_eq!(bench.app().untold.len(), 0, "the card is just being read");
        bench.look_ends(Some(&ended("allow", device)));
        assert_eq!(bench.app().untold.len(), stays, "{device}");
    }
}

/// What the ticks allow is asked for like the card itself, and its answer comes to the page.
#[test]
fn what_the_ticks_allow_is_a_reading_of_the_page() {
    let mut picking = card(false);
    picking["picksDigest"] = "digest".into();
    picking["cardPicks"] = json!({"sections": [{
        "key": "mail", "kind": "agents", "label": "Who may use it?", "min": 0, "max": 2, "signsGrants": true,
        "options": [{"id": "ada", "label": "Ada"}, {"id": "ben", "label": "Ben"}],
    }]});
    let mut bench = Bench::new();
    bench.lists_cards(std::slice::from_ref(&picking));
    let number = bench.opens_card("el-1");
    while !bench.looks.is_empty() {
        bench.look_ends(Some(&picking));
    }
    bench.waits(SECOND);
    bench.said();
    let pick = OnApproval::Pick {
        version: bench.card_page().version,
        section: "mail".to_owned(),
        thing: "ada".to_owned(),
        on: true,
    };
    bench.does(|doing, now| doing.on_page(number, PageInput::Approval(pick), now));
    let is_ready = |bench: &Bench| {
        let mut options = bench.card_page().options.into_iter();
        options.any(|option| option.allows && option.is_ready)
    };
    assert!(!is_ready(&bench));
    bench.waits(SECOND);
    assert_eq!(bench.said(), ["look consent.picked_grants"]);
    // The computer says that something about the card has changed, and the card is the same. That can only be about the ticks.
    bench.hear(Fact::Came(STUDIO.into(), json(&picking)));
    assert_eq!(bench.said(), ["look consent.picked_grants"]);
    // Nothing stands behind this one, so it's the plain yes.
    bench.look_ends(Some(&json!({"grants": [], "picksDigest": "digest"})));
    assert!(is_ready(&bench));
    // The answer to the first question comes too late, so it doesn't matter what became of it.
    bench.look_ends(None);
    assert!(is_ready(&bench));
}
