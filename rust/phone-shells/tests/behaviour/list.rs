//! The list: when it appears, what its rows say, what it's asked for, and what becomes of it when the way to the computer breaks.

use phone_shells::{Choice, Event, Failure, How, ListState, Order, Phase, Place, Who};

use crate::support::*;

#[test]
fn the_list_appears_with_the_last_part_of_the_first_answer() {
    let mut phone = Phone::new(Choice::Own);
    let (watch, params) = phone.takes_watch("shells.watch");
    assert_eq!(
        params,
        json!({"agent_ids": [FONSO], "include_workers": false})
    );
    phone.notice(watch, &part(0, false, &[runs("a")]));
    // Something that happens in between belongs to the list that is still coming.
    phone.notice(watch, &upsert(&runs("b")));
    let list = phone.list.clone().unwrap();
    assert_eq!(
        (list.state, list.runs, list.rows.len()),
        (ListState::Reading, None, 0)
    );
    phone.notice(watch, &part(1, true, &[runs("c")]));
    let list = phone.list.clone().unwrap();
    assert_eq!((list.state, list.runs), (ListState::Current, Some(3)));
    assert_eq!(phone.tasks(), ["a", "b", "c"]);
}

#[test]
fn a_first_answer_that_breaks_off_leaves_no_half_of_a_list() {
    let mut phone = Phone::new(Choice::Own);
    let watch = phone.takes_watch("shells.watch").0;
    phone.notice(watch, &part(0, false, &[runs("a")]));
    phone.breaks(watch, Failure::Lost);
    let list = phone.list.clone().unwrap();
    assert_eq!(
        (list.state, list.runs, list.rows.len()),
        (ListState::Failed, None, 0)
    );
    phone.wait(SECOND);
    let watch = phone.takes_watch("shells.watch").0;
    phone.notice(watch, &part(0, false, &[runs("b")]));
    assert_eq!(phone.list.as_ref().unwrap().rows.len(), 0);
    phone.notice(watch, &part(1, true, &[]));
    assert_eq!(
        (phone.tasks(), phone.state()),
        (vec!["b"], ListState::Current)
    );
}

#[test]
fn a_later_reading_that_fails_leaves_the_rows_and_says_so() {
    let mut phone = Phone::new(Choice::Own);
    let watch = phone.takes_watch("shells.watch").0;
    phone.notice(watch, &whole(&[runs("a")]));
    phone.breaks(watch, Failure::Lost);
    // The next watch is still to be tried.
    assert_eq!(
        (phone.tasks(), phone.state()),
        (vec!["a"], ListState::Older)
    );
    phone.wait(SECOND);
    let watch = phone.takes_watch("shells.watch").0;
    phone.notice(watch, &part(0, false, &[runs("b")]));
    phone.breaks(watch, Failure::Refused("busy".into()));
    assert_eq!(
        (phone.tasks(), phone.state()),
        (vec!["a"], ListState::Failed)
    );
    phone.wait(2 * SECOND);
    let watch = phone.takes_watch("shells.watch").0;
    assert_eq!(
        phone.state(),
        ListState::Failed,
        "it's right only when a list is here"
    );
    phone.notice(watch, &whole(&[runs("b")]));
    assert_eq!(
        (phone.tasks(), phone.state()),
        (vec!["b"], ListState::Current)
    );
}

#[test]
fn a_list_whose_parts_come_in_the_wrong_order_is_read_again() {
    let mut phone = Phone::with(&[runs("a")]);
    let watch = phone_shells::Number(1);
    phone.notice(watch, &part(0, false, &[runs("b")]));
    phone.notice(watch, &part(2, true, &[runs("c")]));
    assert_eq!(phone.orders, [Order::Close(watch)]);
    assert_eq!(
        (phone.tasks(), phone.state()),
        (vec!["a"], ListState::Failed)
    );
    phone.wait(SECOND);
    phone.takes_watch("shells.watch");
}

