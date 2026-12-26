//! How long things take. The numbers are for a person to read; no test depends on them.

use std::sync::Arc;
use std::time::{Duration, Instant};

use cortexkit_fed_client::ClientStore as _;
use fed_core::rdv::{Candidate, CandidateKind, CandidateProvenance};
use phone_store::{CacheStart, Opening, open, sort};
use phone_views::{Part, StoreAction};

use crate::library::{self as lib, ACCOUNT, DAY, Phone, key, peer};
use crate::support::*;

fn print(what: &str, times: usize, mut work: impl FnMut(usize)) {
    let mut took: Vec<Duration> = (0..times)
        .map(|time| {
            let start = Instant::now();
            work(time);
            start.elapsed()
        })
        .collect();
    took.sort();
    println!(
        "{what}: half of them in {:?}, 95 of 100 in {:?}",
        took[times / 2],
        took[times * 95 / 100]
    );
}

/// `cargo test --release -p phone-store -- --ignored --nocapture how_long`
#[test]
#[ignore = "prints times"]
fn how_long_things_take() {
    let folder = Folder::new();
    let store = folder.open();
    let studio = "studio".into();
    print("one write to sent.db", 500, |time| {
        let words = draft(&format!("some words, {time}"));
        (store.sent)
            .save_draft(&field("ada"), &studio, &words)
            .unwrap();
    });
    let actions = |time: usize| {
        let holders = (0..1_000).map(|fonso| phone_merge::SavedHolder {
            fonso: format!("fonso-{fonso}"),
            computer: "studio".into(),
            epoch: if fonso == time { 2 } else { 1 },
        });
        vec![
            StoreAction::Part {
                computer: "studio".into(),
                part: Part::Fleet,
                body: vec![b'x'; 400_000],
            },
            StoreAction::LastAnswer {
                computer: "studio".into(),
                at: time as i64,
            },
            StoreAction::Memory(phone_views::SavedMemory {
                holders: holders.collect(),
                ..Default::default()
            }),
        ]
    };
    print("one write to cache.db, 1,000 Fonsos", 100, |time| {
        store.cache.write(&sort(actions(time)).1).unwrap();
    });
    print("one read from sent.db", 500, |_| {
        store.sent.draft(&field("ada")).unwrap();
    });
    drop(store);
    print("a start with both files", 100, |_| {
        assert_eq!(folder.open().cache_start, CacheStart::Kept);
    });
    print("a start with a new cache.db", 50, |time| {
        open(Opening {
            folder: folder.path(),
            app_version: &format!("{time}"),
            fresh_cache: false,
        })
        .unwrap();
    });
    print("a start in a new folder", 50, |_| {
        drop(Folder::new().open())
    });
}

/// `cargo test -p phone-store -- --ignored --nocapture how_much_room`
#[test]
#[ignore = "prints sizes"]
fn how_much_room_the_librarys_part_takes() {
    let phone = Phone::new();
    let sent = Arc::new(phone.folder.open().sent);
    unlock(&sent);
    let store = phone.library(sent.clone());
    let print = |what: &str| {
        sent.shorten().unwrap();
        let connection = phone.folder.sqlite("sent.db");
        let number = |name| -> i64 {
            connection
                .pragma_query_value(None, name, |row| row.get(0))
                .unwrap()
        };
        let (all, free) = (number("page_count") * 4, number("freelist_count") * 4);
        println!("{what}: the file has {all} KB, {free} KB of them unused");
    };
    print("a new file with its key");
    let rows = (0..20).map(|computer| {
        let mut row = lib::row(key(computer), &format!("computer {computer}"));
        row.candidates = (0..4)
            .map(|address| Candidate {
                kind: CandidateKind::Lan,
                provenance: CandidateProvenance::SelfReported,
                addr: Some(format!("192.0.2.{address}:9444")),
                generation: 1_u64.into(),
                observed_at_ms: 1_798_000_000_000_u64.into(),
                expires_at_ms: 1_798_000_000_000_u64.into(),
            })
            .collect();
        row
    });
    store
        .apply_unverified(ACCOUNT, &lib::list(rows.collect()))
        .unwrap();
    for computer in 0..20 {
        lib::pair(&store, key(computer), [1; 16]);
        store
            .learn_address(key(computer), "192.0.2.1:9444")
            .unwrap();
        store
            .offer_proof_key(key(computer), &crate::library::challenge(computer))
            .unwrap();
    }
    print("with 20 paired computers, all of them in the account's list");
    for change in 0..500 {
        let effect = lib::intent(
            &store,
            &peer(change % 20, "0123456789abcdef0123456789abcdef"),
        );
        lib::answer(&store, &effect, &[b'x'; 300]);
    }
    print("with 500 changes and answers of 300 bytes");
    phone.wait(DAY);
    store.tidy().unwrap();
    print("after tidy");
    assert!(!store.has_unsettled(&key(1).fingerprint()).unwrap());
}
