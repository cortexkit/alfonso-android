//! What a commit asks the system for. A wrong setting here would show in no other test.

use std::fs;
use std::path::Path;

use phone_store::{Counter, sort};
use phone_views::StoreAction;

use crate::child;
use crate::support::*;

#[test]
fn both_files_are_open_with_the_settings_they_need() {
    let folder = Folder::new();
    for _ in ["new files", "old files"] {
        let store = folder.open();
        assert_eq!(store.sent.sqlite_setting("journal_mode").unwrap(), "wal");
        assert_eq!(store.cache.sqlite_setting("journal_mode").unwrap(), "wal");
        // 2 is FULL and 1 is NORMAL.
        assert_eq!(store.sent.sqlite_setting("synchronous").unwrap(), "2");
        assert_eq!(store.cache.sqlite_setting("synchronous").unwrap(), "1");
    }
}

const WRITES: usize = 20;

/// Counts how often the system is asked to put something on the storage. The mark is only a line in the same log.
pub fn child(folder: &Path) {
    let log = std::env::var("STORE_TEST_LOG").unwrap();
    let mark = |what: &str| {
        let all = fs::read_to_string(&log).unwrap_or_default();
        fs::write(&log, format!("{all}{what}\n")).unwrap();
    };
    drop(open_at(folder).unwrap());
    mark("start");
    let store = open_at(folder).unwrap();
    mark("sent");
    for number in 0..WRITES {
        let text = format!("word {number}");
        store
            .sent
            .save_draft(&field("ada"), &"studio".into(), &draft(&text))
            .unwrap();
    }
    mark("cache");
    for at in 0..WRITES {
        let (_, cache) = sort(vec![StoreAction::LastAnswer {
            computer: "studio".into(),
            at: at as i64,
        }]);
        store.cache.write(&cache).unwrap();
    }
    mark("numbers");
    for _ in 0..1_000 {
        store.sent.next_number(Counter::Changes).unwrap();
    }
    mark("end");
}

#[test]
fn each_commit_to_sent_db_is_put_on_the_storage_and_no_start_or_commit_to_cache_db_is() {
    let folder = Folder::new();
    let log = folder.file("log");
    let mut child = child::command("storage", &folder.file("store"));
    child::through_our_system(&mut child);
    let ran = child.env("STORE_TEST_LOG", &log).output().unwrap();
    assert!(ran.status.success(), "{ran:?}");

    let log = fs::read_to_string(log).unwrap();
    let syncs_after = |mark: &str| {
        log.lines()
            .skip_while(|line| *line != mark)
            .skip(1)
            .take_while(|line| *line == "sync")
            .count()
    };
    assert_eq!(syncs_after("start"), 0);
    let sent = syncs_after("sent");
    assert!(sent >= WRITES, "{sent} syncs for {WRITES} commits");
    assert!(sent <= WRITES + 2, "{sent} syncs for {WRITES} commits");
    // Only the head of a new log is, once.
    let cache = syncs_after("cache");
    assert!(cache <= 2, "{cache} syncs for {WRITES} commits to cache.db");
    // A block of numbers costs one write, and the numbers in it none.
    assert_eq!(syncs_after("numbers"), 1);
}
