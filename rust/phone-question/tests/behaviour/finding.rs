//! Opening, and where the question is.

use phone_question::{
    Action, AnsweredBy, Around, Event, Field, Millis, NotYet, Notice, Opening, Reach, ReadEnd,
    RunsOn, Settled, Silence, State,
};
use serde_json::json;

use crate::support::{
    HOME, MINUTE, Phone, SECOND, SILENT, STUDIO, answer, answered, around, listed, named, opening,
    plain, unknown, with,
};

const THERE: Reach = Reach::Answering;

/// A page that was opened from an alert of studio.
fn from_an_alert(around: Around) -> Phone {
    Phone::opens(Opening {
        sender: Some(STUDIO.into()),
        around,
        ..opening(None)
    })
}

fn asks(phone: &mut Phone, computer: &str) -> phone_question::ReadingId {
    let (reading, asked) = phone.reading();
    assert_eq!(asked.as_str(), computer);
    reading
}

#[test]
fn a_question_in_the_list_is_there_at_once_and_is_read_once() {
    let mut phone = Phone::opens(opening(Some(listed(STUDIO, &plain(1)))));
    assert_eq!(*phone.state(), State::Open);
    let reading = asks(&mut phone, STUDIO);
    phone.does(Event::Read(reading, ReadEnd::Failed));
    assert!(!phone.has_changed);
    phone.waits(60 * MINUTE);
    assert_eq!(phone.actions, [], "the watch tells of every change");
    assert_eq!(phone.question.wake_at(), None);
}

#[test]
fn the_computer_that_sent_the_alert_is_asked_first() {
    let mut phone = from_an_alert(around(&[(HOME, THERE), (STUDIO, THERE)]));
    assert_eq!(*phone.state(), State::Looking);
    assert_eq!(phone.page().about, None);
    let reading = asks(&mut phone, STUDIO);
    phone.does(Event::Read(reading, answer(None)));
    assert_eq!(*phone.state(), State::Looking);
    let reading = asks(&mut phone, HOME);
    phone.does(Event::Read(reading, answer(Some(&plain(1)))));
    assert_eq!(*phone.state(), State::Open);
    assert_eq!(phone.page().computer, Some(named("home-pc")));
    assert_eq!(
        phone.question.asked_by().and_then(|by| by.fonso.clone()),
        Some("agent_mila".into())
    );
}

#[test]
fn when_none_has_it_it_is_gone() {
    let mut phone = from_an_alert(around(&[(HOME, THERE), (STUDIO, THERE)]));
    let reading = asks(&mut phone, STUDIO);
    phone.does(Event::Read(reading, answer(None)));
    let reading = asks(&mut phone, HOME);
    phone.does(Event::Read(reading, answer(None)));
    assert_eq!(*phone.state(), State::Looking);
    // Meanwhile it can have moved from home-pc to studio.
    let reading = asks(&mut phone, STUDIO);
    phone.does(Event::Read(reading, answer(None)));
    let computer = Some(named("studio"));
    assert_eq!(*phone.state(), State::Gone { computer });
    assert_eq!(phone.waits(60 * MINUTE).actions, []);
    // It turns up after all.
    phone.is_listed(&plain(1));
    assert_eq!(*phone.state(), State::Open);
}

#[test]
fn a_computer_that_does_not_answer_is_named_and_the_page_opens_when_it_does() {
    let mut phone = from_an_alert(around(&[(HOME, THERE), (STUDIO, SILENT)]));
    let reading = asks(&mut phone, HOME);
    phone.does(Event::Read(reading, answer(None)));
    let computer = Some(named("studio"));
    assert_eq!(*phone.state(), State::Away { computer });
    assert_eq!(phone.waits(60 * MINUTE).actions, []);
    let connecting = Reach::Connecting { last_answer: None };
    phone.does(Event::Around(around(&[
        (HOME, THERE),
        (STUDIO, connecting),
    ])));
    assert!(matches!(phone.state(), State::Away { .. }));
    phone.does(Event::Around(around(&[(HOME, THERE), (STUDIO, THERE)])));
    let reading = asks(&mut phone, STUDIO);
    phone.does(Event::Read(reading, answer(Some(&plain(1)))));
    assert_eq!(*phone.state(), State::Open);
}

