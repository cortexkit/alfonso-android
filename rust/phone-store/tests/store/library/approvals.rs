//! The registration of the approval key, and the notices that this phone has seen.

use phone_store::{SeenNotice, TapKey};

use super::*;

/// What is remembered: the id, the version and the time.
fn seen(store: &LibraryStore) -> Vec<(String, u64, i64)> {
    let notices = store.seen_notices().unwrap().into_iter();
    notices
        .map(|its| (its.notice_id, its.version, its.at))
        .collect()
}

#[test]
fn a_registration_stays_until_it_is_forgotten() {
    let phone = Phone::new();
    let store = phone.start();
    assert_eq!(store.approval_key(), Ok(None));
    store.keep_approval_key(&registration()).unwrap();
    drop(store);
    let store = phone.start();
    assert_eq!(store.approval_key(), Ok(Some(registration())));
    let newer = PhoneRegistration {
        approval_generation: "2".to_owned(),
        ..registration()
    };
    store.keep_approval_key(&newer).unwrap();
    assert_eq!(store.approval_key(), Ok(Some(newer)));
    store.see_notice("a", 1, "approval").unwrap();
    store.forget_approval_key().unwrap();
    assert_eq!(store.approval_key(), Ok(None));
    // The marks are about something else.
    assert_eq!(seen(&store).len(), 1);
}

fn tap_key(number: u8) -> TapKey {
    TapKey {
        public: vec![number; 65],
        chain: vec![vec![number; 700], vec![2; 600]],
        statement: b"what was signed".to_vec(),
        signature: vec![number; 70],
        own_signature: vec![number; 71],
    }
}

/// The line is there before the key, so that nothing is left in Android when the app ends in between.
#[test]
fn a_second_key_stays_until_it_is_forgotten() {
    let phone = Phone::new();
    let store = phone.start();
    assert_eq!(
        (store.tap_key(), store.has_a_tap_key()),
        (Ok(None), Ok(false))
    );
    store.may_have_a_tap_key().unwrap();
    drop(store);
    let store = phone.start();
    assert_eq!(
        (store.tap_key(), store.has_a_tap_key()),
        (Ok(Some(None)), Ok(true))
    );
    store.keep_tap_key(&tap_key(1)).unwrap();
    drop(store);
    let store = phone.start();
    assert_eq!(store.tap_key(), Ok(Some(Some(tap_key(1)))));
    // Android makes another one, and what was signed for the last is worth nothing.
    store.may_have_a_tap_key().unwrap();
    assert_eq!(store.tap_key(), Ok(Some(None)));
    store.keep_tap_key(&tap_key(2)).unwrap();
    assert!(!format!("{:?}", store.tap_key()).contains('2'));
    store.forget_tap_key().unwrap();
    assert_eq!(
        (store.tap_key(), store.has_a_tap_key()),
        (Ok(None), Ok(false))
    );
}

/// It lies sealed in the file, and a broken seal costs one more finger and nothing else.
#[test]
fn a_second_key_with_a_broken_seal_counts_as_not_introduced() {
    let phone = Phone::new();
    let store = phone.start();
    store.keep_tap_key(&tap_key(1)).unwrap();
    let sql = "UPDATE tap_key SET content = (SELECT key_proof FROM identity)";
    phone.folder.sqlite("sent.db").execute_batch(sql).unwrap();
    assert_eq!(store.tap_key(), Ok(Some(None)));
    store.keep_tap_key(&tap_key(2)).unwrap();
    assert_eq!(store.tap_key(), Ok(Some(Some(tap_key(2)))));
    drop(store);
    // Before Android has opened the key for the secrets, it's known only that there may be one.
    let locked = phone.library(Arc::new(phone.folder.open().sent));
    assert!(locked.tap_key().is_err());
    assert_eq!(locked.has_a_tap_key(), Ok(true));
}

