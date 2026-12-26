//! The phone's keys for alerts.

use cortexkit_fed_client::enrollment::PushSealProvider as _;
use phone_store::Error;

use super::*;

fn stage(store: &LibraryStore) -> String {
    store.stage().unwrap().to_hex()
}

fn is_there(store: &LibraryStore, public: &str) -> bool {
    let found = store.find_staged(public).unwrap();
    // Its secret half makes the same public one.
    assert!(found.is_none_or(|found| found.to_hex() == public));
    found.is_some()
}

#[test]
fn a_new_key_takes_the_place_of_the_active_one_which_still_opens_alerts() {
    let phone = Phone::new();
    let store = phone.start();
    assert_eq!(store.active().unwrap(), None);
    let first = stage(&store);
    assert_eq!(store.active().unwrap(), None);
    store.demote_active().unwrap();
    store.activate(&first).unwrap();
    store.prune(&first, None, &[]).unwrap();
    drop(store);

    let store = phone.start();
    assert_eq!(store.active().unwrap().unwrap().to_hex(), first);
    let second = stage(&store);
    // The app may end behind each step, and then the library does all of them again.
    for _ in 0..2 {
        assert!(is_there(&store, &second));
        store.demote_active().unwrap();
        store.activate(&second).unwrap();
        store.prune(&second, Some(&first), &[]).unwrap();
        assert_eq!(store.active().unwrap().unwrap().to_hex(), second);
    }
    assert!(is_there(&store, &first), "an alert is still on its way");
    let third = stage(&store);
    store.activate(&third).unwrap();
    store.prune(&third, Some(&second), &[]).unwrap();
    // The library lets the first one go. But a computer that hasn't met the phone since may still seal with it.
    assert!(is_there(&store, &first) && is_there(&store, &second));
    let names = store.alert_key_names().unwrap();
    assert_eq!((names.len(), &names[0]), (3, &third));
    // `alerts.db` says when nobody does any more. The one in the account's list stays, whoever says what.
    store
        .forget_alert_keys(&[first.clone(), third.clone()])
        .unwrap();
    assert!(!is_there(&store, &first) && is_there(&store, &second));
    assert_eq!(store.active().unwrap().unwrap().to_hex(), third);
}

#[test]
fn a_key_that_may_have_reached_the_service_is_never_thrown_away() {
    let store = Phone::new().start();
    let [abandoned, uncertain, active] = [(); 3].map(|()| stage(&store));
    store.activate(&active).unwrap();
    store
        .prune_abandoned(std::slice::from_ref(&uncertain))
        .unwrap();
    assert!(!is_there(&store, &abandoned));
    assert!(is_there(&store, &uncertain) && is_there(&store, &active));
    let new = stage(&store);
    store.activate(&new).unwrap();
    store
        .prune(&new, Some(&active), std::slice::from_ref(&uncertain))
        .unwrap();
    assert!([&uncertain, &active, &new].map(|key| is_there(&store, key)) == [true; 3]);
    // Only a staged one can be discarded.
    for key in [&uncertain, &active, &new] {
        store.discard_staged(key).unwrap();
    }
    assert!(!is_there(&store, &uncertain));
    assert!(is_there(&store, &active) && is_there(&store, &new));
}

#[test]
fn a_key_that_isnt_there_is_never_active() {
    let store = Phone::new().start();
    let active = stage(&store);
    store.activate(&active).unwrap();
    assert!(store.activate(&key(1).to_hex()).is_err());
    assert_eq!(store.active().unwrap().unwrap().to_hex(), active);
}

/// Without the key of the file nothing is made that nobody could open, and nobody hears that a key doesn't exist.
#[test]
fn while_the_file_is_locked_nothing_is_said_about_a_secret() {
    let phone = Phone::new();
    let public = stage(&phone.start());
    let store = phone.library(Arc::new(phone.folder.open().sent));
    let locked = |error| inner(error) == Some(Error::Locked);
    assert!(locked(store.stage().unwrap_err()));
    assert!(locked(store.find_staged(&public).unwrap_err()));
}
