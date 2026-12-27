//! A file that can't be used. The person sees that there is something, each time.

use std::fs;
use std::time::Duration;

use phone_alerts::{Alerts, Error, NotOpened};
use rusqlite::Connection;

use crate::support::*;
use crate::system::runs_faster;

/// A phone whose file was closed and then changed.
fn after(change: impl FnOnce(&Folder)) -> Phone {
    let mut phone = Phone::new();
    phone.hear("delivery", "before", &question("before", 5, "Which?"));
    phone.restart();
    change(&phone.folder);
    phone
}

/// The first alert shows a fixed text. The core puts the keys in again, and then everything works.
fn begins_anew(mut phone: Phone, what: &str) {
    let ask = |id: &str| message("delivery", id, &question(id, 5, "Which?"));
    let show = shown(phone.get(&ask("a")));
    assert!(show.not_opened.is_some(), "{what}");
    assert_eq!(show.text, "A decision needs you");
    assert_eq!(phone.alerts.key(), Ok(None), "{what}");
    put_phone_key(&phone.alerts);
    phone.pair(STUDIO, Some(MACHINE), &[FIRST]);
    phone.restart();
    assert_eq!(phone.alerts.key().unwrap().as_deref(), Some(WRAPPED));
    assert_eq!(shown(phone.get(&ask("a"))).text, "Which?", "{what}");
}

fn sql(folder: &Folder, change: &str) {
    let connection = Connection::open(folder.file("alerts.db")).unwrap();
    connection.execute_batch(change).unwrap();
}

#[test]
fn a_damaged_file_is_replaced_and_the_fixed_text_shows() {
    if runs_faster("file::a_damaged_file_is_replaced_and_the_fixed_text_shows") {
        return;
    }
    begins_anew(
        after(|folder| fs::write(folder.file("alerts.db"), "no database").unwrap()),
        "garbage",
    );
    begins_anew(
        after(|folder| fs::write(folder.file("alerts.db"), "").unwrap()),
        "nothing in it",
    );
    let broken_pages = |folder: &Folder| {
        let mut bytes = fs::read(folder.file("alerts.db")).unwrap();
        bytes[4096..].fill(0xAB);
        fs::write(folder.file("alerts.db"), bytes).unwrap();
    };
    begins_anew(after(broken_pages), "broken pages");
    for change in [
        "DROP TABLE made_by",
        "DELETE FROM made_by",
        "DROP TABLE tickets",
        "DROP TABLE phone_key_order",
        "DROP TABLE seal_key_taken",
        "DROP TABLE sender_secrets",
        "DROP TABLE phone_keys",
        "DROP TABLE computers",
        "DROP TABLE faces",
        "ALTER TABLE computers DROP COLUMN pairing",
        "UPDATE computers SET machine = CAST(x'FF' AS TEXT)",
        "UPDATE cortexkit_schema_version SET version = 9 WHERE version = 1",
    ] {
        begins_anew(after(|folder| sql(folder, change)), change);
    }
}

#[test]
fn a_file_of_somebody_else_or_of_a_newer_version_is_replaced() {
    if runs_faster("file::a_file_of_somebody_else_or_of_a_newer_version_is_replaced") {
        return;
    }
    for change in [
        "UPDATE cortexkit_owner SET module_id = 'other'",
        "UPDATE cortexkit_schema_version SET namespace = 'cache'",
        "INSERT INTO cortexkit_schema_version VALUES ('alerts', 9, 0)",
    ] {
        begins_anew(after(|folder| sql(folder, change)), change);
    }
}

#[test]
fn when_the_file_is_held_for_long_the_fixed_text_shows_without_a_ticket() {
    let mut phone = Phone::new();
    let sent = message("delivery", "a", &question("a", 5, "Which?"));
    let second = Alerts::new(phone.folder.path(), APP);
    let answer = second.alert(&sent, Some(&known_key()), &["b"], THEN);
    assert_eq!(second.done(answer.receipt), Ok(()));
    let show = shown(answer.action);
    assert_eq!(show.not_opened, Some(NotOpened::File(Error::InUse)));
    assert_eq!((&*show.text, show.ticket), ("A decision needs you", None));
    // The file itself was left alone.
    assert_eq!(shown(phone.get(&sent)).text, "Which?");
}

#[test]
fn an_old_process_that_is_just_ending_is_waited_for() {
    let phone = Phone::new();
    let next = Alerts::new(phone.folder.path(), APP);
    let sent = message("delivery", "a", &question("a", 5, "Which?"));
    let Phone { folder, alerts, .. } = phone;
    std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(200));
            drop(alerts);
        });
        let answer = next.alert(&sent, Some(&known_key()), &["b"], THEN);
        assert_eq!(shown(answer.action).text, "Which?");
    });
    drop(folder);
}

#[test]
fn the_phones_key_isnt_in_the_file_in_the_open() {
    let phone = Phone::new();
    let names = ["alerts.db", "alerts.db-wal"];
    let bytes = names
        .map(|name| fs::read(phone.folder.file(name)).unwrap_or_default())
        .concat();
    let has = |part: &[u8]| bytes.windows(part.len()).any(|other| other == part);
    assert!(has(WRAPPED) && has(&from_hex(FIRST.public)));
    assert!(!has(&PHONE_KEY) && !has(known_key().bytes()));
}
