//! Which review it is, staying up to date with it, and moving with its Fonso.

use phone_notes::*;
use serde_json::json;

use crate::computer::Computer;
use crate::support::*;

fn one_note() -> Computer {
    let mut computer = Computer::new();
    let notes = json!([{ "clientNoteId": "other", "kind": "question", "text": "Why?" }]);
    computer.begins(file_subject(TEXT), notes, person());
    computer
}

fn operations(phone: &Phone) -> Vec<&str> {
    (phone.computer.served.iter())
        .map(|(operation, _)| operation.as_str())
        .collect()
}

#[test]
fn an_opening_asks_for_the_list_the_whole_and_then_for_changes() {
    let mut phone = Phone::reading(one_note());
    assert_eq!(
        operations(&phone),
        ["review.list", "review.get", "review.watch"]
    );
    phone.computer.served.clear();
    phone.waits(30 * SECOND);
    assert_eq!(operations(&phone), ["review.watch", "review.watch"]);
    // Nobody looks, so nobody asks.
    phone.computer.served.clear();
    phone.does(Event::Shown(false));
    phone.waits(MINUTE);
    phone.does(Event::Alert);
    phone.settles();
    assert_eq!(operations(&phone), [""; 0]);
    phone.does(Event::Shown(true));
    phone.settles();
    assert_eq!(operations(&phone), ["review.watch"]);
}

#[test]
fn an_alert_asks_at_once() {
    let mut phone = Phone::reading(one_note());
    let at = phone.computer.clock + 5;
    phone
        .computer
        .newest()
        .answers("n1", fonso(), "Because.", at);
    phone.does(Event::Alert);
    phone.settles();
    let key = NoteKey::from("c:other");
    assert_eq!(&*phone.row(&key).answers[0].text, "Because.");
    assert_eq!(phone.bar().new_answers, 1);
    assert_eq!(operations(&phone).last(), Some(&"review.watch"));
    // It's new until the note was opened, also after the app has ended.
    let mut phone = phone.restarts();
    phone.opens(TEXT);
    assert!(phone.row(&key).is_new);
    phone.does(Event::Saw(key.clone()));
    assert!(!phone.row(&key).is_new);
    assert_eq!(phone.bar().new_answers, 0);
    phone.waits(SECOND);
    let mut phone = phone.restarts();
    phone.opens(TEXT);
    assert!(!phone.row(&key).is_new);
}

#[test]
fn a_mark_of_the_fonso_is_new_too() {
    let mut phone = Phone::reading(one_note());
    let at = phone.computer.clock + 5;
    let reason = json!("It's a name.");
    phone
        .computer
        .newest()
        .marks("n1", fonso(), "wont_fix", reason, at);
    phone.waits(16 * SECOND);
    let key = NoteKey::from("c:other");
    let row = phone.row(&key);
    assert_eq!(row.mark.state, State::WontFix);
    assert_eq!(row.mark.reason.as_deref(), Some("It's a name."));
    assert!(row.is_new);
    assert_eq!(phone.bar().new_answers, 0);
    phone.does(Event::Saw(key.clone()));
    assert!(!phone.row(&key).is_new);
}

