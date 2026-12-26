//! Which computer is asked, and what its answer changes.

use phone_profile::*;
use serde_json::json;

use crate::support::*;

#[test]
fn one_after_the_other_is_asked_until_one_answers() {
    let mut phone = Phone::with(&[
        ("away", None),
        (
            "old",
            Some(Session {
                reads: false,
                ..session(1).unwrap()
            }),
        ),
        (
            "only reads",
            Some(Session {
                saves: false,
                ..session(2).unwrap()
            }),
        ),
        ("studio", session(3)),
        ("home", session(4)),
    ]);
    phone.event(Event::Look);
    // First those that could take a change, too.
    assert_eq!(phone.hears_nothing().computer, "studio");
    assert_eq!(phone.hears(&json!({"token": 7})).computer, "home");
    assert_eq!(phone.hears(&named("a", "Mira")).computer, "only reads");
    assert!(phone.asked.is_empty());
    assert_eq!(phone.name(), is("Mira"));

    // The one that has answered is the first the next time, with the token of what it has said.
    phone.event(Event::Look);
    let asked = phone.hears(&unchanged("a"));
    assert_eq!(
        (asked.computer.as_str(), asked.params),
        ("only reads", json!({"token": "a"}))
    );
}

#[test]
fn nobody_answers_until_a_session_comes() {
    let mut phone = Phone::with(&[("studio", None), ("home", session(1))]);
    phone.event(Event::Look);
    phone.hears_nothing();
    assert_eq!(phone.profile.page().lines, None);
    phone.computers(&[("studio", session(2)), ("home", session(1))]);
    assert_eq!(phone.hears_nothing().computer, "studio");
    phone.hears(&named("a", "Mira"));
    assert_eq!(phone.name(), is("Mira"));
    // Another computer more changes nothing: it would say the same.
    phone.computers(&[("studio", session(3)), ("home", session(1))]);
    assert!(phone.asked.is_empty());
    // A new session of the one that has said it does.
    phone.computers(&[("studio", session(3)), ("home", session(4))]);
    assert_eq!(phone.hears(&named("b", "Zoë")).computer, "home");
    assert_eq!(phone.name(), is("Zoë"));
}

/// It could have been answered before the thing happened for which somebody looks.
#[test]
fn a_look_during_a_reading_reads_once_more_and_only_once() {
    let mut phone = Phone::with(&[("studio", session(1))]);
    phone.event(Event::Look);
    phone.event(Event::Look);
    phone.event(Event::Look);
    assert_eq!(phone.asked.len(), 1);
    phone.hears(&named("a", "Mira"));
    phone.hears(&unchanged("a"));
    assert!(phone.asked.is_empty());
}

/// "Unchanged" about something else than what is held here would leave old lines on the page for ever.
#[test]
fn unchanged_is_only_believed_about_what_is_held() {
    let mut phone = Phone::after(&named("a", "Mira"));
    phone.event(Event::Look);
    phone.hears(&unchanged("b"));
    let asked = phone.hears(&named("b", "Zoë"));
    assert_eq!(asked.params, json!({}));
    assert_eq!(phone.name(), is("Zoë"));

    // And without a token it's no answer at all.
    let mut phone = Phone::with(&[("studio", session(1))]);
    phone.event(Event::Look);
    phone.hears(&unchanged("a"));
    assert!(phone.asked.is_empty());
    assert_eq!(phone.profile.page().lines, None);
}

#[test]
fn a_value_of_tomorrow_is_not_the_same_as_none() {
    let user = json!({"computer_savviness": 9, "verbosity": "poetic", "name": 7, "pronouns": null});
    let phone = Phone::after(&said("a", user, &[]));
    let lines = phone.lines();
    assert_eq!(lines.technical.value, Value::NotKnown);
    assert_eq!(lines.reply_length.value, Value::NotKnown);
    assert_eq!(lines.name.value, Value::NotKnown);
    assert_eq!(lines.pronouns.value, Value::NotSet);
    assert_eq!(phone.profile.technical(), None);
}

/// The app looks right from its first moment, before any computer answers.
#[test]
fn what_was_kept_is_there_at_the_next_start() {
    let user = json!({"name": "Mira", "computer_savviness": 1, "verbosity": "poetic"});
    let mut first = Phone::after(&said("a", user, &[("project", "pj", "Rust")]));
    let kept = first.kept.take().expect("it was handed out");
    // The same once more is nothing new.
    first.event(Event::Look);
    first.hears(&unchanged("a"));
    assert_eq!(first.kept, None);

    let mut next = Phone {
        profile: Profile::new(Some(&kept)),
        ..Phone::with(&[])
    };
    assert_eq!(next.lines(), first.lines());
    assert_eq!(next.profile.technical(), Some(Technical::Everyday));
    next.computers(&[("studio", session(1))]);
    next.event(Event::Look);
    assert_eq!(next.asked[0].params, json!({"token": "a"}));

    // Bytes of another format, or none at all, are no profile.
    for bytes in [&b"{}"[..], b"", b"{\"format\":2}"] {
        assert_eq!(Profile::new(Some(bytes)).page().lines, None);
    }

    // Without a computer nothing is kept.
    next.kept = Some(kept);
    next.computers(&[]);
    assert_eq!((next.kept.take(), next.profile.page().lines), (None, None));
}