#[test]
fn what_runs_stands_first_and_the_newest_above() {
    let at = |row: Value, began: i64| with(row, json!({"started_at_ms": BEGAN + began}));
    let over = |task: &str, end: i64| with(ended(task, 0), json!({"ended_at_ms": BEGAN + end}));
    let waits = with(runs("waits"), json!({"state": "queued"}));
    let phone = Phone::with(&[
        over("ended first", 1_000),
        at(runs("old"), 10),
        over("ended last", 9_000),
        at(runs("new"), 30),
        at(waits, 20),
    ]);
    assert_eq!(
        phone.tasks(),
        ["new", "waits", "old", "ended last", "ended first"]
    );
    assert_eq!(
        phone.list.unwrap().runs,
        Some(3),
        "what waits to start isn't over"
    );
}

#[test]
fn each_end_has_its_word() {
    let end = |more: Value| {
        let row = with(ended("a", 0), json!({"exit": {}}));
        Phone::with(&[with(row, more)]).how("a")
    };
    assert_eq!(end(json!({"exit": {"code": 1}})), How::Exit(1));
    assert_eq!(end(json!({"exit": {"signal": 9}})), How::Signal(9));
    assert_eq!(end(json!({})), How::Finished);
    assert_eq!(end(json!({"end_reason": "timed_out"})), How::TimedOut);
    for word in ["killed", "cancelled", "folder_access_revoked"] {
        assert_eq!(end(json!({"end_reason": word})), How::Stopped);
    }
    assert_eq!(
        end(json!({"end_reason": "killed", "stopped_by": "person"})),
        How::StoppedByYou
    );
    assert_eq!(
        end(json!({"end_reason": "killed", "stopped_by": "agent"})),
        How::Stopped
    );
    assert_eq!(
        end(json!({"end_reason": "lost", "stopped_by": "person"})),
        How::Lost
    );
    assert_eq!(end(json!({"end_reason": "evaporated"})), How::Ended);
    assert_eq!(end(json!({"end_reason": null})), How::Ended);
    let red: Vec<How> = [
        How::Exit(0),
        How::Exit(2),
        How::Signal(9),
        How::TimedOut,
        How::Lost,
    ]
    .into_iter()
    .filter(|how| how.is_red())
    .collect();
    assert_eq!(red, [How::Exit(2)]);
}

#[test]
fn a_row_says_who_where_and_what() {
    let row = |more: Value| {
        let phone = Phone::with(&[with(runs("a"), more)]);
        phone.list.unwrap().rows[0].clone()
    };
    let nameless = row(json!({"title": " ", "command": "cd /work\n  make all\r\n\nmake test\n"}));
    assert_eq!(
        (nameless.title.as_deref(), &*nameless.command),
        (None, "cd /work make all make test")
    );
    assert_eq!(
        (&nameless.who, nameless.place),
        (&Who::Fonso, Place::Computer)
    );
    let place = |phase: &str| {
        row(json!({"kind": "remote", "remote": {"job_id": "j", "phase": phase}})).place
    };
    assert_eq!(
        place("submitting"),
        Place::BuildServer(Some(Phase::Sending))
    );
    assert_eq!(
        place("waiting_on_runner"),
        Place::BuildServer(Some(Phase::WaitsForServer))
    );
    assert_eq!(place("thinking"), Place::BuildServer(None));
    let new = row(json!({"state": "hibernating"}));
    assert_eq!(new.how, How::Open, "nobody has said that it's over");
}

#[test]
fn another_fonso_never_stands_in_the_list() {
    let other = json!({"holder": {"kind": "agent", "agent_id": "agent-bea"}});
    let nobody = json!({"holder": {"kind": "unattributed", "harness": "opencode"}});
    let phone = Phone::with(&[with(runs("a"), other), with(runs("b"), nobody), runs("c")]);
    assert_eq!(phone.tasks(), ["c"]);
}

