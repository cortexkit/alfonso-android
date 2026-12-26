//! What once went wrong on the iPhone, and what the design names because of it. Each test would have caught it.

use phone_notes::*;
use serde_json::json;

use crate::computer::Computer;
use crate::support::*;

/// "Once it didn't, and he wrote everything a second time."
#[test]
fn what_was_just_sent_stands_there_at_the_next_opening_before_any_reading() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Comment, "three weeks", "Two weeks, not three");
    phone.sends();
    phone.settles();
    phone.does(Event::Close);
    phone.settles();
    let mut phone = phone.restarts();
    phone.computer.served.clear();
    phone.does(Event::Open { review: None });
    phone.does(Event::Text(text(TEXT)));
    assert!(phone.computer.served.is_empty());
    let row = phone.row(&key);
    assert_eq!(
        (&*row.text, row.stands),
        ("Two weeks, not three", Stands::Sent)
    );
    assert!(matches!(row.place, Spot::At(_)));
    assert_eq!(phone.bar().to_send, count(0, 0, 0));
}

/// The same, when the app ends at any moment between the answer and the last write.
#[test]
fn what_was_sent_is_never_missing_between_two_writes() {
    for writes in 0..4 {
        let mut phone = Phone::reading(Computer::new());
        let key = phone.writes(Writes::Comment, "three weeks", "Two weeks, not three");
        phone.sends();
        let call = phone.call();
        let served = phone.serves(&call);
        phone.ends(&call, served);
        assert_eq!(phone.row(&key).stands, Stands::Sent);
        for _ in 0..writes {
            let at = (phone.waiting.iter()).position(|action| matches!(action, Action::Write(_)));
            let Some(Action::Write(write)) = at.and_then(|at| phone.waiting.remove(at)) else {
                break;
            };
            phone.stores(write);
        }
        let mut phone = phone.restarts();
        phone.does(Event::Open { review: None });
        assert_eq!(
            &*phone.row(&key).text,
            "Two weeks, not three",
            "after {writes} writes"
        );
        phone.opens(TEXT);
        assert_eq!(phone.computer.newest().notes.len(), 1);
        assert_eq!(phone.words().len(), 1);
    }
}

/// The review and the set are stored in two places, and only one of them can fail. As long as no kept review shows the
/// set, the set alone knows what was sent.
#[test]
fn what_was_sent_is_not_missing_when_its_review_cannot_be_stored() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Comment, "three weeks", "Two weeks, not three");
    phone.sends();
    let call = phone.call();
    let served = phone.serves(&call);
    phone.ends(&call, served);
    let mut has_failed = false;
    while let Some(action) = phone.waiting.pop_front() {
        match action {
            Action::Write(write) if matches!(write.change, Change::Review { .. }) => {
                has_failed = true;
                phone.does(Event::NotStored(write.number));
            }
            Action::Write(write) => phone.stores(write),
            _ => {}
        }
    }
    assert!(has_failed);
    let mut phone = phone.restarts();
    phone.does(Event::Open { review: None });
    assert_eq!(&*phone.row(&key).text, "Two weeks, not three");
}

/// A repeated set gets the receipt of its first time, with the review as it was then. It's an answer to a question that
/// was asked just now, and older than what the page has shown since.
#[test]
fn the_receipt_of_a_repeat_does_not_turn_the_page_back() {
    let mut computer = Computer::new();
    let notes = json!([{ "clientNoteId": "first", "kind": "question", "text": "Why?" }]);
    computer.begins(file_subject(TEXT), notes, person());
    let first = NoteKey::from("c:first");
    let mut phone = Phone::reading(computer);
    phone.answers(&first, "I mean the lamps.");
    phone.sends();
    let call = phone.call();
    let _ = phone.serves(&call);
    phone.does(Event::Ended(call.number, CallEnd::Unknown));
    // The Fonso answers before the set is repeated.
    let at = phone.computer.clock + 5;
    let review = phone.computer.newest();
    review.answers("n1", fonso(), "Now I see.", at);
    phone.does(Event::Alert);
    phone.settles();
    let has_come = |phone: &Phone| {
        let row = phone.row(&first);
        row.answers
            .iter()
            .any(|answer| &*answer.text == "Now I see.")
    };
    assert!(has_come(&phone));
    let calls = phone.waits_alone(5 * SECOND);
    let again = (calls.iter().find(|call| call.request.is_change())).expect("a repeat");
    let served = phone.serves(again);
    assert_eq!(served.as_ref().expect("it's known")["replayed"], true);
    phone.ends(again, served);
    assert!(has_come(&phone), "the page was turned back");
    phone.settles();
    assert!(has_come(&phone));
    assert_eq!(phone.row(&first).answers.len(), 2);
}

