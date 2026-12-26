//! Drafts: what is begun, changed, thrown away and kept, and what becomes of them when the document changes.

use phone_notes::*;

use crate::computer::Computer;
use crate::support::*;

#[test]
fn a_note_is_kept_half_a_second_after_its_first_letter() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Comment, "three weeks", "T");
    phone.settles();
    phone.writes = 0;
    phone.types(Field::Words(key.clone()), "Tw");
    assert_eq!(phone.page().kept, Kept::Soon);
    phone.waits(400);
    phone.types(Field::Words(key.clone()), "Two weeks");
    phone.waits(99);
    assert_eq!(phone.writes, 0);
    phone.waits(1);
    assert_eq!((phone.writes, phone.page().kept), (1, Kept::Yes));
    let phone = phone.restarts();
    assert_eq!(&*phone.row(&key).text, "Two weeks");
    assert_eq!(phone.row(&key).stands, Stands::Draft);
}

#[test]
fn the_end_of_the_sheet_and_the_way_to_the_back_write_at_once() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Comment, "three weeks", "Two");
    phone.settles();
    for end in [Event::SheetClosed, Event::Shown(false), Event::Close] {
        phone.types(Field::Words(key.clone()), &format!("{end:?}"));
        assert_eq!(phone.page().kept, Kept::Soon);
        phone.does(end);
        phone.settles();
        assert_eq!(phone.page().kept, Kept::Yes);
    }
}

#[test]
fn a_sheet_without_words_leaves_nothing() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "three weeks", "  \n");
    // The old words are the beginning of the new wording, so they say nothing by themselves.
    phone.writes(Writes::Change, "three weeks", "three weeks");
    phone.settles();
    assert_eq!(phone.bar().notes, 0);
    assert!(phone.storage.written.is_none());
    // No new wording at all is something: delete it.
    let key = phone.writes(Writes::Change, "three weeks", "");
    assert_eq!(phone.bar().to_send, count(1, 0, 0));
    phone.does(Event::Discard(Draft::Note(key)));
    phone.settles();
    assert_eq!(phone.bar().notes, 0);
    assert!(phone.storage.written.is_none());
}

#[test]
fn another_kind_of_a_note_keeps_every_word() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Change, "three weeks", "two weeks");
    phone.types(Field::Words(key.clone()), "It's enough");
    let becomes = |phone: &mut Phone, kind| {
        phone.does(Event::Kind {
            note: key.clone(),
            kind,
        });
    };
    becomes(&mut phone, Writes::Comment);
    let row = phone.row(&key);
    assert_eq!((&row.kind, &*row.text), (&Kind::Comment, "It's enough"));
    assert_eq!(row.wording, None);
    assert_eq!(row.quote.as_deref(), Some("three weeks"));
    // The new wording is no part of a comment, and it's still there after an end of the app.
    phone.types(Field::Words(key.clone()), " ");
    assert_eq!(
        (phone.bar().to_send, phone.bar().unfinished),
        (count(0, 0, 0), count(1, 0, 0))
    );
    phone.does(Event::SheetClosed);
    phone.settles();
    let mut phone = phone.restarts();
    phone.opens(TEXT);
    becomes(&mut phone, Writes::Question);
    becomes(&mut phone, Writes::Change);
    assert_eq!(phone.row(&key).wording.as_deref(), Some("two weeks"));
    assert_eq!(phone.bar().to_send, count(1, 0, 0));
    // What the computer has stays as it is.
    phone.sends();
    phone.settles();
    becomes(&mut phone, Writes::Comment);
    assert_eq!(phone.row(&key).kind, Kind::Change);
}

#[test]
fn a_comment_that_becomes_a_change_begins_with_the_old_words_and_goes_without_the_aside_wording() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Comment, "three weeks", "Too long");
    phone.does(Event::Kind {
        note: key.clone(),
        kind: Writes::Change,
    });
    assert_eq!(phone.row(&key).wording.as_deref(), Some("three weeks"));
    phone.types(Field::Wording(key.clone()), "two weeks");
    phone.does(Event::Kind {
        note: key.clone(),
        kind: Writes::Comment,
    });
    phone.sends();
    phone.settles();
    let row = phone.row(&key);
    assert_eq!(
        (row.stands, &row.kind, &row.wording),
        (Stands::Sent, &Kind::Comment, &None)
    );
    // The whole document has no words that could be written anew.
    let whole = phone.writes_on(Writes::Comment, On::Whole, "Good");
    phone.does(Event::Kind {
        note: whole.clone(),
        kind: Writes::Change,
    });
    assert_eq!(phone.row(&whole).kind, Kind::Comment);
}