/// When several don't answer and none of them sent an alert, nobody can say whose question it is.
#[test]
fn nobody_is_named_when_it_is_not_certain() {
    let phone = Phone::opens(Opening {
        around: around(&[(HOME, SILENT), (STUDIO, SILENT)]),
        ..opening(None)
    });
    assert_eq!(*phone.state(), State::Away { computer: None });
    let phone = from_an_alert(around(&[(HOME, SILENT), (STUDIO, SILENT)]));
    let computer = Some(named("studio"));
    assert_eq!(*phone.state(), State::Away { computer });
}

#[test]
fn a_reading_without_an_answer_is_tried_again() {
    let mut phone = from_an_alert(around(&[(STUDIO, THERE)]));
    let reading = asks(&mut phone, STUDIO);
    phone.does(Event::Read(reading, ReadEnd::Failed));
    assert!(matches!(phone.state(), State::Away { .. }));
    phone.waits(5 * SECOND);
    // This time nothing comes back at all.
    asks(&mut phone, STUDIO);
    phone.waits(10 * SECOND);
    assert_eq!(phone.actions, []);
    phone.does(Event::TryNow);
    let reading = asks(&mut phone, STUDIO);
    let refusal = br#"{"code":"store_busy","message":"later"}"#;
    phone.does(Event::Read(reading, ReadEnd::Answered(refusal.to_vec())));
    assert!(
        matches!(phone.state(), State::Away { .. }),
        "an error is no answer"
    );
    phone.waits(5 * SECOND).reads(Some(&plain(1)));
    assert_eq!(*phone.state(), State::Open);
}

/// Vanishing alone says nothing. The question is read before the page says anything, and meanwhile nothing is sent.
#[test]
fn a_row_that_vanishes_is_looked_up() {
    let mut phone = Phone::at(&plain(1));
    phone.chooses("Staging").does(Event::NotListed);
    assert_eq!(*phone.state(), State::Open);
    assert_eq!(phone.page().can.send, Err(NotYet::Checking));
    assert_eq!(phone.page().armed, None);
    phone.reads(Some(&answered(plain(1), "Production")));
    let State::Settled(Settled::Answered { by, .. }) = phone.state() else {
        panic!("{:?}", phone.state());
    };
    assert_eq!(*by, Some(AnsweredBy::Elsewhere));
}

#[test]
fn an_open_question_that_no_list_has_is_read_every_half_minute() {
    let mut phone = Phone::at(&plain(1));
    phone.does(Event::NotListed).reads(Some(&plain(1)));
    assert_eq!(phone.page().can.dismiss, Ok(()));
    for _ in 0..3 {
        phone.waits(MINUTE / 2 - 1);
        assert_eq!(phone.actions, []);
        phone.waits(1).reads(Some(&plain(1)));
    }
    phone.is_listed(&plain(1)).waits(60 * MINUTE);
    assert_eq!(phone.actions, []);
}

#[test]
fn without_its_computer_the_page_stays_readable() {
    let mut phone = Phone::at(&plain(1));
    phone.does(Event::Around(around(&[(STUDIO, SILENT)])));
    assert_eq!(*phone.state(), State::Open);
    assert_eq!(phone.page().can.send, Err(NotYet::Unreachable));
    phone.types(Field::Words, "Both");
    assert_eq!(phone.text(&Field::Words), "Both");
    for reach in [Reach::Updating, Reach::Connecting { last_answer: None }] {
        phone.does(Event::Around(around(&[(STUDIO, reach)])));
        assert_eq!(phone.page().can.send, Ok(()), "what is sent waits for it");
    }
}

#[test]
fn a_moving_fonso_takes_its_question_along() {
    let mut phone = Phone::opens(Opening {
        around: around(&[(STUDIO, THERE), (HOME, THERE)]),
        ..opening(Some(listed(STUDIO, &plain(1))))
    });
    phone.reads(Some(&plain(1))).types(Field::Words, "Both");
    let mut moving = listed(STUDIO, &plain(1));
    moving.moving = true;
    phone.does(Event::Listed(moving));
    assert!(phone.page().moving);
    assert_eq!(phone.page().can.send, Err(NotYet::Moving));
    phone.does(Event::Listed(listed(HOME, &plain(1))));
    assert!(!phone.page().moving);
    assert_eq!(phone.page().computer, Some(named("home-pc")));
    phone.taps_send().passes(SECOND);
    phone.taps_send();
    let [phone_question::Action::Send { computer, .. }] = &phone.actions[..] else {
        panic!("{:?}", phone.actions);
    };
    assert_eq!(computer.as_str(), HOME);
}

