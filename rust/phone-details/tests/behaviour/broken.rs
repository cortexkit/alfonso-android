//! What can't be read, and what it costs.

use std::slice::from_ref;

use phone_details::Tab;

use crate::support::*;

fn why(answer: &str) -> String {
    let mut phone = Phone::new();
    let request = phone.asks_newest();
    let read = phone
        .details
        .answered(request.id, answer.as_bytes(), &mut phone.habits);
    read.expect_err("no answer").reason().to_owned()
}

#[test]
fn what_is_no_answer_says_why_and_quotes_nothing() {
    assert_eq!(why("{\"secret"), "broken JSON (line 1, column 8)");
    assert_eq!(why("[\"secret\"]"), "not an object");
    let without = |more: Value| why(&with(newest(&[], None, &[], &[]), more).to_string());
    // Shown as empty lists, these would say that there was never anything.
    assert_eq!(
        without(json!({"work": null})),
        "the list `work` is missing or not a list"
    );
    assert_eq!(
        without(json!({"closedAsks": 7})),
        "the list `closedAsks` is missing or not a list"
    );
    assert_eq!(
        without(json!({"timeline": null})),
        "the object `timeline` is missing or not an object"
    );
    assert_eq!(
        without(json!({"timeline": {}})),
        "the list `events` is missing or not a list"
    );
    // And this one that there is nothing older.
    assert_eq!(
        without(json!({"workCursor": 7})),
        "`workCursor` is there and not a text"
    );
}

#[test]
fn an_answer_that_cant_be_read_changes_nothing() {
    let mut phone = Phone::with(&newest(&[done("a", 1)], Some("c"), &[], &[]));
    let before = phone.details.work();
    let request = phone.asks_older(Tab::Work);
    assert!(
        phone
            .details
            .answered(request.id, b"{}", &mut phone.habits)
            .is_err()
    );
    assert_eq!(phone.details.work(), before);
}

#[test]
fn a_broken_row_costs_itself_and_is_counted_once() {
    let broken = with(done("b", 5), json!({"id": 7}));
    let twice = with(done("a", 6), json!({"title": "Another one"}));
    let work = [
        done("a", 6),
        broken.clone(),
        json!(null),
        json!(null),
        twice,
        done("c", 4),
    ];
    let answer = newest(&work, Some("c"), from_ref(&broken), &[]);
    let asks = json!([ask("q", 1), {"askId": "r"}]);
    let events = json!({"events": [said("e", 1), {"kind": "status", "id": "f", "atMs": 1}, {"kind": "status", "text": "x", "atMs": 1}]});
    let answer = with(answer, json!({"closedAsks": asks, "timeline": events}));
    let mut phone = Phone::with(&answer);
    // It's the same one that the list of running work has.
    assert_eq!(
        (phone.others(), phone.details.work().unreadable),
        ("a c".to_owned(), 4)
    );
    assert_eq!(
        (
            phone.details.asks().unreadable,
            phone.details.timeline().unreadable
        ),
        (1, 2)
    );
    phone.reads(&answer);
    assert_eq!(phone.details.work().unreadable, 4);

    // Later there are new ones on top. The broken ones are further down and still counted.
    phone.reads_older(Tab::Work, &later(&[broken, done("d", 3)], None));
    phone.reads(&newest(&[done("n", 9), done("a", 6)], Some("a"), &[], &[]));
    assert_eq!(
        (phone.others(), phone.details.work().unreadable),
        ("n a c d".to_owned(), 4)
    );
}

#[test]
fn other_broken_members_are_as_if_they_were_not_there() {
    let odd = json!({"title": 7, "model": [], "variant": {}, "score": "high", "session": 7, "executions": 7, "parent": 7,
        "pausedTotalMs": "long", "new": {"deep": [1]}});
    let phone = Phone::with(&newest(&[with(done("a", 5), odd)], None, &[], &[]));
    let row = phone.row("a");
    assert_eq!(
        (&row.title, &row.model, row.score, row.can_open, &row.of),
        (&None, &None, None, false, &None)
    );
    assert_eq!(phone.details.work().unreadable, 0);
}

/// Two of the same name: nobody can say which one counts.
#[test]
fn a_member_that_is_there_twice_is_not_believed() {
    let answer = br#"{"work":[{"kind":"mason","id":"a","status":"done","status":"running"}],"running":[],"paused":[],
        "closedAsks":[],"timeline":{"events":[]}}"#;
    let mut phone = Phone::new();
    let request = phone.asks_newest();
    (phone
        .details
        .answered(request.id, answer, &mut phone.habits))
    .expect("an answer");
    assert_eq!(phone.doing("a"), phone_details::Doing::Unknown);
}