#[test]
fn only_what_was_sent_and_not_settled_is_open() {
    let mut phone = Phone::reading(Computer::new());
    let one = phone.writes(Writes::Comment, "three weeks", "Two");
    phone.writes(Writes::Comment, "Harbor", "Which one?");
    assert_eq!(phone.bar().open, 0);
    phone.sends();
    phone.settles();
    assert_eq!(phone.bar().open, 2);
    phone.marks(&one, Marks::Done);
    assert_eq!(
        phone.bar().open,
        2,
        "the computer doesn't know the mark yet"
    );
    phone.sends();
    phone.settles();
    assert_eq!(phone.bar().open, 1);
    // Also one whose passage has gone.
    phone.does(Event::Text(text(&TEXT.replace("# Harbor", "# Port"))));
    assert_eq!(phone.bar().open, 1);
}

#[test]
fn a_passage_that_cannot_be_quoted_begins_no_note() {
    let mut phone = Phone::new(file(), Computer::new());
    let long = "word ".repeat(1_000);
    phone.opens(&long);
    let mut begins = |on: On, kind: Writes, version: std::sync::Arc<str>| {
        let output = phone.does(Event::Begin {
            id: "d".into(),
            kind,
            on,
            version,
        });
        match &output.actions[..] {
            [Action::NotBegun { why, .. }] => *why,
            other => panic!("{other:?}"),
        }
    };
    let now = version(&long);
    let why = begins(On::Passage(0..5_000), Writes::Comment, now.clone());
    assert_eq!(why, NotBegun::Passage(CannotQuote::TooLong));
    let why = begins(On::Passage(3..3), Writes::Comment, now.clone());
    assert_eq!(why, NotBegun::Passage(CannotQuote::NotAPassage));
    let why = begins(On::Whole, Writes::Change, now);
    assert_eq!(why, NotBegun::WholeDocument);
    // The place was marked in a version that isn't shown any more.
    let why = begins(On::Passage(0..4), Writes::Comment, version("older"));
    assert_eq!(why, NotBegun::OtherVersion);
}

#[test]
fn notes_stand_in_the_order_of_the_document() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes_on(Writes::Comment, On::Whole, "All of it");
    phone.writes(Writes::Comment, "a gate", "Third");
    phone.writes(Writes::Comment, "three weeks", "First");
    phone.writes(Writes::Question, "two lamps", "Second");
    let lost = phone.writes(Writes::Comment, "Harbor", "Gone");
    phone.sends();
    phone.settles();
    phone.writes(Writes::Comment, "ship", "Before the first");
    phone.does(Event::Text(text(&TEXT.replace("# Harbor", "# Port"))));
    let expected = [
        "Before the first",
        "First",
        "Second",
        "Third",
        "All of it",
        "Gone",
    ];
    assert_eq!(phone.words(), expected);
    assert_eq!(phone.row(&lost).place, Spot::NotInThisVersion);
    assert_eq!(&**phone.row(&lost).quote.as_ref().expect("it"), "Harbor");
    // One count, and it has them all.
    assert_eq!(phone.bar().notes, 6);
}

#[test]
fn a_passage_of_two_equal_places_stays_where_this_phone_has_marked_it() {
    let row = "| lamp | 2 |\n".repeat(12);
    let mut phone = Phone::new(file(), Computer::new());
    phone.opens(&row);
    let place = 6 * 13..6 * 13 + 12;
    let key = phone.writes_on(Writes::Comment, On::Passage(place.clone()), "Three");
    let is_there = |phone: &Phone| match &phone.row(&key).place {
        Spot::At(at) => at.bytes == place,
        _ => false,
    };
    assert!(is_there(&phone));
    phone.sends();
    phone.settles();
    assert_eq!(phone.row(&key).stands, Stands::Sent);
    assert!(is_there(&phone));
    let mut phone = phone.restarts();
    phone.opens(&row);
    assert!(is_there(&phone));
    // In another version nobody can say which one it was.
    phone.does(Event::Text(text(&format!("\n{row}"))));
    assert_eq!(phone.row(&key).place, Spot::NotInThisVersion);
    // And no other phone can.
    let mut other = Phone::reading(phone.computer);
    other.does(Event::Text(text(&row)));
    assert_eq!(other.row(&key).place, Spot::NotInThisVersion);
}

