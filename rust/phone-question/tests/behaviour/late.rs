//! What comes too late, or for something that is over, changes nothing. And the page closes in the middle of a tap.

use phone_question::{AnsweredBy, Event, Field, Notice, ReadEnd, Settled, State};
use serde_json::json;

use crate::support::{MINUTE, Phone, answer, answered, plain, recorded, refused, unknown, with};

#[test]
fn an_end_or_an_answer_with_an_old_number_changes_nothing() {
    let mut phone = Phone::at(&plain(1));
    phone.chooses("Staging");
    let (first, _) = phone.sends();
    phone
        .ends(first, refused("busy", None))
        .chooses("Production");
    let (second, _) = phone.sends();
    let page = phone.page().clone();
    phone.ends(first, recorded(&answered(plain(1), "Staging")));
    assert_eq!(*phone.page(), page);
    assert_eq!(*phone.state(), State::Sending);
    phone.ends(second, recorded(&answered(plain(1), "Production")));

    let mut phone = Phone::at(&plain(1));
    phone.does(Event::NotListed);
    let (reading, _) = phone.reading();
    phone.does(Event::Read(reading, answer(Some(&plain(1)))));
    phone.does(Event::Read(reading, answer(None)));
    assert_eq!(*phone.state(), State::Open);
}

#[test]
fn a_reading_that_is_older_than_the_row_does_not_take_it_back() {
    let mut phone = Phone::at(&plain(1));
    phone.does(Event::NotListed);
    let (reading, _) = phone.reading();
    let said = json!({ "thread": [{ "who": "agent", "text": "Because.", "atMs": 3 }] });
    phone.is_listed(&with(plain(1), &said));
    phone.does(Event::Read(reading, answer(Some(&plain(1)))));
    assert_eq!(phone.page().thread.len(), 1);
}

#[test]
fn a_closed_page_waits_for_the_end_of_its_tap_and_no_longer() {
    let mut phone = Phone::at(&plain(1));
    assert!(!phone.question.is_over());
    phone.types(Field::Words, "Both");
    let (tap, _) = phone.sends();
    phone.does(Event::Close);
    assert!(!phone.question.is_over());
    assert!(phone.stored.is_some());
    phone.ends(tap, recorded(&answered(plain(1), "Both")));
    assert!(phone.question.is_over());
    assert_eq!(phone.stored, None);

    // In doubt there's nothing to wait for. The next opening looks at the question itself.
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Both");
    let (tap, _) = phone.sends();
    phone.does(Event::Close).ends(tap, unknown(None));
    assert!(phone.question.is_over());
    assert_eq!(phone.waits(10 * MINUTE).actions, []);
    assert!(phone.stored.is_some());
}

/// The line about what just happened belongs to this page and to this question. Each question has a machine of its own,
/// and one that is opened again begins without a line.
#[test]
fn the_line_never_stands_on_the_next_page() {
    let mut phone = Phone::at(&plain(1));
    phone.chooses("Staging");
    let (tap, _) = phone.sends();
    phone.does(Event::Close);
    phone.ends(tap, recorded(&answered(plain(1), "Staging")));
    phone.does(Event::Open);
    assert_eq!(phone.page().notice, None);

    let mut phone = Phone::at(&plain(1));
    phone.chooses("Staging");
    let (tap, _) = phone.sends();
    phone.ends(tap, recorded(&answered(plain(1), "Staging")));
    assert_eq!(phone.page().notice, Some(Notice::AnswerSent));
    phone.does(Event::Close);
    let mut next = plain(1);
    next["requestID"] = "ask-2".into();
    let phone = Phone::opens(phone_question::Opening {
        question: "ask-2".into(),
        ..crate::support::opening(Some(crate::support::listed(crate::support::STUDIO, &next)))
    });
    assert_eq!(phone.page().notice, None);
}

/// A record of another question never gets onto this page, whoever mixed them up.
#[test]
fn another_question_is_no_answer() {
    let mut phone = Phone::at(&plain(1));
    let mut other = answered(plain(1), "Staging");
    other["requestID"] = "ask-2".into();
    phone.is_listed(&other);
    assert_eq!(*phone.state(), State::Open);
    phone.chooses("Staging");
    let (tap, _) = phone.sends();
    phone.ends(tap, recorded(&other));
    assert_eq!(*phone.state(), State::Unsure);
}

#[test]
fn a_page_that_is_opened_again_during_its_tap_still_shows_it() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Both");
    let (tap, _) = phone.sends();
    phone.does(Event::Close).does(Event::Open);
    assert_eq!(*phone.state(), State::Sending);
    let (reading, _) = phone.reading();
    phone.does(Event::Read(reading, ReadEnd::Failed));
    phone.ends(tap, recorded(&answered(plain(1), "Both")));
    assert_eq!(phone.page().notice, Some(Notice::AnswerSent));

    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Both");
    let (tap, _) = phone.sends();
    phone.does(Event::Close).ends(tap, unknown(None));
    phone.does(Event::Open);
    assert_eq!(*phone.state(), State::Unsure);
    phone.reads(Some(&answered(plain(1), "Both")));
    let State::Settled(Settled::Answered { by, .. }) = phone.state() else {
        panic!("{:?}", phone.state());
    };
    assert_eq!(*by, Some(AnsweredBy::Here));
}
