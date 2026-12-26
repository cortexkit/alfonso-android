//! Words that weren't sent, and pairing codes.

use phone_store::{AnswerPhotos, Error, Field, KeptNotes, Words, sort};
use phone_views::StoreAction;

use crate::support::*;

#[test]
fn the_last_words_of_a_field_are_there_after_a_start() {
    let folder = Folder::new();
    let store = folder.open();
    let studio = "studio".into();
    // A Fonso and a room may have the same id.
    let room = Field::Room("ada".into());
    for text in ["He", "Hello"] {
        store
            .sent
            .save_draft(&field("ada"), &studio, &draft(text))
            .unwrap();
    }
    store
        .sent
        .save_draft(&room, &studio, &draft("Hi all"))
        .unwrap();
    drop(store);

    let store = folder.open();
    assert_eq!(store.sent.draft(&field("ada")), Ok(Some(draft("Hello"))));
    assert_eq!(store.sent.draft(&room), Ok(Some(draft("Hi all"))));
    store
        .sent
        .save_draft(&field("ada"), &studio, &draft(""))
        .unwrap();
    store.sent.delete_draft(&room).unwrap();
    assert_eq!(store.sent.draft(&field("ada")), Ok(None));
    assert_eq!(store.sent.draft(&room), Ok(None));
}

#[test]
fn a_half_written_answer_needs_the_key_and_nothing_else_does() {
    let folder = Folder::new();
    let store = folder.open();
    let (question, studio) = ("q-1".into(), "studio".into());
    let save = |sent: &phone_store::Sent| {
        sent.save_answer(
            &question,
            &studio,
            b"maybe",
            7,
            AnswerPhotos::default(),
            &[],
        )
    };
    assert_eq!(save(&store.sent), Err(Error::Locked));
    unlock(&store.sent);
    save(&store.sent).unwrap();
    drop(store);

    let store = folder.open();
    assert_eq!(store.sent.answer(&question), Err(Error::Locked));
    store
        .sent
        .save_draft(&field("ada"), &studio, &draft("Hello"))
        .unwrap();
    unlock(&store.sent);
    let answer = store.sent.answer(&question).unwrap().unwrap();
    assert_eq!((answer.content.as_slice(), answer.at), (&b"maybe"[..], 7));
    store.sent.delete_answer(&question).unwrap();
    assert_eq!(store.sent.answer(&question), Ok(None));
}

fn notes(document: &str, computer: &str, words: &str) -> KeptNotes {
    KeptNotes {
        document: document.into(),
        computer: computer.into(),
        fonso: Some("ada".into()),
        record: words.into(),
    }
}

#[test]
fn unsent_notes_are_there_after_a_start_without_a_key() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let mut plan = notes("plan", "studio", "Two weeks");
    plan.fonso = None;
    sent.save_notes(&plan).unwrap();
    plan = notes("plan", "studio", "Two weeks, not three");
    sent.save_notes(&plan).unwrap();
    let list = notes("list", "laptop", "Why?");
    sent.save_notes(&list).unwrap();
    drop(sent);
    let sent = folder.open().sent;
    assert_eq!(sent.notes(), Ok(vec![plan.clone(), list.clone()]));
    assert_eq!(sent.notes_on("plan"), Ok(Some(plan.clone())));
    let written = sent.written_words().unwrap();
    let written: Vec<_> = (written.iter())
        .map(|it| (it.computer.as_str(), it.notes.as_deref()))
        .collect();
    let expected = [("studio", &plan.record), ("laptop", &list.record)];
    assert_eq!(
        written,
        expected.map(|(on, record)| (on, Some(&record[..])))
    );
    assert!(!format!("{plan:?}").contains("weeks"));
    sent.delete_notes("plan").unwrap();
    assert_eq!(sent.notes(), Ok(vec![list]));
}

