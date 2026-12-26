//! Signing out: everything goes in one step.

use std::fs;
use std::path::Path;

use cortexkit_fed_client::CredentialStore as _;
use phone_store::{KeyState, VaultCard, sort};
use phone_views::{BellOrder, FilterValue, StoreAction};

use super::*;
use crate::child;
use crate::full::{NO_SPACE, at_every_write};

/// What the person reads at the next sign-in.
const NOTE: &str = "removed; 2 messages, 1 answer";

pub fn child(folder: &Path) {
    let done = open_at(folder).and_then(|store| store.sent.start_over(Some(NOTE)).map(drop));
    println!("\nover: {done:?}");
}

fn signed_in() -> Phone {
    let phone = Phone::new();
    let sent = phone.folder.open().sent;
    unlock(&sent);
    let card = VaultCard {
        computer: "studio".into(),
        id: "card-1".into(),
        round: 0,
    };
    sent.keep_vault_answer(&card, &"studio".into(), b"a signed yes")
        .unwrap();
    let store = phone.library(Arc::new(sent));
    store
        .publish_sign_in(token("ada", "seal"), pin("ada"))
        .unwrap();
    store.device_keys_or_new().unwrap();
    pair(&store, key(1), [1; 16]);
    intent(&store, &peer(1, "epoch"));
    store.keep_approval_key(&registration()).unwrap();
    store.see_notice("a notice", 1, "approval").unwrap();
    phone
}

/// Opens the folder and says whether the person is still signed in. Panics when only a part of it all is there.
fn is_signed_in(folder: &Folder) -> bool {
    let store = folder.open();
    // The person knows that they have signed out. Nobody needs to tell them.
    assert_eq!(store.put_aside, None);
    let membership = store.membership;
    let sent = Arc::new(store.sent);
    let had_a_key = sent.key_state() != KeyState::None;
    // The note comes in the same step.
    assert_eq!(store.signed_out.is_none(), had_a_key);
    unlock(&sent);
    let has_a_yes = !sent.vault_answers().unwrap().is_empty();
    let store = LibraryStore::new(sent, Arc::new(|| BEGINNING));
    let parts = [
        had_a_key,
        membership.signed_in,
        !membership.computers.is_empty(),
        store.account_pin().unwrap().is_some(),
        store.device_keys().unwrap().is_some(),
        store.deposit_key().unwrap().is_some(),
        has_a_yes,
        store.is_pinned(key(1)).unwrap(),
        store.has_unsettled(&key(1).fingerprint()).unwrap(),
        store.approval_key().unwrap().is_some(),
        !store.seen_notices().unwrap().is_empty(),
    ];
    assert!(parts == [parts[0]; 11], "{parts:?}");
    let names = folder.names("sent");
    let old = names
        .iter()
        .any(|name| name.contains("aside") || name.contains("next"));
    assert!(!old, "{names:?}");
    parts[0]
}

#[test]
fn signing_out_leaves_an_empty_store_with_a_new_name_and_no_old_file() {
    let phone = signed_in();
    let sent = phone.folder.open().sent;
    let before = sent.identity();
    let sent = sent.start_over(Some(NOTE)).unwrap();
    let after = sent.identity();
    assert_ne!(before.name, after.name);
    assert_ne!(before.epoch, after.epoch);
    drop(sent);
    assert!(!is_signed_in(&phone.folder));
    for name in phone.folder.names("") {
        let bytes = fs::read(phone.folder.file(&name)).unwrap();
        let its = key(1).to_hex();
        assert!(
            !bytes.windows(64).any(|part| part == its.as_bytes()),
            "{name}"
        );
    }
}

/// How the bell lists what waits is how this person reads. Which Fonsos are pinned, and which are shown, is about the account.
#[test]
fn only_the_order_of_the_bell_stays() {
    let folder = Folder::new();
    let sent = folder.open().sent;
    let (settings, _) = sort(vec![
        StoreAction::BellOrder(BellOrder::NewestFirst),
        StoreAction::Dock {
            order: vec!["ada".into()],
            chosen: Some("ada".into()),
        },
        StoreAction::DockFilter([FilterValue::Workspace("ws-1".into())].into()),
    ]);
    sent.write_settings(&settings).unwrap();
    sent.keep_phone_name("Ada's phone").unwrap();
    drop(sent.start_over(Some(NOTE)).unwrap());
    let store = folder.open();
    assert_eq!(store.saved.bell_order, BellOrder::NewestFirst);
    assert_eq!(store.saved.dock, []);
    assert_eq!(store.saved.chosen, None);
    assert_eq!(store.saved.filter, [].into());
    assert_eq!(store.sent.phone_name().unwrap(), None);
}

