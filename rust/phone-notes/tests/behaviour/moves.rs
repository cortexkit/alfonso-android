//! A Fonso that goes to another computer with everything that belongs to it, and what the old one says then.

use phone_notes::*;
use serde_json::{Value, json};

use crate::computer::Computer;
use crate::support::*;

/// A review with a note of the person, and the row of it.
fn reviewed() -> (Phone, NoteKey) {
    let mut computer = Computer::new();
    let notes = json!([{ "clientNoteId": "first", "kind": "question", "text": "Why?" }]);
    computer.begins(file_subject(TEXT), notes, person());
    (Phone::reading(computer), "c:first".into())
}

fn refused(phone: &mut Phone, call: &Call, code: &str) {
    phone.does(Event::Ended(
        call.number,
        CallEnd::Refused(Refusal {
            code: code.to_owned(),
            detail: None,
        }),
    ));
}

fn set_in(calls: &[Call]) -> &Call {
    let mut sets = calls.iter().filter(|call| call.request.is_change());
    let set = sets.next().expect("a set");
    assert!(sets.next().is_none(), "one at a time");
    set
}

/// During the move the old computer takes nothing. The same set goes again after a pause, although nobody has said yet
/// that the Fonso moves, and after three seconds the bar says what it waits for.
#[test]
fn a_set_that_meets_a_frozen_fonso_goes_again_by_itself() {
    let (mut phone, _) = reviewed();
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.sends();
    phone.computer.is_moving = true;
    let calls = phone.stores_all();
    let set = set_in(&calls).clone();
    let served = phone.serves(&set);
    assert_eq!(served.as_ref().expect_err("no").code, "agent_move_frozen");
    phone.ends(&set, served);
    assert_eq!(phone.bar().way, Some(Way::Sending));
    let calls = phone.waits_alone(3 * SECOND);
    assert_eq!(calls, []);
    assert!(matches!(
        phone.bar().way,
        Some(Way::Waits {
            is_moving: true,
            end: WayOut::TakeBack,
            ..
        })
    ));
    phone.computer.is_moving = false;
    let calls = phone.waits_alone(2 * SECOND);
    let again = set_in(&calls).clone();
    assert_eq!(again.request, set.request);
    let served = phone.serves(&again);
    phone.ends(&again, served);
    phone.settles();
    assert_eq!(phone.places, 0, "nobody had to be asked");
    assert_eq!(phone.words(), ["Three", "Why?"]);
    assert_eq!(phone.bar().not_sent, None);
}

/// After the move the old computer has no trace of the review, or, rarely, says that the Fonso has left. The same set goes
/// to the new one, and nothing of the review is forgotten meanwhile.
#[test]
fn a_set_that_the_old_computer_does_not_know_goes_to_the_new_one() {
    for code in ["review_not_found", "agent_move_released"] {
        let (mut phone, first) = reviewed();
        phone.answers(&first, "Now?");
        phone.sends();
        let calls = phone.stores_all();
        let set = set_in(&calls).clone();
        phone.computer.moves();
        phone.computer.is_released = code == "agent_move_released";
        let served = phone.serves(&set);
        assert_eq!(served.as_ref().expect_err("no").code, code);
        phone.ends(&set, served);
        // It's asked for the place, by a question that begins now, and nothing else goes out.
        let Some(Action::AskPlace { fonso, .. }) = phone.waiting.back() else {
            panic!("{:?}", phone.waiting);
        };
        assert_eq!(fonso.as_ref().map(FonsoId::as_str), Some("agent_juniper"));
        assert_eq!(phone.waiting.len(), 1);
        let row = phone.row(&first);
        assert_eq!((row.answers.len(), row.is_gone), (1, false));
        assert_eq!(phone.bar().not_sent, None);
        assert_eq!(phone.storage.reviews.len(), 1);
        let calls = phone.stores_all();
        let again = set_in(&calls).clone();
        assert_eq!(again.request, set.request);
        assert_eq!(again.computer.as_str(), "computer-1");
        let served = phone.serves(&again);
        phone.ends(&again, served);
        phone.settles();
        assert_eq!(phone.row(&first).answers.len(), 1);
        assert_eq!(
            phone.computer.newest().notes[0]["replies"][0]["text"],
            "Now?"
        );
    }
}