#[test]
fn drafts_go_along_to_a_new_version_and_are_sent_as_they_stand_there() {
    let mut phone = Phone::reading(Computer::new());
    let kept = phone.writes(Writes::Comment, "two lamps", "Three");
    let lost = phone.writes(Writes::Comment, "three weeks", "Two");
    let newer = TEXT.replace("three weeks", "two weeks");
    let newer = format!("Preface.\n\n{newer}");
    phone.does(Event::Text(text(&newer)));
    // It says so before anything is sent, so that the person can still change it.
    assert_eq!(phone.row(&lost).place, Spot::NotInThisVersion);
    assert_eq!(phone.row(&lost).stands, Stands::Draft);
    phone.sends();
    phone.settles();
    let (_, params) = phone
        .computer
        .served
        .iter()
        .find(|(name, _)| name == "review.create")
        .expect("a set");
    assert_eq!(params["subject"]["sha256"], *version(&newer));
    let found = &params["notes"][0]["anchor"];
    let start = newer.find("two lamps").expect("it");
    assert_eq!(
        (&found["start"], &found["startLine"]),
        (&start.into(), &7.into())
    );
    let gone = &params["notes"][1]["anchor"];
    assert_eq!(
        (&gone["exact"], &gone["startLine"]),
        (&"three weeks".into(), &3.into())
    );
    assert!(matches!(phone.row(&kept).place, Spot::At(_)));
    assert_eq!(phone.row(&lost).place, Spot::NotInThisVersion);
}

#[test]
fn a_version_that_comes_back_has_its_passages_again() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Comment, "two lamps", "Three");
    let place = phone.row(&key).place.clone();
    phone.does(Event::Text(text("Nothing.")));
    assert_eq!(phone.row(&key).place, Spot::NotInThisVersion);
    phone.does(Event::Text(text(TEXT)));
    assert_eq!(phone.row(&key).place, place);
}

#[test]
fn a_storage_that_fails_is_not_called_kept() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Comment, "two lamps", "Three");
    let Some(Action::Write(write)) = phone.waiting.pop_front() else {
        panic!("it's written");
    };
    phone.does(Event::NotStored(write.number));
    assert_eq!(phone.page().kept, Kept::Failed);
    assert_eq!(&*phone.row(&key).text, "Three");
    phone.waits(6 * SECOND);
    assert_eq!(phone.page().kept, Kept::Yes);
    assert_eq!(&*phone.restarts().row(&key).text, "Three");
}

/// Words that a newer app has written aren't lost because this one can't read them.
#[test]
fn a_record_of_another_form_is_never_written_over() {
    for bytes in [&b"{\"form\":2,\"later\":true}"[..], b"half a rec"] {
        let storage = Storage {
            written: Some(Record::new(bytes)),
            ..Storage::default()
        };
        let mut phone = Phone::with(file(), Computer::new(), storage);
        phone.opens(TEXT);
        assert_eq!(phone.page().takes, Takes::Unreadable);
        let key = phone.writes(Writes::Comment, "two lamps", "Three");
        assert!(!phone.page().rows.contains_key(&key));
        assert!(
            matches!(phone.said[..], []) || matches!(phone.said[..], [Action::NotBegun { .. }])
        );
        phone.sends();
        phone.does(Event::Close);
        phone.waits(MINUTE);
        assert_eq!(
            phone.storage.written.as_ref().map(Record::bytes),
            Some(bytes)
        );
        assert!(phone.notes.is_over());
        assert_eq!(Record::new(bytes).unsent(), None);
    }
}

#[test]
fn the_record_alone_says_what_is_unsent() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.sends();
    phone.is(Standing::Away);
    phone.writes(Writes::Comment, "a gate", "Two gates");
    phone.stores_all();
    let record = phone.storage.written.clone().expect("a record");
    let unsent = record.unsent().expect("it can be read");
    assert_eq!(unsent.drafts, count(1, 0, 0));
    assert_eq!(unsent.on_their_way, count(1, 0, 0));
    assert!(!format!("{record:?} {:?}", phone.waiting).contains("gates"));
}

#[test]
fn a_document_has_a_key_and_the_key_has_the_document() {
    for document in [file(), attachment()] {
        assert_eq!(Document::from_key(&document.key()), Some(document));
    }
    assert_eq!(Document::from_key("[\"other\",\"a\",\"b\"]"), None);
}

/// The page of a question counts them, also those on a version that isn't its document any more.
#[test]
fn what_waits_is_counted_with_each_letter_and_until_the_computer_has_it() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "two lamps", " ");
    assert_eq!(phone.notes.unsent(), count(0, 0, 0), "it has no words");
    let gone = phone.writes(Writes::Comment, "three weeks", "Two");
    phone.writes(Writes::Comment, "a gate", "Two gates");
    assert_eq!(phone.notes.unsent(), count(2, 0, 0));
    phone.does(Event::Discard(Draft::Note(gone)));
    assert_eq!(phone.notes.unsent(), count(1, 0, 0));

    phone.is(Standing::Away);
    phone.sends();
    phone.stores_all();
    assert_eq!(phone.notes.unsent(), count(1, 0, 0), "it's on its way");
    let record = phone.storage.written.clone().expect("a record");
    let unsent = record.unsent().expect("it can be read");
    assert_eq!(unsent.all(), phone.notes.unsent());
    phone.is(Standing::Here);
    phone.settles();
    assert_eq!(phone.notes.unsent(), count(0, 0, 0));
}
