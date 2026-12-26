//! Secrets: that they can't be read from the files, moved, or seen in a log.

use std::fs;

use phone_store::{AnswerPhotos, Error, Field, KeyState, NewCommand, OpenKey, Zeroizing};

use crate::support::*;

fn other_key() -> OpenKey {
    OpenKey::from_unwrapped(Zeroizing::new(vec![9; 32])).unwrap()
}

fn contains(bytes: &[u8], what: &[u8]) -> bool {
    bytes.windows(what.len()).any(|part| part == what)
}

#[test]
fn no_secret_is_in_the_clear_in_any_file() {
    const ANSWER: &[u8] = b"my cat is called Pudding";
    let folder = Folder::new();
    let store = folder.open();
    unlock(&store.sent);
    let studio = "studio".into();
    for number in 0..20 {
        let question = format!("q-{number}").into();
        store
            .sent
            .save_answer(&question, &studio, ANSWER, 1, AnswerPhotos::default(), &[])
            .unwrap();
        store
            .sent
            .save_answer(&question, &studio, ANSWER, 2, AnswerPhotos::default(), &[])
            .unwrap();
    }
    store
        .sent
        .save_draft(&field("ada"), &studio, &draft("not a secret"))
        .unwrap();

    // Both while the log is there and after it was brought into the file.
    for beginning in ["sent.db-wal", "sent.db"] {
        let mut found_the_draft = false;
        for name in folder.names("") {
            let bytes = fs::read(folder.file(&name)).unwrap();
            assert!(!contains(&bytes, ANSWER), "the answer is in {name}");
            assert!(
                !contains(&bytes, known_key().bytes()),
                "the key is in {name}"
            );
            found_the_draft |= name == beginning && contains(&bytes, b"not a secret");
        }
        assert!(found_the_draft, "the search has to find what is there");
        store.sent.shorten().unwrap();
    }
}

#[test]
fn a_sealed_value_opens_only_in_its_own_place() {
    let folder = Folder::new();
    let store = folder.open();
    unlock(&store.sent);
    let (first, second, studio) = ("q-1".into(), "q-2".into(), "studio".into());
    store
        .sent
        .save_answer(&first, &studio, b"yes", 1, AnswerPhotos::default(), &[])
        .unwrap();
    store
        .sent
        .save_answer(&second, &studio, b"no", 1, AnswerPhotos::default(), &[])
        .unwrap();
    drop(store);

    let sql = "UPDATE answers SET content = (SELECT content FROM answers WHERE question = 'q-1')
               WHERE question = 'q-2'";
    folder.sqlite("sent.db").execute(sql, []).unwrap();
    let store = folder.open();
    unlock(&store.sent);
    assert_eq!(store.sent.answer(&second), Err(Error::SealBroken));
    // The others are as good as before, and a new answer takes the place of the broken one.
    assert!(store.sent.answer(&first).unwrap().is_some());
    store
        .sent
        .save_answer(&second, &studio, b"no", 2, AnswerPhotos::default(), &[])
        .unwrap();
    assert!(store.sent.answer(&second).unwrap().is_some());
}

/// Between two columns, too: the proof of the key is sealed under another name than an answer.
#[test]
fn a_sealed_value_of_another_column_is_not_opened() {
    let folder = Folder::new();
    let store = folder.open();
    unlock(&store.sent);
    let question = "1".into();
    store
        .sent
        .save_answer(
            &question,
            &"studio".into(),
            b"yes",
            1,
            AnswerPhotos::default(),
            &[],
        )
        .unwrap();
    drop(store);
    let sql = "UPDATE answers SET content = (SELECT key_proof FROM identity)";
    folder.sqlite("sent.db").execute(sql, []).unwrap();
    let store = folder.open();
    unlock(&store.sent);
    assert_eq!(store.sent.answer(&question), Err(Error::SealBroken));
}

#[test]
fn a_key_is_made_once_and_only_the_right_one_is_taken() {
    let folder = Folder::new();
    let store = folder.open();
    assert_eq!(store.sent.key_state(), KeyState::None);
    assert_eq!(store.sent.unlock(other_key()), Err(Error::WrongKey));
    let made = store.sent.new_key().unwrap();
    assert_ne!(made.bytes(), store.sent.new_key().unwrap().bytes());
    // A key that nobody has kept isn't used.
    assert_eq!(store.sent.key_state(), KeyState::None);
    unlock(&store.sent);
    assert_eq!(store.sent.key_state(), KeyState::Open);
    drop(store);

    let store = folder.open();
    assert_eq!(store.sent.key_state(), KeyState::Wrapped(WRAPPED.into()));
    assert_eq!(store.sent.new_key().err(), Some(Error::KeyExists));
    assert_eq!(
        store.sent.keep_key(other_key(), b"other"),
        Err(Error::KeyExists)
    );
    assert_eq!(store.sent.unlock(other_key()), Err(Error::WrongKey));
    let short = OpenKey::from_unwrapped(Zeroizing::new(vec![1; 31]));
    assert_eq!(short.err(), Some(Error::WrongKey));
    assert_eq!(store.sent.key_state(), KeyState::Wrapped(WRAPPED.into()));
    store.sent.unlock(known_key()).unwrap();
}

#[test]
fn nothing_that_is_printed_shows_a_secret_or_the_words_of_a_person() {
    let folder = Folder::new();
    let store = folder.open();
    unlock(&store.sent);
    let question = "q-1".into();
    let studio = "studio".into();
    store
        .sent
        .save_answer(
            &question,
            &studio,
            b"Pudding",
            1,
            AnswerPhotos::default(),
            &[],
        )
        .unwrap();
    let room = Field::Room("kitchen".into());
    store
        .sent
        .save_draft(&room, &studio, &draft("Pudding"))
        .unwrap();
    let command = NewCommand {
        id: "c-1",
        kind: "say",
        computer: None,
        at: 1,
    };
    store.sent.start_command(&command).unwrap();
    store.sent.end_command("c-1", b"Pudding", 1);
    let printed = format!(
        "{:?} {:?} {:?} {:?} {:?}",
        store.sent.answer(&question),
        store.sent.draft(&room),
        store.sent.command("c-1"),
        known_key(),
        store,
    );
    let as_bytes = format!("{:?}", b"Pudding");
    let as_bytes = as_bytes.trim_matches(['[', ']']);
    assert!(!printed.contains("Pudding"), "{printed}");
    assert!(!printed.contains(as_bytes), "{printed}");
    assert!(!printed.contains("100, 101"), "{printed}");
}