/// Many events come in several pages, and are shown together.
#[test]
fn events_of_several_pages_are_shown_when_the_last_one_is_there() {
    let mut phone = Phone::reading(one_note());
    let at = phone.computer.clock + 5;
    for nth in 0..7 {
        phone
            .computer
            .newest()
            .answers("n1", fonso(), &format!("{nth}"), at);
    }
    phone.does(Event::Alert);
    let key = NoteKey::from("c:other");
    let mut seen = Vec::new();
    while let Some(action) = phone.waiting.pop_front() {
        match action {
            Action::Call(call) => {
                let served = phone.serves(&call);
                phone.ends(&call, served);
                seen.push(phone.row(&key).answers.len());
            }
            Action::Write(write) => phone.stores(write),
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(seen, [0, 0, 7]);
}

/// A round names its notes only by their ids.
#[test]
fn something_that_the_phone_does_not_know_leads_to_one_whole_reading() {
    let mut phone = Phone::reading(one_note());
    phone.computer.served.clear();
    let id = phone.computer.newest().id.clone();
    let round =
        json!({ "notes": [{ "clientNoteId": "tablet", "kind": "comment", "text": "And this." }] });
    phone.computer.verdict(&id, &round.to_string());
    phone.waits(MINUTE);
    let all = operations(&phone);
    assert_eq!(all.iter().filter(|name| **name == "review.get").count(), 1);
    assert_eq!(phone.words(), ["Why?", "And this."]);
}

#[test]
fn a_fonso_that_has_moved_is_asked_where_it_is_now() {
    let mut phone = Phone::reading(one_note());
    phone.is(Standing::Moving);
    phone.computer.served.clear();
    phone.waits(MINUTE);
    assert_eq!(operations(&phone), [""; 0]);
    phone.computer.moves();
    phone.is(Standing::Here);
    phone.settles();
    let all = operations(&phone);
    assert_eq!(all, ["review.get", "review.watch"]);
    phone.waits(MINUTE);
    assert_eq!(
        operations(&phone)
            .iter()
            .filter(|name| **name == "review.get")
            .count(),
        1
    );
    // The document isn't on the new computer. Its last copy is.
    let copy = phone.page().last_copy.clone().expect("a copy");
    assert_eq!(copy.version, version(TEXT));
    assert!(matches!(copy.copy, Copy::Stored { .. }));
}

/// The app hasn't heard of the move, and only the computer's refusal says it.
#[test]
fn an_unknown_cursor_leads_to_one_whole_reading() {
    let mut phone = Phone::reading(one_note());
    phone.computer.moves();
    phone.computer.served.clear();
    phone.waits(50 * SECOND);
    let all = operations(&phone);
    assert_eq!(all[..3], ["review.watch", "review.get", "review.watch"]);
    assert!(all[3..].iter().all(|name| *name == "review.watch"));
}

#[test]
fn the_list_is_read_until_the_review_is_found() {
    let mut computer = one_note();
    computer.page = 1;
    // Newer ones of other documents and other Fonsos come first if the computer leaves the filter out.
    let mut phone = Phone::new(file(), computer);
    phone.does(Event::Open { review: None });
    phone.is(Standing::Here);
    let mut row = json!({ "id": "x", "agentId": "somebody", "subject": file_subject(TEXT) });
    for nth in 0..3 {
        let call = phone.call();
        let page = json!({ "reviews": [row], "nextCursor": format!("c{nth}") });
        phone.ends(&call, Ok(page));
        assert_eq!(phone.page().earlier, Earlier::Looking);
    }
    row["agentId"] = crate::computer::FONSO.into();
    row["id"] = "rv_1".into();
    let call = phone.call();
    assert!(call.request.params().contains("c2"));
    phone.ends(&call, Ok(json!({ "reviews": [row], "nextCursor": "c9" })));
    phone.settles();
    assert_eq!(phone.words(), ["Why?"]);
}

/// A list that never ends, and one that always gives the same page.
#[test]
fn a_list_without_an_end_is_given_up() {
    let mut phone = Phone::new(file(), Computer::new());
    phone.does(Event::Open { review: None });
    phone.is(Standing::Here);
    let mut count = 0;
    while phone.page().earlier == Earlier::Looking {
        count += 1;
        let call = phone.call();
        phone.ends(
            &call,
            Ok(json!({ "reviews": [], "nextCursor": format!("{count}") })),
        );
    }
    assert_eq!((phone.page().earlier, count), (Earlier::Failed, 101));
    phone.does(Event::TryNow);
    for _ in 0..2 {
        let call = phone.call();
        phone.ends(&call, Ok(json!({ "reviews": [], "nextCursor": "same" })));
    }
    assert_eq!(phone.page().earlier, Earlier::Failed);
}

#[test]
fn a_document_opens_from_its_review_with_and_without_a_network() {
    let mut computer = one_note();
    let subject = file_subject(TEXT);
    // A newer review of the same file doesn't matter: the alert was about the first one.
    computer.begins(
        subject,
        json!([{ "kind": "comment", "text": "Newer" }]),
        fonso(),
    );
    let mut phone = Phone::new(file(), computer);
    let id = ReviewId::from("rv_1");
    let request = FromReview::request(&id);
    let answer = phone.computer.serves(request.operation(), request.params());
    let from = FromReview::read(&id, &end(answer)).expect("it");
    assert_eq!(
        (from.document(), from.version()),
        (&file(), Some(&version(TEXT)))
    );
    phone.computer.served.clear();
    phone.does(Event::Open { review: Some(from) });
    phone.does(Event::Text(text(TEXT)));
    assert_eq!(phone.words(), ["Why?"]);
    phone.is(Standing::Here);
    phone.settles();
    // It was read just now, so it isn't read again.
    assert_eq!(operations(&phone), ["review.watch"]);
    phone.writes_on(Writes::Comment, On::Whole, "Yes.");
    phone.sends();
    phone.settles();
    assert_eq!(phone.computer.review("rv_1").notes.len(), 2);

    let record = phone.storage.reviews.get(&id).expect("it's kept");
    let from = FromReview::kept(record).expect("it can be read");
    let mut offline = Phone::with(file(), Computer::new(), phone.storage.clone());
    offline.does(Event::Open { review: Some(from) });
    assert_eq!(offline.words(), ["Why?", "Yes."]);
}

#[test]
fn a_review_that_is_gone_says_so() {
    let mut phone = Phone::new(file(), one_note());
    let id = ReviewId::from("rv_1");
    let request = FromReview::request(&id);
    let answer = phone.computer.serves(request.operation(), request.params());
    let from = FromReview::read(&id, &end(answer)).expect("it");
    phone.does(Event::Open { review: Some(from) });
    phone.is(Standing::Here);
    phone.settles();
    phone.computer.reviews.clear();
    phone.waits(16 * SECOND);
    assert_eq!(phone.page().earlier, Earlier::Gone);
    let answer = phone.computer.serves(request.operation(), request.params());
    assert_eq!(
        FromReview::read(&id, &end(answer)).err(),
        Some(CannotOpen::Gone)
    );
    let lost = FromReview::read(&id, &CallEnd::Unknown);
    assert_eq!(lost.err(), Some(CannotOpen::NoAnswer));

    // The newest review of a document is looked for again instead, and what was written stays.
    let mut phone = Phone::reading(one_note());
    let key = phone.writes(Writes::Comment, "two lamps", "Three");
    phone.computer.reviews.clear();
    phone.waits(MINUTE);
    assert_eq!(phone.page().earlier, Earlier::Known);
    assert_eq!(phone.page().order, [key]);
    phone.sends();
    phone.settles();
    assert_eq!(phone.computer.reviews.len(), 1);
    assert_eq!(phone.words(), ["Three"]);
}

#[test]
fn without_a_computer_the_page_says_after_a_moment_that_nobody_could_be_asked() {
    let mut phone = Phone::new(file(), Computer::new());
    phone.does(Event::Open { review: None });
    phone.waits(2_999);
    assert_eq!(phone.page().earlier, Earlier::Looking);
    phone.waits(1);
    assert_eq!(phone.page().earlier, Earlier::Failed);
    phone.is(Standing::Here);
    phone.settles();
    assert_eq!(phone.page().earlier, Earlier::Known);
}

/// A computer whose clock is set back still tells the newest last.
#[test]
fn a_clock_that_is_set_back_does_not_bring_old_marks_back() {
    let mut phone = Phone::reading(one_note());
    let at = phone.computer.clock;
    let review = phone.computer.newest();
    review.marks("n1", fonso(), "done", json!(null), at + 9_000);
    review.marks("n1", person(), "open", json!(null), at - 9_000);
    let key = NoteKey::from("c:other");
    phone.waits(16 * SECOND);
    assert_eq!(phone.row(&key).mark.state, State::Open);
    // A whole reading that was asked for later is newer, whatever its time says.
    let mut phone = phone.restarts();
    phone.opens(TEXT);
    assert_eq!(phone.row(&key).mark.state, State::Open);
    let answer = phone
        .computer
        .newest()
        .answers("n1", fonso(), "Good.", at - 20_000);
    assert_eq!(answer, "r1");
    phone.does(Event::Open { review: None });
    phone.settles();
    assert_eq!(phone.row(&key).answers.len(), 1);
}

/// A page that is closed and opened again while the first question is still out doesn't wait for a second one.
#[test]
fn an_opening_uses_the_question_that_is_out() {
    let mut phone = Phone::new(file(), one_note());
    phone.does(Event::Open { review: None });
    phone.is(Standing::Here);
    let list = phone.call();
    phone.does(Event::Close);
    phone.does(Event::Open { review: None });
    assert_eq!(phone.stores_all().len(), 0);
    let served = phone.serves(&list);
    phone.ends(&list, served);
    assert_eq!(phone.page().earlier, Earlier::Known);
    phone.settles();
    assert_eq!(
        operations(&phone),
        ["review.list", "review.get", "review.watch"]
    );
}
