//! Everything that `entorhinal` has recorded about the profile, in the order in which it was recorded.

use std::{collections::BTreeSet, fs, path::PathBuf};

use phone_profile::*;
use serde_json::{Value as Json, json};

use crate::support::*;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/user-profile-v1.2")
}

fn case(name: &str) -> Json {
    let bytes = fs::read(folder().join(format!("{name}.json"))).expect("there is such a file");
    serde_json::from_slice(&bytes).expect("it's JSON")
}

/// The bytes of the answer, exactly as the computer sent them.
fn answer(case: &Json) -> Vec<u8> {
    let bytes = case["reply"]["reply_bytes"].as_str();
    bytes.expect("it's an answer").as_bytes().to_vec()
}

fn studio() -> Scope {
    Scope {
        kind: ScopeKind::Workspace,
        id: "example-studio".into(),
    }
}

fn project(id: &str) -> Scope {
    Scope {
        kind: ScopeKind::Project,
        id: id.into(),
    }
}

/// The tap that makes the request of each recorded change, and what its answer means.
fn changes() -> Vec<(&'static str, Change, SavedEnd)> {
    use Change::{Called, Knows, Name, Pronouns, TimeZone};
    let done = SavedEnd::Done;
    let knows = |scope, text: &str| Knows(scope, text.into());
    vec![
        ("set-name", Name("Mira Example".into()), done),
        ("set-address-as", Called("Mira".into()), done),
        ("set-pronouns", Pronouns("they/them".into()), done),
        (
            "set-computer-savviness",
            Change::Technical(Technical::Hacker),
            done,
        ),
        (
            "set-verbosity",
            Change::ReplyLength(ReplyLength::Concise),
            done,
        ),
        (
            "set-workspace-expertise",
            knows(studio(), "Comfortable with design and research"),
            done,
        ),
        (
            "set-project-expertise",
            knows(project("pj-example-one"), "Learning Rust and SQLite"),
            done,
        ),
        // An empty field.
        ("clear-name", Name(" ".into()), done),
        ("set-time-zone", TimeZone(Some(" US/Pacific ".into())), done),
        ("clear-time-zone", TimeZone(None), done),
        (
            "refuse-unknown-time-zone",
            TimeZone(Some("Future/Unlisted_City".into())),
            SavedEnd::UnknownTimeZone,
        ),
        (
            "refuse-unknown-scope",
            knows(
                Scope {
                    kind: ScopeKind::Workspace,
                    id: "absent".into(),
                },
                "Skill",
            ),
            SavedEnd::PlaceGone,
        ),
        (
            "refuse-implicit-project",
            knows(project("pj-implicit-123"), "Skill"),
            SavedEnd::PlaceGone,
        ),
        (
            "refuse-request-key-reused",
            Name("Other Example".into()),
            SavedEnd::NotSaved,
        ),
    ]
}

/// What this app never asks for, because it's wrong before anybody sees it. The refusal is read all the same.
const NEVER_SENT: [&str; 3] = [
    "refuse-global-scope",
    "refuse-invalid-value",
    "refuse-newline",
];

const READ: [&str; 5] = [
    "get-empty",
    "get-project-override",
    "get-time-zone",
    "get-unchanged",
    "get-workspace-fallback",
];

