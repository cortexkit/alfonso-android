//! Which commands may have gone out.

use phone_store::{Known, NewCommand, Start, Unfinished};

use crate::support::*;

const DAY: i64 = 24 * 60 * 60 * 1000;

fn command(id: &str, at: i64) -> NewCommand<'_> {
    NewCommand {
        id,
        kind: "rename_room",
        computer: None,
        at,
    }
}

#[test]
fn a_command_goes_out_only_the_first_time() {
    let folder = Folder::new();
    let store = folder.open();
    assert_eq!(store.sent.command("c-1"), Ok(None));
    assert_eq!(
        store.sent.start_command(&command("c-1", 1)),
        Ok(Start::First)
    );
    drop(store);

    let store = folder.open();
    assert_eq!(store.sent.command("c-1"), Ok(Some(Known::Started)));
    assert_eq!(
        store.sent.start_command(&command("c-1", 2)),
        Ok(Start::Again(Known::Started))
    );
}

#[test]
fn an_end_is_known_at_once_and_written_with_the_next_change() {
    let folder = Folder::new();
    let store = folder.open();
    let ended = || Some(Known::Ended(b"done".into()));
    let on_the_disk = || {
        let query = "SELECT count(*) FROM commands WHERE reply IS NOT NULL";
        let count: i64 = folder
            .sqlite("sent.db")
            .query_row(query, [], |row| row.get(0))
            .unwrap();
        count
    };
    store.sent.start_command(&command("c-1", 1)).unwrap();
    store.sent.end_command("c-1", b"done", 2);
    assert_eq!(store.sent.command("c-1"), Ok(ended()));
    assert_eq!(store.sent.unfinished_commands(), Ok(vec![]));
    assert_eq!(
        store.sent.start_command(&command("c-1", 3)),
        Ok(Start::Again(Known::Ended(b"done".into())))
    );
    assert_eq!(on_the_disk(), 0);

    // The first end stays.
    store.sent.end_command("c-1", b"something else", 3);
    store
        .sent
        .save_draft(&field("ada"), &"studio".into(), &draft("hi"))
        .unwrap();
    assert_eq!(on_the_disk(), 1);
    assert_eq!(store.sent.command("c-1"), Ok(ended()));

    store.sent.start_command(&command("c-2", 4)).unwrap();
    store.sent.end_command("c-2", b"done", 5);
    store.sent.write_waiting().unwrap();
    assert_eq!(on_the_disk(), 2);
    drop(store);
    assert_eq!(folder.open().sent.command("c-1"), Ok(ended()));
}

#[test]
fn an_end_without_a_command_leaves_no_trace() {
    let folder = Folder::new();
    let store = folder.open();
    store.sent.end_command("never started", b"done", 1);
    assert_eq!(store.sent.command("never started"), Ok(None));
    store.sent.write_waiting().unwrap();
    assert_eq!(store.sent.command("never started"), Ok(None));
}

#[test]
fn commands_whose_end_nobody_knows_can_be_listed() {
    let folder = Folder::new();
    let store = folder.open();
    let studio = "studio".into();
    for (id, at) in [("c-2", 20), ("c-1", 10), ("c-3", 30)] {
        let command = NewCommand {
            computer: Some(&studio),
            ..command(id, at)
        };
        store.sent.start_command(&command).unwrap();
    }
    store.sent.end_command("c-2", b"done", 40);
    let unfinished = |id: &str, at| Unfinished {
        id: id.into(),
        kind: "rename_room".into(),
        computer: Some("studio".into()),
        started_at: at,
    };
    let expected = vec![unfinished("c-1", 10), unfinished("c-3", 30)];
    assert_eq!(store.sent.unfinished_commands(), Ok(expected.clone()));
    drop(store);
    // The end that nobody wrote before the app ended is unknown again.
    assert_eq!(folder.open().sent.unfinished_commands().unwrap().len(), 3);
}

#[test]
fn a_reply_is_forgotten_after_a_day_and_a_command_without_one_never() {
    let folder = Folder::new();
    let store = folder.open();
    store.sent.start_command(&command("ended", 1)).unwrap();
    store.sent.start_command(&command("open", 1)).unwrap();
    store.sent.end_command("ended", b"done", 5);
    store
        .sent
        .start_command(&command("a day later", 5 + DAY))
        .unwrap();
    assert!(store.sent.command("ended").unwrap().is_some());
    store
        .sent
        .start_command(&command("still later", 6 + DAY))
        .unwrap();
    assert_eq!(store.sent.command("ended"), Ok(None));
    assert_eq!(store.sent.command("open"), Ok(Some(Known::Started)));
}
