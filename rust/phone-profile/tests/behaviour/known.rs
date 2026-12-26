//! What the person knows in each workspace and project, and which computer hears of a change there.

use phone_profile::*;
use serde_json::{Value as Json, json};

use crate::support::*;

fn listed(workspaces: &[(&str, &str)], projects: &[(&str, &str)]) -> Json {
    let workspaces = workspaces
        .iter()
        .map(|(id, name)| json!({"workspaceId": id, "name": name}));
    let projects = (projects.iter())
        .map(|(id, name)| json!({"projectId": id, "name": name, "implicit": false}));
    json!({"workspaces": workspaces.collect::<Vec<_>>(), "projects": projects.collect::<Vec<_>>()})
}

fn scope(id: &str) -> Scope {
    let kind = match id.starts_with("wk") {
        true => ScopeKind::Workspace,
        false => ScopeKind::Project,
    };
    Scope {
        kind,
        id: id.into(),
    }
}

/// Each place: its id, its name, what the person knows there, and why it's locked.
fn shown(phone: &Phone) -> Vec<(String, String, String, Option<Locked>)> {
    let of = |place: Place| {
        let text = match place.text.value {
            Value::Is { value: text } => text.to_string(),
            _ => String::new(),
        };
        let name = place.name.map(|name| name.to_string());
        (
            place.scope.id.to_string(),
            name.unwrap_or_default(),
            text,
            place.locked,
        )
    };
    phone.profile.known().places.into_iter().map(of).collect()
}

fn row(
    id: &str,
    name: &str,
    text: &str,
    locked: Option<Locked>,
) -> (String, String, String, Option<Locked>) {
    (id.into(), name.into(), text.into(), locked)
}

/// Two computers, one of which has a project that the other one doesn't have.
fn two_computers() -> Phone {
    let mut phone = Phone::with(&[("studio", session(1)), ("home", session(2))]);
    phone.event(Event::Look);
    let knows = [
        ("project", "pj-garden", "Roses"),
        ("project", "pj-old", "Fortran"),
    ];
    phone.hears(&said("a", json!({}), &knows));
    phone.event(Event::ListShown(true));
    assert!(phone.profile.known().is_reading);
    assert_eq!(phone.asked[0].question, Question::Places);
    phone.hears(&listed(
        &[("wk-1", "Studio")],
        &[("pj-both", "both"), ("pj-studio", "Atlas")],
    ));
    phone.hears(&listed(
        &[],
        &[("pj-both", "both"), ("pj-garden", "Garden")],
    ));
    assert!(!phone.profile.known().is_reading);
    phone
}

#[test]
fn each_place_stands_there_once_with_the_word_of_any_computer() {
    let gone = Some(Locked::NoneOfItsComputers);
    let expected = [
        row("wk-1", "Studio", "", None),
        row("pj-studio", "Atlas", "", None),
        row("pj-both", "both", "", None),
        row("pj-garden", "Garden", "Roses", None),
        // No computer has it any more, and its line can still be read.
        row("pj-old", "", "Fortran", gone),
    ];
    assert_eq!(shown(&two_computers()), expected);
}

#[test]
fn a_line_is_saved_at_a_computer_that_has_the_place() {
    for (place, computer) in [
        ("pj-studio", "studio"),
        ("pj-garden", "home"),
        ("pj-both", "studio"),
    ] {
        let mut phone = two_computers();
        let call = phone.saves(1, Change::Knows(scope(place), "Bees".into()));
        assert_eq!(call.computer.as_str(), computer);
        let its = phone
            .profile
            .known()
            .places
            .into_iter()
            .find(|it| it.scope == scope(place));
        assert_eq!(its.unwrap().text, being_saved("Bees"));
        assert!(
            shown(&phone)
                .iter()
                .all(|(.., locked)| *locked == Some(Locked::Saving))
        );
    }
}