#[test]
fn unsent_notes_go_with_their_computer_unless_the_fonso_has_moved() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    for (document, computer) in [
        ("moved", "studio"),
        ("stayed", "studio"),
        ("other", "laptop"),
    ] {
        sent.save_notes(&notes(document, computer, "words"))
            .unwrap();
    }
    let named = |document: &str| Words::Notes {
        document: document.into(),
        fonso: Some("ada".into()),
    };
    let on_studio = [named("moved"), named("stayed")];
    assert_eq!(sent.words_on(&"studio".into()).unwrap(), on_studio);
    let (mut settings, _) = sort(vec![StoreAction::Forget("studio".into())]);
    settings.stays(named("moved"), "laptop".into());
    sent.write_settings(&settings).unwrap();
    let left = [
        notes("moved", "laptop", "words"),
        notes("other", "laptop", "words"),
    ];
    assert_eq!(sent.notes(), Ok(left.to_vec()));
}

#[test]
fn a_pairing_code_is_new_only_once() {
    let folder = Folder::new();
    assert_eq!(folder.open().sent.use_code(&[7; 32], 1), Ok(true));
    let store = folder.open();
    assert_eq!(store.sent.use_code(&[7; 32], 2), Ok(false));
    assert_eq!(store.sent.is_code_used(&[7; 32]), Ok(true));
    assert_eq!(store.sent.is_code_used(&[8; 32]), Ok(false));
}

#[test]
fn words_whose_fonso_has_moved_stay_when_the_old_computer_is_unpaired() {
    let folder = Folder::new();
    let store = folder.open();
    let sent = &store.sent;
    unlock(sent);
    let room = Field::Room("kitchen".into());
    for (field, computer) in [
        (field("ada"), "studio"),
        (field("bo"), "studio"),
        (room.clone(), "studio"),
        (field("cy"), "laptop"),
    ] {
        sent.save_draft(&field, &computer.into(), &draft("Hello"))
            .unwrap();
    }
    for question in ["moved", "stayed"] {
        sent.save_answer(
            &question.into(),
            &"studio".into(),
            b"maybe",
            1,
            AnswerPhotos::default(),
            &[],
        )
        .unwrap();
    }
    let on_studio = [
        Words::Draft(field("ada")),
        Words::Draft(field("bo")),
        Words::Draft(room.clone()),
        Words::Answer("moved".into()),
        Words::Answer("stayed".into()),
    ];
    assert_eq!(sent.words_on(&"studio".into()).unwrap(), on_studio);

    let (mut settings, _) = sort(vec![StoreAction::Forget("studio".into())]);
    settings.stays(Words::Draft(field("ada")), "laptop".into());
    settings.stays(Words::Draft(room.clone()), "attic".into());
    settings.stays(Words::Answer("moved".into()), "laptop".into());
    // Nothing of this one is on the computer that goes, so it isn't touched.
    settings.stays(Words::Draft(field("cy")), "attic".into());
    sent.write_settings(&settings).unwrap();

    assert_eq!(sent.words_on(&"studio".into()), Ok(vec![]));
    let on_laptop = [
        Words::Draft(field("ada")),
        Words::Draft(field("cy")),
        Words::Answer("moved".into()),
    ];
    assert_eq!(sent.words_on(&"laptop".into()).unwrap(), on_laptop);
    assert_eq!(sent.words_on(&"attic".into()), Ok(vec![Words::Draft(room)]));
    assert_eq!(sent.draft(&field("ada")), Ok(Some(draft("Hello"))));
    assert_eq!(sent.draft(&field("bo")), Ok(None));
    let answer = sent.answer(&"moved".into()).unwrap().unwrap();
    assert_eq!(answer.content.as_slice(), b"maybe");
    assert_eq!(sent.answer(&"stayed".into()), Ok(None));
}

/// Whatever the order of the two: words that would stay on a computer that goes as well are deleted.
#[test]
fn words_stay_only_on_a_computer_that_stays_itself() {
    for [first, second] in [["studio", "laptop"], ["laptop", "studio"]] {
        let folder = Folder::new();
        let store = folder.open();
        let ada = field("ada");
        (store.sent)
            .save_draft(&ada, &"studio".into(), &draft("Hello"))
            .unwrap();
        let (mut settings, _) = sort(vec![
            StoreAction::Forget(first.into()),
            StoreAction::Forget(second.into()),
        ]);
        settings.stays(Words::Draft(ada.clone()), "laptop".into());
        store.sent.write_settings(&settings).unwrap();
        assert_eq!(store.sent.draft(&ada), Ok(None));
    }
}

