//! What is written, and how often.

use phone_views::{Input, Output, Part, Reach, StoreAction};

use crate::support::*;

fn says(text: &str) -> Value {
    patch(&[value!({"agentId": "ada", "board": {"statusText": text, "lanes": []}})])
}

/// A phone on which nothing waits to be written.
fn quiet() -> Phone {
    let mut phone = studio(&["ada"]);
    phone.notice("studio", Part::Fleet, &resync(&[runs("ada")]));
    phone.waits(60 * SECOND).waits(60 * SECOND);
    assert_eq!(
        phone.output.wake_at, None,
        "nothing happens, so nothing has to be done"
    );
    phone.stored.clear();
    phone
}

fn parts(output: &Output) -> Vec<Part> {
    let part = |action: &StoreAction| match action {
        StoreAction::Part { part, .. } => Some(*part),
        _ => None,
    };
    output.store.iter().filter_map(part).collect()
}

#[test]
fn a_part_is_written_at_most_once_in_thirty_seconds() {
    let mut phone = quiet();
    phone.notice("studio", Part::Fleet, &says("one"));
    assert_eq!(parts(&phone.output), [Part::Fleet]);
    for text in ["two", "three", "four"] {
        phone.waits(SECOND);
        phone.notice("studio", Part::Fleet, &says(text));
        assert!(phone.output.store.is_empty());
    }
    phone.sleeps();
    assert_eq!(parts(&phone.output), [Part::Fleet]);
    assert_eq!(phone.now.steady, 150 * SECOND);
    let (count, body) = phone.stored_part("studio", Part::Fleet);
    assert_eq!(count, 2);
    let body: Value = serde_json::from_slice(&body).expect("JSON");
    assert_eq!(body["agents"][0]["board"]["statusText"], "four");
    assert_eq!(phone.output.wake_at, None);
}

#[test]
fn everything_open_is_written_when_the_app_leaves_the_front() {
    let mut phone = quiet();
    phone.notice("studio", Part::Fleet, &says("one"));
    phone.waits(SECOND);
    phone.notice("studio", Part::Fleet, &says("two"));
    let at = phone.now.real;
    phone.waits(SECOND);
    phone.handle(Input::Leaving);
    assert_eq!(parts(&phone.output), [Part::Fleet]);
    let computer = "studio".into();
    assert_eq!(
        phone.output.store[1..],
        [StoreAction::LastAnswer { computer, at }]
    );
    phone.handle(Input::Leaving);
    assert!(phone.output.store.is_empty(), "it's all there");
}

/// An answer that repeats the last one writes nothing, but it has come all the same.
#[test]
fn the_moment_of_the_last_answer_is_written_when_the_app_leaves_the_front() {
    let mut phone = quiet();
    phone.reads("studio", Part::Names, &names(1, &[name("ada")]));
    let at = phone.now.real;
    assert!(phone.output.store.is_empty());
    phone.waits(SECOND).handle(Input::Leaving);
    let computer = "studio".into();
    assert_eq!(
        phone.output.store,
        [StoreAction::LastAnswer { computer, at }]
    );
}

#[test]
fn questions_and_approvals_are_never_written() {
    let mut phone = quiet();
    phone
        .reads("studio", Part::Questions, &value!([ask("q", "ada", 1)]))
        .reads("studio", Part::Approvals, &cards(&[card("el_1", "ada")]))
        .waits(60 * SECOND)
        .handle(Input::Leaving);
    assert!(parts(&phone.output).is_empty());
    let all = format!("{:?}", phone.stored);
    assert!(!all.contains("q?") && !all.contains("Allow el_1"), "{all}");
}

#[test]
fn an_unpaired_computer_leaves_nothing_behind() {
    let mut phone = Phone::with(&["studio", "workshop"]);
    settle(&mut phone, "studio", 1, &["ada"]);
    phone.reads("workshop", Part::Names, &names(2, &[name("bo")]));
    phone.reads("workshop", Part::Questions, &value!([ask("q", "bo", 1)]));
    phone.pairs(&["studio"]);
    assert!(
        phone
            .output
            .store
            .contains(&StoreAction::Forget("workshop".into()))
    );
    assert_eq!(phone.dock(), ["ada"]);
    assert!(phone.needs().is_empty());
    assert_eq!(
        phone.fonso("ada").computer,
        None,
        "there is nothing to tell apart any more"
    );
    phone.reach("workshop", Reach::Answering);
    assert_eq!(phone.draws(), 0);
}
