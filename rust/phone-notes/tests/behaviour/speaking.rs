//! Words that the person has said into a note: they come late, once, and in place of nothing.

use phone_notes::*;
use phone_voice::RecordingId;

use crate::computer::Computer;
use crate::support::*;

fn said(recording: &str, words: &str, cursor: Option<usize>) -> Said {
    Said {
        recording: RecordingId::new(recording),
        words: words.to_owned(),
        cursor,
    }
}

#[test]
fn they_come_where_the_cursor_was_and_a_late_word_of_the_screen_does_not_delete_them() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Comment, "three weeks", "Two weeks");
    let field = Field::Words(key.clone());
    let before = phone.row(&key).edition;
    phone.does(Event::Spoken {
        field: field.clone(),
        said: said("r1", "or four", Some(3)),
    });
    assert_eq!(&*phone.row(&key).text, "Two or four weeks");
    assert!(phone.row(&key).edition > before);
    // The screen has typed this before it could know of the words.
    phone.does(Event::Typed {
        field: field.clone(),
        edition: before,
        text: "Two weeks!".to_owned(),
    });
    assert_eq!(&*phone.row(&key).text, "Two or four weeks");
    phone.settles();
    let mut phone = phone.restarts();
    phone.does(Event::Spoken {
        field,
        said: said("r1", "or four", None),
    });
    assert_eq!(
        &*phone.row(&key).text,
        "Two or four weeks",
        "once is enough"
    );
    assert_eq!(phone.notes.recordings(), [RecordingId::new("r1")]);
    phone.does(Event::Discard(Draft::Note(key)));
    assert!(phone.notes.recordings().is_empty());
}

/// The person has only spoken, and closes the sheet before the words are there. Without a word in it the note would go.
#[test]
fn a_note_without_words_stays_while_some_are_on_their_way() {
    let begins = |phone: &mut Phone| {
        phone.does(Event::Begin {
            id: "d-1".into(),
            kind: Writes::Comment,
            on: On::Whole,
            version: version(TEXT),
        });
    };
    let mut phone = Phone::reading(Computer::new());
    begins(&mut phone);
    let key = NoteKey::of(&"d-1".into());
    let field = Field::Words(key.clone());
    let waits = |waits| Event::Waits {
        field: field.clone(),
        waits,
    };
    phone.does(waits(true));
    phone.does(Event::SheetClosed);
    phone.settles();
    let mut phone = phone.restarts();
    phone.does(Event::Spoken {
        field: field.clone(),
        said: said("r1", "Four weeks", None),
    });
    assert_eq!(&*phone.row(&key).text, "Four weeks");

    // The person has thrown the recording away instead.
    let mut phone = Phone::reading(Computer::new());
    begins(&mut phone);
    phone.does(waits(true));
    phone.does(Event::SheetClosed);
    assert_eq!(phone.bar().notes, 1);
    phone.does(waits(false));
    phone.does(Event::SheetClosed);
    phone.settles();
    assert_eq!(phone.bar().notes, 0);
}

#[test]
fn a_closed_document_has_them_when_it_is_opened_again() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Comment, "three weeks", "Two");
    phone.does(Event::Close);
    phone.settles();
    let kept = phone.storage.written.clone().expect("it's kept");
    let field = Field::Words(key.clone());
    let with = kept.with_words(&field, &said("r1", "or four", None));
    let with = with.expect("the note is there");
    assert_eq!(with.recordings().0, [RecordingId::new("r1")]);
    phone.storage.written = Some(with);
    let phone = phone.restarts();
    assert_eq!(&*phone.row(&key).text, "Two or four");

    let gone = Field::Answer("never begun".into());
    assert!(kept.with_words(&gone, &said("r1", "lost", None)).is_none());
}
