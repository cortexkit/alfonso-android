//! "Stop": each answer, the lost one, and the refusal. The recorded answers are in `recorded`.

use phone_shells::{Choice, Event, How, Number, StopButton, StopEnd, StopSaid};

use crate::support::*;

const LIST: Number = Number(1);

fn by_you(task: &str) -> Value {
    with(
        ended(task, 137),
        json!({"end_reason": "killed", "stopped_by": "person"}),
    )
}

/// A phone that has pressed "Stop" on the page of a running command.
fn pressed() -> (Phone, Number) {
    let mut phone = Phone::with(&[runs("a")]);
    phone.opens("a");
    let number = phone.stops().expect("it's offered");
    (phone, number)
}

fn page(phone: &Phone) -> (How, StopButton, Option<StopSaid>) {
    (phone.page().row.how, phone.page().stop, phone.page().said)
}

const RUNNING: How = How::Running { since: BEGAN };

#[test]
fn an_answer_that_was_lost_is_said_after_twenty_seconds() {
    let (mut phone, number) = pressed();
    phone.stop_ended(number, StopEnd::Unknown);
    phone.wait(20 * SECOND - 1);
    assert_eq!(page(&phone), (RUNNING, StopButton::Stopping, None));
    assert_eq!(phone.stops(), None, "it's under way");
    phone.wait(1);
    assert_eq!(
        page(&phone),
        (RUNNING, StopButton::Offered, Some(StopSaid::NoAnswer))
    );
    let again = phone.stops().expect("it's there again");
    assert_eq!(page(&phone), (RUNNING, StopButton::Stopping, None));
    phone.stop_answered(
        again,
        &json!({"result": "already_finished", "row": by_you("a")}),
    );
    assert_eq!(
        page(&phone),
        (
            How::StoppedByYou,
            StopButton::Nothing,
            Some(StopSaid::AlreadyEnded)
        )
    );
}

#[test]
fn the_list_decides_when_the_answer_was_lost() {
    let (mut phone, number) = pressed();
    phone.stop_ended(number, StopEnd::Unknown);
    phone.notice(LIST, &upsert(&by_you("a")));
    assert_eq!(page(&phone), (How::StoppedByYou, StopButton::Nothing, None));
    phone.wait(60 * SECOND);
    assert_eq!(page(&phone), (How::StoppedByYou, StopButton::Nothing, None));
}

#[test]
fn an_answer_that_comes_late_still_counts() {
    let (mut phone, number) = pressed();
    phone.wait(25 * SECOND);
    assert_eq!(phone.page().said, Some(StopSaid::NoAnswer));
    phone.stop_answered(number, &json!({"result": "stopped", "row": by_you("a")}));
    assert_eq!(page(&phone), (How::StoppedByYou, StopButton::Nothing, None));

    // Also when the button was pressed again. What it says about the stop counts only for the last one.
    let (mut phone, first) = pressed();
    phone.wait(25 * SECOND);
    phone.stops().unwrap();
    phone.stop_answered(first, &json!({"result": "stop_unconfirmed"}));
    assert_eq!(page(&phone), (RUNNING, StopButton::Stopping, None));
}

#[test]
fn stopped_is_never_said_without_a_row_that_says_so() {
    for reply in [
        json!({"result": "stopped"}),
        json!({"result": "stopped", "row": runs("a")}),
        json!({"result": "stopped", "row": by_you("another")}),
    ] {
        let (mut phone, number) = pressed();
        phone.stop_answered(number, &reply);
        assert_eq!(
            page(&phone),
            (RUNNING, StopButton::Stopping, None),
            "{reply}"
        );
        phone.notice(LIST, &upsert(&by_you("a")));
        assert_eq!(phone.page().row.how, How::StoppedByYou);
    }
    let (mut phone, number) = pressed();
    phone.stop_answered(number, &json!({"result": "evaporated"}));
    assert_eq!(
        page(&phone),
        (RUNNING, StopButton::Offered, Some(StopSaid::NotConfirmed))
    );
    let (mut phone, number) = pressed();
    phone.stop_ended(number, StopEnd::Answer(b"half of an ans".to_vec()));
    assert_eq!(page(&phone), (RUNNING, StopButton::Stopping, None));
}

#[test]
fn a_stop_that_never_left_says_so_at_once() {
    let (mut phone, number) = pressed();
    phone.stop_ended(number, StopEnd::DidNotRun);
    assert_eq!(
        page(&phone),
        (RUNNING, StopButton::Offered, Some(StopSaid::NoAnswer))
    );
}