#[test]
fn a_command_becomes_quiet_by_the_time_alone_and_runs_again_with_its_next_word() {
    // Ten seconds have gone since it has printed.
    let mut phone = Phone::with(&[runs("a")]);
    let watch = phone_shells::Number(1);
    assert_eq!(phone.pages.wake_at(), Some(50 * SECOND));
    assert_eq!(phone.wait(50 * SECOND - 1), []);
    assert_eq!(phone.how("a"), How::Running { since: BEGAN });
    assert_eq!(phone.wait(1).len(), 1);
    assert_eq!(phone.how("a"), How::Quiet { since: BEGAN });
    assert_eq!(phone.pages.wake_at(), None);
    assert_eq!(
        phone.wait(3_600 * SECOND),
        [],
        "the screen counts the minutes by itself"
    );

    let prints = json!({"revision": 2, "last_output_at_ms": phone.now.real});
    assert!(
        phone
            .notice(watch, &upsert(&with(runs("a"), prints)))
            .list
            .is_some()
    );
    assert_eq!(phone.how("a"), How::Running { since: BEGAN });
}

#[test]
fn nothing_becomes_quiet_while_nobody_tells_what_it_does() {
    let mut phone = Phone::with(&[runs("a")]);
    phone.give(Event::Answers {
        computer: STUDIO,
        answers: false,
    });
    assert!(phone.list.as_ref().unwrap().is_silent);
    phone.wait(600 * SECOND);
    assert_eq!(phone.how("a"), How::Running { since: BEGAN });
    phone.give(Event::Answers {
        computer: STUDIO,
        answers: true,
    });
    assert_eq!(phone.how("a"), How::Quiet { since: BEGAN });

    // The same while the app is in the back.
    let mut phone = Phone::with(&[runs("a")]);
    phone.give(Event::Back);
    phone.wait(600 * SECOND);
    phone.give(Event::Front);
    assert_eq!(phone.how("a"), How::Running { since: BEGAN });
}

#[test]
fn an_older_computer_is_asked_for_its_list_every_five_seconds() {
    let mut phone = Phone::new(Choice::WithWorkers);
    let watch = phone.takes_watch("shells.watch").0;
    phone.breaks(watch, Failure::Refused("fed_not_exposed".into()));
    let (first, params) = phone.takes_ask();
    assert_eq!(
        params,
        json!({"agent_ids": [FONSO], "include_workers": true})
    );
    phone.pass(SECOND);
    phone.answer(
        first,
        &json!({"rows": [runs("a")], "next_cursor": "after-a"}),
    );
    assert_eq!(phone.state(), ListState::Reading, "a page isn't the list");
    let (second, params) = phone.takes_ask();
    assert_eq!(params["cursor"], "after-a");
    phone.answer(second, &json!({"rows": [runs("b")]}));
    assert_eq!(
        (phone.tasks(), phone.state()),
        (vec!["a", "b"], ListState::Current)
    );

    phone.wait(4 * SECOND - 1);
    assert!(phone.orders.is_empty());
    phone.wait(1);
    let next = phone.takes_ask().0;
    assert_eq!(
        phone
            .answer(next, &json!({"rows": [runs("a"), runs("b")]}))
            .list,
        None
    );
    phone.wait(5 * SECOND);
    // A reading that fails in its middle leaves the rows.
    let next = phone.takes_ask().0;
    phone.answer(next, &json!({"rows": [], "next_cursor": "more"}));
    let next = phone.takes_ask().0;
    phone.give(Event::TooSlow(next));
    assert_eq!(
        (phone.tasks(), phone.state()),
        (vec!["a", "b"], ListState::Failed)
    );
    phone.wait(SECOND);
    let next = phone.takes_ask().0;
    phone.answer(next, &json!({"rows": [runs("b")]}));
    assert_eq!(
        (phone.tasks(), phone.state()),
        (vec!["b"], ListState::Current)
    );

    // A new session can be with a newer version.
    phone.session(STUDIO, None);
    phone.session(STUDIO, Some(2));
    phone.takes_watch("shells.watch");
}

