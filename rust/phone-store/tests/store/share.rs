//! What another app has shared: files that belong to several messages, a share that goes once, and to whom the person has
//! last written.

use phone_store::{
    Error, Field, FileChange, FileOwner, KeptShare, OutboxChange, Sent, SentFile, SharedFile,
    Written,
};

use crate::support::*;

const HOUR: i64 = 60 * 60 * 1_000;
const DAY: i64 = 24 * HOUR;
const NOW: i64 = 1_800_000_000_000;

fn photo(id: &str) -> SentFile {
    SentFile {
        id: id.into(),
        stored_as: format!("{id}.jpg"),
        name: String::new(),
        mime: "image/jpeg".into(),
        size: 300_000,
        sha256: "c3".repeat(32),
        long_side: Some(2048),
    }
}

fn written(to: &Field) -> Written<'_> {
    Written { to, at: NOW }
}

/// Sends a share with one photo to all of these, as the core does it.
fn send(sent: &Sent, share: &str, photo: &str, to: &[Field]) -> Result<(), Error> {
    let ids: Vec<_> = (0..to.len()).map(|place| format!("m-{place}")).collect();
    let files: Vec<_> = (0..to.len())
        .map(|place| format!("{photo}-{place}"))
        .collect();
    let files: Vec<_> = (files.iter())
        .map(|id| {
            [SharedFile {
                staged: photo,
                id,
                name: "Shared photo 1.jpg",
            }]
        })
        .collect();
    let begins = ids.iter().zip(&files).zip(to);
    let mut changes: Vec<_> = begins
        .map(|((id, files), to)| OutboxChange::BeginShared {
            id,
            record: b"a record",
            share,
            files,
            written: written(to),
        })
        .collect();
    changes.push(OutboxChange::IsShared {
        share,
        sent: "to all of them",
        at: NOW,
    });
    sent.write_outbox(&changes)
}

fn owners(sent: &Sent) -> Vec<FileOwner> {
    let files = sent.files().unwrap();
    files.into_iter().map(|kept| kept.owner).collect()
}

fn message(id: &str) -> FileOwner {
    FileOwner::Message(id.into())
}

#[test]
fn the_bytes_go_with_the_last_message_that_needs_them() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let ada = field("ada");
    sent.save_draft(&ada, &"studio".into(), &draft("Half a word"))
        .unwrap();
    sent.stage("s", &photo("p"), NOW).unwrap();
    send(&sent, "s", "p", &["ada", "bo", "lin"].map(field)).unwrap();
    assert_eq!(owners(&sent), ["m-0", "m-1", "m-2"].map(message));
    assert_eq!(sent.outbox().unwrap().len(), 3);
    // The share has no line any more, and three messages have.
    assert_eq!(sent.freed_files(), [""; 0]);
    // What stands in the chat with Ada has nothing to do with it.
    assert_eq!(sent.draft(&ada), Ok(Some(draft("Half a word"))));

    let forget = |id| OutboxChange::Forget { id };
    sent.write_outbox(&[forget("m-1")]).unwrap();
    assert_eq!(sent.freed_files(), [""; 0]);
    // One has a smaller photo by now, so it doesn't need the large one.
    let smaller = SentFile {
        id: "p-0".into(),
        stored_as: "small.jpg".into(),
        ..photo("p")
    };
    let replaced = FileChange::Replaced {
        file: &smaller,
        upload: b"small",
    };
    sent.write_files(&[replaced]).unwrap();
    assert_eq!(sent.freed_files(), [""; 0]);
    // The other one goes back to the field with it, and is taken out there.
    let hand_back = OutboxChange::HandBack {
        id: "m-2",
        record: b"gone",
        field: &field("lin"),
        computer: &"studio".into(),
        text: "Look",
        answers: None,
        urgent: false,
        at: NOW,
    };
    sent.write_outbox(&[hand_back]).unwrap();
    assert_eq!(sent.freed_files(), [""; 0]);
    sent.remove_file(&field("lin"), "p-2").unwrap();
    assert_eq!(sent.freed_files(), ["p.jpg"]);
    sent.write_outbox(&[forget("m-0")]).unwrap();
    assert_eq!(sent.freed_files(), ["small.jpg"]);
    assert_eq!(owners(&sent), []);
}

#[test]
fn when_all_of_them_end_in_one_write_the_bytes_are_named_once() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    sent.stage("s", &photo("p"), NOW).unwrap();
    send(&sent, "s", "p", &["ada", "bo"].map(field)).unwrap();
    let ends = ["m-0", "m-1"].map(|id| OutboxChange::Bare { id, record: b"id" });
    sent.write_outbox(&ends).unwrap();
    assert_eq!(sent.freed_files(), ["p.jpg"]);
}

