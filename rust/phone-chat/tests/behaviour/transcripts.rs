//! The transcript of a work: a chat that can only be read, and that is gone when it's left.

use std::collections::BTreeSet;
use std::sync::Arc;

use phone_chat::phone_display::{Opens, Shows as Part};
use phone_chat::{
    Address, Aim, Event, Level, Number, SearchAct, Shows, StepAct, StepPage, Unknown, Whose, Why,
};
use serde_json::{Value, json};

use crate::desk::{BIRCH, Desk, WORK, at, opens_the_work, page_with, work};
use crate::phone::{PAGE, STUDIO};

const WATCH: &str = "session.chat_watch";

/// A call of the tool that gives work away, as the computer has recorded it.
fn gives_work(id: &str) -> Value {
    json!({
        "log": "log", "asOf": 1, "atMs": 0, "view": "full", "stretches": [{}],
        "entries": [{
            "id": "m1#cgive", "message": "m1", "ordinal": 1, "part": "0", "place": "0000000001.00000",
            "kind": "call", "rev": 1, "atMs": 6000,
            "content": {
                "tool": "work", "callId": "give", "callKey": "ck_give",
                "arguments": "{\"action\":\"run\",\"title\":\"Compare the coastal gauges\",\"prompt\":\"Compare them.\",\"iq\":50}",
                "argumentsTruncated": false, "startedAtMs": 6000, "finishedAtMs": 6200, "outputBytes": 20,
                "record": {"workId": id, "model": "sample/forecast:xhigh", "state": "running"},
            },
        }],
    })
}

/// The watch of a chat that says nothing new says so now and then.
fn signs(desk: &mut Desk, watches: &[Number]) {
    let sign = json!({
        "log": "log", "asOf": 1, "after": 1, "atMs": 0, "view": "full", "stretches": [], "entries": [],
    });
    for number in watches {
        desk.notice(*number, &sign);
    }
}

/// Opens the page of the only call, and has it read whole.
fn opens_the_call(desk: &mut Desk) {
    desk.tap(0);
    let (number, _) = desk.take("session.transcript_page");
    let call = &gives_work("wi_1")["entries"][0]["content"];
    let whole = json!({"result": {"fullContent": true, "historyVersion": 1, "reachedStart": true, "messages": [{
        "messageId": "m1", "ordinal": 1, "role": "assistant", "createdAtMs": 6000, "parts": [{
            "type": "tool", "tool": "work", "callId": "give", "callKey": "ck_give", "partIndex": 0, "partKey": "0",
            "arguments": call["arguments"], "argumentsTruncated": false, "content": "Created it.", "isError": false,
        }],
    }]}});
    desk.answer(number, Ok(&whole));
    desk.wait(5_000);
}

/// The works to which the open page of a call has a button.
fn buttons(desk: &Desk) -> Vec<String> {
    let StepPage::Card(card) = &desk.step().page else {
        panic!("{:?}", desk.step().page);
    };
    let opens = card.parts.iter().filter_map(|part| match &part.shows {
        Part::Opens {
            opens: Opens::Work(id),
            ..
        } => Some(id.clone()),
        _ => None,
    });
    opens.collect()
}

fn works(page: &str, ids: &[&str]) -> Event {
    let ids: BTreeSet<String> = ids.iter().map(|id| (*id).to_owned()).collect();
    Event::Works {
        page: page.into(),
        works: Arc::new(ids),
    }
}

#[test]
fn a_transcript_says_whose_it_is_and_offers_nothing_to_do() {
    let page = page_with(&[("bash", "one", json!({"command": "make"}), false)]);
    let desk = Desk::open("ses", "one", &page);
    assert_eq!(desk.facts.whose, Whose::Fonso);
    assert!(desk.facts.stops.is_some());
    assert!(desk.said_of_the_chat > 0);

    let mut desk = Desk::of_a_work("ses", "one");
    let title = work().title;
    assert_eq!(desk.facts.whose, Whose::Work { title });
    desk.chat.messages = page["result"]["messages"].as_array().unwrap().clone();
    desk.chat.busy = true;
    let (number, params) = desk.take(WATCH);
    let first = desk.chat.opening(number.0, &params);
    desk.notice(number, &json!({ "result": first }));
    desk.wait(100);
    assert!(desk.facts.works, "it follows whoever is at work");
    assert_eq!((&desk.facts.stops, desk.said_of_the_chat), (&None, 0));
    desk.give(Event::Search(SearchAct::Open(WORK.into())));
    assert!(!desk.chats.is_search_open());
}

