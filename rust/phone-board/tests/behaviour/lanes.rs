//! The order of the lanes, which of them start open, and which rest.

use phone_board::{Running, WorkKind};

use crate::support::*;

#[test]
fn what_waits_for_the_person_leads_then_what_is_late_then_what_changed_last() {
    let late = |id| with(item(id, "active"), json!({"eta_ms": NOW - 1}));
    let page = page_at(
        NOW,
        &[
            lane("calm", NOW - 1, &[item("1", "active")]),
            lane("late old", NOW - 9, &[late("1")]),
            lane("yours old", NOW - 90, &[item("1", "active"), for_you("2")]),
            lane("done", NOW, &[item("1", "done")]),
            lane("late", NOW - 8, &[late("1")]),
            lane("yours", NOW - 80, &[for_you("1")]),
        ],
    );
    let order = ["yours", "yours old", "late", "late old", "done", "calm"];
    assert_eq!(ids(&page.lanes), order);
    let open: Vec<bool> = page.lanes.iter().map(|lane| lane.starts_open).collect();
    assert_eq!(open, [true, true, true, true, false, false]);
    let yours: Vec<bool> = page.lanes.iter().map(|lane| lane.waits_for_you).collect();
    assert_eq!(yours, [true, true, false, false, false, false]);
}

#[test]
fn lanes_of_the_same_moment_keep_the_order_of_the_computer() {
    let at = |id, at| lane(id, at, &[item("1", "active")]);
    let no_time = with(at("no time", 0), json!({"updated_at_ms": null}));
    let page = page_at(
        NOW,
        &[no_time, at("b", 5), at("c", 5), at("a", 5), at("0", 0)],
    );
    assert_eq!(ids(&page.lanes), ["b", "c", "a", "0", "no time"]);
    assert_eq!(page.lanes[4].changed_at, None);
}

#[test]
fn finished_items_come_first_and_both_halves_keep_their_order() {
    let items = [
        item("a", "active"),
        item("b", "done"),
        item("c", "pending"),
        item("d", "done"),
        item("e", "new word"),
    ];
    let lane = lane_at(NOW, lane("l", NOW, &items));
    let order: Vec<&str> = lane.items.iter().map(|item| &*item.id).collect();
    assert_eq!(order, ["b", "d", "a", "c", "e"]);
    assert_eq!(lane.finished, 2);
}

#[test]
fn an_answered_question_lifts_and_opens_no_lane() {
    let answered = waits(
        "1",
        json!({"on": "user", "ref": "ask:a", "ref_state": "terminal"}),
    );
    let page = page_at(
        NOW,
        &[
            lane("answered", NOW - 1, &[answered]),
            lane("newer", NOW, &[item("1", "active")]),
        ],
    );
    assert_eq!(ids(&page.lanes), ["newer", "answered"]);
    assert!(!page.lanes[1].waits_for_you && !page.lanes[1].starts_open);
}

/// The computer should not send either, and only the first would lift a lane for something that is over.
#[test]
fn a_wait_on_a_finished_item_counts_for_nothing_and_on_an_active_one_it_counts() {
    let you = json!({"wait": {"on": "user", "ref": "ask:a", "ref_state": "pending"}});
    let finished = lane_at(NOW, lane("l", NOW, &[with(item("1", "done"), you.clone())]));
    assert!(!finished.waits_for_you && !finished.starts_open);
    let active = lane_at(NOW, lane("l", NOW, &[with(item("1", "active"), you)]));
    assert!(active.waits_for_you && active.starts_open);
}

#[test]
fn a_lane_rests_only_while_its_first_date_is_more_than_a_day_away() {
    let lanes = |first| {
        [lane(
            "l",
            NOW,
            &[
                item("0", "done"),
                due_by_wait("1", NOW + 9 * DAY),
                due_by_wait("2", first),
            ],
        )]
    };
    let page = page_at(NOW, &lanes(NOW + DAY));
    assert_eq!((ids(&page.lanes), later_ids(&page)), (vec!["l"], vec![]));
    assert!(!page.lanes[0].starts_open);

    let page = page_at(NOW, &lanes(NOW + DAY + 1));
    assert_eq!((ids(&page.lanes), later_ids(&page)), (vec![], vec!["l"]));
    assert_eq!(page.later[0].next, NOW + DAY + 1);
    assert_eq!(page.changes_at, Some(NOW + 1));
    assert!(page.later[0].lane.starts_open);
}

