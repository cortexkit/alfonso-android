//! Notes that go with a question's answer.

use phone_notes::*;
use serde_json::json;

use crate::computer::Computer;
use crate::support::*;

/// The page of a question's document: the Fonso has begun the review itself.
fn asked() -> Phone {
    let mut computer = Computer::new();
    let notes = json!([{ "clientNoteId": "f", "kind": "question", "text": "Two or three?" }]);
    computer.begins(file_subject(TEXT), notes, fonso());
    let mut phone = Phone::new(file(), computer);
    let id = ReviewId::from("rv_1");
    let request = FromReview::request(&id);
    let answer = phone.computer.serves(request.operation(), request.params());
    let from = FromReview::read(&id, &end(answer)).expect("it");
    phone.does(Event::Open { review: Some(from) });
    phone.does(Event::Text(text(TEXT)));
    phone.is(Standing::Here);
    phone.settles();
    phone
}

fn gives(phone: &mut Phone) -> SetNumber {
    let number = SetNumber::from(phone.name("v"));
    phone.does(Event::Verdict {
        number: number.clone(),
        question: "ask_harbor".into(),
        review: "rv_1".into(),
    });
    number
}

fn round(phone: &Phone) -> Option<String> {
    match phone.said.last() {
        Some(Action::HandOver { review_round, .. }) => review_round.clone(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_notes_go_when_the_answer_is_recorded() {
    let mut phone = asked();
    let key = phone.writes(Writes::Comment, "two lamps", "Three");
    let number = gives(&mut phone);
    phone.settles();
    assert_eq!(phone.bar().on_their_way, count(1, 0, 0));
    assert_eq!(phone.bar().way, Some(Way::Sending));
    let round = round(&phone).expect("a note");
    phone.computer.verdict("rv_1", &round);
    phone.does(Event::VerdictEnded(number, VerdictEnd::Taken));
    // It stands there as sent before anything was read,
    assert_eq!(phone.row(&key).stands, Stands::Sent);
    phone.settles();
    // and once afterwards.
    assert_eq!(phone.words(), ["Three", "Two or three?"]);
    phone.waits(SECOND);
    assert!(phone.storage.written.is_none());
}

/// The service takes only notes with an answer, and drops the rest without a word. So the rest goes first.
#[test]
fn answers_and_marks_go_before_the_verdict() {
    let mut phone = asked();
    let first = NoteKey::from("c:f");
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.answers(&first, "Three.");
    phone.marks(&first, Marks::Done);
    let number = gives(&mut phone);
    let calls = phone.stores_all();
    let set = calls
        .iter()
        .find(|call| call.request.is_change())
        .expect("a set");
    let params: serde_json::Value = serde_json::from_str(set.request.params()).expect("JSON");
    let expected = json!({
        "replies": [{ "note": "n1", "text": "Three." }], "review": "rv_1",
        "sendId": format!("{number}-1"), "states": [{ "note": "n1", "state": "done" }],
    });
    assert_eq!(params, expected);
    assert!(phone.said.is_empty(), "the answer waits for it");
    let served = phone.serves(set);
    phone.ends(set, served);
    phone.settles();
    assert!(round(&phone).expect("a note").contains("Three"));
    // The answer fails afterwards. What went before it stays there, and the note is a draft again.
    phone.does(Event::VerdictEnded(number, VerdictEnd::NotTaken));
    assert_eq!(phone.bar().to_send, count(1, 0, 0));
    assert_eq!(phone.row(&first).answers.len(), 1);
}

#[test]
fn a_verdict_stays_when_what_goes_before_it_is_refused() {
    let mut phone = asked();
    phone.computer.limit = 10;
    let first = NoteKey::from("c:f");
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.answers(&first, "Rather three of them.");
    let number = gives(&mut phone);
    phone.settles();
    assert_eq!(phone.said, [Action::VerdictStays(number)]);
    assert_eq!(phone.bar().to_send, count(1, 1, 0));
    assert!(phone.row(&first).answers[0].problem.is_some());
    assert_eq!(phone.bar().on_their_way, count(0, 0, 0));
}

/// Somebody answers from the bell, and the document wasn't opened since the start of the app. Its notes go along all the
/// same, and the page of the question can say so before.
#[test]
fn notes_go_with_an_answer_also_when_the_document_is_not_open() {
    let mut phone = asked();
    let first = NoteKey::from("c:f");
    let key = phone.writes(Writes::Comment, "two lamps", "Three");
    phone.answers(&first, "Three.");
    phone.does(Event::Close);
    phone.stores_all();
    let mut phone = phone.restarts();
    assert_eq!(
        phone.bar().to_send,
        count(0, 1, 0),
        "the bar is about \"Send\""
    );
    let with = WithAnAnswer {
        goes: count(1, 1, 0),
        ..WithAnAnswer::default()
    };
    assert_eq!(phone.notes.with_an_answer(&"rv_1".into()), with);
    let id = ReviewId::from("rv_1");
    let from = FromReview::kept(&phone.storage.reviews[&id]).expect("it's kept");
    phone.does(Event::Open { review: Some(from) });
    phone.does(Event::Shown(false));
    phone.is(Standing::Here);
    let number = gives(&mut phone);
    let before = phone.notes.with_an_answer(&"rv_1".into()).before;
    assert_eq!(before, count(1, 1, 0), "all of it is on its way");
    phone.settles();
    let round = round(&phone).expect("a note");
    assert!(round.contains("two lamps") && round.contains("Three"));
    phone.computer.verdict("rv_1", &round);
    phone.does(Event::VerdictEnded(number, VerdictEnd::Taken));
    phone.settles();
    assert_eq!(phone.row(&key).stands, Stands::Sent);
    assert_eq!(
        phone.notes.with_an_answer(&"rv_1".into()),
        WithAnAnswer::default()
    );
}

/// A note without words isn't counted among those that go. The document's row says "1 note can't be sent".
#[test]
fn an_empty_note_does_not_go_with_an_answer() {
    let mut phone = asked();
    phone.does(Event::Begin {
        id: "blank".into(),
        kind: Writes::Change,
        on: On::Passage(0..8),
        version: version(TEXT),
    });
    let with = phone.notes.with_an_answer(&"rv_1".into());
    assert_eq!((with.goes, with.cannot), (count(0, 0, 0), 1));
    gives(&mut phone);
    phone.settles();
    assert_eq!(round(&phone), None);
}

#[test]
fn without_notes_the_answer_goes_alone() {
    let mut phone = asked();
    gives(&mut phone);
    phone.settles();
    assert_eq!(round(&phone), None);
}

/// Nobody knows whether the answer was recorded. If the notes are in the review, it was.
#[test]
fn the_review_can_settle_a_doubt() {
    for has_arrived in [false, true] {
        let mut phone = asked();
        let key = phone.writes(Writes::Comment, "two lamps", "Three");
        let number = gives(&mut phone);
        phone.settles();
        let round = round(&phone).expect("a note");
        if has_arrived {
            phone.computer.verdict("rv_1", &round);
        }
        phone.does(Event::VerdictEnded(number.clone(), VerdictEnd::Unknown));
        assert_eq!(
            phone.bar().way,
            Some(Way::Unsure {
                number: number.clone(),
                question: "ask_harbor".into(),
            })
        );
        // The app ends, and the new one knows as much.
        let mut phone = phone.restarts();
        assert_eq!(
            phone.bar().way,
            Some(Way::Unsure {
                number: number.clone(),
                question: "ask_harbor".into(),
            })
        );
        phone.opens(TEXT);
        assert_eq!(phone.bar().way.is_none(), has_arrived);
        assert_eq!(phone.words(), ["Three", "Two or three?"]);
        if has_arrived {
            assert_eq!(phone.row(&key).stands, Stands::Sent);
        } else {
            assert_eq!(phone.row(&key).stands, Stands::OnItsWay);
            // The question is still open, says whoever has read it.
            phone.does(Event::VerdictEnded(number, VerdictEnd::NotTaken));
            assert_eq!(phone.row(&key).stands, Stands::Draft);
        }
    }
}

/// The question has our answer, but it was recorded without the notes, for example by another device.
#[test]
fn notes_that_were_not_with_the_answer_are_drafts_again() {
    let mut phone = asked();
    let key = phone.writes(Writes::Comment, "two lamps", "Three");
    let number = gives(&mut phone);
    phone.settles();
    phone.does(Event::VerdictEnded(number, VerdictEnd::Taken));
    phone.settles();
    assert_eq!(phone.row(&key).stands, Stands::Draft);
    let problem = phone.bar().not_sent.as_ref().map(|its| &its.problem);
    assert_eq!(problem, Some(&Problem::NotWithTheAnswer));
}

/// Whether the question is open or not says nothing for sure about our answer. Until the review has said it, the notes are
/// called neither sent nor not sent.
#[test]
fn after_a_doubt_the_review_says_what_became_of_the_notes() {
    for (has_arrived, end) in [
        (true, VerdictEnd::Over),
        (true, VerdictEnd::Open),
        (false, VerdictEnd::Over),
        (false, VerdictEnd::Open),
    ] {
        let mut phone = asked();
        let key = phone.writes(Writes::Comment, "two lamps", "Three");
        let number = gives(&mut phone);
        phone.settles();
        if has_arrived {
            let round = round(&phone).expect("a note");
            phone.computer.verdict("rv_1", &round);
        }
        phone.does(Event::Close);
        let mut phone = phone.restarts();
        assert_eq!(phone.notes.unsure().map(|(its, _)| its), Some(&number));
        phone.does(Event::VerdictEnded(number, end));
        assert_eq!(phone.notes.unsure(), None, "the question can't say more");
        assert_eq!(phone.row(&key).stands, Stands::OnItsWay);
        phone.is(Standing::Here);
        phone.settles();
        let stands = phone.row(&key).stands;
        let problem = phone.bar().not_sent.as_ref().map(|its| its.problem.clone());
        let expected = match (has_arrived, end) {
            (true, _) => (Stands::Sent, None),
            (false, VerdictEnd::Open) => (Stands::Draft, None),
            // Whoever has answered hasn't sent our notes.
            _ => (Stands::Draft, Some(Problem::NotWithTheAnswer)),
        };
        assert_eq!((stands, problem), expected);
    }
}

/// The answer wasn't handed over yet when the app ended, so surely nothing has left.
#[test]
fn a_verdict_that_was_not_handed_over_is_a_draft_after_a_restart() {
    let mut phone = asked();
    let first = NoteKey::from("c:f");
    let key = phone.writes(Writes::Comment, "two lamps", "Three");
    phone.answers(&first, "Three.");
    phone.is(Standing::Away);
    gives(&mut phone);
    phone.stores_all();
    assert!(phone.said.is_empty());
    let phone = phone.restarts();
    assert_eq!(phone.row(&key).stands, Stands::Draft);
    assert_eq!(phone.bar().on_their_way, count(0, 1, 0));
}

/// The page hasn't found out yet which review the document has. The question has named its own, so nothing has to wait.
#[test]
fn a_verdict_goes_before_the_page_knows_a_review() {
    let mut phone = Phone::new(file(), Computer::new());
    phone.does(Event::Open { review: None });
    let number = gives(&mut phone);
    phone.settles();
    let review_round = None;
    let goes = Action::HandOver {
        number,
        review_round,
    };
    assert_eq!(phone.said, [goes]);
}

/// Notes that were recorded with an answer have no number of their own. If they went once more by themselves, the computer
/// couldn't recognize them.
#[test]
fn notes_that_went_with_an_answer_never_go_by_themselves() {
    let mut phone = asked();
    let key = phone.writes(Writes::Comment, "two lamps", "Three");
    let number = gives(&mut phone);
    phone.settles();
    let round = round(&phone).expect("a note");
    phone.computer.verdict("rv_1", &round);
    phone.does(Event::VerdictEnded(number, VerdictEnd::Taken));
    phone.does(Event::SheetClosed);
    phone.waits_alone(SECOND);
    let mut phone = phone.restarts();
    assert_eq!(phone.row(&key).stands, Stands::Sent);
    phone.opens(TEXT);
    assert_eq!(phone.computer.review("rv_1").notes.len(), 2);
    assert_eq!(phone.words(), ["Three", "Two or three?"]);
    phone.waits(SECOND);
    assert!(phone.storage.written.is_none());
}

/// A repeated set brings the receipt of its first time. It was made before the question was answered, so it says nothing
/// about the notes that went with the answer.
#[test]
fn an_older_receipt_does_not_bring_recorded_notes_back() {
    let mut phone = asked();
    phone.answers(&"c:f".into(), "Three.");
    phone.sends();
    let calls = phone.stores_all();
    let set = calls
        .iter()
        .find(|call| call.request.is_change())
        .expect("a set");
    let _ = phone.serves(set);
    phone.does(Event::Ended(set.number, CallEnd::Unknown));
    let key = phone.writes(Writes::Comment, "two lamps", "Three");
    // The page is closed, so nothing is read before the set goes once more.
    let number = gives(&mut phone);
    assert_eq!(phone.bar().on_their_way, count(1, 1, 0));
    let calls = phone.waits_alone(5 * SECOND);
    let again = calls
        .iter()
        .find(|call| call.request.is_change())
        .expect("a repeat");
    let receipt = phone.serves(again);
    phone.ends(again, receipt.clone());
    phone.stores_all();
    let round = round(&phone).expect("a note");
    phone.computer.verdict("rv_1", &round);
    phone.does(Event::VerdictEnded(number, VerdictEnd::Taken));
    phone.stores_all();
    let mut phone = phone.restarts();
    phone.is(Standing::Here);
    let get = phone.call();
    phone.does(Event::Ended(get.number, CallEnd::Unknown));
    assert_eq!(phone.row(&key).stands, Stands::Sent);
    phone.waits(MINUTE);
    assert_eq!(phone.computer.review("rv_1").notes.len(), 2);
    assert!(phone.storage.written.is_none());
}

/// Two questions are about one document, and each has a review of its own. The page has been open for the first one since before
/// the second one came. The notes go with the second answer, so they're looked for in its review, and what was answered in the
/// first one stays for "Send".
#[test]
fn notes_are_looked_for_in_the_review_of_their_question() {
    let mut phone = asked();
    let first = NoteKey::from("c:f");
    phone.writes(Writes::Comment, "two lamps", "word7;");
    phone.answers(&first, "Three.");
    let notes = json!([{ "clientNoteId": "g", "kind": "question", "text": "When?" }]);
    let second = phone.computer.begins(file_subject(TEXT), notes, fonso());
    let review = ReviewId::from(second.as_str());
    assert_eq!(phone.notes.review(), Some(&"rv_1".into()));
    assert_eq!(phone.notes.with_an_answer(&review).goes, count(1, 0, 0));
    let number = SetNumber::from(phone.name("v"));
    phone.does(Event::Verdict {
        number: number.clone(),
        question: "ask_pier".into(),
        review,
    });
    phone.settles();
    let round = round(&phone).expect("a note");
    phone.computer.verdict(&second, &round);
    phone.does(Event::VerdictEnded(number, VerdictEnd::Taken));
    phone.settles();
    phone.waits(MINUTE);
    assert_eq!(
        phone.bar().to_send,
        count(0, 1, 0),
        "the note isn't a draft again"
    );
    assert_eq!(phone.bar().not_sent, None);
    assert_eq!(phone.computer.said["word7;"], 1);
}