/// Bytes that another reader has made: they can be shown, and the whole profile is asked for.
#[test]
fn the_token_of_another_reader_is_not_used() {
    let kept = Phone::after(&named("a", "Mira")).kept.unwrap();
    let text = String::from_utf8(kept).unwrap();
    let other = text.replace("\"reader\":1", "\"reader\":0");
    assert_ne!(text, other);
    let mut phone = Phone {
        profile: Profile::new(Some(other.as_bytes())),
        ..Phone::with(&[])
    };
    assert_eq!(phone.name(), is("Mira"));
    phone.computers(&[("studio", session(1))]);
    phone.event(Event::Look);
    assert_eq!(phone.asked[0].params, json!({}));
}

/// The session goes on, so no other event would bring the profile.
#[test]
fn a_profile_that_nobody_could_say_is_asked_for_again() {
    let mut phone = Phone::with(&[("away", None), ("studio", session(1)), ("home", session(2))]);
    assert!(!phone.profile.wants_again());
    phone.event(Event::Look);
    phone.hears_nothing();
    assert!(!phone.profile.wants_again(), "home is being asked");
    phone.hears_nothing();
    let not_read = |phone: &Phone| phone.profile.page().not_read;
    let both = ["studio", "home"].map(ComputerKey::from);
    assert_eq!(not_read(&phone), both);
    assert!(phone.profile.wants_again());

    phone.event(Event::Again);
    assert!(!phone.profile.wants_again());
    assert_eq!(not_read(&phone), both, "it's still so while they are asked");
    phone.event(Event::Again);
    assert_eq!(phone.asked.len(), 1, "never twice at the same time");
    // One answer is enough, because there's one profile for all.
    phone.hears(&named("a", "Mira"));
    assert_eq!(phone.name(), is("Mira"));
    assert!(!phone.profile.wants_again() && not_read(&phone).is_empty());

    // Without a computer there's nobody to ask, and nobody to name.
    phone.event(Event::Look);
    phone.hears_nothing();
    phone.hears_nothing();
    phone.computers(&[("away", None), ("studio", None), ("home", None)]);
    assert!(!phone.profile.wants_again() && not_read(&phone).is_empty());
}

#[test]
fn a_list_without_the_projects_of_a_computer_says_so_and_asks_again() {
    let mut phone = Phone::with(&[("away", None), ("studio", session(1)), ("home", session(2))]);
    phone.event(Event::ListShown(true));
    phone.hears(&json!({"workspaces": [], "projects": [{"projectId": "pj-a", "name": "A"}]}));
    phone.hears_nothing();
    let known = phone.profile.known();
    assert_eq!((known.places.len(), known.is_reading), (1, false));
    assert_eq!(known.not_read, [ComputerKey::from("home")]);
    assert_eq!(known.away, [ComputerKey::from("away")]);
    assert!(phone.profile.wants_again());

    phone.event(Event::Again);
    let list = json!({"workspaces": [], "projects": [{"projectId": "pj-b", "name": "B"}]});
    assert_eq!(phone.hears(&list).computer, "home");
    assert!(phone.asked.is_empty(), "studio has said its own");
    let known = phone.profile.known();
    assert_eq!((known.places.len(), known.not_read.len()), (2, 0));
    assert!(!phone.profile.wants_again());

    // What a computer has said stays when it goes.
    phone.computers(&[("away", None), ("studio", None), ("home", session(2))]);
    let known = phone.profile.known();
    assert_eq!((known.places.len(), known.away.len()), (2, 1));
    // Nobody waits for a list that isn't shown.
    phone.event(Event::ListShown(true));
    phone.hears_nothing();
    phone.event(Event::ListShown(false));
    assert!(!phone.profile.wants_again());
}

#[test]
fn when_the_computer_that_has_said_it_is_unpaired_another_one_is_asked() {
    let mut phone = Phone::with(&[("studio", session(1)), ("home", session(2))]);
    phone.event(Event::Look);
    assert_eq!(phone.hears(&named("a", "Mira")).computer, "studio");
    phone.computers(&[("home", session(2))]);
    assert!(phone.profile.wants_again());
    phone.computers(&[("home", session(3))]);
    assert_eq!(phone.hears(&named("b", "Mira Example")).computer, "home");
    assert_eq!(phone.name(), is("Mira Example"));
    assert!(!phone.profile.wants_again());
}
