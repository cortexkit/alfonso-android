//! What was sent and what is owed.

use phone_store::{Draft, Error, Field, KeptMessage, OutboxChange, OwedThing, sort};
use phone_views::StoreAction;

use crate::support::*;

fn kitchen() -> Field {
    Field::Room("kitchen".into())
}

fn kept(id: &str, record: &str) -> KeptMessage {
    KeptMessage {
        id: id.into(),
        record: record.into(),
    }
}

#[test]
fn a_message_takes_its_words_out_of_the_field_and_gives_them_back() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let (field, studio) = (kitchen(), "studio".into());
    sent.save_draft(&field, &studio, &draft("Who has the key"))
        .unwrap();
    let begin = OutboxChange::Begin {
        id: "m-1",
        record: b"one",
        field: Some(&field),
        edition: 0,
        text: "",
        files: &[],
        from: None,
        written: None,
    };
    sent.write_outbox(&[begin]).unwrap();
    assert_eq!(sent.outbox(), Ok(vec![kept("m-1", "one")]));
    assert_eq!(sent.draft(&field), Ok(None));

    let hand_back = OutboxChange::HandBack {
        id: "m-1",
        record: b"gone",
        field: &field,
        computer: &studio,
        text: "Who has the key?",
        answers: None,
        urgent: false,
        at: 1_000,
    };
    sent.write_outbox(&[hand_back]).unwrap();
    let words = |text: &str, edition| Draft {
        edition,
        cursor: Some(16),
        ..draft(text)
    };
    drop(sent);
    let sent = folder.open().sent;
    assert_eq!(sent.outbox(), Ok(vec![kept("m-1", "gone")]));
    assert_eq!(sent.draft(&field), Ok(Some(words("Who has the key?", 1))));
    // What stands in the field by now isn't lost for it.
    sent.save_draft(&field, &studio, &words("Or the lamp", 1))
        .unwrap();
    sent.write_outbox(&[hand_back]).unwrap();
    let both = words("Who has the key?\n\nOr the lamp", 2);
    assert_eq!(sent.draft(&field), Ok(Some(both)));

    sent.write_outbox(&[OutboxChange::Forget { id: "m-1" }])
        .unwrap();
    assert_eq!(sent.outbox(), Ok(vec![]));
}

/// One change in it fails, and nothing of the others may be there.
#[test]
fn a_write_of_the_outbox_is_there_whole_or_not_at_all() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let field = kitchen();
    sent.save_draft(&field, &"studio".into(), &draft("Hello"))
        .unwrap();
    folder
        .sqlite("sent.db")
        .execute_batch(
            "CREATE TRIGGER fails BEFORE INSERT ON outbox WHEN NEW.id = 'm-2'
             BEGIN SELECT RAISE(ABORT, 'a test wants it so'); END",
        )
        .unwrap();
    let written = sent.write_outbox(&[
        OutboxChange::Begin {
            id: "m-1",
            record: b"one",
            field: Some(&field),
            edition: 0,
            text: "",
            files: &[],
            from: None,
            written: None,
        },
        OutboxChange::Keep {
            id: "m-2",
            record: b"two",
        },
    ]);
    assert!(matches!(written, Err(Error::System(_))), "{written:?}");
    assert_eq!(sent.outbox(), Ok(vec![]));
    assert_eq!(sent.draft(&field), Ok(Some(draft("Hello"))));
}

