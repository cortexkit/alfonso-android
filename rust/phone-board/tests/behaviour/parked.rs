//! Questions that the person has put off: "answer later". Nothing is needed from them for these now.

use phone_board::{
    Bead, ChainEnd, ChainTarget, Item, Meta, Millis, Page, Parked, QuestionId, Target,
};

use crate::support::*;

const SINCE: Millis = NOW - 5 * DAY;

/// The page when the person has put off the question `ask_1`.
fn page(now: Millis, lanes: &[Value]) -> Page {
    held(&answer(lanes)).page(now, nobody, put_off)
}

fn put_off(question: &QuestionId) -> Option<Parked> {
    (question.as_str() == "ask_1").then_some(Parked { since: Some(SINCE) })
}

fn row(one: Value) -> Item {
    page(NOW, &[lane("l", NOW, &[one])]).lanes[0].items[0].clone()
}

fn for_you_about(id: &str, question: &str) -> Value {
    waits(id, json!({"on": "user", "ref": format!("ask:{question}")}))
}

fn your_answer(question: &str, parked: Option<Parked>) -> Target {
    Target::YourAnswer {
        question: Some(question.into()),
        parked,
    }
}

#[test]
fn an_item_that_waits_for_it_waits_like_any_other_and_says_since_when() {
    let item = row(for_you("1"));
    assert_eq!(item.bead, Bead::WaitsForOther);
    let parked = Some(Parked { since: Some(SINCE) });
    let expected = Meta::Waits {
        target: your_answer("ask_1", parked),
        since: Some(NOW - HOUR),
    };
    assert_eq!(item.meta, expected);
    // A time that is over counts again, because nothing stands before it any more.
    let late = with(for_you("1"), json!({"eta_ms": NOW - 1}));
    assert_eq!(row(late).bead, Bead::Overdue);
}

#[test]
fn it_is_put_off_also_when_nobody_can_say_since_when() {
    let board = held(&answer(&[lane("l", NOW, &[for_you("1")])]));
    let page = board.page(NOW, nobody, |_| Some(Parked { since: None }));
    assert_eq!(page.lanes[0].items[0].bead, Bead::WaitsForOther);
    assert!(!page.lanes[0].waits_for_you);
}

#[test]
fn it_neither_lifts_nor_opens_its_lane() {
    let lanes = [
        lane("other", NOW, &[item("1", "active")]),
        lane("put off", NOW - 1, &[for_you("1")]),
        lane("asks", NOW - 2, &[for_you_about("1", "ask_2")]),
        lane(
            "both",
            NOW - 3,
            &[for_you("1"), for_you_about("2", "ask_2")],
        ),
    ];
    let page = page(NOW, &lanes);
    assert_eq!(ids(&page.lanes), ["asks", "both", "other", "put off"]);
    let last = &page.lanes[3];
    assert!(!last.waits_for_you && !last.starts_open);
    assert!(page.lanes[1].waits_for_you && page.lanes[1].starts_open);
}

#[test]
fn its_lane_rests_by_the_rule_for_all_lanes() {
    let far = |more| with(for_you("1"), more);
    let by_wait = json!({"eta_ms": NOW + DAY + 1, "eta_source": "wait"});
    let rests = lane("l", NOW, &[far(by_wait.clone())]);
    let page_of = |lane: &Value| page(NOW, std::slice::from_ref(lane));
    assert_eq!(later_ids(&page_of(&rests)), ["l"]);
    assert!(!page_of(&rests).later[0].lane.waits_for_you);
    // When it isn't put off, a lane that waits for the person never rests.
    assert_eq!(later_ids(&page_at(NOW, &[rests])), [""; 0]);

    let guessed = json!({"eta_ms": NOW + 2 * DAY, "eta_source": "manual"});
    let soon = json!({"eta_ms": NOW + DAY, "eta_source": "wait"});
    let asks_more = lane(
        "l",
        NOW,
        &[
            far(by_wait.clone()),
            with(for_you_about("2", "ask_2"), by_wait),
        ],
    );
    for stays in [
        lane("l", NOW, &[far(guessed)]),
        lane("l", NOW, &[far(soon)]),
        lane("l", NOW, &[for_you("1")]),
        asks_more,
    ] {
        assert_eq!(later_ids(&page_of(&stays)), [""; 0], "{stays}");
    }
}

#[test]
fn a_wait_that_has_ended_isnt_put_off_any_more() {
    let ended = json!({"on": "user", "ref": "ask:ask_1", "ref_state": "terminal"});
    let expected = Meta::WaitEnded {
        target: your_answer("ask_1", None),
        since: None,
        removed: false,
    };
    assert_eq!(row(waits("1", ended)).meta, expected);
}

/// Without the question's id nobody can say whether it's the one.
#[test]
fn what_names_no_question_still_waits_for_the_person() {
    for reference in [json!("external:Sign the paper"), json!(null), json!("ask:")] {
        let wait = json!({"on": "user", "ref": reference});
        assert_eq!(row(waits("1", wait)).bead, Bead::WaitsForYou, "{reference}");
    }
}

#[test]
fn the_end_of_a_chain_says_it_too() {
    let chained = |question: &str| {
        let root =
            json!({"kind": "ask", "ref": format!("ask:{question}"), "ask": {"id": question}});
        let wait = json!({"on": "Bo", "ref": "item:ag_bo/it_1", "root": root});
        row(waits("1", wait)).chain_end
    };
    let end = |question: &str, parked| {
        let target = ChainTarget::Question {
            question: question.into(),
            parked,
        };
        Some(ChainEnd {
            target,
            since: None,
        })
    };
    let parked = Some(Parked { since: Some(SINCE) });
    assert_eq!(chained("ask_1"), end("ask_1", parked));
    assert_eq!(chained("ask_2"), end("ask_2", None));
}

#[test]
fn putting_it_off_changes_exactly_the_lanes_that_wait_for_it() {
    let root = json!({"kind": "ask", "ref": "ask:ask_1", "ask": {"id": "ask_1"}});
    let chained = json!({"on": "Bo", "ref": "item:ag_bo/it_1", "root": root});
    let lanes = [
        lane("waits", NOW, &[item("1", "active"), for_you("2")]),
        lane("chained", NOW, &[waits("1", chained)]),
        lane("other question", NOW, &[for_you_about("1", "ask_2")]),
        lane("other", NOW, &[item("1", "active")]),
    ];
    let (before, after) = (page_at(NOW, &lanes), page(NOW, &lanes));
    let find = |page: &Page, id: &str| {
        let mut lanes = page.lanes.iter();
        lanes.find(|lane| &*lane.id == id).cloned().expect("a lane")
    };
    let changed = ["waits", "chained", "other question", "other"]
        .into_iter()
        .filter(|id| find(&before, id) != find(&after, id));
    assert_eq!(changed.collect::<Vec<_>>(), ["waits", "chained"]);
}
