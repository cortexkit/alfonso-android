//! Words that the person has said into a field: they come late, once, and in place of nothing.

use phone_question::{Command, Event, Field, Said, SpokenInto};
use phone_voice::RecordingId;

use crate::support::{
    Phone, STUDIO, answered, form, listed, of, plain, questions, recorded, second_round,
};

fn into(field: Field, round: i64) -> SpokenInto {
    SpokenInto { field, round }
}

fn said(recording: &str, words: &str, cursor: Option<usize>) -> Said {
    Said {
        recording: RecordingId::new(recording),
        words: words.to_owned(),
        cursor,
    }
}

fn hears(phone: &mut Phone, into: SpokenInto, said: Said) {
    phone.does(Event::Spoken { into, said });
}

#[test]
fn they_come_where_the_cursor_was_and_a_late_word_of_the_screen_does_not_delete_them() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Take it");
    let before = phone.number(&Field::Words);
    let words = || into(Field::Words, 0);
    hears(&mut phone, words(), said("r1", "the lamp and", Some(4)));
    assert_eq!(phone.text(&Field::Words), "Take the lamp and it");
    assert!(phone.number(&Field::Words) > before);
    // The screen has typed this before it could know of the words.
    phone.does(Event::Typed {
        field: Field::Words,
        number: before,
        text: "Take it!".to_owned(),
    });
    assert_eq!(phone.text(&Field::Words), "Take the lamp and it");
    // They are on the storage at once, and the recording isn't put in a second time.
    phone.starts_again(Some(listed(STUDIO, &plain(1))));
    phone.reads(Some(&plain(1)));
    hears(&mut phone, words(), said("r1", "the lamp and", None));
    assert_eq!(phone.text(&Field::Words), "Take the lamp and it");
    assert_eq!(phone.question.recordings(), [RecordingId::new("r1")]);
    // Whoever deletes them needs the recording no more.
    phone.types(Field::Words, "Take it");
    assert!(phone.question.recordings().is_empty());
}

#[test]
fn the_recording_is_not_needed_once_the_answer_is_recorded() {
    let mut phone = Phone::at(&plain(1));
    hears(&mut phone, into(Field::Words, 0), said("r1", "Both", None));
    let (tap, command) = phone.sends();
    assert!(matches!(command, Command::Answer { .. }));
    assert_eq!(phone.question.recordings().len(), 1, "nobody has it yet");
    phone.ends(tap, recorded(&answered(plain(1), "Both")));
    assert!(phone.question.recordings().is_empty());
}

/// The page is closed when the words come. They stand in the half-written answer, and the page has them when it's opened.
#[test]
fn a_closed_page_has_them_when_it_is_opened_again() {
    let mut phone = Phone::at(&form(1, 1));
    phone.types(of("notes"), "Bring rope");
    phone.waits(1_000);
    let half = phone.stored.clone().expect("it's kept");
    let words = said("r1", "and a lamp", None);
    let (half, recordings) = half
        .with_words(&into(of("notes"), 1), &words)
        .expect("they are new");
    assert_eq!(recordings, [RecordingId::new("r1")]);
    assert_eq!(half.with_words(&into(of("notes"), 1), &words), None);
    phone.stored = Some(half);
    phone.starts_again(Some(listed(STUDIO, &form(1, 1))));
    phone.reads(Some(&form(1, 1)));
    assert_eq!(phone.text(&of("notes")), "Bring rope and a lamp");
}

/// A Fonso can ask a second set of questions behind the first one, a new round of the form. When that happens while the words are on their
/// way, they still belong to the first round, also when a question of the second one has the same id.
#[test]
fn words_for_the_round_before_come_into_no_field_of_the_next_one() {
    let mut phone = Phone::at(&form(1, 1));
    phone.is_listed(&second_round(form(1, 1), 2, &questions()));
    let before = phone.text(&of("notes")).to_owned();
    hears(&mut phone, into(of("notes"), 1), said("r1", "a lamp", None));
    assert_eq!(phone.text(&of("notes")), before);
    assert_eq!(
        phone.own_words(),
        ["a lamp"],
        "and the person still finds them"
    );
}
