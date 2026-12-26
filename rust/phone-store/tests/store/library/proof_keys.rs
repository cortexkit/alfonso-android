//! The list of the keys that Android holds.

use cortexkit_fed_client::proof::PairingProofOutcome::{Accepted, NotUsed, Refused, Unknown};
use phone_store::Standing::{Kept, Offered, ToDelete};
use phone_store::{ProofKey, Standing};

use super::*;

fn standings(store: &LibraryStore) -> Vec<Standing> {
    let keys = store.proof_keys().unwrap();
    keys.into_iter().map(|key| key.standing).collect()
}

/// Offers a key for the pairing with this number.
fn offer(store: &LibraryStore, computer: i64, pairing: i64) -> String {
    let made = store.offer_proof_key(key(computer), &challenge(pairing));
    made.unwrap()
}

fn settle(store: &LibraryStore, pairing: i64, outcome: PairingProofOutcome) -> bool {
    let settled = store.settle_proof_key(&challenge(pairing), outcome);
    settled.unwrap()
}

#[test]
fn a_key_that_is_accepted_takes_the_place_of_the_older_ones() {
    let phone = Phone::new();
    let store = phone.start();
    assert_eq!(store.proof_key(key(1)).unwrap(), None);
    let first = offer(&store, 1, 1);
    // The app may end right here, before Android has made the key.
    assert_eq!(standings(&store), [Offered]);
    assert!(!settle(&store, 1, Accepted), "there's nothing to delete");
    let other = offer(&store, 2, 2);
    settle(&store, 2, Accepted);

    offer(&store, 1, 3);
    assert!(!settle(&store, 3, Unknown));
    // The computer may have taken the second one. Until that is known, the kept one signs.
    assert_eq!(store.proof_key(key(1)).unwrap(), Some(first));
    let third = offer(&store, 1, 4);
    offer(&store, 1, 5);
    assert!(settle(&store, 4, Accepted));
    assert_eq!(standings(&store), [ToDelete, Kept, ToDelete, Kept, Offered]);
    assert_eq!(store.proof_key(key(1)).unwrap(), Some(third.clone()));
    assert!(settle(&store, 5, Refused));
    drop(store);

    let store = phone.start();
    assert_eq!(
        standings(&store),
        [ToDelete, Kept, ToDelete, Kept, ToDelete]
    );
    for ProofKey { name, .. } in store.proof_keys().unwrap() {
        // Also said of keys that aren't to be deleted, by mistake. They stay.
        store.proof_key_is_deleted(&name).unwrap();
    }
    let left = store.proof_keys().unwrap();
    let names: Vec<_> = left.iter().map(|key| &key.name).collect();
    assert_eq!(names, [&other, &third]);
}

/// The end of a pairing can come when the next one with the same computer is long over. It never touches the key of that one.
#[test]
fn ends_that_come_late_and_in_any_order_find_their_own_key() {
    use PairingProofOutcome::{Accepted as Yes, NotUsed as No};
    // Of the two pairings, the end of which comes first, and what both ends are.
    for (first, ends, expected) in [
        (1, [No, Yes], [ToDelete, Kept]),
        (2, [No, Yes], [ToDelete, Kept]),
        (1, [Yes, No], [Kept, ToDelete]),
        (2, [Yes, No], [Kept, ToDelete]),
        (1, [Yes, Yes], [ToDelete, Kept]),
        // The newer one has taken the place already.
        (2, [Yes, Yes], [ToDelete, Kept]),
    ] {
        let store = Phone::new().start();
        for pairing in [1, 2] {
            offer(&store, 1, pairing);
        }
        for pairing in [first, 3 - first] {
            settle(&store, pairing, ends[pairing as usize - 1]);
        }
        assert_eq!(standings(&store), expected, "{first} {ends:?}");
    }
}

#[test]
fn without_a_kept_key_the_newest_offered_one_signs() {
    let store = Phone::new().start();
    let [_, second, _] = [1, 2, 3].map(|pairing| offer(&store, 1, pairing));
    settle(&store, 2, Unknown);
    settle(&store, 3, NotUsed);
    assert_eq!(store.proof_key(key(1)).unwrap(), Some(second));
}

/// Android may have deleted it already.
#[test]
fn a_key_that_is_to_be_deleted_never_comes_back() {
    let store = Phone::new().start();
    offer(&store, 1, 1);
    settle(&store, 1, Accepted);
    offer(&store, 1, 2);
    settle(&store, 2, NotUsed);
    assert!(!settle(&store, 2, Accepted));
    assert_eq!(standings(&store), [Kept, ToDelete]);
}

#[test]
fn no_name_is_given_twice() {
    let phone = Phone::new();
    let store = phone.start();
    let mut names = vec![];
    for pairing in 1..=3 {
        let name = offer(&store, 1, pairing);
        settle(&store, pairing, Refused);
        store.proof_key_is_deleted(&name).unwrap();
        names.push(name);
    }
    assert_eq!(store.proof_keys().unwrap(), []);
    drop(store);
    // After signing out, Android still has the old keys, and the list of them is gone.
    let sent = phone.folder.open().sent.start_over(None).unwrap();
    let store = phone.library(Arc::new(sent));
    names.push(offer(&store, 1, 4));
    assert!(names.iter().all(|name| name.starts_with("release-")));
    let count = names.len();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), count);
    // A challenge of the old file says nothing about a key of the new one.
    assert!(!settle(&store, 1, Accepted));
    assert_eq!(standings(&store), [Offered]);
}