/// The old computer can keep a copy that says nothing about an answer which went to the new one.
#[test]
fn only_the_computer_of_the_question_says_what_became_of_it() {
    let mut phone = Phone::opens(Opening {
        around: around(&[(STUDIO, THERE), (HOME, THERE)]),
        ..opening(Some(listed(HOME, &plain(1))))
    });
    phone.reads(Some(&plain(1))).chooses("Staging");
    let (tap, _) = phone.sends();
    phone.does(Event::Around(around(&[(STUDIO, THERE), (HOME, SILENT)])));
    phone
        .ends(tap, crate::support::unknown(None))
        .waits(60 * MINUTE);
    assert_eq!(phone.actions, []);
    assert_eq!(*phone.state(), State::Unsure);
}

#[test]
fn a_page_that_was_opened_closed_never_says_answered_elsewhere() {
    let over = answered(plain(1), "Staging");
    let mut phone = from_an_alert(around(&[(STUDIO, THERE)]));
    phone.reads(Some(&over));
    let by = |phone: &Phone| match phone.state() {
        State::Settled(Settled::Answered { by, .. }) => *by,
        other => panic!("{other:?}"),
    };
    assert_eq!(by(&phone), None);
    // The list still has it for a moment, and then with another small change.
    phone.is_listed(&plain(1));
    assert_eq!(by(&phone), None);
    let delivered = json!({ "resolution": "answered_delivered" });
    phone.is_listed(&with(over, &delivered));
    phone.does(Event::NotListed);
    assert_eq!(by(&phone), None);
    assert_eq!(phone.page().notice, None);
    // Asked anew it is open, and from then on it can be answered elsewhere.
    phone
        .is_listed(&plain(2))
        .is_listed(&answered(plain(2), "Production"));
    assert_eq!(by(&phone), Some(AnsweredBy::Elsewhere));
}

#[test]
fn silence_has_four_meanings_and_changes_at_its_moment() {
    let shown = |record| Phone::at(&record).page().silence;
    assert_eq!(shown(plain(1)), Some(Silence::Waits));
    let phone = Phone::at(&plain(1));
    let at = phone.now.real + 3 * MINUTE;
    let window = |at: i64| json!({ "silencePolicy": { "mode": "veto_window", "waitUntil": at } });
    let record = with(plain(1), &window(at));
    let mut phone = Phone::at(&record);
    assert_eq!(phone.page().silence, Some(Silence::AheadAt(at)));
    phone.waits(3 * MINUTE - 1);
    assert_eq!(phone.page().silence, Some(Silence::AheadAt(at)));
    phone.waits(1);
    assert_eq!(phone.page().silence, Some(Silence::AheadAnyTime));
    let damage = with(record, &json!({ "materialDamage": true }));
    assert_eq!(shown(damage), Some(Silence::NeverAhead));
    // It waits, whatever moment stands beside it.
    let blocks = json!({ "silencePolicy": { "mode": "block", "waitUntil": at } });
    assert_eq!(shown(with(plain(1), &blocks)), Some(Silence::Waits));
}

#[test]
fn the_marks_of_a_question() {
    let record = with(
        plain(1),
        &json!({
            "blocking": true, "materialDamage": true, "reversibility": 0.39, "urgency": "high", "context": "C",
            "whyItMatters": "W", "scope": " ", "attachments": [
                { "kind": "link", "title": "bad", "url": "file:///etc/hosts" }, { "kind": "file", "title": "old", "index": 2 },
                { "kind": "sculpture" },
            ],
        }),
    );
    let phone = Phone::at(&record);
    let about = phone.page().about.clone().expect("the question");
    assert!(about.stops && about.damage && about.hard_to_undo);
    assert_eq!(about.urgency.as_deref(), Some("high"));
    assert_eq!(
        (about.context.as_ref().map(|its| its.plain()), &about.scope),
        (Some("C".to_owned()), &None)
    );
    let opens: Vec<_> = about
        .attachments
        .iter()
        .map(|one| one.opens.clone())
        .collect();
    assert_eq!(opens, [None, Some(phone_question::Opens::Inline(2)), None]);
    let table = json!({ "reversibility": 0.4, "urgency": "Normal" });
    let about = Phone::at(&with(plain(1), &table))
        .page()
        .about
        .clone()
        .expect("the question");
    assert!(!about.hard_to_undo && about.urgency.is_none());
}