/// "Two numbers that disagreed looked like lost notes."
#[test]
fn there_is_one_count_and_it_has_the_notes_that_are_not_in_this_version() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "three weeks", "Two");
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.sends();
    phone.settles();
    phone.writes(Writes::Comment, "a gate", "Two");
    phone.does(Event::Text(text("Everything is new.")));
    assert_eq!(phone.bar().notes, 3);
    assert_eq!(phone.bar().notes, phone.page().order.len());
    assert_eq!(phone.bar().notes, phone.page().rows.len());
}

/// Before the first "Send" the iPhone kept notes under the version they were written on, and lost them from sight when the
/// file changed.
#[test]
fn unsent_notes_follow_a_changed_file() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Comment, "three weeks", "Two weeks, not three");
    phone.does(Event::Close);
    phone.settles();
    let mut phone = phone.restarts();
    phone.opens("Another text altogether.");
    let row = phone.row(&key);
    assert_eq!(
        (&*row.text, &row.place),
        ("Two weeks, not three", &Spot::NotInThisVersion)
    );
    assert_eq!(phone.bar().to_send, count(1, 0, 0));
}

/// The same when a review has begun somewhere else.
#[test]
fn unsent_notes_follow_into_a_review_from_somewhere_else() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "three weeks", "Two weeks, not three");
    phone.does(Event::Close);
    phone.settles();
    let notes = json!([{ "kind": "finding", "text": "A typo." }]);
    phone.computer.begins(file_subject(TEXT), notes, fonso());
    let mut phone = phone.restarts();
    phone.opens(TEXT);
    assert_eq!(phone.words(), ["Two weeks, not three", "A typo."]);
    phone.sends();
    phone.settles();
    assert_eq!(phone.computer.reviews.len(), 1);
    assert_eq!(phone.computer.newest().notes.len(), 2);
}

/// "The reason stood first, and he typed his new wording into it." The wording is a field of its own and begins with the
/// old words, and only the reason can be left out.
#[test]
fn a_change_carries_its_wording_and_not_a_reason_in_its_place() {
    let mut phone = Phone::reading(Computer::new());
    let version = version(TEXT);
    let start = TEXT.find("three weeks").expect("it");
    phone.does(Event::Begin {
        id: "d".into(),
        kind: Writes::Change,
        on: On::Passage(start..start + 11),
        version,
    });
    let key = NoteKey::of(&"d".into());
    assert_eq!(phone.row(&key).wording.as_deref(), Some("three weeks"));
    assert_eq!(&*phone.row(&key).text, "");
    phone.types(Field::Wording(key.clone()), "two weeks");
    phone.sends();
    phone.settles();
    let note = &phone.computer.newest().notes[0];
    assert_eq!(
        (&note["replacement"], &note["text"]),
        (&json!("two weeks"), &json!(""))
    );
}

/// "The sheet never says that something is kept that isn't."
#[test]
fn nothing_is_called_kept_before_the_storage_has_said_so() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Comment, "three weeks", "Two");
    let Some(Action::Write(first)) = phone.waiting.pop_front() else {
        panic!("it's written");
    };
    // More was typed while the write was out. Its end is about the older words.
    phone.types(Field::Words(key), "Two weeks");
    phone.stores(first);
    assert_eq!(phone.page().kept, Kept::Soon);
    phone.waits(500);
    assert_eq!(phone.page().kept, Kept::Yes);
}

/// "It never says nothing."
#[test]
fn a_tap_on_send_always_changes_the_bar() {
    for standing in [Standing::Here, Standing::Away, Standing::Moving] {
        let mut phone = Phone::reading(Computer::new());
        phone.writes(Writes::Comment, "three weeks", "Two");
        phone.settles();
        phone.is(standing);
        let output = phone.does(Event::Send("s".into()));
        assert!(output.changed.contains(&Changed::Bar));
        assert_eq!(phone.bar().way, Some(Way::Sending));
    }
}

/// A kept copy of an older app had no word about what was kept of each version, and no cursor ever brought it.
#[test]
fn the_first_reading_after_an_opening_is_whole_also_with_a_kept_copy() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "three weeks", "Two");
    phone.sends();
    phone.settles();
    phone.waits(MINUTE);
    let (id, record) = phone.storage.reviews.pop_first().expect("it's kept");
    let mut kept: serde_json::Value = serde_json::from_slice(record.bytes()).expect("JSON");
    assert!(kept["cursor"].is_string());
    kept["review"]["rounds"][0]["snapshot"] = json!(null);
    let record = Record::new(kept.to_string());
    phone.storage.reviews.insert(id, record);
    let mut phone = phone.restarts();
    phone.does(Event::Open { review: None });
    let copy = |phone: &Phone| phone.page().last_copy.clone().expect("a round").copy;
    assert_eq!(copy(&phone), Copy::None(None));
    phone.opens(TEXT);
    assert!(matches!(copy(&phone), Copy::Stored { .. }));
}