#[test]
fn a_transcript_that_was_left_has_no_watch_and_the_chat_before_it_keeps_its_own() {
    let mut desk = Desk::before_the_opening("ses", "of-ada");
    let (chat, _) = desk.take(WATCH);
    desk.notice(chat, &json!({ "result": gives_work("wi_1") }));
    desk.wait(31_000);
    let copies = desk.copies;
    assert!(copies > 1, "a chat is kept");

    for (nth, session) in ["one", "two"].into_iter().enumerate() {
        desk.give(opens_the_work("ses", session));
        assert_eq!(desk.chats.held(), 2);
        let (transcript, params) = desk.take(WATCH);
        assert_eq!(params["session"], session);
        // The recording says something that is new, so a chat would be kept.
        desk.notice(transcript, &json!({ "result": gives_work("wi_1") }));
        for _ in 0..4 {
            signs(&mut desk, &[chat, transcript]);
            desk.wait(10_000);
        }
        assert_eq!(desk.chats.rows().len(), 1);
        assert_eq!(desk.given_up, [], "{nth}");
        if nth == 0 {
            desk.give(Event::Left);
        } else {
            // Another page takes its place.
            desk.give(Event::Open {
                page: PAGE.into(),
                at: Some(at("ses", "of-ada")),
                level: Level::Everything,
                aim: Aim::Usual,
            });
        }
        assert_eq!(std::mem::take(&mut desk.given_up), [transcript]);
        assert_eq!(desk.chats.held(), 1);
        for _ in 0..4 {
            signs(&mut desk, &[chat]);
            desk.wait(10_000);
        }
    }
    assert_eq!(desk.copies, copies, "nothing of it goes to the disk");
    assert_eq!(desk.given_up, []);
    assert!(desk.chats.is_complete(PAGE));
}

#[test]
fn a_transcript_that_is_shown_when_the_app_goes_to_the_back_comes_back() {
    let mut desk = Desk::of_a_work("ses", "one");
    let (watch, _) = desk.take(WATCH);
    desk.notice(watch, &json!({ "result": gives_work("wi_1") }));
    desk.wait(1_000);
    desk.give(Event::Back);
    assert_eq!(desk.given_up, [watch]);
    desk.wait(60_000);
    assert!(desk.asked.is_empty());
    desk.give(Event::Front);
    desk.take(WATCH);
    assert_eq!((desk.chats.rows().len(), desk.copies), (1, 0));
}

#[test]
fn a_transcript_whose_computer_is_not_paired_says_so() {
    let mut desk = Desk::of_a_work("ses", "one");
    let (watch, _) = desk.take(WATCH);
    desk.notice(watch, &json!({ "result": gives_work("wi_1") }));
    desk.wait(1_000);
    assert_eq!(desk.facts.shows, Shows::Chat);
    desk.give(Event::Unpaired(STUDIO));
    assert_eq!(desk.facts.shows, Shows::Closed(Why::NotPaired));
    desk.give(Event::Left);
    desk.give(Event::OpenWork {
        page: WORK.into(),
        work: work(),
        at: Address {
            computer: None,
            ..at("ses", "one")
        },
        level: Level::Everything,
        aim: Aim::Usual,
    });
    assert_eq!(desk.facts.shows, Shows::Closed(Why::NotPaired));
    // The person has paired it again.
    desk.give(Event::Session {
        computer: STUDIO,
        session: Some(2),
    });
    desk.give(Event::Answers {
        computer: STUDIO,
        answers: true,
    });
    desk.give(Event::Moved {
        page: WORK.into(),
        at: Some(at("ses", "one")),
    });
    let (watch, _) = desk.take(WATCH);
    desk.notice(watch, &json!({ "result": gives_work("wi_1") }));
    desk.wait(1_000);
    assert_eq!(desk.facts.shows, Shows::Chat);
}

