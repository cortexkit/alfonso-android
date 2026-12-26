//! How much is done for one small thing. A time would only be true for one phone.

use std::sync::Arc;

use phone_notes::*;

use crate::computer::Computer;
use crate::support::*;

/// A document with 200 notes, each on a line of its own, and one more that is just being written.
fn full_page() -> (Phone, NoteKey) {
    let lines: String = (0..800)
        .map(|line| format!("Line {line} is about lamp {line}.\n"))
        .collect();
    let mut computer = Computer::new();
    let notes: Vec<serde_json::Value> = (0..200)
        .map(|note| {
            let exact = format!("about lamp {}.", note * 4);
            serde_json::json!({
                "clientNoteId": format!("other-{note}"), "kind": "comment", "text": format!("Note {note}"),
                "anchor": { "exact": exact, "startLine": 1, "endLine": 1 },
            })
        })
        .collect();
    computer.begins(file_subject(&lines), notes.into(), person());
    let mut phone = Phone::new(file(), computer);
    phone.opens(&lines);
    let key = phone.writes(Writes::Comment, "about lamp 401.", "Two week");
    phone.settles();
    phone.waits(SECOND);
    assert_eq!(phone.bar().notes, 201);
    (phone, key)
}

/// One more letter: one row, and that not everything is written yet. No action, no search, and no other row is touched.
#[test]
fn one_letter_changes_one_row_of_two_hundred() {
    let (mut phone, key) = full_page();
    let rows = phone.page().rows.clone();
    let read = phone.notes.bytes_read();
    let output = phone.types(Field::Words(key.clone()), "Two weeks");
    let expected = Output {
        actions: Vec::new(),
        changed: vec![Changed::Row(key.clone()), Changed::Kept],
    };
    assert_eq!(output, expected);
    assert_eq!(phone.notes.bytes_read(), read);
    for (other, row) in &phone.page().rows {
        assert_eq!(Arc::ptr_eq(row, &rows[other]), *other != key);
    }
    // The next letter changes only the row: "not written yet" stands there already.
    let output = phone.types(Field::Words(key.clone()), "Two weeks,");
    assert_eq!(output.changed, [Changed::Row(key)]);
    assert_eq!(output.actions, []);
}

/// Somebody who types without a pause causes two writes in a second, and each has the newest words.
#[test]
fn typing_for_ten_seconds_costs_twenty_writes() {
    let (mut phone, key) = full_page();
    phone.writes = 0;
    let mut words = String::new();
    for _ in 0..100 {
        words.push('x');
        phone.types(Field::Words(key.clone()), &words);
        phone.settles();
        phone.waits(100);
    }
    assert!((19..=21).contains(&phone.writes), "{}", phone.writes);
    phone.waits(SECOND);
    let kept = phone.restarts();
    assert_eq!(&*kept.row(&key).text, words);
}

/// The largest document is read once for all its passages, and not at all for a note that comes later on a known place.
#[test]
fn the_document_is_read_once_for_all_passages() {
    let (mut phone, _) = full_page();
    let read = phone.notes.bytes_read();
    phone.does(Event::SheetClosed);
    phone.waits(MINUTE);
    assert_eq!(phone.notes.bytes_read(), read);
    phone.writes(Writes::Question, "about lamp 5.", "Why?");
    assert_eq!(
        phone.notes.bytes_read(),
        read,
        "where it was marked is known"
    );
}

/// A quiet minute: four questions, no write, and nothing new on the page.
#[test]
fn a_quiet_minute_costs_four_questions() {
    let (mut phone, _) = full_page();
    phone.settles();
    phone.waits(20 * SECOND);
    phone.computer.served.clear();
    phone.changed.clear();
    phone.writes = 0;
    phone.waits(MINUTE);
    assert_eq!(phone.computer.served.len(), 4);
    assert!(
        phone
            .computer
            .served
            .iter()
            .all(|(operation, _)| operation == "review.watch")
    );
    assert_eq!((phone.writes, phone.changed.len()), (0, 0));
}

/// A note that comes changes its own row and the order.
#[test]
fn a_new_note_changes_no_other_row() {
    let (mut phone, _) = full_page();
    let shown = lines_shown(&phone);
    let start = shown.find("Line 1 ").expect("a line");
    let version = version(&shown);
    let output = phone.does(Event::Begin {
        id: "new".into(),
        kind: Writes::Comment,
        on: On::Passage(start..start + 6),
        version,
    });
    let key = NoteKey::of(&"new".into());
    let expected = [Changed::Row(key), Changed::Order, Changed::Bar];
    assert_eq!(output.changed, expected);
}

fn lines_shown(phone: &Phone) -> String {
    phone.shown().text().to_owned()
}
