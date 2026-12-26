//! The send log, beyond what the library tests.

use std::collections::HashSet;
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};

use cortexkit_fed_client::{
    ClientStore as _, SendLogState, SettlementTransition, UnrecordedSettlement,
};
use fed_core::frame::{CallFrameKind, EffectRef};
use sha2::{Digest as _, Sha256};

use super::*;

#[test]
fn who_we_are_and_the_next_number_cost_no_write() {
    let phone = Phone::new();
    let store = phone.start();
    // The first number of a block costs one write, for the next 1,023.
    store.next_sequence().unwrap();
    let log = || {
        fs::metadata(phone.folder.file("sent.db-wal"))
            .unwrap()
            .len()
    };
    let before = log();
    for _ in 0..1_000 {
        store.local_identity().unwrap();
        store.next_sequence().unwrap();
    }
    assert_eq!(log(), before);
    for _ in 0..24 {
        store.next_sequence().unwrap();
    }
    assert!(log() > before, "the next block has to be written down");
}

/// A computer refuses the hello of a phone whose incarnation isn't a UUID, so there would never be a session.
#[test]
fn the_computers_take_our_incarnation() {
    let phone = Phone::new();
    let identity = phone.start().local_identity().unwrap();
    assert!(fed_core::frame::valid_uuid(&identity.incarnation));
    assert_eq!(phone.start().local_identity().unwrap(), identity);
}

/// Recovery hears an old answer again without the flag that says whether it's binary, and then sets another one.
#[test]
fn the_same_end_is_known_by_its_kind_and_its_body() {
    use SettlementTransition::{AlreadyTerminal, Applied, Conflict};
    let store = Phone::new().start();
    let effect = intent(&store, &peer(1, "epoch"));
    let settle =
        |kind, body: &[u8], binary| store.settle_recorded(&effect, kind, body, binary).unwrap();
    assert_eq!(settle(CallFrameKind::Response, b"done", false), Applied);
    assert_eq!(
        settle(CallFrameKind::Response, b"done", true),
        AlreadyTerminal
    );
    assert_eq!(settle(CallFrameKind::Error, b"done", false), Conflict);
    assert_eq!(settle(CallFrameKind::Response, b"don", false), Conflict);
    let kept = store.effect(&effect).unwrap().unwrap().state;
    assert!(matches!(kept, SendLogState::Recorded { binary: false, .. }));
}

/// During a call, the provider's voice asks the computer things. The answers belong to the person: they may not be found on the phone, also
/// not in the write-ahead log or as a digest that somebody could try sentences on.
#[test]
fn the_answers_to_the_voice_of_a_call_are_never_written() {
    use SettlementTransition::{AlreadyTerminal, Applied, Conflict};
    let phone = Phone::new();
    let store = phone.start();
    let to = peer(1, "epoch");
    let asks = |module: &str, name: &str| {
        let effect = EffectRef {
            incarnation: store.local_identity().unwrap().incarnation,
            seq: store.next_sequence().unwrap(),
        };
        store.record_intent(&to, &effect, module, name).unwrap();
        effect
    };
    let words = b"the pineapple is behind the shed";
    let is_somewhere = |bytes: &[u8]| {
        ["sent.db", "sent.db-wal"].iter().any(|name| {
            let file = fs::read(phone.folder.file(name)).unwrap();
            file.windows(bytes.len()).any(|part| part == bytes)
        })
    };
    let secret = asks("colliculus", "realtime.tool_call");
    assert_eq!(answer(&store, &secret, words), Applied);
    assert!(!is_somewhere(words));
    let mut plain = Sha256::new();
    plain.update(8_u64.to_be_bytes());
    plain.update("response");
    plain.update(words);
    assert!(!is_somewhere(&plain.finalize()));
    let kept = store.effect(&secret).unwrap().unwrap().state;
    let SendLogState::Recorded { kind, body, .. } = kept else {
        panic!("{kept:?}");
    };
    assert_eq!((kind.as_deref(), body), (Some("response"), None));
    // The same answer a second time is recognised, also after a new start of the app. A different one contradicts it.
    drop(store);
    let store = phone.start();
    assert_eq!(answer(&store, &secret, words), AlreadyTerminal);
    assert_eq!(answer(&store, &secret, b"something else"), Conflict);
    assert!(!is_somewhere(words));

    // Only the operation decides it: the same words as the answer of another one are kept.
    let effect = EffectRef {
        incarnation: store.local_identity().unwrap().incarnation,
        seq: store.next_sequence().unwrap(),
    };
    (store.record_intent(&to, &effect, "colliculus", "realtime.call_report")).unwrap();
    assert_eq!(answer(&store, &effect, words), Applied);
    assert!(is_somewhere(words), "the search finds what is written");
}

#[test]
fn a_number_of_another_file_is_never_recorded_and_none_twice() {
    let store = Phone::new().start();
    let to = peer(1, "epoch");
    let effect = intent(&store, &to);
    assert!(store.record_intent(&to, &effect, "room", "again").is_err());
    let foreign = EffectRef {
        incarnation: "another".into(),
        ..effect
    };
    assert!(store.record_intent(&to, &foreign, "room", "x").is_err());
    assert!(store.effect(&foreign).unwrap().is_none());
    assert_eq!(
        answer(&store, &foreign, b""),
        SettlementTransition::Conflict
    );
    assert_eq!(store.unsettled(&to.fingerprint).unwrap().len(), 1);
}