#[test]
fn on_its_way_to_a_build_server_it_waits_for_the_list_also_over_a_closed_page_and_a_new_session() {
    let (mut phone, number) = pressed();
    phone.stop_answered(number, &json!({"result": "stop_pending", "row": runs("a")}));
    phone.wait(40 * SECOND);
    assert_eq!(page(&phone), (RUNNING, StopButton::Stopping, None));
    phone.give(Event::CloseShell);
    phone.takes(|_| true);
    phone.opens("a");
    assert_eq!(page(&phone), (RUNNING, StopButton::Stopping, None));

    // Nobody can say any more what became of it.
    phone.session(STUDIO, None);
    assert_eq!(
        page(&phone),
        (RUNNING, StopButton::Silent, Some(StopSaid::NoAnswer))
    );
    phone.session(STUDIO, Some(2));
    assert_eq!(page(&phone), (RUNNING, StopButton::Stopping, None));
    let watch = phone.takes_watch("shells.watch").0;
    phone.notice(watch, &whole(&[by_you("a")]));
    assert_eq!(page(&phone), (How::StoppedByYou, StopButton::Nothing, None));
}

#[test]
fn a_stop_that_nobody_confirmed_can_be_tried_again_until_the_end_is_sure() {
    let lost = with(
        ended("a", 0),
        json!({"revision": 2, "exit": {}, "end_reason": "lost", "stopped_by": "person"}),
    );
    let (mut phone, number) = pressed();
    phone.stop_answered(number, &json!({"result": "stop_unconfirmed", "row": lost}));
    let doubt = (How::Lost, StopButton::Offered, Some(StopSaid::NotConfirmed));
    assert_eq!(page(&phone), doubt);
    phone.notice(LIST, &upsert(&lost));
    assert_eq!(page(&phone), doubt);
    phone.stops().expect("once more");
    assert_eq!(page(&phone), (How::Lost, StopButton::Stopping, None));
    phone.notice(LIST, &upsert(&by_you("a")));
    assert_eq!(page(&phone), (How::StoppedByYou, StopButton::Nothing, None));

    // A command that got lost by itself has nothing to stop.
    phone.notice(LIST, &upsert(&with(lost, json!({"task_id": "b"}))));
    phone.give(Event::CloseShell);
    phone.takes(|_| true);
    phone.opens("b");
    assert_eq!(page(&phone), (How::Lost, StopButton::Nothing, None));
}

#[test]
fn a_computer_that_is_silent_offers_no_stop() {
    let mut phone = Phone::with(&[runs("a")]);
    phone.opens("a");
    let answers = |answers| Event::Answers {
        computer: STUDIO,
        answers,
    };
    phone.give(answers(false));
    assert_eq!((page(&phone).1, phone.stops()), (StopButton::Silent, None));
    phone.give(answers(true));
    assert_eq!(page(&phone).1, StopButton::Offered);
}

#[test]
fn a_phone_that_may_only_look_hears_it_once_in_a_session() {
    for code in ["shells_read_only", "fed_not_exposed", "unknown_method"] {
        let (mut phone, number) = pressed();
        phone.notice(LIST, &upsert(&runs("b")));
        phone.stop_ended(number, StopEnd::Refused(code.into()));
        assert_eq!(page(&phone), (RUNNING, StopButton::OnlyLooks, None));
        assert_eq!(phone.stops(), None);
        phone.give(Event::CloseShell);
        phone.takes(|_| true);
        phone.opens("b");
        assert_eq!(
            page(&phone).1,
            StopButton::OnlyLooks,
            "it counts for the computer"
        );
        phone.session(STUDIO, Some(2));
        assert_eq!(page(&phone).1, StopButton::Offered);
    }
    // The word of an old session says nothing about the new one.
    let (mut phone, number) = pressed();
    phone.session(STUDIO, Some(2));
    phone.stop_ended(number, StopEnd::Refused("shells_read_only".into()));
    assert_eq!(page(&phone).1, StopButton::Offered);
}

#[test]
fn a_command_that_two_devices_stop_ends_once() {
    let (mut phone, number) = pressed();
    // The other device was faster, and the list knows it already.
    phone.notice(LIST, &upsert(&by_you("a")));
    assert_eq!(page(&phone), (How::StoppedByYou, StopButton::Nothing, None));
    phone.stop_answered(
        number,
        &json!({"result": "already_finished", "row": by_you("a")}),
    );
    assert_eq!(
        page(&phone),
        (
            How::StoppedByYou,
            StopButton::Nothing,
            Some(StopSaid::AlreadyEnded)
        )
    );
}

#[test]
fn nothing_is_stopped_from_the_list() {
    let mut phone = Phone::new(Choice::Own);
    phone.give(Event::Stop);
    assert_eq!(
        phone.takes(|order| matches!(order, phone_shells::Order::Stop { .. })),
        []
    );
}
