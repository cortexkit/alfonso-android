//! From "Save" to what the computers say in the end.

use phone_profile::*;
use serde_json::json;

use crate::support::*;

fn mira() -> Change {
    Change::Name("Mira Example".into())
}

#[test]
fn a_line_that_is_being_saved_is_marked_and_the_others_wait() {
    let mut phone = Phone::after(&named("a", "Mira"));
    phone.saves(1, mira());
    let page = phone.profile.page();
    assert_eq!(phone.name(), being_saved("Mira Example"));
    assert_eq!(phone.lines().called.value, Value::NotSet);
    assert_eq!(
        (page.locked, page.saving),
        (Some(Locked::Saving), Some(SaveId(1)))
    );

    // One at a time.
    phone.event(Event::Save(SaveId(2), Change::Called("M".into())));
    assert!(phone.calls.is_empty());
    phone.ends(
        1,
        End::Answer(named("b", "Mira Example").to_string().as_bytes()),
    );
    assert_eq!(phone.name(), is("Mira Example"));
    let saved = phone.profile.page().saved.unwrap();
    assert_eq!(
        (saved.id, saved.what, saved.end),
        (SaveId(1), What::Name, SavedEnd::Done)
    );
}

/// The answer has the whole profile, also what another device has changed in the same moment.
#[test]
fn the_answer_is_shown_and_not_the_wish() {
    let mut phone = Phone::after(&named("a", "Mira"));
    phone.saves(1, mira());
    let answer = said("b", json!({"name": "Someone Else", "address_as": "Z"}), &[]);
    phone.ends(1, End::Answer(answer.to_string().as_bytes()));
    assert_eq!(
        (phone.name(), phone.lines().called),
        (is("Someone Else"), is("Z"))
    );
    assert_eq!(phone.end(), Some(SavedEnd::Done));
}

#[test]
fn a_refused_change_leaves_the_line_as_it_was() {
    let mut phone = Phone::after(&named("a", "Mira"));
    for end in [End::Refused("operator_declined"), End::NotSent] {
        phone.saves(1, mira());
        phone.ends(1, end);
        assert_eq!(
            (phone.name(), phone.end()),
            (is("Mira"), Some(SavedEnd::NotSaved))
        );
        assert!(phone.asked.is_empty());
    }
    // Two taps on "Save" are two requests.
    let keys: Vec<String> = [3, 4]
        .map(|id| {
            let call = phone.saves(id, mira());
            phone.ends(id, End::NotSent);
            call.params
        })
        .into();
    assert_ne!(keys[0], keys[1]);
}

#[test]
fn after_a_lost_answer_the_same_computer_says_whether_it_was_saved() {
    for (now, end) in [
        (named("b", "Mira Example"), SavedEnd::Done),
        // It never came there, or somebody else has changed it since. Nobody can tell.
        (named("a", "Mira"), SavedEnd::NotConfirmed),
        (named("c", "Someone Else"), SavedEnd::NotConfirmed),
    ] {
        let mut phone = Phone::with(&[("home", session(1)), ("studio", session(2))]);
        phone.event(Event::Look);
        phone.hears_nothing();
        phone.hears(&named("a", "Mira"));
        let call = phone.saves(1, mira());
        assert_eq!(call.computer.as_str(), "studio", "whose profile is shown");
        phone.ends(1, End::NotKnown);
        assert_eq!(phone.name(), being_saved("Mira Example"));
        let asked = phone.hears(&now);
        assert_eq!(
            (asked.computer.as_str(), asked.params),
            ("studio", json!({}))
        );
        assert_eq!(phone.end(), Some(end));
        assert!(!phone.name().is_saving);
        assert!(phone.calls.is_empty(), "it leaves once");
    }
}

#[test]
fn a_computer_that_is_gone_after_a_save_is_asked_first_when_it_is_back() {
    let mut phone = Phone::after(&named("a", "Mira"));
    phone.saves(1, mira());
    phone.computers(&[("home", session(5)), ("studio", None)]);
    phone.ends(1, End::NotKnown);
    assert_eq!(
        (phone.name(), phone.end()),
        (is("Mira"), Some(SavedEnd::NotConfirmed))
    );
    assert!(phone.asked.is_empty());
    phone.computers(&[("home", session(5)), ("studio", session(6))]);
    assert_eq!(phone.hears(&named("b", "Mira Example")).computer, "studio");
    assert_eq!(phone.name(), is("Mira Example"));

    // One that can't be read either.
    phone.saves(2, Change::Name(String::new()));
    phone.ends(2, End::Answer(b"broken"));
    phone.hears_nothing();
    assert_eq!(
        (phone.name(), phone.end()),
        (is("Mira Example"), Some(SavedEnd::NotConfirmed))
    );

    // Or that isn't paired any more.
    phone.saves(3, mira());
    phone.computers(&[("home", session(5))]);
    assert_eq!(
        (phone.end(), phone.profile.page().saving),
        (Some(SavedEnd::NotConfirmed), None)
    );
    phone.ends(3, End::Answer(named("c", "Late").to_string().as_bytes()));
    assert_eq!(phone.name(), is("Mira Example"));
}

