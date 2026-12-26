//! The account, a sign-in under way, and the phone's own keys.

use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};

use cortexkit_fed_client::enrollment::{EnrollmentStore as _, PairJoinResult, PairJoinState};
use cortexkit_fed_client::{ClientStore as _, CredentialStore as _};
use phone_store::Error;

use super::*;

/// Opens the store and leaves the key locked, as in the first seconds after a start of the phone.
fn locked(phone: &Phone) -> (Arc<Sent>, LibraryStore) {
    let sent = Arc::new(phone.folder.open().sent);
    (sent.clone(), phone.library(sent))
}

/// Another request that waited already can bring the phone into another account than the last sign-in was for.
#[test]
fn the_address_counts_only_for_the_account_that_it_was_typed_for() {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    unlock(&sent);
    let store = phone.library(sent.clone());
    let address = || store.account_address().unwrap();
    let signs_in = |account: &str| {
        store
            .publish_sign_in(token(account, "seal"), pin("p"))
            .unwrap();
    };
    let keeps = |account: &str, address| store.keep_account_address(account, address).unwrap();
    keeps("ada", Some("ada@example.test"));
    assert_eq!(address(), None, "the phone hasn't joined yet");
    signs_in("ada");
    assert_eq!(address().as_deref(), Some("ada@example.test"));
    keeps("bo", Some("bo@example.test"));
    assert_eq!(address(), None);
    signs_in("bo");
    assert_eq!(address().as_deref(), Some("bo@example.test"));
    sent.shorten().unwrap();
    let file = std::fs::read(phone.folder.file("sent.db")).unwrap();
    let holds = |word: &[u8]| file.windows(word.len()).any(|part| part == word);
    assert!(
        holds(b"account_address") && !holds(b"example.test"),
        "it's sealed"
    );

    // Without a mail nothing may be left of an earlier address.
    keeps("bo", None);
    assert_eq!(address(), None);
    keeps("bo", Some("bo@example.test"));
    drop(store);
    let sent = Arc::into_inner(sent).unwrap();
    let new = Arc::new(sent.start_over(None).unwrap());
    unlock(&new);
    assert_eq!(phone.library(new).account_address(), Ok(None));
}

#[test]
fn a_renewal_that_could_not_be_saved_is_saved_later_with_exactly_that_token() {
    let phone = Phone::new();
    let [old, new, newer] = ["old", "new", "newer"].map(|seal| token("ada", seal));
    phone
        .start()
        .publish_sign_in(old.clone(), pin("p"))
        .unwrap();

    // The locked key stands for any reason why nothing can be saved.
    let (sent, store) = locked(&phone);
    assert_eq!(
        inner(store.renew(&old, new.clone()).unwrap_err()),
        Some(Error::Locked)
    );
    assert!(store.persist_renewal().is_err());
    // A late answer to some other renewal doesn't push it out.
    assert!(store.renew("another", newer.clone()).is_err());
    unlock(&sent);
    assert_eq!(store.renewal_token().unwrap(), old);
    store.persist_renewal().unwrap();
    assert_eq!(store.renewal_token().unwrap(), new);
    assert_eq!(store.account_pin().unwrap(), Some(("ada".into(), pin("p"))));
    drop((sent, store));
    assert_eq!(phone.start().renewal_token().unwrap(), new);
}

#[test]
fn a_token_that_was_never_saved_can_be_renewed_again() {
    let phone = Phone::new();
    let [old, new, newer] = ["old", "new", "newer"].map(|seal| token("ada", seal));
    phone
        .start()
        .publish_sign_in(old.clone(), pin("p"))
        .unwrap();
    let (sent, store) = locked(&phone);
    store.renew(&old, new.clone()).unwrap_err();
    unlock(&sent);
    assert!(store.renew(&new, newer.clone()).unwrap());
    store.persist_renewal().unwrap();
    assert_eq!(store.renewal_token().unwrap(), newer);
}