/// What the old computer says after the caller has named the new one is about nothing any more.
#[test]
fn a_late_refusal_of_the_old_computer_is_passed_over() {
    let (mut phone, first) = reviewed();
    phone.answers(&first, "Now?");
    phone.sends();
    let calls = phone.stores_all();
    let set = set_in(&calls).clone();
    phone.computer.moves();
    phone.is(Standing::Here);
    refused(&mut phone, &set, "review_not_found");
    phone.settles();
    assert_eq!(phone.places, 0);
    assert_eq!(phone.row(&first).answers.len(), 1);
    assert_eq!(phone.bar().on_their_way, count(0, 0, 0));
}

/// A reading that finds nothing at the old computer takes no note off the page, not even for a moment, and the kept review
/// stays.
#[test]
fn a_page_stays_when_the_old_computer_has_nothing_any_more() {
    let (mut phone, first) = reviewed();
    phone.computer.moves();
    let calls = phone.waits_alone(15 * SECOND);
    let [watch] = &calls[..] else {
        panic!("{calls:?}");
    };
    assert_eq!(watch.request.operation(), "review.watch");
    let served = phone.serves(watch);
    phone.ends(watch, served);
    assert_eq!(phone.words(), ["Why?"]);
    assert_eq!(phone.storage.reviews.len(), 1);
    phone.settles();
    assert_eq!((phone.places, phone.words()), (1, vec!["Why?"]));

    // The same at an opening: the list is empty, and the whole review isn't there.
    phone.does(Event::Open { review: None });
    phone.computer.moves();
    let list = phone.call();
    let served = phone.serves(&list);
    assert_eq!(served.as_ref().expect("a list")["reviews"], json!([]));
    phone.ends(&list, served);
    assert_eq!(phone.words(), ["Why?"]);
    assert_eq!(phone.page().earlier, Earlier::Looking);
    phone.settles();
    assert_eq!((phone.places, phone.words()), (2, vec!["Why?"]));
    assert!(phone.row(&first).can_answer);
    assert_eq!(phone.storage.reviews.len(), 1);
    assert_eq!(phone.page().earlier, Earlier::Known);
}

/// Only the computer that runs the Fonso can say that a review is gone.
#[test]
fn a_review_is_gone_when_the_computer_of_its_fonso_says_so() {
    let (mut phone, first) = reviewed();
    phone.answers(&first, "Now?");
    phone.sends();
    phone.computer.reviews.clear();
    let calls = phone.stores_all();
    let set = set_in(&calls).clone();
    let served = phone.serves(&set);
    phone.ends(&set, served);
    assert_eq!(phone.bar().on_their_way, count(0, 1, 0));
    // Nobody knew before how often the Fonso had moved. So the first time it goes once more, at once.
    let calls = phone.stores_all();
    assert_eq!((phone.places, phone.bar().not_sent.clone()), (1, None));
    let again = set_in(&calls).clone();
    assert_eq!(again.request, set.request);
    let served = phone.serves(&again);
    phone.ends(&again, served);
    phone.stores_all();
    assert_eq!(phone.places, 2);
    let not_sent = phone.bar().not_sent.clone().expect("it's refused");
    assert_eq!(not_sent.problem, Problem::ReviewGone);
    assert_eq!(phone.bar().to_send, count(0, 1, 0));

    // "The Fonso has left" from the very computer that runs it means that the last word isn't spoken yet.
    let (mut phone, first) = reviewed();
    phone.answers(&first, "Now?");
    phone.sends();
    let calls = phone.stores_all();
    refused(&mut phone, set_in(&calls), "agent_move_released");
    phone.stores_all();
    assert_eq!((phone.places, phone.bar().not_sent.clone()), (1, None));
    assert_eq!(phone.bar().on_their_way, count(0, 1, 0));
}

