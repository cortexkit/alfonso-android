//! A Fonso moves from one computer to another while the person taps on something of it.

use phone_changes::{
    Action, AnswerQuestion, Answers, Clarify, ClearDnd, CommandId, ComputerId, Dismiss, Done, End,
    Event, Keep, KeepForLater, Outcome, Photo, Runs, SetDnd, Tap, Whom, Why,
};
use serde_json::{Value, json};

use crate::support::{DID_NOT_RUN, LOST, MAC, MINUTE, Phone, SECOND, answer, ran, refused, sends};

/// Where the Fonso goes.
const HOME: ComputerId = ComputerId(2);

const DONE: End = End::Done(Done::Plain);

fn yes() -> Tap {
    Tap::Answer(AnswerQuestion {
        question: "ask-1".into(),
        revision: 1,
        answer: Answers::One("Yes".into()),
        photos: Vec::new(),
        notes: None,
    })
}

fn asks_back() -> Tap {
    Tap::Clarify(Clarify {
        question: "ask-1".into(),
        text: "Which one?".into(),
        photos: Vec::new(),
    })
}

/// Everything that goes along with a Fonso, with a good answer to it.
fn all_that_go_along() -> Vec<(Tap, &'static str)> {
    let question = || "ask-1".to_owned();
    let whom = || Whom::Fonso("agent_1".into());
    let keep = |keep| {
        Tap::KeepForLater(KeepForLater {
            question: question(),
            keep,
        })
    };
    let dismiss = Tap::Dismiss(Dismiss {
        question: question(),
        revision: 1,
        words: None,
    });
    let quiet = Tap::SetDnd(SetDnd {
        whom: whom(),
        until: None,
    });
    let loud = Tap::ClearDnd(ClearDnd { whom: whom() });
    vec![
        (yes(), r#"{"ok":true}"#),
        (asks_back(), r#"{"requestID":"ask-1","thread":[]}"#),
        (keep(Keep::Yes(None)), r#"{"id":"ask-1"}"#),
        (keep(Keep::No), r#"{"id":"ask-1"}"#),
        (dismiss, r#"{"ok":true}"#),
        (quiet, r#"{"ok":true}"#),
        (loud, r#"{"ok":true}"#),
    ]
}

/// A refusal in both ways in which a service can say it.
fn both(code: &str) -> [Outcome; 2] {
    let body = json!({"ok": false, "code": code});
    [refused(code), ran(&body.to_string())]
}

fn on(computer: ComputerId, moves: i64) -> Runs {
    Runs::On {
        computer,
        moves: Some(moves),
    }
}

/// Two computers that are there, and a tap that has just gone to the first.
fn tapped(tap: Tap) -> (Phone, CommandId) {
    let mut phone = Phone::connected();
    phone.event(Event::SessionUp(HOME));
    let id = phone.tap(tap);
    (phone, id)
}

fn is_refused_with(phone: &mut Phone, outcome: Outcome) {
    let (change, ..) = phone.sent();
    phone.ends(change, outcome);
}

/// The computer that the only send goes to.
#[track_caller]
fn goes_to(phone: &Phone) -> ComputerId {
    phone.sent();
    let mut computers = phone.said.iter().filter_map(|action| match action {
        Action::Send { computer, .. } => Some(*computer),
        _ => None,
    });
    computers.next().expect("there is one")
}

/// A question as `ask.get` gives it, or null for one that isn't there.
fn looked(question: &Value) -> Option<phone_changes::Answer> {
    Some(answer(&json!({ "result": question }).to_string()))
}

#[test]
fn while_the_fonso_moves_the_same_request_goes_again_after_three_seconds_and_then_every_five() {
    for (tap, good) in all_that_go_along() {
        for outcome in both("agent_move_frozen") {
            let (mut phone, _) = tapped(tap.clone());
            let (_, first, _) = phone.sent();
            is_refused_with(&mut phone, outcome.clone());
            assert_eq!(phone.said, [], "the person hears nothing of it");
            assert!(phone.progress.is_moving);
            for pause in [3, 5, 5, 5] {
                assert!(sends(&phone.wait(pause * SECOND - 1)).is_empty());
                phone.wait(1);
                let (_, call, _) = phone.sent();
                assert_eq!(call, first, "a repeat is the same");
                assert_eq!(goes_to(&phone), MAC);
                is_refused_with(&mut phone, outcome.clone());
            }
            phone.wait(5 * SECOND);
            is_refused_with(&mut phone, ran(good));
            assert_eq!(phone.replied(), DONE);
        }
    }
}

#[test]
fn a_move_gets_three_minutes_from_the_tap_and_then_nothing_was_sent() {
    let (mut phone, _) = tapped(yes());
    is_refused_with(&mut phone, refused("agent_move_frozen"));
    let mut end = None;
    while end.is_none() {
        phone.wait(SECOND);
        end = phone.reply();
        if !sends(&phone.said).is_empty() {
            is_refused_with(&mut phone, refused("agent_move_frozen"));
            end = phone.reply();
        }
    }
    assert_eq!(end, Some(End::Refused(Why::Moving.into())));
    assert!(
        (175 * SECOND..=180 * SECOND).contains(&phone.now),
        "{}",
        phone.now
    );
    assert_eq!(phone.changes.wake_at(), None);
}

#[test]
fn after_the_move_it_is_asked_where_the_fonso_runs_and_the_same_request_goes_there() {
    for (tap, good) in all_that_go_along() {
        for code in ["agent_move_released", "agent_held_elsewhere"] {
            for outcome in both(code) {
                let (mut phone, id) = tapped(tap.clone());
                let (_, first, _) = phone.sent();
                is_refused_with(&mut phone, outcome);
                assert_eq!(phone.said, [Action::WhereIs(id)]);
                assert!(phone.progress.is_moving);
                phone.event(Event::Runs(id, on(HOME, 2)));
                assert_eq!(phone.said[0], Action::Goes { id, computer: HOME });
                let (_, call, _) = phone.sent();
                assert_eq!((call, goes_to(&phone)), (first, HOME));
                assert!(!phone.progress.is_moving);
                is_refused_with(&mut phone, ran(good));
                assert_eq!(phone.replied(), DONE);
            }
        }
    }
}

/// A computer says "not found" about a question that has moved, exactly as about one that is gone.
#[test]
fn not_found_is_no_end_before_the_computer_of_the_fonso_has_said_it() {
    let (mut phone, id) = tapped(yes());
    let gone = || ran(r#"{"ok":false,"code":"not_found"}"#);
    is_refused_with(&mut phone, gone());
    assert_eq!(phone.said, [Action::WhereIs(id)]);
    assert!(!phone.progress.is_moving, "nobody has said that it moves");
    phone.event(Event::Runs(id, on(HOME, 2)));
    assert_eq!(goes_to(&phone), HOME);
    is_refused_with(&mut phone, gone());
    // It could have moved on in the meantime.
    assert_eq!(phone.said, [Action::WhereIs(id)]);
    phone.event(Event::Runs(id, on(HOME, 2)));
    let End::Refused(refused) = phone.replied() else {
        panic!("it's gone");
    };
    assert_eq!(refused.code(), Some("not_found"));
}

/// The lists have the Fonso on the computer that has just said "not found". They were read after that, and the Fonso can
/// have come back with the question in between.
#[test]
fn not_found_counts_only_if_the_fonso_was_there_all_the_while() {
    let (mut phone, id) = tapped(yes());
    let gone = || ran(r#"{"ok":false,"code":"not_found"}"#);
    is_refused_with(&mut phone, gone());
    phone.event(Event::Runs(id, on(MAC, 3)));
    assert_eq!(goes_to(&phone), MAC, "once more");
    is_refused_with(&mut phone, gone());
    // It was away again.
    phone.event(Event::Runs(id, on(MAC, 5)));
    is_refused_with(&mut phone, gone());
    phone.event(Event::Runs(id, on(MAC, 5)));
    assert!(matches!(phone.replied(), End::Refused(_)));
}

#[test]
fn when_nobody_can_say_where_it_runs_it_was_not_sent() {
    let (mut phone, id) = tapped(yes());
    is_refused_with(&mut phone, ran(r#"{"ok":false,"code":"not_found"}"#));
    let mut end = None;
    while end.is_none() {
        phone.event(Event::Runs(id, Runs::Unknown));
        end = phone.reply();
        if end.is_none() {
            phone.wait(SECOND);
            end = phone.reply();
        }
    }
    // Not that it was answered already, because nobody knows that.
    assert_eq!(end, Some(End::NotSent));
    assert!(phone.now <= 31 * SECOND, "{}", phone.now);
}

#[test]
fn a_fonso_on_a_computer_that_this_phone_is_not_paired_with_ends_it_at_once() {
    let (mut phone, id) = tapped(yes());
    is_refused_with(&mut phone, refused("agent_move_released"));
    phone.event(Event::Runs(id, Runs::NotPaired));
    assert_eq!(phone.replied(), End::Refused(Why::MovedAway.into()));
}

#[test]
fn a_move_that_is_given_up_needs_no_whole_pause_when_the_lists_know_it() {
    let (mut phone, id) = tapped(yes());
    is_refused_with(&mut phone, refused("agent_move_frozen"));
    phone.event(Event::Runs(id, Runs::Moving));
    assert_eq!(phone.said, []);
    phone.event(Event::Runs(id, on(MAC, 1)));
    assert_eq!(goes_to(&phone), MAC);
    assert!(!phone.progress.is_moving);
}

/// Somebody moves the Fonso and shuts the old computer down.
#[test]
fn the_old_computer_need_not_come_back() {
    let (mut phone, id) = tapped(yes());
    is_refused_with(&mut phone, refused("agent_move_frozen"));
    phone.event(Event::SessionDown(MAC));
    phone.wait(10 * SECOND);
    assert_eq!(phone.said, []);
    phone.event(Event::Runs(id, on(HOME, 2)));
    assert_eq!(goes_to(&phone), HOME);
}

/// The answer was saved before the move, and its reply got lost. It has gone along with the question.
#[test]
fn an_answer_that_was_saved_before_the_move_is_found_on_the_new_computer() {
    let (mut phone, id) = tapped(yes());
    is_refused_with(&mut phone, LOST);
    let (look, ..) = phone.looks();
    phone.event(Event::Looked(look, looked(&Value::Null)));
    assert_eq!(phone.said, [Action::WhereIs(id)]);
    phone.event(Event::Runs(id, on(HOME, 2)));
    let (look, ..) = phone.looks();
    assert!(phone.said.contains(&Action::Goes { id, computer: HOME }));
    let ours = json!({"requestID": "ask-1", "question": "Now?", "askedAt": 1,
        "answeredAt": 2, "answer": "Yes"});
    phone.event(Event::Looked(look, looked(&ours)));
    assert_eq!(phone.replied(), DONE);
}

/// Twice the same words in the thread are worse than a "may have arrived".
#[test]
fn a_question_back_in_doubt_is_looked_for_on_the_new_computer_and_never_goes_twice() {
    let (mut phone, id) = tapped(asks_back());
    is_refused_with(&mut phone, LOST);
    let (look, ..) = phone.looks();
    phone.event(Event::Looked(look, looked(&Value::Null)));
    phone.event(Event::Runs(id, on(HOME, 2)));
    let (look, ..) = phone.looks();
    let without = json!({"requestID": "ask-1", "question": "Now?", "askedAt": 1});
    phone.event(Event::Looked(look, looked(&without)));
    assert!(matches!(
        phone.replied(),
        End::MaybeArrived { looked: true, .. }
    ));
    assert!(sends(&phone.said).is_empty());
}

#[test]
fn a_setting_waits_for_no_move() {
    for (tap, _) in crate::taps::each() {
        let mut phone = Phone::connected();
        phone.tap(tap);
        is_refused_with(&mut phone, refused("agent_moving"));
        assert_eq!(phone.replied(), End::Refused(Why::Moving.into()));
    }
}

/// Rooms, approvals and what is set for a whole computer stay where they are.
#[test]
fn what_stays_behind_follows_nobody() {
    for (tap, _) in crate::taps::each() {
        if matches!(
            tap,
            Tap::Answer(_) | Tap::Clarify(_) | Tap::KeepForLater(_) | Tap::Dismiss(_)
        ) {
            continue;
        }
        let mut phone = Phone::connected();
        phone.tap(tap);
        is_refused_with(&mut phone, refused("not_found"));
        assert!(matches!(phone.replied(), End::Refused(_)));
    }
}

#[test]
fn it_can_be_taken_back_while_nothing_of_it_has_gone_out() {
    let taps = all_that_go_along().into_iter().map(|(tap, _)| tap);
    for tap in taps {
        let can = matches!(tap, Tap::Answer(_) | Tap::Clarify(_) | Tap::Dismiss(_));
        let (mut phone, id) = tapped(tap);
        // It's out.
        assert!(!phone.progress.can_be_taken_back);
        let (change, ..) = phone.sent();
        assert_eq!(phone.event(Event::TakeBack(id)), []);
        phone.ends(change, refused("agent_move_frozen"));
        assert_eq!(phone.progress.can_be_taken_back, can);
        phone.event(Event::TakeBack(id));
        assert_eq!(phone.reply(), can.then_some(End::TakenBack));
        assert_eq!(phone.changes.wake_at().is_none(), can);
    }
    // In doubt nobody can promise it.
    let (mut phone, id) = tapped(yes());
    is_refused_with(&mut phone, LOST);
    assert!(!phone.progress.can_be_taken_back);
    assert_eq!(phone.event(Event::TakeBack(id)), []);
    // Without a session nothing has gone out either.
    let mut phone = Phone::new();
    let id = phone.tap(yes());
    assert!(phone.progress.can_be_taken_back);
    phone.event(Event::TakeBack(id));
    assert_eq!(phone.replied(), End::TakenBack);
}

#[test]
fn an_upload_stays_behind_and_the_photos_are_brought_to_the_new_computer() {
    let photo = Photo {
        file: "file 1".into(),
        name: "roof.jpg".into(),
    };
    let Tap::Answer(mut tap) = yes() else {
        unreachable!("it's an answer");
    };
    tap.photos = vec![photo.clone()];
    let mut phone = Phone::connected();
    phone.event(Event::SessionUp(HOME));
    phone.brings = false;
    let id = phone.tap(Tap::Answer(tap));
    let bring = |computer| Action::Bring {
        id,
        computer,
        photos: vec![photo.clone()],
    };
    assert_eq!(phone.said, [bring(MAC)]);
    phone.event(Event::Brought(id, Ok(vec!["att_mac".into()])));
    is_refused_with(&mut phone, refused("agent_move_released"));
    phone.event(Event::Runs(id, on(HOME, 2)));
    assert_eq!(
        phone.said,
        [Action::Goes { id, computer: HOME }, bring(HOME)]
    );
    phone.event(Event::Brought(id, Ok(vec!["att_home".into()])));
    let (_, call, _) = phone.sent();
    let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
    let expected = json!([{"attachment_id": "att_home", "filename": "roof.jpg"}]);
    assert_eq!(params["attachments"], expected);
    // It goes back, and the first upload is still there.
    is_refused_with(&mut phone, refused("agent_move_released"));
    phone.event(Event::Runs(id, on(MAC, 3)));
    let (_, call, _) = phone.sent();
    assert!(call.params.contains("att_mac"), "{}", call.params);
}

#[test]
fn a_break_in_the_middle_of_a_move_changes_nothing() {
    let (mut phone, _) = tapped(yes());
    is_refused_with(&mut phone, refused("agent_move_frozen"));
    phone.wait(3 * SECOND);
    is_refused_with(&mut phone, DID_NOT_RUN);
    let said = phone.wait(MINUTE);
    assert_eq!(sends(&said).len(), 1, "{said:?}");
}