#[test]
fn a_line_about_a_new_version_needs_a_new_version() {
    let mut phone = Phone::at(&plain(1));
    phone.is_listed(&with(plain(1), &json!({ "asOf": { "seq": 4 } })));
    assert_eq!(phone.page().notice, None);
    assert!(!phone.has_changed);
    phone.is_listed(&plain(2));
    assert_eq!(phone.page().notice, Some(Notice::Updated));
}

/// Studio was asked while the Fonso was away from it, and says "no" only when the list has the question there again.
#[test]
fn an_older_no_does_not_count_against_the_list() {
    let mut phone = Phone::opens(Opening {
        around: around(&[(STUDIO, THERE), (HOME, THERE)]),
        ..opening(Some(listed(STUDIO, &plain(1))))
    });
    phone.reads(Some(&plain(1))).does(Event::NotListed);
    let reading = asks(&mut phone, STUDIO);
    phone.is_listed(&plain(1));
    phone.does(Event::Read(reading, answer(None)));
    assert_eq!(*phone.state(), State::Open);

    // Here the "no" comes before the row, and home's after it.
    phone.does(Event::NotListed);
    let reading = asks(&mut phone, STUDIO);
    phone.does(Event::Read(reading, answer(None)));
    let reading = asks(&mut phone, HOME);
    phone.is_listed(&plain(1));
    phone.does(Event::Read(reading, answer(None)));
    assert_eq!(*phone.state(), State::Open);
    assert_eq!(phone.page().can.dismiss, Ok(()));
}

const HOUR: Millis = 60 * MINUTE;

/// Lets this time pass at a computer that never says anything useful. Gives the moments at which it was asked.
fn asked_within(phone: &mut Phone, span: Millis, answers: bool) -> Vec<Millis> {
    let end = phone.now.steady + span;
    let mut asked = Vec::new();
    loop {
        for action in std::mem::take(&mut phone.actions) {
            let Action::Read { reading, .. } = action else {
                panic!("{action:?}");
            };
            asked.push(phone.now.steady);
            if answers {
                phone.does(Event::Read(reading, ReadEnd::Failed));
            }
        }
        let Some(at) = phone.question.wake_at().filter(|at| *at <= end) else {
            break;
        };
        phone.passes(at - phone.now.steady);
        phone.does(Event::Tick);
    }
    phone.passes(end - phone.now.steady);
    asked
}

fn pauses(asked: &[Millis]) -> Vec<Millis> {
    let next = asked.iter().zip(&asked[1..]);
    next.map(|(one, next)| (next - one) / SECOND).collect()
}

/// 720 questions in this hour would find nothing more than these 80.
#[test]
fn in_front_the_pauses_grow_until_there_is_news() {
    let mut phone = from_an_alert(around(&[(STUDIO, THERE)]));
    let asked = asked_within(&mut phone, HOUR, true);
    assert_eq!(asked.len(), 80);
    let pauses_were = pauses(&asked);
    assert_eq!(
        pauses_were[..12],
        [5, 5, 5, 5, 5, 5, 10, 20, 40, 50, 50, 50]
    );
    assert_eq!(pauses_were.last(), Some(&50));

    let elsewhere = |moves| Around {
        runs: Some(RunsOn {
            computer: HOME.into(),
            moves: Some(moves),
        }),
        ..around(&[(STUDIO, THERE)])
    };
    let news = [
        // Its Fonso has gone, or has left and come back.
        Event::Around(elsewhere(1)),
        Event::Around(elsewhere(3)),
        // The person does something, even if there's nothing to be done.
        Event::DeleteWords { page: 0 },
    ];
    for event in news {
        phone.does(event.clone());
        let asked = asked_within(&mut phone, 10 * MINUTE, true);
        assert_eq!(pauses(&asked)[..7], [5, 5, 5, 5, 5, 5, 10], "{event:?}");
    }
    // Said once more, it's no news.
    phone.does(Event::Around(elsewhere(3)));
    let asked = asked_within(&mut phone, 10 * MINUTE, true);
    assert!(pauses(&asked).iter().all(|pause| *pause == 50), "{asked:?}");
    // A new session is looked at once.
    phone.does(Event::Around(Around {
        runs: elsewhere(3).runs,
        ..around(&[(STUDIO, SILENT)])
    }));
    assert_eq!(asked_within(&mut phone, HOUR, true), [0; 0]);
    phone.does(Event::Around(elsewhere(3)));
    let asked = asked_within(&mut phone, MINUTE, true);
    assert_eq!(pauses(&asked)[..6], [5, 5, 5, 5, 5, 5]);
}

