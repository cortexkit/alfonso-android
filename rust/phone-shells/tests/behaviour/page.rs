//! The page of one command, and what it follows.

use phone_shells::{Choice, Copied, Event, Failure, How, ListState, Order, StopButton, StopSaid};

use crate::support::*;

const LIST: phone_shells::Number = phone_shells::Number(1);

fn chunk(from: usize, text: &str) -> Value {
    json!({"type": "chunk", "stream": "stdout", "offset": from, "end_offset": from + text.len(), "text": text})
}

#[test]
fn a_page_says_what_the_command_is_and_how_it_ended() {
    let mut phone = Phone::with(&[with(runs("a"), json!({"command": "cd x\nmake\n"}))]);
    let output = phone.opens("a");
    let page = phone.page();
    assert_eq!(
        (&*page.command, &*page.row.command),
        ("cd x\nmake", "cd x make")
    );
    assert_eq!(
        (page.output.as_ref(), page.stop),
        (None, StopButton::Offered)
    );
    phone.notice(
        output,
        &json!({"type": "start", "task_id": "a", "ansi": "strip"}),
    );
    phone.notice(output, &chunk(0, "one\n"));
    phone.notice(output, &json!({"type": "end", "row": ended("a", 2)}));
    let page = phone.page().clone();
    assert_eq!(
        (page.row.how, page.row.took(), page.stop),
        (How::Exit(2), Some(10_000), StopButton::Nothing)
    );
    assert_eq!(phone.output(), "one");
    assert_eq!(
        phone.pages.copy(),
        Some(Copied::Text {
            text: "one\n".into(),
            missing: 0
        })
    );
    assert_eq!(phone.how("a"), How::Exit(2));
}

#[test]
fn an_older_word_never_brings_an_ended_command_back() {
    let mut phone = Phone::with(&[runs("a")]);
    let output = phone.opens("a");
    phone.notice(output, &json!({"type": "end", "row": ended("a", 0)}));
    // The list was put together before the end.
    phone.notice(LIST, &whole(&[runs("a")]));
    assert_eq!(phone.page().row.how, How::Exit(0));
}

#[test]
fn an_output_is_drawn_four_times_a_second_at_most() {
    let mut phone = Phone::with(&[runs("a")]);
    let output = phone.opens("a");
    let mut drawn = 0;
    for nth in 0..1_000 {
        let news = phone.notice(output, &chunk(nth * 5, "line\n"));
        drawn += usize::from(news.shell.is_some());
        drawn += phone
            .wait(1)
            .iter()
            .filter(|news| news.shell.is_some())
            .count();
    }
    drawn += phone
        .wait(250)
        .iter()
        .filter(|news| news.shell.is_some())
        .count();
    assert!((4..=6).contains(&drawn), "{drawn}");
    assert_eq!(phone.page().output.as_ref().unwrap().text.lines, 1_000);
}

#[test]
fn only_the_open_page_reads_an_output_and_it_goes_on_where_it_was() {
    let mut phone = Phone::with(&[runs("a"), runs("b")]);
    let output = phone.opens("a");
    phone.notice(output, &chunk(0, "one\n"));
    let number = phone.page().output.as_ref().unwrap().text.number;
    phone.give(Event::Back);
    let closed = phone.takes(|order| matches!(order, Order::Close(_)));
    assert_eq!(closed.len(), 2, "the list and the output");
    phone.give(Event::Front);
    let (output, params) = phone.takes_watch("shells.output");
    assert_eq!(params["from_offset"], json!({"stdout": 4, "stderr": 0}));
    phone.wait(SECOND);
    phone.notice(output, &chunk(4, "two\n"));
    phone.wait(SECOND);
    assert_eq!(phone.output(), "one\ntwo");
    assert!(phone.pages.has_output(number));

    phone.give(Event::CloseShell);
    assert_eq!(phone.takes(|order| *order == Order::Close(output)).len(), 1);
    assert_eq!(phone.pages.lines_from(1), None);
    let output = phone.opens("b");
    phone.notice(output, &chunk(0, "other\n"));
    assert!(
        !phone.pages.has_output(number),
        "no line of the last page belongs here"
    );
}