/// The library calls from several threads at once. Each change of theirs is there afterwards with one end, and of two
/// different ends for the same change only one is taken.
#[test]
fn many_threads_at_once_lose_and_double_nothing() {
    const THREADS: i64 = 6;
    const EACH: usize = 40;
    let phone = Phone::new();
    let store = phone.start();
    let shared = intent(&store, &peer(99, "epoch"));
    let done = AtomicBool::new(false);
    let (all, wins) = std::thread::scope(|scope| {
        let tidying = scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                store.tidy().unwrap();
            }
        });
        let threads: Vec<_> = (0..THREADS)
            .map(|thread| {
                let (store, shared) = (&store, &shared);
                scope.spawn(move || {
                    let to = peer(thread, "epoch");
                    let mut numbers = Vec::new();
                    for change in 0..EACH {
                        let effect = intent(store, &to);
                        assert!(store.has_unsettled(&to.fingerprint).unwrap());
                        let end = if change % 2 == 0 {
                            answer(store, &effect, b"done")
                        } else {
                            store
                                .settle_without_outcome(&effect, UnrecordedSettlement::NotSent)
                                .unwrap()
                        };
                        assert_eq!(end, SettlementTransition::Applied);
                        let watermark = store.settled_watermark(&to.fingerprint).unwrap();
                        assert_eq!(watermark, Some(effect.clone()));
                        numbers.push(effect.seq);
                    }
                    let body = thread.to_string();
                    let won = answer(store, shared, body.as_bytes());
                    (numbers, won == SettlementTransition::Applied)
                })
            })
            .collect();
        let ended: Vec<_> = threads.into_iter().map(|it| it.join().unwrap()).collect();
        done.store(true, Ordering::Relaxed);
        tidying.join().unwrap();
        let wins = ended.iter().filter(|(_, won)| *won).count();
        let all: Vec<u64> = ended.into_iter().flat_map(|(numbers, _)| numbers).collect();
        (all, wins)
    });
    assert_eq!(wins, 1);
    assert_eq!(all.iter().collect::<HashSet<_>>().len(), all.len());
    drop(store);
    let store = phone.start();
    let incarnation = store.local_identity().unwrap().incarnation;
    for seq in all {
        let incarnation = incarnation.clone();
        let effect = EffectRef { incarnation, seq };
        let state = store.effect(&effect).unwrap().unwrap().state;
        assert!(!matches!(state, SendLogState::Unsettled));
    }
}

/// "I can't say" must never sound like "no": a computer that was removed would be let in, or a change sent twice.
#[test]
fn what_cannot_be_read_is_an_error_and_never_a_no() {
    let phone = Phone::new();
    let store = phone.start();
    let effect = intent(&store, &peer(1, "epoch"));
    let sql = phone.folder.sqlite("sent.db");
    sql.execute_batch(
        "DROP TABLE effects; DROP TABLE poisons; DROP TABLE computers; DROP TABLE tombstones;
         DROP TABLE registry; DROP TABLE pairings; DROP TABLE account; DROP TABLE enrollment;
         DROP TABLE enrollment_submissions; DROP TABLE device_key; DROP TABLE release_keys;
         DROP TABLE addresses; DROP TABLE sign_in_begun; DROP TABLE approval_key;
         DROP TABLE seen_notices",
    )
    .unwrap();
    use cortexkit_fed_client::CredentialStore as _;
    use cortexkit_fed_client::control::RegistryStore as _;
    use cortexkit_fed_client::enrollment::EnrollmentStore as _;
    assert!(store.effect(&effect).is_err());
    assert!(store.unsettled("").is_err());
    assert!(store.has_unsettled("").is_err());
    assert!(store.recorded_sentinel("", "").is_err());
    assert!(store.settled_watermark("").is_err());
    assert!(store.is_epoch_poisoned("", "").is_err());
    assert!(store.is_pinned(key(1)).is_err());
    assert!(store.peer_machine_id(key(1)).is_err());
    assert!(store.is_tombstoned(key(1)).is_err());
    assert!(store.registry_row(ACCOUNT, key(1)).is_err());
    assert!(store.pairing_record(key(1)).is_err());
    assert!(store.renewal_blocked().is_err());
    assert!(store.renewal_token().is_err());
    assert!(store.account_pin().is_err());
    assert!(store.read_pending().is_err());
    assert!(store.read_transition().is_err());
    assert!(store.read_pair_join_result().is_err());
    assert!(store.uncertain_enrollment_keys().is_err());
    assert!(store.computers().is_err());
    assert!(store.device_keys().is_err());
    assert!(store.device_keys_or_new().is_err());
    assert!(store.sign_in_begun().is_err());
    assert!(store.approval_key().is_err());
    assert!(store.seen_notices().is_err());
    assert!(store.see_notice("a", 1, "approval").is_err());
    assert!(store.listed_devices(ACCOUNT).is_err());
    assert!(store.proof_key(key(1)).is_err());
    assert!(store.proof_keys().is_err());
}
