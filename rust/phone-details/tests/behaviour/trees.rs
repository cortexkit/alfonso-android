//! Who has started what.

use std::slice::from_ref;

use phone_details::{Tab, WorkKind};

use crate::support::*;

fn campaign(id: &str, began: i64) -> Value {
    with(
        done(id, began),
        json!({"kind": "spec_campaign", "title": format!("Campaign {id}")}),
    )
}

fn is_running(one: Value) -> Value {
    with(one, json!({"status": "dispatch", "endedAtMs": null}))
}

#[test]
fn work_stands_below_the_one_that_has_started_it_and_never_more_than_two_steps_in() {
    let a = campaign("a", 1);
    let b = started_by(done("b", 2), &a);
    let c = started_by(done("c", 3), &b);
    let d = started_by(done("d", 4), &c);
    let e = started_by(done("e", 5), &a);
    let alone = done("alone", 6);
    let phone = Phone::with(&newest(&[alone, e, d, c, b, a], None, &[], &[]));
    assert_eq!(phone.others(), "alone a .e .b ..c ..d");
    // The tree is where its newest work is, so it has that one's day.
    let days: Vec<_> = phone
        .details
        .work()
        .others
        .iter()
        .map(|row| row.day)
        .collect();
    assert_eq!(days, [Some(6), Some(5), Some(5), Some(5), Some(5), Some(5)]);
}

/// Its page wasn't read yet, and the answer sends it along.
#[test]
fn a_parent_from_another_page_is_drawn_and_not_twice_when_its_page_comes() {
    let parent = campaign("c", 1);
    let slice = started_by(done("s", 9), &parent);
    let answer = with(
        newest(&[slice], Some("more"), &[], &[]),
        json!({"parents": [parent]}),
    );
    let mut phone = Phone::with(&answer);
    assert_eq!(phone.others(), "c .s");
    phone.reads_older(Tab::Work, &later(&[done("x", 5), parent], None));
    assert_eq!(phone.others(), "c .s x");
}

#[test]
fn above_running_work_a_parent_that_doesnt_run_is_only_named() {
    let parent = campaign("c", 1);
    let slice = started_by(runs("s", 9), &parent);
    let answer = newest(
        &[slice.clone(), parent.clone()],
        None,
        from_ref(&slice),
        &[],
    );
    let phone = Phone::with(&answer);
    assert_eq!(phone.ids(), ["s", "", "c"]);
    assert_eq!(phone.row("s").of, Some("Campaign c".to_owned().into()));

    // Paused isn't running either.
    let paused = with(
        parent.clone(),
        json!({"status": "paused", "endedAtMs": null}),
    );
    let phone = Phone::with(&newest(&[], None, from_ref(&slice), &[paused]));
    assert_eq!(phone.ids(), ["s", "c", ""]);
    assert_eq!(phone.row("s").of, Some("Campaign c".to_owned().into()));

    let phone = Phone::with(&newest(&[], None, &[slice, is_running(parent)], &[]));
    assert_eq!(phone.ids(), ["c .s", "", ""]);
    assert_eq!(phone.row("s").of, None);
}

#[test]
fn a_parent_that_is_on_top_isnt_drawn_below_once_more() {
    let parent = is_running(campaign("c", 1));
    let slice = started_by(done("s", 9), &parent);
    let phone = Phone::with(&newest(&[slice, parent.clone()], None, &[parent], &[]));
    assert_eq!(phone.ids(), ["c", "", "s"]);
    assert_eq!(phone.row("s").of, Some("Campaign c".to_owned().into()));
}

#[test]
fn a_parent_that_nobody_has_sent_is_named() {
    let slice = started_by(done("s", 9), &campaign("c", 1));
    assert_eq!(
        Phone::with(&newest(&[slice], None, &[], &[])).row("s").of,
        Some("Campaign c".to_owned().into())
    );
}

#[test]
fn a_parent_of_another_kind_is_drawn_also_when_its_kind_isnt_chosen() {
    let parent = campaign("c", 1);
    let slice = started_by(done("s", 9), &parent);
    let mut phone = Phone::with(&newest(&[slice.clone(), parent.clone()], None, &[], &[]));
    let request = phone
        .details
        .choose(Some(WorkKind::Mason), &phone.habits)
        .expect("a request");
    // Also while the answer is on its way.
    assert_eq!(phone.others(), "c .s");
    let answer = with(
        newest(&[slice], None, &[], &[]),
        json!({"parents": [parent]}),
    );
    phone.is_answered(&request, &answer);
    assert_eq!(phone.others(), "c .s");
}

#[test]
fn two_kinds_can_share_an_id() {
    let mason = done("1", 9);
    let consult = with(done("1", 5), json!({"kind": "consult"}));
    let child = started_by(done("2", 10), &consult);
    let phone = Phone::with(&newest(&[child, mason, consult], None, &[], &[]));
    assert_eq!(phone.others(), "1 .2 1");
    let page = phone.details.work();
    assert_eq!(page.others[0].key.kind, WorkKind::Consult);
    assert_eq!(page.unreadable, 0);
}

#[test]
fn work_that_has_started_itself_or_each_other_is_all_there_once() {
    let itself = started_by(done("1", 9), &done("1", 9));
    let (a, b) = (done("a", 5), done("b", 4));
    let both = [itself, started_by(a.clone(), &b), started_by(b, &a)];
    assert_eq!(
        Phone::with(&newest(&both, None, &[], &[])).others(),
        "1 b .a"
    );
    assert_eq!(
        Phone::with(&newest(&both, None, &both, &[])).ids(),
        ["1 b .a", "", ""]
    );
}

#[test]
fn a_day_never_comes_twice() {
    let queued = |id: &str| {
        with(
            done(id, 0),
            json!({"status": "pending", "startedAtMs": null, "endedAtMs": null}),
        )
    };
    // The work that began at 7 stands below, although the computer has it later than its neighbour.
    let list = [
        queued("q"),
        done("a", 9),
        queued("r"),
        done("b", 5),
        done("c", 7),
        queued("s"),
    ];
    let phone = Phone::with(&newest(&list, None, &[], &[]));
    assert_eq!(phone.others(), "q a r b c s");
    let days: Vec<_> = phone
        .details
        .work()
        .others
        .iter()
        .map(|row| row.day)
        .collect();
    assert_eq!(days, [Some(9), Some(9), Some(5), Some(5), Some(5), None]);

    // The next one that has a day can also be one that stands on top.
    let phone = Phone::with(&newest(
        &[queued("q"), runs("a", 9)],
        None,
        &[runs("a", 9)],
        &[],
    ));
    assert_eq!(phone.row("q").day, Some(9));
}
