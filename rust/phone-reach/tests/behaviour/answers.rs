//! What the pages make of an answer. The samples are made up, see `fixtures/README.md`.

use std::{fs, path::Path};

use phone_reach::*;
use serde_json::{Value, json};

use crate::support::*;

fn cases(file: &str) -> Vec<Value> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/made-up");
    let bytes = fs::read(folder.join(format!("{file}.json"))).expect("there is such a file");
    let file: Value = serde_json::from_slice(&bytes).expect("it's JSON");
    file["cases"].as_array().expect("a list").clone()
}

fn name(title: &Title) -> String {
    match title {
        Title::Words(words) => words.to_string(),
        Title::Code(code) => format!("`{code}`"),
    }
}

/// How the services of each case of a file stand.
fn stands(file: &str) -> Vec<Vec<Option<Stands>>> {
    let of = |case: Value| {
        let services = Phone::with(&case["body"])
            .page()
            .services
            .expect("it has answered");
        services.iter().map(|it| it.stands).collect()
    };
    cases(file).into_iter().map(of).collect()
}

fn things(things: &[Thing]) -> Vec<(String, &Is)> {
    things.iter().map(|it| (name(&it.title), &it.is)).collect()
}

#[test]
fn how_a_service_stands() {
    let one = |stands| vec![Some(stands)];
    let expected = [
        one(Stands::AllOn),
        one(Stands::Off),
        one(Stands::ViewOnly),
        one(Stands::ViewOnly),
        vec![],
    ];
    assert_eq!(stands("read"), expected);
    let some = json!({"modules": [{"module": "a", "state": "mixed"}]});
    let page = Phone::with(&some).page();
    assert_eq!(page.services.unwrap()[0].stands, Some(Stands::SomeOn));
}

#[test]
fn a_service_with_its_group_and_its_things() {
    let phone = Phone::with(&cases("read")[2]["body"]);
    let service = phone.reach.service("notes").unwrap();
    assert_eq!(service.title, Some(Title::Words("Notes".into())));
    let [group] = &service.groups[..] else {
        panic!("one group");
    };
    assert_eq!(
        (name(&group.title), group.stands),
        ("Write notes".into(), Some(Stands::Off))
    );
    assert_eq!(
        group.detail.as_deref(),
        Some("Make changes to notes on this computer.")
    );
    assert_eq!(things(&service.things), [("Search notes".into(), &Is::On)]);
    let group = phone.reach.group("notes", "writing").unwrap();
    assert_eq!(things(&group.things), [("`write`".into(), &Is::Off)]);
}

#[test]
fn a_thing_without_words_has_the_name_that_programs_use() {
    let [bare, named] = &cases("names")[..] else {
        panic!("two cases");
    };
    let phone = Phone::with(&bare["body"]);
    let service = phone.reach.service("notes").unwrap();
    // The same name on two ways is two things.
    let expected = [
        ("`read`", &Is::On),
        ("`write`", &Is::On),
        ("`write`", &Is::On),
    ];
    assert_eq!(
        things(&service.things),
        expected.map(|(name, is)| (name.to_owned(), is))
    );
    assert_ne!(service.things[1].id, service.things[2].id);

    let phone = Phone::with(&named["body"]);
    let group = phone.reach.group("notes", "editing").unwrap();
    let write = || ("Write notes".to_owned(), &Is::On);
    assert_eq!(things(&group.things), [write(), write()]);
    assert_eq!(phone.page().reading.unreadable, 0);
}

#[test]
fn why_something_is_not_there() {
    let phone = Phone::with(&cases("not-there")[0]["body"]);
    let service = phone.reach.service("notes").unwrap();
    let words = |words: &str| Title::Words(words.into());
    let code = |code: &str| Title::Code(code.into());
    let needs = |first, more| Because::Needs { first, more };
    let expected = [
        Because::NotRunning(words("Notes")),
        Because::OnlyInRelease,
        Because::NotSaid,
        needs(words("Write notes"), 0),
        needs(code("export"), 0),
        needs(words("Voice and Media"), 0),
        needs(code("missing"), 0),
        needs(words("Voice and Media"), 2),
        // The computer says that something is missing, and by its own answer nothing is.
        Because::NotSaid,
    ];
    let reasons: Vec<Because> = (service.things[2..].iter())
        .map(|thing| match &thing.is {
            Is::NotThere(because) => because.clone(),
            other => panic!("{:?}: {other:?}", thing.title),
        })
        .collect();
    assert_eq!(reasons, expected);
}

#[test]
fn a_word_of_tomorrow_is_neither_on_nor_off() {
    assert_eq!(stands("of-tomorrow"), [[None]]);
    let phone = Phone::with(&cases("of-tomorrow")[0]["body"]);
    let service = phone.reach.service("notes").unwrap();
    assert_eq!(service.groups[0].stands, None);
    let [draft] = &service.things[..] else {
        panic!("one thing");
    };
    assert_eq!(
        (draft.is.clone(), draft.detail.as_deref()),
        (Is::NotKnown, Some("A draft"))
    );
}

/// A notice is only a reason to ask, whatever it says.
#[test]
fn a_notice_is_not_an_answer() {
    let mut phone = Phone::with(&cases("read")[0]["body"]);
    for case in cases("watch") {
        let before = phone.page();
        phone.event(Event::Changed(key("studio")));
        assert_eq!(phone.page().services, before.services);
        let body = case
            .get("body")
            .unwrap_or(&cases("read")[0]["body"])
            .clone();
        phone.hears(&body);
        assert!(phone.asks.is_empty());
    }
    assert!(phone.ids().is_empty());
}

#[test]
fn a_refusal_leaves_the_last_answer() {
    for case in cases("refused") {
        let mut phone = Phone::with(&cases("read")[0]["body"]);
        phone.event(Event::Look);
        phone.comes(Came::Refused(case["body"]["code"].as_str().unwrap()));
        let page = phone.page();
        assert_eq!(phone.ids(), ["notes"]);
        assert_eq!(page.reading.trouble, Some(Trouble::Refused));
        assert_eq!(page.reading.checked_at, Some(1_000));
    }
}

#[test]
fn one_broken_entry_does_not_cost_its_neighbours() {
    let good = service("good", "on");
    let mut half = service("half", "on");
    half["operations"] = json!("all");
    let thing = half["groups"][0]["operations"][0].clone();
    half["groups"][0]["operations"] = json!([7, {"name": "x"}, thing, thing]);
    half["groups"]
        .as_array_mut()
        .unwrap()
        .push(json!({"title": "No id"}));
    let phone = Phone::with(&answer(&[
        json!(1),
        json!({"state": "on"}),
        good.clone(),
        good,
        half,
    ]));
    assert_eq!(phone.ids(), ["good", "half"]);
    // Two services and the second "good" one, the list that isn't one, three things and a group.
    assert_eq!(phone.page().reading.unreadable, 8);
    assert_eq!(phone.reach.group("half", "all").unwrap().things.len(), 1);

    for broken in [
        json!({}),
        json!([]),
        json!({"modules": {}}),
        json!({"result": null}),
    ] {
        let page = Phone::with(&broken).page();
        assert_eq!(
            (page.services, page.reading.trouble),
            (None, Some(Trouble::Unreadable))
        );
    }
    assert_eq!(
        Phone::with(&json!({"result": answer(&[])}))
            .page()
            .services
            .unwrap()
            .len(),
        0
    );
}