#[test]
fn owed_things_wait_for_the_next_write_and_go_with_their_computer() {
    let owed = |computer: &str, key: &str, since| OwedThing {
        computer: computer.into(),
        key: key.into(),
        content: format!("since {since}"),
        since,
    };
    let folder = Folder::new();
    let sent = folder.open().sent;
    sent.owe(owed("studio", "notice:1", 1));
    sent.owe(owed("laptop", "notice:1", 2));
    sent.owe(owed("studio", "room:kitchen", 3));
    // The newest one counts.
    sent.owe(owed("studio", "notice:1", 4));
    assert_eq!(sent.owed(), Ok(vec![]), "it isn't worth a write of its own");
    sent.write_waiting().unwrap();
    drop(sent);

    let sent = folder.open().sent;
    let all = [
        owed("laptop", "notice:1", 2),
        owed("studio", "room:kitchen", 3),
        owed("studio", "notice:1", 4),
    ];
    assert_eq!(sent.owed(), Ok(all.to_vec()));
    sent.is_not_owed(&"studio".into(), "notice:1");
    sent.write_waiting().unwrap();
    assert_eq!(sent.owed(), Ok(all[..2].to_vec()));

    let message = OutboxChange::Keep {
        id: "m-1",
        record: b"for studio",
    };
    sent.write_outbox(&[message]).unwrap();
    // One that still waits goes, too.
    sent.owe(owed("studio", "notice:9", 5));
    let (forget, _) = sort(vec![StoreAction::Forget("studio".into())]);
    sent.write_settings(&forget).unwrap();
    assert_eq!(sent.owed(), Ok(all[..1].to_vec()));
    assert_eq!(sent.outbox().unwrap().len(), 1, "messages stay");
}

/// The app gives words back to a field while its screen still has older ones. Whichever of the two came later would have deleted
/// the words of the other.
#[test]
fn words_over_an_older_edition_of_a_draft_are_neither_saved_nor_sent() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let (field, studio) = (kitchen(), "studio".into());
    let typed = |text: &str, edition| Draft {
        edition,
        ..draft(text)
    };
    sent.save_draft(&field, &studio, &typed("Or the lamp", 0))
        .unwrap();
    sent.write_outbox(&[OutboxChange::HandBack {
        id: "m-1",
        record: b"gone",
        field: &field,
        computer: &studio,
        text: "Who has the key?",
        answers: None,
        urgent: false,
        at: 1_000,
    }])
    .unwrap();
    let there = sent.draft(&field).unwrap().unwrap();
    assert_eq!(there.text, "Who has the key?\n\nOr the lamp");
    assert_eq!(sent.editions(), Ok(vec![(field.clone(), there.edition)]));

    for late in ["Or the lamp?", ""] {
        let saved = sent.save_draft(&field, &studio, &typed(late, 0));
        assert_eq!(saved, Err(Error::OldEdition));
    }
    let send = |edition| OutboxChange::Begin {
        id: "m-2",
        record: b"Or the lamp",
        field: Some(&field),
        edition,
        text: "Or the lamp",
        files: &[],
        from: None,
        written: None,
    };
    let old = sent.write_outbox(&[send(0)]);
    assert_eq!(old, Err(Error::OldEdition));
    assert_eq!(sent.outbox().unwrap().len(), 1, "nothing of it was begun");
    assert_eq!(sent.draft(&field), Ok(Some(there.clone())));

    // Typing over the newest one leaves its number as it is.
    let more = typed("Who has the key? I need it.", there.edition);
    sent.save_draft(&field, &studio, &more).unwrap();
    assert_eq!(sent.draft(&field), Ok(Some(more)));
    sent.write_outbox(&[send(there.edition)]).unwrap();
    assert_eq!(sent.draft(&field), Ok(None));
}

/// The line of a draft goes with its words. If the next one began to count anew, a screen would take it for the one it has.
#[test]
fn an_edition_is_never_given_twice() {
    let folder = Folder::new();
    let (field, studio) = (kitchen(), "studio".into());
    let mut last = 0;
    for _ in 0..3 {
        let sent = folder.open().sent;
        sent.write_outbox(&[OutboxChange::HandBack {
            id: "m-1",
            record: b"gone",
            field: &field,
            computer: &studio,
            text: "Who has the key?",
            answers: None,
            urgent: false,
            at: 1_000,
        }])
        .unwrap();
        let edition = sent.draft(&field).unwrap().unwrap().edition;
        assert!(edition > last, "{edition} after {last}");
        last = edition;
        sent.delete_draft(&field).unwrap();
    }
}
