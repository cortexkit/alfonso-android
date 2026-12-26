//! Closed questions, and what has happened on the board.

use phone_board::{Meta, Reading, read_board};
use phone_details::{Bead, Happened, ItemChange, Outcome, Target};

use crate::support::*;

fn page(asks: &[Value], events: &[Value]) -> Phone {
    let answer = json!({"closedAsks": asks, "timeline": {"events": events}});
    Phone::with(&with(newest(&[], None, &[], &[]), answer))
}

fn what(event: Value) -> Happened {
    page(&[], &[event]).details.timeline().events[0]
        .what
        .clone()
}

fn item(change: Value) -> (ItemChange, Bead) {
    let event = json!({"kind": "item", "id": "e", "atMs": 5, "laneTitle": "Release", "itemText": "Ship it",
        "change": "state", "from": "active"});
    match what(with(event, change)) {
        Happened::Item { change, bead, .. } => (change, bead),
        other => panic!("not about an item: {other:?}"),
    }
}

#[test]
fn an_answer_is_shown_only_when_there_is_one() {
    let shown = |more: Value| {
        let page = page(&[with(ask("a", 5), more)], &[]).details.asks();
        (
            page.closed[0].outcome.clone(),
            page.closed[0].answer.clone(),
        )
    };
    assert_eq!(
        shown(json!({})),
        (Outcome::Answered, Some("This one".into()))
    );
    assert_eq!(shown(json!({"answer": null})), (Outcome::Answered, None));
    assert_eq!(shown(json!({"answer": 7})), (Outcome::Answered, None));
    assert_eq!(shown(json!({"answer": " "})), (Outcome::Answered, None));
    assert_eq!(
        shown(json!({"outcome": "dismissed"})),
        (Outcome::Dismissed, None)
    );
    assert_eq!(
        shown(json!({"outcome": "expired"})),
        (Outcome::Expired, None)
    );
    assert_eq!(
        shown(json!({"outcome": "moved", "answer": null})),
        (Outcome::Other("moved".into()), None)
    );
}

#[test]
fn a_closed_question_opens_with_its_whole_text() {
    let phone = page(&[ask("a", 5), ask("b", 4)], &[]);
    let one = phone.details.closed_ask(&"b".into()).expect("the question");
    assert_eq!(
        (one.question.as_str(), one.closed_at),
        ("Which b?", Some(4))
    );
    assert!(phone.details.closed_ask(&"c".into()).is_none());
}

/// The contract wants that. They are no fault, so they aren't counted as unreadable either.
#[test]
fn events_of_an_unknown_kind_are_left_out_without_a_word() {
    let events = [
        said("1", 9),
        json!({"kind": "weather", "id": "2", "atMs": 8}),
        json!({"kind": "lane", "id": "3", "atMs": 7, "change": "painted"}),
        json!({"kind": "item", "id": "4", "atMs": 6, "change": "painted"}),
        said("5", 5),
    ];
    let page = page(&[], &events).details.timeline();
    let ids: Vec<_> = page.events.iter().map(|event| &*event.id).collect();
    assert_eq!((ids, page.unreadable), (vec!["1", "5"], 0));
}

#[test]
fn each_change_of_an_item_is_said() {
    let is = |change: Value, said: ItemChange, bead: Bead| assert_eq!(item(change), (said, bead));
    is(json!({"to": "done"}), ItemChange::Done, Bead::Done);
    is(json!({"to": "active"}), ItemChange::Started, Bead::Active);
    is(json!({"to": "pending"}), ItemChange::PutBack, Bead::Pending);
    is(
        json!({"to": "blocked"}),
        ItemChange::Waits(None),
        Bead::WaitsForOther,
    );
    is(
        json!({"to": "blocked", "wait": 7}),
        ItemChange::Waits(None),
        Bead::Unknown,
    );
    is(
        json!({"to": "frozen"}),
        ItemChange::Other("frozen".into()),
        Bead::Unknown,
    );
    is(json!({}), ItemChange::Changed, Bead::Unknown);
    is(
        json!({"from": "done", "to": "active"}),
        ItemChange::Reopened,
        Bead::Active,
    );
    is(
        json!({"from": "done", "to": "done"}),
        ItemChange::Done,
        Bead::Done,
    );
    is(json!({"from": "done"}), ItemChange::Changed, Bead::Unknown);
    is(
        json!({"change": "removed", "to": "done"}),
        ItemChange::Removed,
        Bead::Unknown,
    );
    is(json!({"change": "added"}), ItemChange::Added, Bead::Unknown);
    is(
        json!({"change": "added", "to": "active"}),
        ItemChange::Added,
        Bead::Active,
    );
}

#[test]
fn a_lane_says_with_how_many_items_it_came() {
    let lane = |more: Value| {
        what(with(
            json!({"kind": "lane", "id": "e", "atMs": 5, "laneTitle": "Release"}),
            more,
        ))
    };
    let title = Some("Release".to_owned().into());
    assert_eq!(
        lane(json!({"change": "added", "itemCount": 3})),
        Happened::LaneAdded {
            title: title.clone(),
            items: Some(3)
        }
    );
    assert_eq!(
        lane(json!({"change": "retired"})),
        Happened::LaneRetired { title }
    );
}

/// The same wait on the board and in its history.
#[test]
fn a_wait_means_the_same_here_as_on_the_board() {
    for (on, reference) in [
        ("user", "ask:a1"),
        ("user", "external:your key"),
        ("ci", "ci:7"),
        ("external", "external:the review"),
        ("external", "external:"),
        ("Bo", "item:ag_bo/it_1"),
        ("ag_bo", "peer:ag_bo"),
        ("worker", "work:wi_1"),
        ("athena", "consult:ct_1"),
        ("flow", "flow:f"),
        ("github", "flow:f"),
    ] {
        let wait = json!({"on": on, "ref": reference});
        let (change, bead) = item(json!({"to": "blocked", "wait": wait}));
        let board = json!({"laneBlocks": [{"id": "l", "title": "Release", "items": [
            {"id": "i", "text": "Ship it", "state": "blocked", "wait": wait}]}]});
        let Ok(Reading::Board(board)) = read_board(board.to_string().as_bytes()) else {
            panic!("a board");
        };
        let row = board.page(0, |_| None, |_| None).lanes[0].items[0].clone();
        let Meta::Waits { target, .. } = row.meta else {
            panic!("it waits");
        };
        assert_eq!(
            (change, bead),
            (ItemChange::Waits(Some(target)), row.bead),
            "{wait}"
        );
    }
    let outside =
        item(json!({"to": "blocked", "wait": {"on": "external", "ref": "external:the review"}}));
    let words = Target::Described("the review".to_owned().into());
    assert_eq!(
        outside,
        (ItemChange::Waits(Some(words)), Bead::WaitsForOther)
    );
}