/// A file that was put aside before, because it was damaged, isn't the one that goes.
#[test]
fn signing_out_leaves_files_alone_that_were_put_aside_before() {
    let folder = Folder::new();
    fs::write(folder.file("sent.db"), "no database").unwrap();
    let sent = folder.open().sent.start_over(None).unwrap();
    drop(sent);
    assert_eq!(folder.names("sent-aside"), ["sent-aside-1.db"]);
    assert_eq!(folder.open().put_aside, None);
}

#[test]
fn the_note_stands_until_the_person_has_read_it() {
    let folder = signed_in().folder;
    drop(folder.open().sent.start_over(Some(NOTE)).unwrap());
    for _ in 0..2 {
        assert_eq!(folder.open().signed_out.as_deref(), Some(NOTE));
    }
    folder.open().sent.forget_signed_out().unwrap();
    assert_eq!(folder.open().signed_out, None);
    // Signing out once more without one leaves none.
    drop(folder.open().sent.start_over(Some(NOTE)).unwrap());
    drop(folder.open().sent.start_over(None).unwrap());
    assert_eq!(folder.open().signed_out, None);
}

#[test]
fn the_end_of_the_app_while_signing_out_leaves_all_or_nothing() {
    let own = "library::starting_over::the_end_of_the_app_while_signing_out_leaves_all_or_nothing";
    if child::runs_faster(own) {
        return;
    }
    const THE_END: i32 = 0;
    let (signed_in, signed_out) = (AtomicU64::new(0), AtomicU64::new(0));
    at_every_write(
        "start over",
        &self::signed_in().folder,
        THE_END,
        "",
        |folder, _| {
            let count = if is_signed_in(folder) {
                &signed_in
            } else {
                &signed_out
            };
            count.fetch_add(1, Ordering::Relaxed);
        },
    );
    // Both have happened, or this has looked at only one side.
    assert!(signed_in.into_inner() > 0 && signed_out.into_inner() > 0);
}

#[test]
fn on_a_full_phone_signing_out_works_or_says_that_it_did_not() {
    let own = "library::starting_over::on_a_full_phone_signing_out_works_or_says_that_it_did_not";
    if child::runs_faster(own) {
        return;
    }
    at_every_write(
        "start over",
        &signed_in().folder,
        NO_SPACE,
        "",
        |folder, said| {
            let done = said == ["over: Ok(())"];
            assert!(done || said == ["over: Err(Full)"], "{said:?}");
            let still_in = is_signed_in(folder);
            // When the last step has failed, the next opening finishes it.
            assert!(!(done && still_in), "{said:?}");
        },
    );
}

/// Nobody has decided to sign out, so nothing is deleted. But nothing of the old account is in the way of the next one either.
#[test]
fn an_account_that_cant_be_opened_is_put_aside_and_kept() {
    for table in ["account", "device_key"] {
        let phone = signed_in();
        assert!(phone.start().account_opens().unwrap());
        let query = format!("UPDATE {table} SET content = zeroblob(80)");
        phone.folder.sqlite("sent.db").execute(&query, []).unwrap();
        let sent = phone.folder.open().sent;
        unlock(&sent);
        let sent = Arc::new(sent);
        let store = LibraryStore::new(sent.clone(), Arc::new(|| BEGINNING));
        assert!(!store.account_opens().unwrap(), "{table}");
        // The phone's keys can still be opened with the same seal, so the storage is probably whole and the app has made the mistake.
        let seals = store.seals().unwrap();
        assert_eq!((seals.whole, seals.broken), (1, 1));
        drop(store);
        let sent = Arc::into_inner(sent).unwrap();
        let (sent, aside) = sent.put_aside_without_account().unwrap();
        assert_eq!(aside.reason, phone_store::Reason::AccountUnreadable);
        drop(sent);
        let again = phone.folder.open();
        assert_eq!(again.put_aside, Some(aside.clone()));
        assert_eq!(again.membership, phone_store::Membership::default());
        assert!(aside.path.exists());
    }
}