#[test]
fn a_newer_sign_in_wins_over_a_renewal_that_could_not_be_saved() {
    let phone = Phone::new();
    let old = token("ada", "old");
    phone
        .start()
        .publish_sign_in(old.clone(), pin("p"))
        .unwrap();
    let (sent, store) = locked(&phone);
    store.renew(&old, token("ada", "new")).unwrap_err();
    assert!(store.publish_sign_in(token("bo", "bo"), pin("q")).is_err());
    unlock(&sent);
    // The failed sign-in has changed nothing, and the renewal is still there.
    store.publish_sign_in(token("bo", "bo"), pin("q")).unwrap();
    // Even if the same old token came back, the renewal is forgotten.
    store.publish_sign_in(old.clone(), pin("p")).unwrap();
    store.persist_renewal().unwrap();
    assert_eq!(store.renewal_token().unwrap(), old);
}

#[test]
fn no_thread_ever_sees_half_a_sign_in() {
    let phone = Phone::new();
    let store = phone.start();
    let sign_in = |round: usize| {
        let name = ["ada", "bo"][round % 2];
        store
            .publish_sign_in(token(name, "seal"), pin(name))
            .unwrap();
    };
    sign_in(0);
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| {
                while !done.load(Ordering::Relaxed) {
                    let (account, pin) = store.account_pin().unwrap().unwrap();
                    assert_eq!(account, pin.key_id);
                }
            });
        }
        scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                let old = store.renewal_token().unwrap();
                store.renew(&old, old.clone()).unwrap();
            }
        });
        for round in 0..200 {
            sign_in(round);
        }
        done.store(true, Ordering::Relaxed);
    });
}

#[test]
fn a_sign_in_that_waits_stops_the_renewal() {
    let phone = Phone::new();
    let store = phone.start();
    assert!(!store.renewal_blocked().unwrap());
    store.write_pending(b"waits").unwrap();
    drop(store);
    // It can be said without the key, too.
    let (sent, store) = locked(&phone);
    assert!(store.renewal_blocked().unwrap());
    unlock(&sent);
    store.write_transition(b"interrupted").unwrap();
    store.delete_pending().unwrap();
    store.delete_pending().unwrap();
    assert!(!store.renewal_blocked().unwrap());
    assert_eq!(store.read_transition().unwrap().unwrap(), b"interrupted");
    store.delete_transition().unwrap();
    assert_eq!(store.read_transition().unwrap(), None);
}

#[test]
fn a_submission_counts_until_it_is_cleared() {
    let phone = Phone::new();
    let store = phone.start();
    let mark = |key: &str, challenge: &str| {
        store
            .mark_challenged_enrollment_submission(key, challenge)
            .unwrap()
    };
    assert!(!mark("aa", "first"));
    assert!(!mark("bb", "second"));
    assert!(mark("cc", "first"));
    assert!(mark("aa", "first"));
    store.clear_enrollment_submission("aa").unwrap();
    store.clear_enrollment_submission("cc").unwrap();
    assert!(!mark("aa", "first"));
    // Nobody knows which question this one has answered, so it may have been any.
    store.mark_enrollment_submission("dd").unwrap();
    assert!(mark("ee", "third"));
    drop(store);
    let keys = phone.start().uncertain_enrollment_keys().unwrap();
    assert_eq!(keys, ["aa", "bb", "dd", "ee"]);
}

#[test]
fn the_result_of_a_join_comes_back() {
    let phone = Phone::new();
    let store = phone.start();
    assert_eq!(store.read_pair_join_result().unwrap(), None);
    let result = PairJoinResult {
        enrollment_id: "e".into(),
        account: "ada".into(),
        state: PairJoinState::Ended,
        reason: Some("cancelled".into()),
    };
    store.write_pair_join_result(&result).unwrap();
    drop(store);
    assert_eq!(phone.start().read_pair_join_result().unwrap(), Some(result));
}

