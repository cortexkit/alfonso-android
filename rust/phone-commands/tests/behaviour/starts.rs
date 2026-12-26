//! What a new start does with a run that was out.

use phone_commands::{Event, How, Kept, OpenRun, Order, PressId, RunEnd, WhyNothing};
use serde_json::json;

use crate::support::{MINUTE, Phone, REAL, STUDIO, chat, entry, key, runs, said};

fn kept(press: u64) -> Kept {
    Kept {
        press: PressId(press),
        chat: chat("ses_1"),
        command: key("garden", "water"),
        title: "Water the garden".into(),
        pressed: REAL - MINUTE,
    }
}

fn started() -> Phone {
    let phone = Phone::found(vec![kept(5)]);
    assert_eq!(
        phone.said,
        [Order::Look(PressId(5))],
        "it looks once, and sends nothing"
    );
    phone
}

#[test]
fn its_chat_says_that_it_is_open_until_somebody_knows() {
    let mut phone = started();
    phone.event(Event::Session(STUDIO.into(), true));
    phone.event(Event::Open(chat("ses_2")));
    assert_eq!(phone.page().open_run, None);
    phone.event(Event::Open(chat("ses_1")));
    let run = OpenRun {
        key: key("garden", "water"),
        title: "Water the garden".into(),
    };
    assert_eq!(phone.page().open_run, Some(run));
    phone.ends(5, said(&json!({"outcome": "applied"})));
    assert_eq!(phone.said, [Order::Unkeep(PressId(5))]);
    let page = phone.page();
    assert_eq!(
        (page.open_run, page.end.expect("an end").how),
        (None, How::Applied)
    );
}

#[test]
fn every_end_of_the_look_is_told_as_it_is() {
    for (end, how) in [
        (RunEnd::NotSent, How::NothingRan(WhyNothing::NotReached)),
        (RunEnd::Open { body: None }, How::Open),
        (
            said(&json!({"outcome": "preview_stale"})),
            How::NothingRan(WhyNothing::Stale),
        ),
        (said(&json!({"outcome": "scheduled"})), How::Scheduled),
    ] {
        let mut phone = started();
        phone.event(Event::Open(chat("ses_1")));
        phone.ends(5, end);
        assert_eq!(phone.page().end.expect("an end").how, how);
        assert!(runs(&phone.said).is_empty());
    }
}

#[test]
fn its_end_waits_ten_minutes_for_the_person() {
    let mut phone = started();
    phone.wait(MINUTE);
    phone.ends(5, said(&json!({"outcome": "applied"})));
    phone.wait(10 * MINUTE - 1);
    phone.event(Event::Open(chat("ses_1")));
    assert!(phone.page().end.is_some());

    let mut phone = started();
    phone.ends(5, said(&json!({"outcome": "applied"})));
    phone.wait(10 * MINUTE);
    assert_eq!(phone.said, [Order::Unkeep(PressId(5))]);
    phone.event(Event::Open(chat("ses_1")));
    assert_eq!(phone.page().end, None);
}

#[test]
fn two_ends_are_read_one_after_the_other() {
    let mut phone = Phone::found(vec![kept(5), kept(6)]);
    phone.event(Event::Open(chat("ses_1")));
    phone.ends(6, said(&json!({"outcome": "applied"})));
    phone.ends(5, RunEnd::NotSent);
    assert_eq!(phone.said, [], "the second one isn't on the page yet");
    assert_eq!(phone.page().end.expect("the first").how, How::Applied);
    assert_eq!(phone.event(Event::Dismiss), [Order::Unkeep(PressId(5))]);
    assert_eq!(
        phone.page().end.expect("the second").how,
        How::NothingRan(WhyNothing::NotReached)
    );
    phone.event(Event::Dismiss);
    assert_eq!(phone.page().end, None);
}

#[test]
fn a_look_that_brings_nothing_ends_as_open() {
    let mut phone = started();
    phone.event(Event::Open(chat("ses_1")));
    phone.wait(330_000 - 1);
    assert!(phone.page().open_run.is_some());
    phone.wait(1);
    assert_eq!(phone.page().end.expect("an end").how, How::Open);
    // Whatever comes later changes nothing any more.
    phone.ends(5, said(&json!({"outcome": "applied"})));
    assert_eq!(phone.page().end.expect("an end").how, How::Open);
}

#[test]
fn a_new_run_is_free_while_an_old_one_is_open() {
    let water = entry("water", "Water the garden", &["reversible"], json!([]));
    let mut phone = started();
    phone.event(Event::Session(STUDIO.into(), true));
    phone.event(Event::Open(chat("ses_1")));
    phone.event(Event::Quiet);
    phone.tells_the_subject();
    phone.answers(&json!({"commands": [water]}));
    phone.picks(&water);
    phone.answers(&crate::support::beds("v1", 1));
    phone.presses(6);
    assert_eq!(phone.run().press, PressId(6));
    phone.ends(5, said(&json!({"outcome": "applied"})));
    let page = phone.page();
    assert!(page.end.is_some() && page.card.is_some());
}

/// What was kept by one version of the app is read by the next one.
#[test]
fn what_is_kept_keeps_its_form() {
    let line = json!({
        "press": 5, "chat": {"computer": STUDIO, "harness": "opencode2", "session": "ses_1"},
        "command": {"service": "garden", "id": "water"}, "title": "Water the garden", "pressed": REAL - MINUTE,
    });
    assert_eq!(serde_json::to_value(kept(5)).expect("it's plain"), line);
    assert_eq!(
        serde_json::from_value::<Kept>(line).expect("it's right"),
        kept(5)
    );
}
