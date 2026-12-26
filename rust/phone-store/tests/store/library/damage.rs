//! A `sent.db` that a broken storage has changed, with the library's part in it.

use std::fs;

use cortexkit_fed_client::control::RegistryStore as _;
use cortexkit_fed_client::enrollment::{EnrollmentStore as _, PushSealProvider as _};
use cortexkit_fed_client::{ClientStore as _, CredentialStore as _};

use super::*;
use crate::child;
use crate::damage::{everywhere, places};

const LINES: i64 = 6;

fn fill(store: &LibraryStore, round: i64) {
    for number in 0..LINES {
        let its = key(number);
        let effect = intent(store, &peer(number, "epoch"));
        if number % 2 == 0 {
            answer(store, &effect, &[b'x'; 300]);
        }
        store
            .poison_epoch(&number.to_string(), &round.to_string(), "reason")
            .unwrap();
        pair(store, its, [1; 16]);
        store.learn_address(its, "192.0.2.1:9444").unwrap();
        prove(store, its, LINES * round + number);
        reach_receipt(store, key(100 + number), SystemTime::now());
        store
            .apply_unverified(ACCOUNT, &removal(key(200 + number), round as u64))
            .unwrap();
        store
            .mark_enrollment_submission(&number.to_string())
            .unwrap();
    }
    let rows = (0..LINES).map(|number| new_row(key(number), "a name", 3));
    store
        .apply_unverified(ACCOUNT, &list(rows.collect()))
        .unwrap();
    store
        .publish_sign_in(token("ada", "seal"), pin("p"))
        .unwrap();
    let alerts = store.stage().unwrap().to_hex();
    store.activate(&alerts).unwrap();
    store.write_pending(b"pending").unwrap();
    store.write_transition(b"transition").unwrap();
    store
        .keep_sign_in_begun(b"begun", BEGINNING + HOUR)
        .unwrap();
    store.keep_approval_key(&registration()).unwrap();
    store
        .see_notice("a notice", round as u64, "approval")
        .unwrap();
}

/// Everything that was filled in, table by table and mostly line by line. Errors are answers, too.
fn everything(store: &LibraryStore) -> Vec<String> {
    let incarnation = store.local_identity().unwrap().incarnation;
    let mut all = vec![
        format!("{:?}", store.computers()),
        format!("{:?}", store.proof_keys()),
        format!("{:?}", store.active()),
        format!("{:?}", store.uncertain_enrollment_keys()),
        format!("{:?} {:?}", store.renewal_token(), store.account_pin()),
        format!("{:?}", store.read_pending()),
        format!("{:?}", store.read_transition()),
        format!("{:?}", store.sign_in_begun()),
        format!("{:?}", store.approval_key()),
        format!("{:?}", store.seen_notices()),
        format!(
            "{:?}",
            store.device_keys().map(|keys| keys.unwrap().public())
        ),
    ];
    for number in 0..LINES {
        let incarnation = incarnation.clone();
        let seq = number as u64 + 1;
        all.extend([
            format!("{:?}", store.effect(&EffectRef { incarnation, seq })),
            format!("{:?}", store.is_epoch_poisoned(&number.to_string(), "1")),
            format!("{:?}", store.pairing_record(key(100 + number))),
            format!("{:?}", store.registry_row(ACCOUNT, key(number))),
            format!("{:?}", store.is_tombstoned(key(200 + number))),
        ]);
    }
    all
}

#[test]
fn with_one_wrong_byte_the_librarys_part_is_used_whole_or_put_aside() {
    let own = "library::damage::with_one_wrong_byte_the_librarys_part_is_used_whole_or_put_aside";
    if child::runs_faster(own) {
        return;
    }
    let phone = Phone::new();
    let store = phone.start();
    store.device_keys_or_new().unwrap();
    fill(&store, 1);
    let whole = everything(&store);
    drop(store);
    let bytes = fs::read(phone.folder.file("sent.db")).unwrap();

    let places = places();
    let used = everywhere(places, |place| {
        let mut random = Random(place as u64);
        let mut bytes = bytes.clone();
        let at = random.below(bytes.len());
        bytes[at] ^= 1 + random.below(255) as u8;
        let phone = Phone::new();
        fs::write(phone.folder.file("sent.db"), bytes).unwrap();
        let opened = phone.folder.open();
        let used = opened.put_aside.is_none();
        unlock(&opened.sent);
        let store = phone.library(Arc::new(opened.sent));
        if used {
            let found = everything(&store);
            let differences: Vec<_> = found.iter().zip(&whole).filter(|(a, b)| a != b).collect();
            assert!(differences.len() <= 1, "{differences:#?}");
        } else {
            assert_eq!(store.computers(), Ok(vec![]));
            assert!(store.device_keys().unwrap().is_none());
        }
        // Whatever is there now can be written.
        fill(&store, 2);
        store.tidy().unwrap();
        used
    });
    assert!(used > 0 && used < places, "{used} of {places} were used");
}