#[test]
fn a_share_goes_once_and_whole_or_not_at_all() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let two = ["ada", "bo"].map(field);
    sent.stage("s", &photo("p"), NOW - 1).unwrap();
    // The same command twice.
    sent.stage("s", &photo("p"), NOW).unwrap();
    assert_eq!(sent.staged("s"), Ok(vec![photo("p")]));
    for (share, file) in [("s", "another"), ("another", "p")] {
        let sends = send(&sent, share, file, &two);
        assert!(matches!(sends, Err(Error::System(_))), "{sends:?}");
    }
    assert_eq!(sent.outbox(), Ok(vec![]));
    assert_eq!(owners(&sent), [FileOwner::Staged("s".into())]);
    assert_eq!(sent.written_to(), Ok(vec![]));
    assert_eq!(sent.freed_files(), [""; 0]);

    send(&sent, "s", "p", &two).unwrap();
    drop(sent);
    let sent = folder.open().sent;
    let share = KeptShare {
        number: "s".into(),
        at: NOW,
        sent: Some("to all of them".into()),
    };
    assert_eq!(sent.shares(), Ok(vec![share.clone()]));
    // Words alone have no line that could be missing, so the share's own line says it.
    let again = OutboxChange::IsShared {
        share: "s",
        sent: "to somebody else",
        at: NOW + 1,
    };
    assert!(sent.write_outbox(&[again]).is_err());
    // A copy that comes too late, and "Cancel", change nothing of it either.
    sent.stage("s", &photo("late"), NOW).unwrap();
    sent.unstage("s").unwrap();
    assert_eq!(sent.shares(), Ok(vec![share]));
    assert_eq!(sent.staged("s"), Ok(vec![]));
    assert_eq!(owners(&sent), ["m-0", "m-1"].map(message));
}

#[test]
fn what_is_thrown_away_or_forgotten_leaves_no_file() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    sent.stage("s", &photo("a"), NOW).unwrap();
    sent.stage("s", &photo("b"), NOW).unwrap();
    sent.unstage("s").unwrap();
    sent.unstage("never there").unwrap();
    assert_eq!(sent.freed_files(), ["a.jpg", "b.jpg"]);
    assert_eq!((sent.shares(), owners(&sent)), (Ok(vec![]), vec![]));

    sent.stage("old", &photo("old"), NOW).unwrap();
    sent.stage("new", &photo("new"), NOW + 1).unwrap();
    let words = OutboxChange::IsShared {
        share: "words",
        sent: "to Ada",
        at: NOW,
    };
    sent.write_outbox(&[words]).unwrap();
    let numbers = || -> Vec<String> {
        let shares = sent.shares().unwrap().into_iter();
        shares.map(|share| share.number).collect()
    };
    sent.forget_old_shares(NOW + DAY).unwrap();
    assert_eq!(numbers(), ["old", "words", "new"]);
    sent.forget_old_shares(NOW + DAY + 1).unwrap();
    assert_eq!(numbers(), ["words", "new"]);
    assert_eq!(sent.freed_files(), ["old.jpg"]);
    // Somebody has set the clock back by more than a day.
    sent.forget_old_shares(NOW - DAY).unwrap();
    assert_eq!(numbers(), ["words"]);
    sent.forget_old_shares(NOW + 7 * DAY).unwrap();
    assert_eq!(numbers(), ["words"]);
    sent.forget_old_shares(NOW + 7 * DAY + 1).unwrap();
    assert_eq!(numbers(), [""; 0]);
}

#[test]
fn a_shared_file_belongs_to_somebody() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    sent.stage("s", &photo("p"), NOW).unwrap();
    let outgoing = folder.file("outgoing");
    std::fs::create_dir(&outgoing).unwrap();
    for name in ["p.jpg", "nobody.jpg"] {
        std::fs::write(outgoing.join(name), "bytes").unwrap();
    }
    // By this clock both were written long ago.
    let found = sent.files_of_nobody(&outgoing, i64::MAX / 2);
    assert_eq!(found, Ok(vec![outgoing.join("nobody.jpg")]));
}

#[test]
fn who_was_written_to_last_stands_first() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let write = |number: usize, to: &Field, at| {
        let id = format!("m-{number}");
        let begin = OutboxChange::Begin {
            id: &id,
            record: b"one",
            field: Some(to),
            edition: 0,
            text: "",
            files: &[],
            from: None,
            written: Some(Written { to, at }),
        };
        sent.write_outbox(&[begin]).unwrap();
    };
    let kitchen = Field::Room("kitchen".into());
    write(1, &field("ada"), NOW);
    write(2, &kitchen, NOW);
    write(3, &field("bo"), NOW + 5);
    // The clock was set back meanwhile, and Ada is written to once more.
    write(4, &field("ada"), NOW - DAY);
    let expected = [field("ada"), field("bo"), kitchen.clone()];
    assert_eq!(sent.written_to(), Ok(expected.to_vec()));
    // A room and a Fonso can have the same id.
    write(5, &Field::Room("ada".into()), NOW + 6);
    assert_eq!(sent.written_to().unwrap().len(), 4);

    for number in 0..50 {
        write(100 + number, &field(&format!("f{number}")), NOW + DAY);
    }
    let all = sent.written_to().unwrap();
    assert_eq!((all.len(), &all[0]), (50, &field("f49")));
    assert_eq!(all[49], field("f0"), "the oldest have gone");
    // What takes the place of another message wasn't written now.
    let anew = OutboxChange::Begin {
        id: "m-100-p1",
        record: b"two",
        field: None,
        edition: 0,
        text: "",
        files: &[],
        from: Some("m-100"),
        written: None,
    };
    sent.write_outbox(&[anew]).unwrap();
    assert_eq!(sent.written_to(), Ok(all));
}