#[test]
fn every_recorded_file_is_read() {
    let files = fs::read_dir(folder()).expect("the folder is there");
    let files = files.map(|file| file.unwrap().path());
    let files = files.filter(|file| file.extension().is_some_and(|it| it == "json"));
    let files: BTreeSet<String> = files
        .map(|file| file.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    let changes = changes();
    let used = (changes.iter().map(|(name, ..)| *name))
        .chain(NEVER_SENT)
        .chain(READ);
    assert_eq!(files, used.map(Into::into).collect());
}

#[test]
fn every_recorded_change() {
    for (name, change, end) in changes() {
        let case = case(name);
        let mut phone = Phone::after(&said("u1:0", json!({}), &[]));
        phone.event(Event::ListShown(true));
        // A computer that lists the place, also when it doesn't know it any more a moment later.
        phone.hears(&json!({"projects": [
            {"projectId": "pj-example-one", "name": "One"}, {"projectId": "pj-implicit-123", "name": "Two"},
        ], "workspaces": [
            {"workspaceId": "example-studio", "name": "Studio"}, {"workspaceId": "absent", "name": "Three"},
        ]}));

        let call = phone.saves(7, change.clone());
        let mut params: Json = serde_json::from_str(&call.params).unwrap();
        let mut request = case["request"].clone();
        assert_eq!(params["request_key"], "0000000000000007");
        params["request_key"] = request["request_key"].clone();
        if name == "set-time-zone" {
            // The blanks around it are cut off by the computer anyway.
            request["value"] = json!("US/Pacific");
        }
        assert_eq!(params, request, "{name}");

        match case["reply"]["refusal"]["code"].as_str() {
            Some(code) => phone.ends(7, End::Refused(code)),
            None => phone.ends(7, End::Answer(&answer(&case))),
        }
        assert_eq!(phone.end(), Some(end), "{name}");
        if end == SavedEnd::Done {
            // Also after a lost answer the same profile says that it was saved.
            let mut phone = Phone::after(&said("u1:0", json!({}), &[]));
            if let Change::Knows(..) = change {
                continue;
            }
            phone.saves(8, change);
            phone.ends(8, End::NotKnown);
            let asked = phone.asked.remove(0);
            phone.event(Event::Heard(asked.id, Came::Answer(&answer(&case))));
            assert_eq!(phone.end(), Some(SavedEnd::Done), "{name}");
        }
    }
}

#[test]
fn every_recorded_profile() {
    let read = |name: &str| {
        let mut phone = Phone::with(&[("studio", session(1))]);
        phone.event(Event::Look);
        let asked = phone.asked.remove(0);
        phone.event(Event::Heard(asked.id, Came::Answer(&answer(&case(name)))));
        phone
    };
    let empty = read("get-empty").lines();
    assert_eq!((empty.name.value, empty.known_in), (Value::NotSet, 0));
    assert_eq!(empty.technical.value, Value::NotSet);

    for name in ["get-project-override", "get-workspace-fallback"] {
        let phone = read(name);
        let lines = phone.lines();
        assert_eq!(lines.name, is("Mira Example"));
        assert_eq!(
            (lines.called, lines.pronouns),
            (is("Mira"), is("they/them"))
        );
        assert_eq!(phone.profile.technical(), Some(Technical::Hacker));
        assert_eq!(
            lines.reply_length.value,
            Value::Is {
                value: ReplyLength::Concise
            }
        );
        assert_eq!(lines.time_zone.value, Value::NotSet);
        let known = phone.profile.known().places;
        let known: Vec<_> = known.into_iter().map(|it| (it.scope, it.text)).collect();
        let expected = [
            (studio(), is("Comfortable with design and research")),
            (project("pj-example-one"), is("Learning Rust and SQLite")),
        ];
        assert_eq!(known, expected);
    }
    let lines = read("get-time-zone").lines();
    assert_eq!(
        (lines.time_zone, lines.name.value),
        (is("US/Pacific"), Value::NotSet)
    );

    // The profile is held already.
    let mut phone = read("get-workspace-fallback");
    let before = phone.lines();
    phone.event(Event::Look);
    let asked = phone.asked.remove(0);
    let case = case("get-unchanged");
    assert_eq!(asked.params["token"], case["request"]["token"]);
    phone.event(Event::Heard(asked.id, Came::Answer(&answer(&case))));
    assert_eq!(phone.lines(), before);
    assert!(phone.asked.is_empty());
}

#[test]
fn the_other_recorded_refusals() {
    for name in NEVER_SENT {
        let case = case(name);
        let mut phone = Phone::after(&said("u1:0", json!({}), &[]));
        phone.saves(1, Change::Name("Mira".into()));
        phone.ends(
            1,
            End::Refused(case["reply"]["refusal"]["code"].as_str().unwrap()),
        );
        assert_eq!(phone.end(), Some(SavedEnd::NotSaved));
    }
}
