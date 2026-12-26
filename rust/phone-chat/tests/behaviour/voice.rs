//! A voice call that is over, by the recorded chat of a computer. The words are those of the approved pictures.

use phone_chat::{Event, Goal, Says, StepAct, StepPage, VoiceCall};
use serde_json::{Value, json};

use crate::desk::Desk;
use crate::phone::PAGE;

fn recorded() -> Value {
    let text = include_str!("../../fixtures/chat-list-voice-call-v2/full.json");
    serde_json::from_str(text).unwrap()
}

fn opened(answer: &Value) -> Desk {
    let mut desk = Desk::before_the_opening("broca", "one");
    let (number, _) = desk.take("session.chat_watch");
    desk.notice(number, &json!({ "result": answer }));
    desk.wait(1_000);
    desk
}

fn calls(desk: &Desk) -> Vec<VoiceCall> {
    let rows = desk.chats.rows();
    let calls = rows.iter().filter_map(|row| match &row.says {
        Says::VoiceCall(call) => Some((**call).clone()),
        _ => None,
    });
    calls.collect()
}

fn page(desk: &mut Desk, call: &VoiceCall) -> phone_chat::Conversation {
    let call = call.call.clone().expect("an arrow");
    desk.give(Event::Step(StepAct::Open { call }));
    let step = desk.step().clone();
    assert_eq!(
        (step.place, step.has_next, step.has_before),
        (None, false, false)
    );
    match step.page {
        StepPage::VoiceCall(page) => *page,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_call_that_is_over_has_its_row_and_its_page() {
    let mut desk = opened(&recorded());
    desk.give(Event::Names(vec![(PAGE.into(), Some("Juniper".into()))]));
    let its = calls(&desk);
    let titles: Vec<&str> = its.iter().map(|call| &*call.title).collect();
    assert_eq!(titles, ["Call · 45 s", "Call · 12 s"]);
    for call in &its {
        assert!(call.under.ends_with(" · Read the whole conversation"));
    }

    let first = page(&mut desk, &its[0]);
    assert_eq!(first.title, "Call with Juniper");
    assert!(first.heading.ends_with(" · 45 s · Camera on"), "{first:?}");
    assert_eq!(first.missing, None);
    let lines = first.lines.iter().map(|its| (its.is_person, &*its.text));
    assert_eq!(
        lines.collect::<Vec<_>>(),
        [
            (true, "Is the release ready?"),
            (false, "Yes, it's been ready since this morning."),
            (true, "Then please publish it."),
            (false, "I've passed it on. \"Publish\" it is."),
        ]
    );
    assert_eq!(
        first.passed_on_title.as_deref(),
        Some("Passed on to Juniper")
    );
    let [passed_on] = &first.passed_on[..] else {
        panic!("{first:?}");
    };
    assert_eq!(
        (&*passed_on.message, &*passed_on.text),
        ("m2", "Then please publish it.")
    );
    // Nothing of it is read from the computer.
    assert!(
        desk.asked
            .iter()
            .all(|(_, asked, _)| *asked != "session.transcript_page")
    );

    // The person taps on what was passed on.
    desk.give(Event::Step(StepAct::Closed));
    desk.give(Event::LookFor {
        page: PAGE.into(),
        goal: Goal::Message {
            message: passed_on.message.clone(),
        },
        sent: None,
    });
    desk.wait(1_000);
    let looking = desk.chats.rows();
    assert!(looking.iter().any(|row| row.key.starts_with("m2")));

    let second = page(&mut desk, &its[1]);
    assert!(second.heading.ends_with(" · 12 s"), "the camera was off");
    assert_eq!((second.passed_on_title, second.passed_on), (None, vec![]));
}

#[test]
fn a_call_of_which_nothing_was_kept_has_no_arrow_and_opens_nothing() {
    let mut answer = recorded();
    let data = &mut answer["entries"][3]["content"]["noticeRecord"]["data"];
    data["lines"] = json!([]);
    let mut desk = opened(&answer);
    let its = calls(&desk);
    assert_eq!((&*its[0].title, &its[0].call), ("Call · 45 s", &None));
    let says = "What was said on this call wasn’t kept.";
    assert!(its[0].under.ends_with(says), "{}", its[0].under);
    desk.give(Event::Step(StepAct::Open { call: "m4".into() }));
    assert!(!desk.chats.is_step_open());
}

#[test]
fn a_long_call_says_that_its_beginning_is_missing() {
    let mut answer = recorded();
    answer["entries"][3]["content"]["noticeRecord"]["data"]["omitted_lines"] = 3.into();
    let mut desk = opened(&answer);
    let call = calls(&desk)[0].clone();
    let missing = page(&mut desk, &call).missing.unwrap();
    assert!(
        missing.ends_with("Only the last part of a long call is kept."),
        "{missing}"
    );
}

/// Without that record nobody knows the person's words, and the page has no title over nothing.
#[test]
fn what_was_passed_on_without_words_is_left_out() {
    let mut answer = recorded();
    let message = answer["entries"][1]["content"].as_object_mut().unwrap();
    message
        .remove("noticeRecord")
        .expect("the record of what was passed on");
    let mut desk = opened(&answer);
    let call = calls(&desk)[0].clone();
    let page = page(&mut desk, &call);
    assert_eq!((page.passed_on_title, page.passed_on), (None, vec![]));
}

/// A mistake in the module of the calls leaves a row that says less, and never a wrong one.
#[test]
fn a_record_that_cannot_be_read_is_no_card() {
    let mut answer = recorded();
    answer["entries"][3]["content"]["noticeRecord"]["data"]["lines"] = 7.into();
    let desk = opened(&answer);
    assert_eq!(calls(&desk).len(), 1);
}

#[test]
fn a_call_stands_on_every_level_of_detail() {
    let mut desk = opened(&recorded());
    for level in alfonso_chat::chat_levels::Level::ALL {
        desk.give(Event::Shows {
            page: PAGE.into(),
            level,
        });
        desk.wait(100);
        assert_eq!(calls(&desk).len(), 2, "{level:?}");
    }
}
