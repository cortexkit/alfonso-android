//! Recordings, and where their words stand.

use phone_store::{
    AnswerPhotos, Draft, Error, KeptSpeech, OutboxChange, Sent, SpeechChange, ToSay,
};
use phone_views::{ComputerKey, QuestionId};
use phone_voice::RecordingId;

use crate::support::*;

fn id(name: &str) -> RecordingId {
    RecordingId::new(name)
}

fn says(sent: &Sent, recording: &str, words: &str) -> Result<Draft, Error> {
    let say = ToSay {
        recording: &id(recording),
        words,
        computer: &"studio".into(),
        at: 2_000,
    };
    sent.say_into_draft(&field("ada"), say)
}

fn types(sent: &Sent, text: &str, edition: u32, cursor: Option<u32>) -> Vec<RecordingId> {
    let draft = Draft {
        edition,
        cursor,
        ..draft(text)
    };
    let saved = sent.save_draft(&field("ada"), &"studio".into(), &draft);
    saved.unwrap()
}

#[test]
fn a_recording_and_a_list_are_there_until_nobody_needs_them() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let recording = |record| SpeechChange::Recording { id: "r1", record };
    let words = |record| SpeechChange::Words {
        computer: "studio",
        fonso: "ada",
        record,
    };
    for record in [&b"old"[..], b"new"] {
        let changes = [recording(Some(record)), words(Some(record))];
        sent.write_speech(&changes).unwrap();
    }
    drop(sent);
    let sent = folder.open().sent;
    let kept = KeptSpeech {
        recordings: vec![(id("r1"), b"new".into())],
        lists: vec![("studio".into(), "ada".into(), b"new".into())],
        ..KeptSpeech::default()
    };
    assert_eq!(sent.speech(), Ok(kept));
    sent.write_speech(&[recording(None), words(None)]).unwrap();
    assert_eq!(sent.speech(), Ok(KeptSpeech::default()));
}

/// The field has words of the person and gets those of a recording. Whatever either of them does, the other one's words stay.
#[test]
fn spoken_words_come_where_the_cursor_was_and_never_twice() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    assert!(types(&sent, "Ada, please!", 0, Some(4)).is_empty());
    let said = says(&sent, "r1", "open the door").unwrap();
    assert_eq!(said.text, "Ada, open the door please!");
    assert_eq!((said.edition, said.cursor), (1, Some(18)));
    assert_eq!(sent.draft(&field("ada")), Ok(Some(said.clone())));
    // The app can end after this write and before the core hears that it has worked. Then the next core puts the same words there once more.
    assert_eq!(says(&sent, "r1", "open the door"), Ok(said));
    // A second recording follows the first one.
    let both = says(&sent, "r2", "and the window").unwrap();
    assert_eq!(both.text, "Ada, open the door and the window please!");
    assert_eq!(both.edition, 2);

    let late = Draft {
        edition: 1,
        ..draft("Ada!")
    };
    let late = sent.save_draft(&field("ada"), &"studio".into(), &late);
    assert_eq!(late, Err(Error::OldEdition));
    let left = types(&sent, "Ada, and the window please!", 2, None);
    assert_eq!(left, [id("r2")], "the words of the first one were deleted");
    drop(sent);
    assert_eq!(folder.open().sent.speech().unwrap().in_fields, [id("r2")]);
}

#[test]
fn words_without_a_cursor_come_at_the_end_and_into_an_empty_field_too() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let said = says(&sent, "r1", "One.").unwrap();
    assert_eq!((said.text.as_str(), said.cursor), ("One.", Some(4)));
    types(&sent, "One. Two.", said.edition, None);
    let said = says(&sent, "r2", "Three.").unwrap();
    assert_eq!(said.text, "One. Two. Three.");
}

#[test]
fn a_message_knows_which_of_its_words_were_spoken_and_gives_them_back() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let ada = field("ada");
    let said = says(&sent, "r1", "Open the door").unwrap();
    let begin = |id, text, edition, from: Option<&'static str>| OutboxChange::Begin {
        id,
        record: b"a letter",
        field: if from.is_none() { Some(&ada) } else { None },
        edition,
        text,
        files: &[],
        from,
        written: None,
    };
    // What was typed since the last pause is only in the message.
    let first = begin("m-1", "Open the door, please", said.edition, None);
    sent.write_outbox(&[first]).unwrap();
    let in_messages = |sent: &Sent| sent.speech().unwrap().in_messages;
    assert_eq!(in_messages(&sent), [("m-1".into(), vec![id("r1")])]);
    assert!(sent.speech().unwrap().in_fields.is_empty());
    // A new record, and the end of its words, leave that as it is.
    let record = &b"later"[..];
    sent.write_outbox(&[OutboxChange::Keep { id: "m-1", record }])
        .unwrap();
    sent.write_outbox(&[OutboxChange::Bare { id: "m-1", record }])
        .unwrap();
    assert_eq!(in_messages(&sent).len(), 1);
    // The same for one that takes its place under another id.
    let again = begin("m-2", "Open the door, please", 0, Some("m-1"));
    sent.write_outbox(&[again, OutboxChange::Forget { id: "m-1" }])
        .unwrap();
    assert_eq!(in_messages(&sent), [("m-2".into(), vec![id("r1")])]);

    types(&sent, "And the window", 0, None);
    sent.write_outbox(&[
        OutboxChange::HandBack {
            id: "m-2",
            record,
            field: &ada,
            computer: &"studio".into(),
            text: "Open the door, please",
            answers: None,
            urgent: false,
            at: 3_000,
        },
        OutboxChange::Forget { id: "m-2" },
    ])
    .unwrap();
    let back = sent.draft(&ada).unwrap().unwrap();
    assert_eq!(back.text, "Open the door, please\n\nAnd the window");
    assert_eq!(back.spoken.recordings(&back.text), [id("r1")]);
    // Without the spoken words it's a typed message.
    assert!(types(&sent, "And the window", back.edition, None).is_empty());
    let typed = begin("m-3", "And the window", back.edition, None);
    sent.write_outbox(&[typed]).unwrap();
    assert!(in_messages(&sent).is_empty());
}

/// The key isn't open at the start, and which recordings are in an answer is needed right then.
#[test]
fn the_recordings_of_a_half_written_answer_are_known_without_the_key() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    unlock(&sent);
    let (question, studio) = (QuestionId::from("q-1"), ComputerKey::from("studio"));
    let photos = AnswerPhotos::default();
    let ids = [id("r1")];
    sent.save_answer(&question, &studio, b"half", 1, photos, &ids)
        .unwrap();
    // The page is closed when more words come.
    let ids = [id("r1"), id("r2")];
    sent.change_answer(&question, &"home".into(), b"more", 2, &ids)
        .unwrap();
    drop(sent);
    let sent = folder.open().sent;
    assert_eq!(sent.speech().unwrap().in_fields, ids);
    let on = sent.words_on(&studio).unwrap();
    assert_eq!(on.len(), 1, "it stays with its computer");
}