#[test]
fn all_words_that_were_not_sent_are_named_with_their_computers() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    unlock(&sent);
    let (home, office) = ("home".into(), "office".into());
    sent.save_draft(&field("ada"), &home, &draft("hello"))
        .unwrap();
    sent.save_draft(&Field::Room("rm".into()), &office, &draft("all of you"))
        .unwrap();
    sent.save_answer(
        &"ask".into(),
        &home,
        b"half",
        1,
        AnswerPhotos::default(),
        &[],
    )
    .unwrap();
    let written = sent.written_words().unwrap();
    let texts: Vec<_> = (written.iter())
        .map(|it| (it.words.clone(), it.computer.as_str(), it.text.as_deref()))
        .collect();
    let room = Words::Draft(Field::Room("rm".into()));
    assert_eq!(
        texts,
        [
            (Words::Draft(field("ada")), "home", Some("hello")),
            (room, "office", Some("all of you")),
            (Words::Answer("ask".into()), "home", None),
        ]
    );
    assert!(!format!("{written:?}").contains("hello"));
}

/// What the person has chosen for a post stands in the same line as its words, and goes with it.
#[test]
fn a_field_of_a_room_keeps_which_post_it_answers_and_that_its_urgent() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let (room, studio) = (Field::Room("rm-1".into()), "studio".into());
    let typed = |text: &str, answers, urgent| phone_store::Draft {
        answers,
        urgent,
        ..draft(text)
    };
    let keeps = |sent: &phone_store::Sent, text: &str, answers, urgent| {
        let draft = typed(text, answers, urgent);
        sent.save_draft(&room, &studio, &draft).unwrap();
        sent.draft(&room).unwrap()
    };
    let whole = typed("@all, look", Some(7), true);
    assert_eq!(
        keeps(&sent, "@all, look", Some(7), true),
        Some(whole.clone())
    );
    drop(sent);
    let sent = folder.open().sent;
    assert_eq!(sent.draft(&room), Ok(Some(whole)));

    // "Reply" comes before the first letter. Without words nobody is woken, so the switch begins anew.
    let alone = typed("", Some(7), false);
    assert_eq!(keeps(&sent, "", Some(7), true), Some(alone));
    assert_eq!(sent.written_words(), Ok(vec![]), "none of it are words");
    assert_eq!(sent.words_on(&studio), Ok(vec![Words::Draft(room.clone())]));
    assert_eq!(keeps(&sent, "", None, true), None);
    assert_eq!(keeps(&sent, "Look", None, false), Some(draft("Look")));

    keeps(&sent, "Look", Some(8), true);
    let begin = phone_store::OutboxChange::Begin {
        id: "p-1",
        record: b"Look",
        field: Some(&room),
        edition: 0,
        text: "Look",
        files: &[],
        from: None,
        written: None,
    };
    sent.write_outbox(&[begin]).unwrap();
    assert_eq!(sent.draft(&room), Ok(None), "it goes with the post");
}

/// What comes back is there again, and never in the place of something that the person has chosen since.
#[test]
fn what_was_chosen_for_a_post_comes_back_with_its_words() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let (room, studio) = (Field::Room("rm-1".into()), "studio".into());
    // What stands in the field, and what it answers and whether it's urgent after the words of an urgent post to number 7 have come.
    let cases = [
        (("", None, false), (Some(7), true)),
        (("", Some(9), false), (Some(9), true)),
        (("And", None, false), (Some(7), false)),
        (("And", Some(9), false), (Some(9), false)),
        (("And", None, true), (Some(7), true)),
    ];
    for ((text, answers, urgent), expected) in cases {
        sent.delete_draft(&room).unwrap();
        let there = phone_store::Draft {
            answers,
            urgent,
            edition: 1_000,
            ..draft(text)
        };
        sent.save_draft(&room, &studio, &there).unwrap();
        sent.write_outbox(&[phone_store::OutboxChange::HandBack {
            id: "p-1",
            record: b"gone",
            field: &room,
            computer: &studio,
            text: "Look",
            answers: Some(7),
            urgent: true,
            at: 1_000,
        }])
        .unwrap();
        let now = sent.draft(&room).unwrap().unwrap();
        assert!(now.text.starts_with("Look"));
        assert_eq!((now.answers, now.urgent), expected, "after {there:?}");
    }
}