#[test]
fn the_phones_keys_are_made_once_and_sort_below_every_computers() {
    let phone = Phone::new();
    let store = phone.start();
    assert!(store.device_keys().unwrap().is_none());
    assert!(store.deposit_key().unwrap().is_none());
    assert!(store.deposit_secret().unwrap().is_none());
    // Several threads want them at once, and all get the same.
    let made: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..4)
            .map(|_| scope.spawn(|| store.device_keys_or_new().unwrap().public()))
            .collect();
        threads.into_iter().map(|it| it.join().unwrap()).collect()
    });
    assert_eq!(made, [made[0]; 4]);
    assert_eq!(made[0].as_bytes()[0], 0);
    let secret = store
        .device_keys()
        .unwrap()
        .unwrap()
        .secret_bytes()
        .unwrap();
    let deposits = store.deposit_key().unwrap().unwrap().public();
    // The private half is the one that belongs to it.
    let private = store.deposit_secret().unwrap().unwrap();
    let digits: String = private.iter().map(|byte| format!("{byte:02x}")).collect();
    let file = format!(r#"{{"private_key_hex":"{digits}"}}"#);
    let pair = fed_core::identity::PushSealKeypair::from_secret_bytes(file.as_bytes()).unwrap();
    assert_eq!(pair.public(), deposits);
    drop(store);
    let store = phone.start();
    let kept = store.device_keys_or_new().unwrap();
    assert_eq!(store.deposit_key().unwrap().unwrap().public(), deposits);
    assert_eq!(kept.secret_bytes().unwrap(), secret);
    assert!(kept.has_cloud_signing_key());
}

#[test]
fn a_begun_sign_in_is_there_until_its_time_is_over() {
    let phone = Phone::new();
    let store = phone.start();
    let read = |store: &LibraryStore| store.sign_in_begun().unwrap().map(|kept| kept.to_vec());
    assert_eq!(read(&store), None);
    store.keep_sign_in_begun(b"first", phone.now() + 1).unwrap();
    store
        .keep_sign_in_begun(b"second", phone.now() + HOUR)
        .unwrap();
    drop(store);
    let store = phone.start();
    phone.wait(HOUR - 1);
    store.tidy().unwrap();
    assert_eq!(read(&store), Some(b"second".to_vec()));
    phone.wait(1);
    assert_eq!(read(&store), None);
    let lines = || -> i64 {
        let query = "SELECT count(*) FROM sign_in_begun";
        (phone.folder.sqlite("sent.db"))
            .query_row(query, [], |row| row.get(0))
            .unwrap()
    };
    assert_eq!(lines(), 1);
    store.tidy().unwrap();
    assert_eq!(lines(), 0);
    store
        .keep_sign_in_begun(b"third", phone.now() + HOUR)
        .unwrap();
    store.forget_sign_in_begun().unwrap();
    assert_eq!(read(&store), None);
    // It has nothing to do with what the library keeps.
    assert_eq!(store.read_pending().unwrap(), None);
}

fn with_all_secrets(store: &LibraryStore) {
    store
        .publish_sign_in(token("ada", "seal"), pin("p"))
        .unwrap();
    store.write_pending(b"Pudding waits").unwrap();
    store.write_transition(b"Pudding is interrupted").unwrap();
    store
        .keep_sign_in_begun(b"Pudding has a code", BEGINNING + DAY)
        .unwrap();
    store.keep_approval_key(&registration()).unwrap();
    store.see_notice("Pudding", 1, "approval").unwrap();
    store.device_keys_or_new().unwrap();
}

