//! The library's part on a phone without room: each change is there whole or was refused, and a new token isn't lost.

use std::io::Write as _;
use std::path::Path;

use cortexkit_fed_client::control::RegistryStore as _;
use cortexkit_fed_client::enrollment::{EnrollmentStore as _, PushSealProvider as _};
use cortexkit_fed_client::{ClientStore as _, CredentialStore as _, SendLogState, StoreError};
use phone_store::{Error, Standing, computer_key, sort};

use super::*;
use crate::child;
use crate::full::{NO_SPACE, at_every_write};

/// When the child deletes it, there's room again.
const TAKES_ROOM: &str = "takes-room";
/// Three computers that are paired before the child begins, each for another end.
const REMOVED: i64 = 1;
const UNPAIRED: i64 = 2;
const STAYS: i64 = 3;
const NEW: i64 = 4;

fn library(sent: Arc<Sent>) -> LibraryStore {
    LibraryStore::new(sent, Arc::new(|| BEGINNING))
}

fn plain<T>(result: Result<T, StoreError>) -> Result<T, Error> {
    result.map_err(|error| inner(error).expect("an error of the storage"))
}

pub fn child(folder: &Path) {
    let say = |what: &str, done: Result<(), Error>| {
        let line = format!("{what}: {done:?}\n");
        std::io::stdout().write_all(line.as_bytes()).unwrap();
    };
    println!();
    let sent = match open_at(folder) {
        Ok(store) => Arc::new(store.sent),
        Err(error) => return say("open", Err(error)),
    };
    unlock(&sent);
    let store = library(sent);
    match store.next_sequence() {
        Err(error) => say("number", plain(Err(error))),
        Ok(seq) => {
            let incarnation = store.local_identity().unwrap().incarnation;
            let effect = EffectRef { incarnation, seq };
            let to = peer(STAYS, "new epoch");
            let recorded = store.record_intent(&to, &effect, "room", "rename");
            let goes_out = recorded.is_ok();
            say("intent", plain(recorded));
            if goes_out {
                println!("sent {seq}: Ok(())");
                let kind = CallFrameKind::Response;
                let settled = store.settle_recorded(&effect, kind, b"done", false);
                say("answer", plain(settled).map(|_| ()));
            }
        }
    }
    let epoch = store.poison_epoch("a computer", "an epoch", "a reason");
    say("poison", plain(epoch));
    let rows = [NEW, STAYS].map(|computer| row(key(computer), "new"));
    say("list", store.apply_unverified(ACCOUNT, &list(rows.into())));
    say(
        "removal",
        store.apply_unverified(ACCOUNT, &removal(key(REMOVED), 1)),
    );
    say("unpair", store.unpair(key(UNPAIRED), &sort(vec![]).0));
    let receipt = store.pairing_record(key(NEW)).unwrap().unwrap();
    let PairingRecord::Matched(receipt) = receipt else {
        panic!("{receipt:?}");
    };
    let granted = store.commit_pairing_grant_with_machine_id(&receipt, Some(&[4; 16]));
    say("grant", plain(granted).map(|granted| assert!(granted)));
    let learned = store.learn_address(key(STAYS), "192.0.2.9:9444");
    say("address", learned.map(|_| ()));
    let offered = store.offer_proof_key(key(STAYS), &challenge(NEW));
    say("proof", offered.map(|_| ()));
    say("alert key", plain(store.stage()).map(|_| ()));
    let bo = store.publish_sign_in(token("bo", "old"), pin("bo"));
    say("sign-in", plain(bo));
    say("pending", plain(store.write_pending(b"new")));
    say("transition", plain(store.write_transition(b"new")));
    say("submission", plain(store.mark_enrollment_submission("new")));
    say("begun", store.keep_sign_in_begun(b"new", BEGINNING + 1));
    say("keys", store.device_keys_or_new().map(|_| ()));
    say("tidy", store.tidy());
    // The service has given a new token and takes the old one no more.
    let old = store.renewal_token().unwrap();
    let new = token(&account_of(&store), "new");
    say(
        "renew",
        plain(store.renew(&old, new)).map(|renewed| assert!(renewed)),
    );
    std::fs::remove_file(folder.join(TAKES_ROOM)).unwrap();
    say("persist", plain(store.persist_renewal()));
}

fn account_of(store: &LibraryStore) -> String {
    store.account_pin().unwrap().unwrap().0
}

fn prepared() -> Folder {
    let folder = Folder::new();
    std::fs::write(folder.file(TAKES_ROOM), "").unwrap();
    let sent = Arc::new(folder.open().sent);
    unlock(&sent);
    let store = library(sent.clone());
    let rows = [REMOVED, STAYS, NEW].map(|computer| row(key(computer), "old"));
    store.apply_unverified(ACCOUNT, &list(rows.into())).unwrap();
    for computer in [REMOVED, UNPAIRED, STAYS] {
        pair(&store, key(computer), [computer as u8; 16]);
        store
            .learn_address(key(computer), "192.0.2.1:9444")
            .unwrap();
        prove(&store, key(computer), computer);
        let ada = field(&format!("ada-{computer}"));
        sent.save_draft(&ada, &computer_key(key(computer)), &draft("words"))
            .unwrap();
    }
    reach_receipt(&store, key(NEW), SystemTime::now());
    store
        .publish_sign_in(token("ada", "old"), pin("ada"))
        .unwrap();
    // Two answers from long ago. The first one can go, and the second one loses its body.
    let long_ago = LibraryStore::new(sent, Arc::new(|| BEGINNING - DAY));
    for _ in 0..2 {
        let effect = intent(&long_ago, &peer(9, "epoch"));
        answer(&long_ago, &effect, b"old");
    }
    folder
}