#[test]
fn a_command_that_vanishes_without_an_end_is_not_listed_any_more() {
    let mut phone = Phone::with(&[runs("a"), ended("b", 0)]);
    let output = phone.opens("a");
    phone.notice(output, &chunk(0, "one\n"));
    phone.notice(LIST, &json!({"type": "remove", "task_id": "a"}));
    let page = phone.page();
    assert_eq!(
        (page.stop, page.said),
        (StopButton::Nothing, Some(StopSaid::NotListed))
    );
    assert_eq!(phone.output(), "one");
    assert_eq!(phone.orders, [Order::Close(output)]);
    assert_eq!(phone.stops(), None);
    // A list that was cut off in between can have it again.
    phone.notice(LIST, &whole(&[runs("a"), ended("b", 0)]));
    assert_eq!(
        (phone.page().stop, phone.page().said),
        (StopButton::Offered, None)
    );

    // One that is over leaves the list after half an hour.
    phone.give(Event::CloseShell);
    phone.asked();
    phone.opens("b");
    phone.notice(LIST, &json!({"type": "remove", "task_id": "b"}));
    assert_eq!(
        (phone.page().row.how, phone.page().said),
        (How::Exit(0), None)
    );
}

#[test]
fn the_page_of_a_fonso_that_has_moved_keeps_what_it_has() {
    let mut phone = Phone::with(&[runs("a")]);
    let output = phone.opens("a");
    phone.notice(output, &chunk(0, "one\n"));
    let stop = phone.stops().unwrap();
    phone.session(LAPTOP, Some(5));
    phone.orders.clear();
    phone.moved(Some(LAPTOP));
    let page = phone.page();
    assert_eq!(
        (page.stop, page.said),
        (StopButton::Nothing, Some(StopSaid::NotListed))
    );
    assert_eq!(phone.output(), "one");
    let watch = phone.takes_watch("shells.watch").0;
    // The new computer can have a command of the same name.
    phone.notice(watch, &whole(&[ended("a", 7)]));
    phone.stop_answered(stop, &json!({"result": "stopped", "row": ended("a", 8)}));
    assert_eq!(phone.page().row.how, How::Running { since: BEGAN });
    assert_eq!(phone.how("a"), How::Exit(7));
    assert_eq!(
        phone.asked(),
        [],
        "its output isn't asked for at the new computer"
    );

    // The Fonso comes back, and the command has ended meanwhile.
    phone.moved(Some(STUDIO));
    let watch = phone.takes_watch("shells.watch").0;
    phone.notice(watch, &whole(&[ended("a", 0)]));
    assert_eq!(
        (phone.page().row.how, phone.page().said),
        (How::Exit(0), None)
    );
    let (_, params) = phone.takes_watch("shells.output");
    assert_eq!(params["from_offset"]["stdout"], 4);
}

#[test]
fn a_page_stays_while_the_way_breaks() {
    let mut phone = Phone::with(&[runs("a")]);
    let output = phone.opens("a");
    phone.notice(output, &chunk(0, "one\n"));
    phone.session(STUDIO, None);
    assert_eq!(
        (phone.page().stop, phone.state()),
        (StopButton::Silent, ListState::Older)
    );
    phone.session(STUDIO, Some(2));
    assert_eq!(phone.page().stop, StopButton::Offered);
    let (output, params) = phone.takes_watch("shells.output");
    assert_eq!(params["from_offset"]["stdout"], 4);
    phone.breaks(output, Failure::Refused("fed_not_exposed".into()));
    assert!(phone.page().has_no_output);
    assert_eq!(
        phone.page().output.as_ref().unwrap().text.bytes,
        4,
        "what was here stays"
    );
}

#[test]
fn a_page_opens_only_for_a_row_that_is_there() {
    let mut phone = Phone::new(Choice::Own);
    phone.give(Event::OpenShell("a".into()));
    assert_eq!(phone.shell, None);
    phone.give(Event::Stop);
    assert_eq!(phone.takes(|order| matches!(order, Order::Stop { .. })), []);
}