#[test]
fn of_a_very_long_list_ten_pages_are_read_and_it_says_so() {
    let mut phone = Phone::new(Choice::Own);
    let watch = phone.takes_watch("shells.watch").0;
    phone.breaks(watch, Failure::Refused("unknown_method".into()));
    for page in 0..10 {
        let number = phone.takes_ask().0;
        let rows: Vec<Value> = (0..50).map(|nth| runs(&format!("{page}-{nth}"))).collect();
        phone.answer(
            number,
            &json!({"rows": rows, "next_cursor": format!("{page}")}),
        );
    }
    assert!(phone.orders.is_empty());
    let list = phone.list.clone().unwrap();
    assert_eq!(
        (list.rows.len(), list.cut, list.state),
        (500, Some(500), ListState::Current)
    );

    // What isn't among them may still be there, so an open page doesn't say that it's gone.
    let _output = phone.opens("9-49");
    phone.wait(5 * SECOND);
    for page in 0..10 {
        let number = phone.takes_ask().0;
        phone.answer(
            number,
            &json!({"rows": [runs(&format!("n{page}"))], "next_cursor": "x"}),
        );
    }
    assert_eq!(phone.page().said, None);
}

#[test]
fn another_choice_begins_anew_and_is_kept_for_the_next_fonso() {
    let mut phone = Phone::with(&[runs("a")]);
    phone.give(Event::Chosen(Choice::WithWorkers));
    let list = phone.list.clone().unwrap();
    assert_eq!(
        (list.state, list.runs, list.rows.len()),
        (ListState::Reading, None, 0)
    );
    assert_eq!(
        phone.takes(|order| matches!(order, Order::Close(_))).len(),
        1
    );
    let (_, params) = phone.takes_watch("shells.watch");
    assert_eq!(params["include_workers"], true);
    phone.give(Event::Left);
    let fonso = "agent-bea".into();
    let at = Some(STUDIO);
    phone.give(Event::Opened { fonso, at });
    let (_, params) = phone.takes_watch("shells.watch");
    assert_eq!(
        params,
        json!({"agent_ids": ["agent-bea"], "include_workers": true})
    );
}

#[test]
fn a_fonso_that_moves_leaves_no_row_behind() {
    let mut phone = Phone::with(&[runs("a")]);
    let old = phone_shells::Number(1);
    phone.moved(None);
    assert_eq!(phone.orders, [Order::Close(old)]);
    assert_eq!(
        (phone.tasks(), phone.state()),
        (vec!["a"], ListState::Older)
    );
    phone.orders.clear();
    phone.session(LAPTOP, Some(5));
    phone.moved(Some(LAPTOP));
    let list = phone.list.clone().unwrap();
    assert_eq!(
        (list.computer, list.runs, list.rows.len()),
        (Some(LAPTOP), None, 0)
    );
    // What was on its way from the old one is too late.
    assert_eq!(phone.notice(old, &upsert(&runs("late"))).list, None);
    let watch = phone.takes_watch("shells.watch").0;
    phone.notice(watch, &whole(&[runs("b")]));
    assert_eq!(phone.tasks(), ["b"]);

    // Where it was is unknown for a moment, and then it's still there.
    phone.moved(None);
    phone.moved(Some(LAPTOP));
    assert_eq!(phone.tasks(), ["b"]);
    phone.takes_watch("shells.watch");
}

#[test]
fn nothing_is_open_while_nobody_looks_and_the_number_stays_with_the_page() {
    let mut phone = Phone::with(&[runs("a")]);
    let watch = phone_shells::Number(1);
    phone.give(Event::Hidden);
    assert_eq!(phone.orders, [Order::Close(watch)]);
    assert_eq!(phone.list.as_ref().unwrap().runs, Some(1));
    assert_eq!(phone.pages.wake_at(), None);
    phone.orders.clear();
    phone.session(STUDIO, Some(2));
    assert!(phone.orders.is_empty());
    phone.open();
    phone.takes_watch("shells.watch");
    phone.give(Event::Back);
    phone.session(STUDIO, Some(3));
    assert_eq!(phone.asked(), []);
    phone.give(Event::Front);
    phone.takes_watch("shells.watch");
    phone.give(Event::Left);
    assert_eq!(phone.asked(), []);
    assert_eq!(phone.pages.wake_at(), None);
    assert!(!phone.pages.has_news());
}