fn check(folder: &Folder, said: &[String]) {
    let store = folder.open();
    assert_eq!(store.put_aside, None);
    let sent = Arc::new(store.sent);
    unlock(&sent);
    let store = library(sent.clone());
    let done = |what: &str| said.contains(&format!("{what}: Ok(())"));

    // Nothing goes out without its line, and no answer is lost that was taken.
    let went_out = (said.iter()).find_map(|line| line.strip_prefix("sent ")?.split(':').next());
    assert_eq!(went_out.is_some(), done("intent"));
    if let Some(seq) = went_out {
        let incarnation = store.local_identity().unwrap().incarnation;
        let seq = seq.parse().unwrap();
        let state = store
            .effect(&EffectRef { incarnation, seq })
            .unwrap()
            .unwrap()
            .state;
        assert_eq!(
            matches!(state, SendLogState::Recorded { .. }),
            done("answer")
        );
    }
    let open = store.has_unsettled(&key(STAYS).fingerprint()).unwrap();
    assert_eq!(open, done("intent") && !done("answer"));
    assert_eq!(
        store.is_epoch_poisoned("a computer", "an epoch").unwrap(),
        done("poison")
    );

    let name = |computer: i64| {
        let row = store.registry_row(ACCOUNT, key(computer)).unwrap();
        row.map(|row| row.name)
    };
    let expected = if done("list") { "new" } else { "old" };
    assert_eq!(name(NEW).as_deref(), Some(expected));
    assert_eq!(name(STAYS).as_deref(), Some(expected));
    assert_eq!(name(REMOVED).is_none(), done("list") || done("removal"));
    assert_eq!(store.is_tombstoned(key(REMOVED)).unwrap(), done("removal"));

    let computers = store.computers().unwrap();
    for (computer, gone) in [
        (REMOVED, done("removal")),
        (UNPAIRED, done("unpair")),
        (STAYS, false),
    ] {
        let line = computers.iter().find(|one| one.key == key(computer));
        assert_eq!(line.is_none(), gone);
        assert!(line.is_none_or(|line| !line.addresses.is_empty()));
        assert_eq!(store.proof_key(key(computer)).unwrap().is_none(), gone);
        // Words go only when the person unpairs. After a removal by the account the caller has to
        // say first which of them stay.
        let words = sent.words_on(&computer_key(key(computer))).unwrap();
        assert_eq!(words.is_empty(), computer == UNPAIRED && gone);
    }
    let new = computers.iter().find(|one| one.key == key(NEW));
    assert_eq!(new.is_some(), done("grant"));
    assert_eq!(
        store.pairing_record(key(NEW)).unwrap().is_none(),
        done("grant")
    );
    if let Some(new) = new {
        assert_eq!(new.machine_id, Some([4; 16]));
        assert_eq!(new.name.as_deref(), Some(expected));
    }
    let stays = computers.iter().find(|one| one.key == key(STAYS)).unwrap();
    assert_eq!(stays.addresses.len() == 2, done("address"));
    let offered = store.proof_keys().unwrap();
    let offered = offered.iter().any(|one| one.standing == Standing::Offered);
    assert_eq!(offered, done("proof"));
    let staged: bool = (folder.sqlite("sent.db"))
        .query_row("SELECT count(*) FROM alert_keys", [], |row| row.get(0))
        .unwrap();
    assert_eq!(staged, done("alert key"));

    let new = |bytes: Option<Vec<u8>>| bytes.is_some_and(|bytes| bytes == b"new");
    assert_eq!(new(store.read_pending().unwrap()), done("pending"));
    assert_eq!(new(store.read_transition().unwrap()), done("transition"));
    let submitted = store.uncertain_enrollment_keys().unwrap();
    assert_eq!(!submitted.is_empty(), done("submission"));
    let begun = store.sign_in_begun().unwrap().map(|kept| kept.to_vec());
    assert_eq!(new(begun), done("begun"));
    assert_eq!(store.device_keys().unwrap().is_some(), done("keys"));
    let left: i64 = (folder.sqlite("sent.db"))
        .query_row(
            "SELECT count(*) + count(body) FROM effects WHERE epoch = 'epoch'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(left, if done("tidy") { 1 } else { 4 });

    // Whether it could be saved at once or only when there was room again, the new token is there.
    let account = if done("sign-in") { "bo" } else { "ada" };
    let (its_account, its_pin) = store.account_pin().unwrap().unwrap();
    assert_eq!((its_account.as_str(), its_pin), (account, pin(account)));
    let opened = !said.iter().any(|line| line.starts_with("open:"));
    assert_eq!(opened, done("persist"));
    let seal = if opened { "new" } else { "old" };
    assert_eq!(store.renewal_token().unwrap(), token(account, seal));
}

#[test]
fn on_a_full_phone_the_library_loses_nothing_that_it_was_told_is_saved() {
    let own = "library::full::on_a_full_phone_the_library_loses_nothing_that_it_was_told_is_saved";
    if child::runs_faster(own) {
        return;
    }
    at_every_write(
        "library full",
        &prepared(),
        NO_SPACE,
        TAKES_ROOM,
        |folder, said| {
            for line in said {
                assert!(
                    line.ends_with(": Ok(())") || line.ends_with(": Err(Full)"),
                    "{line}"
                );
            }
            check(folder, said);
        },
    );
}