/// What comes for a session goes to one page.
#[test]
fn a_work_in_the_session_of_its_fonso_takes_the_place_of_the_chat() {
    let mut desk = Desk::before_the_opening("ses", "one");
    let (watch, _) = desk.take(WATCH);
    desk.notice(watch, &json!({ "result": gives_work("wi_1") }));
    desk.wait(1_000);
    desk.give(opens_the_work("ses", "one"));
    let (watch, _) = desk.take(WATCH);
    desk.notice(watch, &json!({ "result": gives_work("wi_1") }));
    desk.wait(1_000);
    let title = work().title;
    assert_eq!(desk.facts.whose, Whose::Work { title });
    assert_eq!(
        (desk.facts.shows.clone(), desk.chats.held()),
        (Shows::Chat, 1)
    );
    assert!(desk.facts.is_current);
    desk.give(Event::Open {
        page: PAGE.into(),
        at: Some(at("ses", "one")),
        level: Level::Everything,
        aim: Aim::Usual,
    });
    desk.wait(1_000);
    let (watch, _) = desk.take(WATCH);
    desk.notice(watch, &json!({ "result": gives_work("wi_1") }));
    desk.wait(1_000);
    assert_eq!(desk.facts.whose, Whose::Fonso);
    assert!(desk.facts.is_current);
}

#[test]
fn the_command_of_a_worker_is_among_those_of_its_fonso() {
    let page = page_with(&[("bash", "one", json!({"command": "make"}), false)]);
    let mut desk = Desk::of_a_work("ses", "one");
    desk.chat.messages = page["result"]["messages"].as_array().unwrap().clone();
    desk.chat.busy = true;
    let (number, params) = desk.take(WATCH);
    let first = desk.chat.opening(number.0, &params);
    desk.notice(number, &json!({ "result": first }));
    desk.wait(100);
    desk.tap(0);
    let (_, params) = desk.take("shells.watch");
    assert_eq!(
        params,
        json!({"agent_ids": [BIRCH], "include_workers": true})
    );
}

#[test]
fn a_page_has_a_button_only_for_a_work_that_the_app_can_show() {
    let mut desk = Desk::before_the_opening("ses", "one");
    let (watch, _) = desk.take(WATCH);
    desk.notice(watch, &json!({ "result": gives_work("wi_1") }));
    desk.wait(1_000);
    let wants = |desk: &mut Desk| {
        let unknown = std::mem::take(&mut desk.unknown).into_iter();
        unknown.filter(|(_, its)| *its == Unknown::Works).count()
    };
    assert_eq!(wants(&mut desk), 0);
    opens_the_call(&mut desk);
    assert_eq!(buttons(&desk), Vec::<String>::new());
    assert_eq!(wants(&mut desk), 1, "once for each opening");
    // The answer doesn't have it.
    desk.give(works(PAGE, &["wi_2"]));
    desk.wait(5_000);
    assert_eq!((buttons(&desk).len(), wants(&mut desk)), (0, 0));
    desk.give(works(PAGE, &["wi_1", "wi_2"]));
    assert_eq!(buttons(&desk), ["wi_1"]);
    // It's known when the page is opened again.
    desk.give(Event::Step(StepAct::Closed));
    opens_the_call(&mut desk);
    assert_eq!((buttons(&desk).len(), wants(&mut desk)), (1, 0));
}

/// Nobody can show the works of somebody who only works for a Fonso.
#[test]
fn a_page_over_a_transcript_asks_for_no_works() {
    let mut desk = Desk::of_a_work("ses", "one");
    let (watch, _) = desk.take(WATCH);
    desk.notice(watch, &json!({ "result": gives_work("wi_1") }));
    desk.wait(1_000);
    opens_the_call(&mut desk);
    assert_eq!(buttons(&desk), Vec::<String>::new());
    assert!(!desk.unknown.iter().any(|(_, its)| *its == Unknown::Works));
}