/// "A slower, older answer changes nothing."
#[test]
fn an_older_answer_that_comes_later_changes_nothing() {
    let mut computer = Computer::new();
    let notes = json!([{ "clientNoteId": "first", "kind": "question", "text": "Why?" }]);
    computer.begins(file_subject(TEXT), notes, fonso());
    let first = NoteKey::from("c:first");

    // A question for changes was answered before the set, and its answer comes after the set's.
    let mut phone = Phone::reading(computer);
    let at = phone.computer.clock + 1;
    phone
        .computer
        .newest()
        .marks("n1", fonso(), "done", json!(null), at);
    phone.does(Event::Alert);
    let watch = phone.call();
    let old = phone.serves(&watch);
    phone.waits(0);
    phone.computer.clock += 5;
    // Meanwhile the person has reopened it with another device, and that is in the receipt.
    let at = phone.computer.clock;
    phone
        .computer
        .newest()
        .marks("n1", person(), "open", json!(null), at);
    phone.answers(&first, "Not yet.");
    phone.sends();
    let set = phone.call();
    let served = phone.serves(&set);
    phone.ends(&set, served);
    assert_eq!(phone.row(&first).mark.state, State::Open);
    phone.ends(&watch, old);
    assert_eq!(phone.row(&first).mark.state, State::Open);
    assert_eq!(phone.row(&first).answers.len(), 1);
    phone.settles();
    assert_eq!(phone.row(&first).mark.state, State::Open);

    // The same with a whole review.
    phone.does(Event::Open { review: None });
    let list = phone.call();
    let served = phone.serves(&list);
    phone.ends(&list, served);
    let get = phone.call();
    let old = phone.serves(&get);
    phone.answers(&first, "Now.");
    phone.sends();
    let set = phone.call();
    let served = phone.serves(&set);
    phone.ends(&set, served);
    phone.ends(&get, old);
    assert_eq!(phone.row(&first).answers.len(), 2);
}

/// "What the person writes is never replaced by something that arrives."
#[test]
fn nothing_that_arrives_touches_half_written_words() {
    let mut computer = Computer::new();
    let notes = json!([{ "clientNoteId": "first", "kind": "question", "text": "Why?" }]);
    computer.begins(file_subject(TEXT), notes, person());
    let mut phone = Phone::reading(computer);
    let first = NoteKey::from("c:first");
    phone.does(Event::Answer {
        id: "a".into(),
        note: first.clone(),
    });
    phone.types(Field::Answer("a".into()), "I mea");
    let own = phone.writes(Writes::Change, "two lamps", "three la");
    let at = phone.computer.clock + 1;
    let review = phone.computer.newest();
    review.answers("n1", fonso(), "Because.", at);
    review.marks("n1", fonso(), "done", json!(null), at);
    phone.waits(MINUTE);
    let row = phone.row(&first);
    assert_eq!(row.mark.state, State::Done);
    let words: Vec<&str> = row.answers.iter().map(|answer| &*answer.text).collect();
    assert_eq!(words, ["Because.", "I mea"]);
    assert_eq!(phone.row(&own).wording.as_deref(), Some("three la"));
}

/// The iPhone showed no notes on the page of a note that was removed, and with it the answer that couldn't be sent.
#[test]
fn a_removed_note_stays_as_long_as_something_is_written_on_it() {
    let mut computer = Computer::new();
    let notes = json!([
        { "clientNoteId": "first", "kind": "question", "text": "Why?" },
        { "clientNoteId": "second", "kind": "comment", "text": "Good." },
    ]);
    computer.begins(file_subject(TEXT), notes, person());
    let mut phone = Phone::reading(computer);
    let first = NoteKey::from("c:first");
    let answer = phone.answers(&first, "I mean the lamps.");
    phone.computer.newest().notes.remove(0);
    phone.does(Event::Open { review: None });
    phone.settles();
    assert_eq!(phone.words(), ["Good.", "Why?"]);
    assert!(phone.row(&first).is_gone && !phone.row(&first).can_answer);
    phone.sends();
    phone.settles();
    assert_eq!(
        phone.row(&first).answers[0].problem,
        Some(Problem::NoteGone)
    );
    phone.does(Event::Discard(Draft::Answer(answer)));
    assert_eq!(phone.words(), ["Good."]);
    assert_eq!(phone.bar().not_sent, None);
}