/// Somebody waits to hear what became of their answer.
#[test]
fn a_doubt_is_looked_up_once_a_minute_at_least() {
    for answers in [true, false] {
        let mut phone = Phone::at(&plain(1));
        phone.chooses("Staging");
        let (tap, _) = phone.sends();
        phone.ends(tap, unknown(None));
        assert_eq!(*phone.state(), State::Unsure);
        let asked = asked_within(&mut phone, HOUR, answers);
        assert!(pauses(&asked).iter().all(|pause| *pause <= 60), "{asked:?}");
        assert!((60..=81).contains(&asked.len()), "{}", asked.len());
    }
}

#[test]
fn in_the_back_nobody_is_asked_and_the_return_looks_at_once() {
    let day = 24 * HOUR;
    let looks = || from_an_alert(around(&[(STUDIO, THERE)]));
    let waits_long = || {
        let mut phone = looks();
        asked_within(&mut phone, HOUR, true);
        phone
    };
    // Its answer never comes, because the app stands still.
    let is_asking = || {
        let mut phone = looks();
        phone.actions.clear();
        phone
    };
    let no_list_has_it = || {
        let mut phone = looks();
        phone.reads(Some(&plain(1)));
        phone
    };
    let is_unsure = || {
        let mut phone = Phone::at(&plain(1));
        phone.chooses("Staging");
        let (tap, _) = phone.sends();
        phone.ends(tap, unknown(None));
        phone
    };
    for phone in [waits_long(), is_asking(), no_list_has_it(), is_unsure()] {
        let mut phone = phone;
        phone.does(Event::Back);
        // A computer that comes back is no reason either.
        phone.does(Event::Around(around(&[(STUDIO, SILENT)])));
        phone.does(Event::Around(around(&[(STUDIO, THERE)])));
        assert_eq!(asked_within(&mut phone, day, true), [0; 0]);
        phone.does(Event::Front);
        asks(&mut phone, STUDIO);
    }

    // The page is opened before the app is in front.
    let mut phone = Phone::opens(Opening {
        in_back: true,
        ..opening(None)
    });
    assert_eq!(asked_within(&mut phone, day, true), [0; 0]);
    phone.does(Event::Front);
    asks(&mut phone, STUDIO);

    // An answer that has just been in doubt may still be on its way, and a reading would find the question open.
    let mut phone = is_unsure();
    phone.does(Event::Back).passes(SECOND);
    phone.does(Event::Front);
    assert_eq!(asked_within(&mut phone, 28 * SECOND, true), [0; 0]);
    assert_eq!(asked_within(&mut phone, SECOND, true).len(), 1);
}

/// What a computer has said yesterday counts no more: the question can have come to it since.
#[test]
fn after_the_return_each_computer_is_asked_anew() {
    let mut phone = from_an_alert(around(&[(HOME, THERE), (STUDIO, THERE)]));
    let reading = asks(&mut phone, STUDIO);
    phone.does(Event::Read(reading, answer(None)));
    let reading = asks(&mut phone, HOME);
    phone.does(Event::Back).passes(HOUR);
    phone.does(Event::Read(reading, answer(None)));
    phone.does(Event::Front);
    assert_eq!(*phone.state(), State::Looking);
    phone.reads(Some(&plain(1)));
    assert_eq!(*phone.state(), State::Open);
}