/// The answer to the reading was made before the change, and would take it back on the screen.
#[test]
fn a_reading_from_before_the_save_does_not_count() {
    let mut phone = Phone::after(&named("a", "Mira"));
    phone.event(Event::Look);
    let before = phone.asked.remove(0);
    phone.saves(1, mira());
    let answer = named("a", "Mira").to_string();
    phone.event(Event::Heard(before.id, Came::Answer(answer.as_bytes())));
    assert_eq!(phone.name(), being_saved("Mira Example"));
    phone.event(Event::Look);
    assert!(phone.asked.is_empty(), "it waits for the save");
    phone.ends(
        1,
        End::Answer(named("b", "Mira Example").to_string().as_bytes()),
    );
    // What the reading was for is still wanted.
    assert_eq!(phone.hears(&unchanged("b")).params, json!({"token": "b"}));
    assert!(phone.asked.is_empty());
}

#[test]
fn what_is_too_long_never_leaves_and_is_said_while_it_is_typed() {
    let long = |count| "é".repeat(count);
    let place = Scope {
        kind: ScopeKind::Project,
        id: "pj".into(),
    };
    for (what, limit) in [
        (What::Name, 64),
        (What::Called, 64),
        (What::Pronouns, 32),
        (What::Knows(place), 300),
    ] {
        assert_eq!(what.problem(&long(limit)), None);
        assert_eq!(
            what.problem(&format!("  {} ", long(limit))),
            None,
            "blanks don't count"
        );
        assert_eq!(
            what.problem(&long(limit + 1)),
            Some(Problem::TooLong { most: limit })
        );
        assert_eq!(what.problem("a\nb"), Some(Problem::NotOneLine));
        assert_eq!(what.problem(" "), None);
    }
    assert_eq!(What::TimeZone.problem(&long(400)), None);

    let mut phone = Phone::after(&named("a", "Mira"));
    phone.event(Event::Save(SaveId(1), Change::Pronouns(long(33))));
    assert!(phone.calls.is_empty());
    assert_eq!(
        phone.end(),
        Some(SavedEnd::Problem(Problem::TooLong { most: 32 }))
    );
}

#[test]
fn another_computer_takes_the_change_when_the_first_does_not_offer_it() {
    let only_reads = Session {
        saves: false,
        ..session(1).unwrap()
    };
    let mut phone = Phone::with(&[("studio", Some(only_reads))]);
    phone.event(Event::Look);
    phone.hears(&named("a", "Mira"));
    assert_eq!(phone.profile.page().locked, Some(Locked::NoComputer));
    phone.event(Event::Save(SaveId(1), mira()));
    assert_eq!(
        (phone.end(), phone.calls.len()),
        (Some(SavedEnd::NotSaved), 0)
    );

    phone.computers(&[("studio", Some(only_reads)), ("home", session(2))]);
    assert_eq!(phone.profile.page().locked, None);
    assert_eq!(phone.saves(2, mira()).computer.as_str(), "home");
    phone.ends(
        2,
        End::Answer(named("b", "Mira Example").to_string().as_bytes()),
    );
    // From now on that one is asked first: the other one may not have heard of it yet.
    phone.event(Event::Look);
    assert_eq!(phone.asked[0].computer, "home");
}

/// The app itself shows more or less for the level, and only by the word of a computer.
#[test]
fn the_level_counts_as_soon_as_it_is_saved() {
    let mut phone = Phone::after(&said("a", json!({"computer_savviness": 1}), &[]));
    phone.saves(1, Change::Technical(Technical::Hacker));
    assert_eq!(
        phone.lines().technical.value,
        Value::Is {
            value: Technical::Hacker
        }
    );
    assert_eq!(phone.profile.technical(), Some(Technical::Everyday));
    let answer = said("b", json!({"computer_savviness": 3}), &[]);
    phone.ends(1, End::Answer(answer.to_string().as_bytes()));
    assert_eq!(phone.profile.technical(), Some(Technical::Hacker));
}

#[test]
fn nothing_private_in_a_log() {
    let mut phone = Phone::after(&named("a", "Mira"));
    let call = phone.saves(1, mira());
    let answer = named("b", "Mira Example").to_string();
    let answer = answer.as_bytes();
    let said = format!(
        "{:?} {call:?} {:?} {:?}",
        mira(),
        Came::Answer(answer),
        End::Answer(answer)
    );
    assert!(!said.contains("Mira"), "{said}");
}