#[test]
fn one_item_that_could_go_on_keeps_a_lane_from_resting() {
    let far = NOW + 3 * DAY;
    let rests = |other: Value| {
        let page = page_at(NOW, &[lane("l", NOW, &[due_by_wait("1", far), other])]);
        page.later.len() == 1
    };
    let changed = |more| with(due_by_wait("2", far), more);
    assert!(rests(due_by_wait("2", far)));
    assert!(rests(item("2", "done")));
    assert!(!rests(item("2", "active")));
    assert!(!rests(changed(json!({"state": "pending"}))));
    assert!(!rests(changed(json!({"state": "new word"}))));
    assert!(!rests(changed(json!({"eta_ms": null}))));
    for guessed in ["manual", "wait_unresolved", "new word"] {
        assert!(!rests(changed(json!({"eta_source": guessed}))), "{guessed}");
    }
    assert!(!rests(changed(json!({"eta_source": null}))));
    // It has ended, so its Fonso can go on.
    let ended = json!({"wait": {"on": "Bo", "ref": "item:ag_bo/1", "ref_state": "terminal"}});
    assert!(!rests(changed(ended)));
    // Nobody knows what these are.
    assert!(!rests(changed(json!({"wait": 7}))));
    assert!(!rests(json!({"id": "2"})));
}

#[test]
fn a_lane_that_waits_for_the_person_never_rests() {
    let question = with(
        for_you("1"),
        json!({"eta_ms": NOW + 9 * DAY, "eta_source": "wait"}),
    );
    let page = page_at(NOW, &[lane("l", NOW, &[question])]);
    assert_eq!((ids(&page.lanes), later_ids(&page)), (vec!["l"], vec![]));
    assert!(page.lanes[0].starts_open);
}

#[test]
fn lanes_without_open_items_do_not_rest() {
    let page = page_at(
        NOW,
        &[lane("empty", 2, &[]), lane("done", 1, &[item("1", "done")])],
    );
    assert_eq!(ids(&page.lanes), ["empty", "done"]);
    assert_eq!(page.changes_at, None);
}

#[test]
fn resting_lanes_have_the_order_of_the_others_and_not_of_their_dates() {
    let rests = |id, changed, days| lane(id, changed, &[due_by_wait("1", NOW + days * DAY)]);
    let page = page_at(NOW, &[rests("a", 1, 2), rests("b", 3, 9), rests("c", 2, 5)]);
    assert_eq!(later_ids(&page), ["b", "c", "a"]);
}

#[test]
fn running_work_counts_once_and_not_for_resting_lanes() {
    let attached = |lane, works: Value| with(lane, json!({"attached": works}));
    let page = page_at(
        NOW,
        &[
            attached(
                lane("a", 2, &[]),
                json!([
                    {"kind": "review", "id": "1"},
                    {"kind": "consult", "id": "1", "terminal": false},
                    {"kind": "work", "id": "1", "terminal": null},
                    {"kind": "work", "id": "2", "terminal": true},
                    {"kind": "work"}, 7,
                ]),
            ),
            attached(
                lane("b", 1, &[]),
                json!([{"kind": "work", "id": "1"}, {"kind": "work", "id": "3"}, {"kind": "work", "id": "3"}]),
            ),
            attached(
                lane("rests", 0, &[due_by_wait("1", NOW + 2 * DAY)]),
                json!([{"kind": "work", "id": "4"}]),
            ),
        ],
    );
    let running = |kind, count| Running { kind, count };
    let other = || WorkKind::Other("review".into());
    assert_eq!(
        page.running,
        [
            running(WorkKind::Worker, 2),
            running(WorkKind::Consult, 1),
            running(other(), 1)
        ]
    );
    assert_eq!(
        *page.lanes[0].running,
        [
            running(WorkKind::Worker, 1),
            running(WorkKind::Consult, 1),
            running(other(), 1)
        ]
    );
    assert_eq!(*page.lanes[1].running, [running(WorkKind::Worker, 2)]);
    assert_eq!(*page.later[0].lane.running, [running(WorkKind::Worker, 1)]);
}