/// While the key isn't there, "I can't say" must not sound like "nobody is signed in". And without the right key nothing
/// new is made in the place of what is there.
#[test]
fn without_the_key_nothing_is_taken_for_missing() {
    let phone = Phone::new();
    with_all_secrets(&phone.start());
    let (sent, store) = locked(&phone);
    let locked = Some(Error::Locked);
    assert_eq!(inner(store.renewal_token().unwrap_err()), locked);
    assert_eq!(inner(store.account_pin().unwrap_err()), locked);
    assert_eq!(inner(store.read_pending().unwrap_err()), locked);
    assert_eq!(inner(store.read_transition().unwrap_err()), locked);
    assert_eq!(inner(store.read_pair_join_result().unwrap_err()), locked);
    assert_eq!(store.sign_in_begun().err(), locked);
    assert_eq!(store.approval_key().err(), locked);
    assert_eq!(store.seen_notices().err(), locked);
    assert_eq!(store.see_notice("a", 1, "approval").err(), locked);
    assert_eq!(store.device_keys().err(), locked);
    assert_eq!(store.deposit_key().err(), locked);
    assert_eq!(store.device_keys_or_new().err(), locked);
    // The pairings and the send log are no secrets. They must work, or a change could run twice.
    assert!(!store.is_pinned(key(1)).unwrap());
    intent(&store, &peer(1, "epoch"));
    unlock(&sent);
    assert!(store.device_keys().unwrap().is_some());
    assert!(store.account_pin().unwrap().is_some());
}

/// The seal of one line is put in another's place, and the key can't open it there. That stays so forever.
#[test]
fn a_broken_seal_hides_nothing_and_keeps_nobody_from_signing_in_again() {
    let phone = Phone::new();
    with_all_secrets(&phone.start());
    let sql = "UPDATE enrollment SET content = (SELECT content FROM account);
               UPDATE device_key SET content = (SELECT content FROM account);
               UPDATE sign_in_begun SET content = (SELECT content FROM account);
               UPDATE account SET content = (SELECT key_proof FROM identity)";
    phone.folder.sqlite("sent.db").execute_batch(sql).unwrap();
    let store = phone.start();
    let broken = Some(Error::SealBroken);
    assert_eq!(inner(store.renewal_token().unwrap_err()), broken);
    assert_eq!(inner(store.read_pending().unwrap_err()), broken);
    assert_eq!(inner(store.read_transition().unwrap_err()), broken);
    assert_eq!(store.sign_in_begun().err(), broken);
    assert_eq!(store.device_keys().err(), broken);
    assert_eq!(store.device_keys_or_new().err(), broken);
    // The library asks this before each sign-in. An error would keep the person out for good.
    assert_eq!(store.account_pin().unwrap(), None);
    store
        .publish_sign_in(token("ada", "again"), pin("p"))
        .unwrap();
    assert_eq!(store.renewal_token().unwrap(), token("ada", "again"));
    store.delete_pending().unwrap();
    assert_eq!(store.read_pending().unwrap(), None);
}

#[test]
fn no_secret_of_the_library_is_in_the_clear_in_any_file() {
    let phone = Phone::new();
    let (sent, store) = locked(&phone);
    unlock(&sent);
    for seal in ["one", "two"] {
        with_all_secrets(&store);
        let old = store.renewal_token().unwrap();
        assert!(store.renew(&old, token("ada", seal)).unwrap());
        assert!(store.sign_in_begun().unwrap().is_some());
    }
    store.pin_peer(key(1)).unwrap();
    let keys = store
        .device_keys()
        .unwrap()
        .unwrap()
        .secret_bytes()
        .unwrap();
    let account = token("ada", "x");
    let secrets: [&[u8]; 4] = [
        // The first part of all these tokens.
        account.split('.').next().unwrap().as_bytes(),
        b"Pudding",
        &keys[1..33],
        &keys[33..],
    ];
    let contains = |bytes: &[u8], what: &[u8]| bytes.windows(what.len()).any(|part| part == what);
    let public = key(1).to_hex();
    for beginning in ["sent.db-wal", "sent.db"] {
        let mut found_the_public_key = false;
        for name in phone.folder.names("") {
            let bytes = fs::read(phone.folder.file(&name)).unwrap();
            for secret in secrets {
                assert!(!contains(&bytes, secret), "a secret is in {name}");
            }
            found_the_public_key |= name == beginning && contains(&bytes, public.as_bytes());
        }
        assert!(found_the_public_key, "the search has to find what is there");
        sent.shorten().unwrap();
    }
    assert!(!format!("{store:?}").contains("Pudding"));
}