#[test]
fn of_each_notice_the_highest_version_is_remembered() {
    let phone = Phone::new();
    let store = phone.start();
    for (id, version) in [("a", 2), ("b", 1), ("a", 1), ("a", 10), ("a", 9)] {
        phone.wait(1);
        store.see_notice(id, version, "removal").unwrap();
    }
    drop(store);
    let store = phone.start();
    let expected = [("a", 10, BEGINNING + 4), ("b", 1, BEGINNING + 2)];
    assert_eq!(
        store.seen_notices(),
        Ok(expected
            .map(|(id, version, at)| SeenNotice {
                notice_id: id.to_owned(),
                version,
                kind: "removal".to_owned(),
                at,
            })
            .to_vec())
    );
}

/// The account may send a notice again and again when its receipts are lost.
#[test]
fn a_notice_that_is_known_costs_no_write() {
    let phone = Phone::new();
    let store = phone.start();
    store.see_notice("a", 2, "approval").unwrap();
    let log = || std::fs::read(phone.folder.file("sent.db-wal")).unwrap();
    let before = log();
    store.see_notice("a", 2, "approval").unwrap();
    store.see_notice("a", 1, "approval").unwrap();
    store.tidy().unwrap();
    assert!(log() == before);
}

#[test]
fn a_notice_is_forgotten_after_30_days_also_without_the_key() {
    let phone = Phone::new();
    let store = phone.start();
    store.see_notice("old", 1, "approval").unwrap();
    phone.wait(DAY);
    store.see_notice("newer", 1, "approval").unwrap();
    phone.wait(29 * DAY - 1);
    store.tidy().unwrap();
    assert_eq!(seen(&store).len(), 2);
    phone.wait(1);
    // It counts as gone at once, whenever the file is tidied.
    assert_eq!(seen(&store), [("newer".to_owned(), 1, BEGINNING + DAY)]);
    let lines = || -> i64 {
        (phone.folder.sqlite("sent.db"))
            .query_row("SELECT count(*) FROM seen_notices", [], |row| row.get(0))
            .unwrap()
    };
    assert_eq!(lines(), 2);
    drop(store);
    let locked = phone.library(Arc::new(phone.folder.open().sent));
    locked.tidy().unwrap();
    assert_eq!(lines(), 1);
}

#[test]
fn a_notice_from_the_future_counts_from_now_on() {
    let phone = Phone::new();
    let store = phone.start();
    store.see_notice("a", 1, "approval").unwrap();
    phone.jump(-365 * DAY);
    store.tidy().unwrap();
    assert_eq!(seen(&store), [("a".to_owned(), 1, phone.now())]);
}

/// Neither may keep the person from anything for good.
#[test]
fn a_broken_seal_counts_as_none_and_the_next_one_takes_its_place() {
    let phone = Phone::new();
    let store = phone.start();
    store.keep_approval_key(&registration()).unwrap();
    store.see_notice("a", 1, "approval").unwrap();
    store.see_notice("b", 1, "approval").unwrap();
    let sql = "UPDATE approval_key SET content = (SELECT key_proof FROM identity);
               UPDATE seen_notices SET content = (SELECT content FROM seen_notices WHERE number = 2)";
    phone.folder.sqlite("sent.db").execute_batch(sql).unwrap();
    assert_eq!(store.approval_key(), Ok(None));
    // A line that was moved to another place isn't opened there.
    assert_eq!(seen(&store), [("b".to_owned(), 1, BEGINNING)]);
    store.keep_approval_key(&registration()).unwrap();
    store.see_notice("a", 1, "approval").unwrap();
    assert_eq!(store.approval_key(), Ok(Some(registration())));
    assert_eq!(seen(&store).len(), 2);
}

#[test]
fn all_devices_of_one_account_are_listed() {
    let phone = Phone::new();
    let store = phone.start();
    assert_eq!(store.listed_devices(ACCOUNT), Ok(vec![]));
    let rows = [row(key(1), "studio"), row(key(2), "this phone")];
    store
        .apply_unverified(ACCOUNT, &list(rows.to_vec()))
        .unwrap();
    store
        .apply_unverified("another", &list(vec![row(key(3), "loft")]))
        .unwrap();
    assert_eq!(store.listed_devices(ACCOUNT), Ok(rows.to_vec()));
}