#[test]
fn a_place_whose_computers_are_away_stays_and_can_only_be_read() {
    let mut phone = two_computers();
    phone.computers(&[("studio", session(1)), ("home", None)]);
    let garden = shown(&phone)
        .into_iter()
        .find(|it| it.0 == "pj-garden")
        .unwrap();
    assert_eq!(
        garden,
        row(
            "pj-garden",
            "Garden",
            "Roses",
            Some(Locked::NoneOfItsComputers)
        )
    );
    phone.event(Event::Save(
        SaveId(1),
        Change::Knows(scope("pj-garden"), "x".into()),
    ));
    assert_eq!(
        (phone.calls.len(), phone.end()),
        (0, Some(SavedEnd::NotSaved))
    );
    // Another line can be changed all the same.
    assert_eq!(phone.profile.page().locked, None);

    phone.computers(&[("studio", None), ("home", None)]);
    assert!(
        shown(&phone)
            .iter()
            .all(|(.., locked)| *locked == Some(Locked::NoComputer))
    );
}

/// It's gone since the list was read, so the list of that computer is read once more.
#[test]
fn a_place_that_its_computer_has_lost_meanwhile() {
    let mut phone = two_computers();
    phone.saves(1, Change::Knows(scope("pj-garden"), "Bees".into()));
    phone.ends(1, End::Refused("unknown_scope"));
    assert_eq!(phone.end(), Some(SavedEnd::PlaceGone));
    let asked = phone.hears(&listed(&[], &[("pj-both", "both")]));
    assert_eq!(
        (asked.question, asked.computer.as_str()),
        (Question::Places, "home")
    );
    let garden = shown(&phone)
        .into_iter()
        .find(|it| it.0 == "pj-garden")
        .unwrap();
    assert_eq!(garden.3, Some(Locked::NoneOfItsComputers));
}

/// A folder in which somebody has worked without setting up a project. The computer refuses to save anything about it.
#[test]
fn an_implicit_project_is_not_offered() {
    let mut phone = Phone::after(&said("a", json!({}), &[("project", "pj-old", "Fortran")]));
    phone.event(Event::ListShown(true));
    phone.hears(&json!({"workspaces": [], "projects": [
        {"projectId": "pj-new", "name": "New", "implicit": true},
        {"projectId": "pj-old", "name": "Old", "implicit": true},
    ]}));
    assert_eq!(
        shown(&phone),
        [row(
            "pj-old",
            "Old",
            "Fortran",
            Some(Locked::NoneOfItsComputers)
        )]
    );
}

#[test]
fn computers_are_asked_for_their_places_only_while_somebody_looks() {
    let mut phone = Phone::after(&said("a", json!({}), &[]));
    assert!(phone.asked.is_empty());
    phone.event(Event::ListShown(true));
    let old = phone.asked.remove(0);
    // A new session is asked again, and the older question doesn't count any more.
    phone.computers(&[("studio", session(2))]);
    let its = |asked: &Asked| asked.question == Question::Places;
    assert_eq!(phone.asked.iter().filter(|it| its(it)).count(), 1);
    let answer = listed(&[], &[("pj-a", "A")]).to_string();
    phone.event(Event::Heard(old.id, Came::Answer(answer.as_bytes())));
    assert_eq!(shown(&phone), []);

    let new = phone.asked.iter().find(|it| its(it)).unwrap().id;
    phone.event(Event::Heard(new, Came::Answer(answer.as_bytes())));
    assert_eq!(shown(&phone).len(), 1);
    // Something that can't be read leaves the last list.
    phone.event(Event::ListShown(true));
    let again = phone.asked.pop().unwrap();
    phone.event(Event::Heard(again.id, Came::Answer(b"{}")));
    assert_eq!(shown(&phone).len(), 1);

    phone.asked.clear();
    phone.event(Event::ListShown(false));
    phone.computers(&[("studio", session(3))]);
    assert!(!phone.asked.iter().any(its));
}
