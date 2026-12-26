//! Where the words go, and which parts of a field are spoken.

use phone_voice::{RecordingId, Spoken};

use crate::bench::id;

/// A field, as Android has it.
#[derive(Default)]
struct Draft {
    text: Vec<u16>,
    spoken: Spoken,
}

impl Draft {
    fn new(text: &str) -> Self {
        Self {
            text: text.encode_utf16().collect(),
            ..Self::default()
        }
    }

    fn text(&self) -> String {
        String::from_utf16(&self.text).expect("whole characters")
    }

    fn inserts(&mut self, name: &str, words: &str, cursor: usize) -> usize {
        let text = self.text();
        let place = self.spoken.insert(&id(name), words, &text, cursor);
        let place = place.expect("they don't stand there yet");
        let units = place.text.encode_utf16();
        self.text.splice(place.at..place.at, units);
        place.cursor
    }

    fn edits(&mut self, at: usize, removed: usize, added: &str) {
        self.text.splice(at..at + removed, added.encode_utf16());
        let added = added.encode_utf16().count();
        self.spoken.edited(at, removed, added);
    }

    fn holds(&self) -> Vec<RecordingId> {
        self.spoken.recordings(&self.text())
    }
}

#[test]
fn a_blank_comes_on_each_side_where_one_is_missing() {
    for (text, cursor, result, behind) in [
        ("", 0, "one two", 7),
        ("Ada", 3, "Ada one two", 11),
        ("Ada ", 4, "Ada one two", 11),
        ("Ada", 0, "one two Ada", 7),
        ("Ada\nBen", 4, "Ada\none two Ben", 11),
        ("Ada Ben", 3, "Ada one two Ben", 11),
        ("AdaBen", 3, "Ada one two Ben", 11),
        // Behind everything, as far as Kotlin's and Rust's idea of the end can differ.
        ("Ada", 99, "Ada one two", 11),
        // Two units, and a cursor in the middle of them.
        ("🦊", 2, "🦊 one two", 10),
        ("🦊", 1, "🦊 one two", 10),
    ] {
        let mut draft = Draft::new(text);
        let cursor = draft.inserts("r1", " one two\n", cursor);
        assert_eq!((&draft.text()[..], cursor), (result, behind), "{text:?}");
        assert_eq!(draft.holds(), [id("r1")]);
    }
}

#[test]
fn the_same_words_never_go_in_twice() {
    let mut draft = Draft::new("");
    draft.inserts("r1", "one", 0);
    let text = draft.text();
    assert_eq!(draft.spoken.insert(&id("r1"), "one", &text, 0), None);
}

#[test]
fn only_a_message_without_any_spoken_word_is_a_typed_one() {
    let mut draft = Draft::new("Ada, ");
    draft.inserts("r1", "one two", 5);
    draft.edits(0, 0, "Dear ");
    draft.edits(17, 0, "!");
    assert_eq!(draft.text(), "Dear Ada, one two!");
    // The first word goes, and the second one is corrected.
    draft.edits(10, 4, "");
    draft.edits(11, 1, "WW");
    assert_eq!(draft.text(), "Dear Ada, tWWo!");
    assert!(draft.spoken.is_in(&draft.text()));
    // Everything that was spoken goes together with what is around it.
    draft.edits(8, 6, "?");
    assert_eq!(draft.text(), "Dear Ada?!");
    assert!(!draft.spoken.is_in(&draft.text()));
}

#[test]
fn a_blank_alone_is_no_word() {
    let mut draft = Draft::new("");
    draft.inserts("r1", "one two", 0);
    draft.edits(4, 3, "");
    draft.edits(0, 3, "");
    assert_eq!(draft.text(), " ");
    assert!(draft.holds().is_empty());
}

#[test]
fn what_is_typed_at_the_edge_is_typed() {
    let mut draft = Draft::new("");
    draft.inserts("r1", "one", 0);
    draft.edits(3, 0, " more");
    draft.edits(0, 0, "Some ");
    draft.edits(5, 3, "");
    assert_eq!(draft.text(), "Some  more");
    assert!(draft.holds().is_empty());
}

#[test]
fn words_of_two_recordings_are_told_apart_also_inside_each_other() {
    let mut draft = Draft::new("");
    draft.inserts("r1", "one two", 0);
    draft.inserts("r2", "inside", 3);
    assert_eq!(draft.text(), "one inside two");
    assert_eq!(draft.holds(), [id("r1"), id("r2")]);
    draft.edits(4, 6, "");
    assert_eq!(draft.holds(), [id("r1")]);
    draft.edits(0, 3, "");
    assert_eq!(
        draft.holds(),
        [id("r1")],
        "the second half still stands there"
    );
    draft.edits(0, draft.text.len(), "");
    assert!(draft.holds().is_empty());
}

#[test]
fn it_goes_to_the_storage_and_back() {
    let mut draft = Draft::new("🦊");
    draft.inserts("r1", "one", 2);
    let kept = serde_json::to_string(&draft.spoken).unwrap();
    assert_eq!(serde_json::from_str::<Spoken>(&kept).unwrap(), draft.spoken);
}

/// A screen saves its whole text after a pause, and says nothing of what was done in between.
#[test]
fn whoever_has_only_both_texts_finds_what_is_still_spoken() {
    let table = [
        // What stands there afterwards, and how much of it is spoken.
        ("Mila, open the door!", Some("open the door")),
        ("Mila, open the door! Please", Some("open the door")),
        (
            "\u{1f469}\u{200d}\u{1f680} Mila, open the door !",
            Some("open the door"),
        ),
        ("open the door !", Some("open the door")),
        ("Mila, open the big door!", Some("open the big door")),
        ("Mila, open!", Some("open")),
        ("Mila, !", None),
        ("Mila, close it!", None),
        ("Something else", None),
        ("", None),
    ];
    for (after, still) in table {
        let mut draft = Draft::new("Mila, !");
        draft.inserts("r1", "open the door", 6);
        let before = draft.text();
        assert_eq!(before, "Mila, open the door !");
        draft.spoken.changed(&before, after);
        let expected = Vec::from_iter(still.map(|_| id("r1")));
        assert_eq!(draft.spoken.recordings(after), expected, "{after:?}");
        // Without the spoken words the rest is a typed text.
        if let Some(still) = still {
            draft.spoken.changed(after, &after.replace(still, ""));
            assert!(draft.spoken.is_empty(), "{after:?}");
        }
    }
}