/// The Fonso can have been away just when its computer was asked. It runs there again when the lists are asked, but the number
/// of its moves is another one. So "not there" isn't believed, and the same set goes once more.
#[test]
fn not_there_is_not_believed_when_the_fonso_has_left_and_come_back_meanwhile() {
    let (mut phone, first) = reviewed();
    phone.answers(&first, "Now?");
    phone.sends();
    let mut calls = phone.stores_all();
    for round in 1..=3 {
        let set = set_in(&calls).clone();
        phone.computer.leaves_and_comes_back();
        refused(&mut phone, &set, "review_not_found");
        calls = phone.stores_all();
        assert_eq!(phone.places, round);
        assert_eq!(phone.bar().not_sent, None, "after {round}");
        assert_eq!(set_in(&calls).request, set.request);
    }
    let set = set_in(&calls).clone();
    let served = phone.serves(&set);
    phone.ends(&set, served);
    phone.settles();
    assert_eq!(phone.row(&first).answers.len(), 1);

    // A reading takes nothing off the page either.
    let calls = phone.waits_alone(15 * SECOND);
    let [watch] = &calls[..] else {
        panic!("{calls:?}");
    };
    phone.computer.leaves_and_comes_back();
    refused(&mut phone, watch, "review_not_found");
    phone.settles();
    assert_eq!(phone.words(), ["Why?"]);
    assert_eq!(phone.storage.reviews.len(), 1);
}

/// Two services have their own words for a Fonso that has left. All of them mean the same.
#[test]
fn every_code_for_a_fonso_that_has_left_leads_to_the_new_computer() {
    for code in [
        "agent_move_released",
        "agent_held_elsewhere",
        "session_held_elsewhere",
    ] {
        let (mut phone, first) = reviewed();
        phone.answers(&first, "Now?");
        phone.sends();
        let calls = phone.stores_all();
        let set = set_in(&calls).clone();
        phone.computer.moves();
        refused(&mut phone, &set, code);
        let calls = phone.stores_all();
        assert_eq!(
            (phone.places, phone.bar().not_sent.clone()),
            (1, None),
            "{code}"
        );
        let again = set_in(&calls).clone();
        assert_eq!(again.request, set.request);
        assert_eq!(again.computer.as_str(), "computer-1", "{code}");
    }
}

/// When nobody can say where the Fonso is, nothing is given up, and it goes on with pauses.
#[test]
fn without_a_place_the_same_is_tried_again_after_a_pause() {
    let (mut phone, first) = reviewed();
    phone.is_lost = true;
    phone.answers(&first, "Now?");
    phone.sends();
    phone.computer.moves();
    for round in 1..=3 {
        let calls = if round == 1 {
            phone.stores_all()
        } else {
            phone.waits_alone((5 * SECOND) << (round - 2))
        };
        let set = set_in(&calls).clone();
        assert_eq!(set.computer.as_str(), "computer-0");
        refused(&mut phone, &set, "review_not_found");
        assert_eq!(phone.stores_all(), []);
        assert_eq!(phone.places, round);
        assert_eq!(phone.words(), ["Why?"]);
    }
    // An answer that never comes counts as none.
    let calls = phone.waits_alone(20 * SECOND);
    refused(&mut phone, set_in(&calls), "review_not_found");
    assert!(matches!(
        phone.waiting.pop_back(),
        Some(Action::AskPlace { .. })
    ));
    phone.is_lost = false;
    let calls = phone.waits_alone(4 * MINUTE);
    assert_eq!(calls, []);
    phone.waits(6 * MINUTE);
    assert_eq!(phone.bar().on_their_way, count(0, 0, 0));
    assert_eq!(
        phone.computer.newest().notes[0]["replies"][0]["text"],
        json!("Now?")
    );
}

/// An alert opens a page before there is a machine, and there it's the same.
#[test]
fn an_opening_from_a_review_can_find_nothing_at_the_old_computer() {
    let id = ReviewId::from("rv_1");
    for code in ["review_not_found", "agent_move_released"] {
        let refusal = Refusal {
            code: code.to_owned(),
            detail: Some(Value::Null.to_string()),
        };
        let end = CallEnd::Refused(refusal);
        assert_eq!(FromReview::read(&id, &end).err(), Some(CannotOpen::Gone));
    }
}
