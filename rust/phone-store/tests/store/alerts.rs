//! `alerts.db`: the file for the moments in which the rest of the app doesn't run.

use std::fs;

use phone_merge::ComputerKey;
use phone_store::{
    AlertStore, Confirmation, Error, Handled, NamedKey, NamedKeys, NewTicket, PhoneKey, Zeroizing,
};

use crate::support::*;

const DAY: i64 = 24 * 60 * 60 * 1_000;

fn alerts(folder: &Folder) -> AlertStore {
    AlertStore::new(folder.path(), APP)
}

fn studio() -> ComputerKey {
    "studio".into()
}

fn secret(byte: u8) -> PhoneKey {
    PhoneKey {
        public: format!("the public half of {byte}"),
        secret: Zeroizing::new(vec![byte; 32]),
    }
}

/// The private halves alone.
fn secrets(keys: &[PhoneKey]) -> Vec<Zeroizing<Vec<u8>>> {
    keys.iter().map(|key| key.secret.clone()).collect()
}

fn handled(item: &str, event: i64, at: i64) -> Handled {
    Handled {
        computers: vec![studio()],
        item: item.into(),
        event: Some(event),
        at,
        ..Handled::default()
    }
}

fn ticket<'a>(tag: &'a str, computer: &'a ComputerKey, at: i64) -> NewTicket<'a> {
    NewTicket {
        tag,
        computer: Some(computer),
        kind: "question",
        target: "a page",
        at,
        arrived: at,
    }
}

/// The first answer of a computer.
fn named<'a>(
    computer: &'a ComputerKey,
    machine: Option<&'a str>,
    keys: &'a [NamedKey],
) -> NamedKeys<'a> {
    NamedKeys {
        computer,
        pairing: 1,
        machine,
        keys,
        lists_seal_key: false,
        steady: 0,
    }
}

#[test]
fn removed_sender_ids_keep_only_the_two_hundred_newest() {
    let folder = Folder::new();
    let store = alerts(&folder);
    let computer = studio();
    let ids = (0_u64..201).map(u64::to_be_bytes);
    let keys: Vec<NamedKey> = ids
        .map(|id| {
            let mut public = [0; 32];
            public[..8].copy_from_slice(&id);
            (id, public)
        })
        .collect();
    assert!(
        store
            .put_sender_keys(&named(&computer, None, &keys[..1]))
            .unwrap()
    );
    store.forget(&computer, 1).unwrap();
    let laptop = "laptop".into();
    assert!(
        store
            .put_sender_keys(&named(&laptop, None, &keys[1..]))
            .unwrap()
    );
    store.forget(&laptop, 1).unwrap();
    assert!(!store.sender_was_removed(keys[0].0).unwrap());
    for (id, _) in &keys[1..] {
        assert!(store.sender_was_removed(*id).unwrap());
    }
}

#[test]
fn it_needs_no_fsync_and_lies_beside_the_open_store() {
    let folder = Folder::new();
    let _store = folder.open();
    let alerts = AlertStore::new(&folder.file("alerts"), APP);
    assert!(!alerts.is_open());
    assert_eq!(alerts.wrapped_key(), Ok(None));
    assert!(alerts.is_open());
    assert_eq!(alerts.sqlite_setting("journal_mode").unwrap(), "wal");
    // 1 is NORMAL: the system has it, and that is enough.
    assert_eq!(alerts.sqlite_setting("synchronous").unwrap(), "1");
}

#[test]
fn the_phones_keys_come_back_only_with_their_key_and_are_sealed_on_the_disk() {
    let folder = Folder::new();
    let keys = [secret(0x51), secret(0x52)];
    let first = alerts(&folder);
    first.put_phone_keys(&known_key(), WRAPPED, &keys).unwrap();
    drop(first);
    let alerts = alerts(&folder);
    assert_eq!(alerts.wrapped_key().unwrap().as_deref(), Some(WRAPPED));
    assert_eq!(alerts.phone_keys(&known_key()).unwrap(), secrets(&keys));
    let names = keys.clone().map(|key| key.public);
    assert_eq!(alerts.has_phone_keys(&names), Ok(true));
    for others in [&names[..1], &[names[1].clone(), names[0].clone()], &[]] {
        assert_eq!(alerts.has_phone_keys(others), Ok(false));
    }
    let other = AlertStore::new_key().unwrap();
    assert_eq!(alerts.phone_keys(&other), Err(Error::SealBroken));
    let bytes = fs::read(folder.file("alerts.db")).unwrap();
    assert!(!bytes.windows(32).any(|part| part == &keys[0].secret[..]));

    // The same again writes nothing.
    let log = || fs::metadata(folder.file("alerts.db-wal")).unwrap().len();
    let before = log();
    alerts.put_phone_keys(&known_key(), WRAPPED, &keys).unwrap();
    assert_eq!(log(), before);
    // A new key replaces everything.
    alerts
        .put_phone_keys(&other, b"another", &keys[1..])
        .unwrap();
    assert_eq!(alerts.phone_keys(&other).unwrap(), secrets(&keys[1..]));
}

#[test]
fn the_newest_time_stays_the_newest() {
    let folder = Folder::new();
    let alerts = alerts(&folder);
    let laptop = ComputerKey::from("laptop");
    for event in [5, 3] {
        alerts.remember(&handled("a", event, 1)).unwrap();
    }
    assert_eq!(alerts.newest(&[studio()], "a"), Ok(Some(5)));
    assert_eq!(alerts.newest(std::slice::from_ref(&laptop), "a"), Ok(None));
    let of_laptop = Handled {
        computers: vec![laptop.clone()],
        ..handled("a", 9, 1)
    };
    alerts.remember(&of_laptop).unwrap();
    assert_eq!(alerts.newest(&[studio(), laptop], "a"), Ok(Some(9)));
}

#[test]
fn after_thirty_days_nothing_is_left_of_an_alert() {
    let folder = Folder::new();
    let alerts = alerts(&folder);
    let studio = studio();
    let ended = Confirmation {
        expires: None,
        ended: true,
    };
    let old = Handled {
        confirmation: Some(ended),
        ..handled("a", 5, 0)
    };
    alerts.remember(&old).unwrap();
    let number = alerts.new_ticket(&ticket("a", &studio, 0)).unwrap();
    alerts.remember(&handled("b", 5, 30 * DAY)).unwrap();
    assert_eq!(
        alerts.newest(std::slice::from_ref(&studio), "a"),
        Ok(Some(5))
    );
    assert_eq!(alerts.confirmation(&studio, "a"), Ok(Some(ended)));
    assert!(alerts.shown("a").unwrap().is_some());
    alerts.remember(&handled("b", 6, 30 * DAY + 1)).unwrap();
    assert_eq!(alerts.newest(std::slice::from_ref(&studio), "a"), Ok(None));
    assert_eq!(alerts.confirmation(&studio, "a"), Ok(None));
    assert_eq!(alerts.shown("a"), Ok(None));
    assert_eq!(alerts.take_ticket(number), Ok(None));
}

#[test]
fn the_expiry_of_a_confirmation_isnt_forgotten_by_its_end() {
    let folder = Folder::new();
    let alerts = alerts(&folder);
    for (expires, ended) in [(Some(9), false), (None, true)] {
        let now = Handled {
            confirmation: Some(Confirmation { expires, ended }),
            ..handled("a", 5, 1)
        };
        alerts.remember(&now).unwrap();
    }
    let known = Confirmation {
        expires: Some(9),
        ended: true,
    };
    assert_eq!(alerts.confirmation(&studio(), "a"), Ok(Some(known)));
}

#[test]
fn a_ticket_is_taken_once_and_only_the_last_one_of_a_tag_stays() {
    let folder = Folder::new();
    let alerts = alerts(&folder);
    let studio = studio();
    let [first, second, other] =
        ["a", "a", "b"].map(|tag| alerts.new_ticket(&ticket(tag, &studio, 1)).unwrap());
    let replaced = Handled {
        tag: Some("a".into()),
        ticket: Some(second),
        ..handled("a", 5, 1)
    };
    alerts.remember(&replaced).unwrap();
    assert_eq!(alerts.take_ticket(first), Ok(None));
    assert_eq!(
        alerts.take_ticket(second).unwrap().as_deref(),
        Some("a page")
    );
    assert_eq!(alerts.take_ticket(second), Ok(None));
    // A notification without a ticket takes the place of one that had one.
    let without = Handled {
        tag: Some("b".into()),
        ..handled("b", 5, 1)
    };
    alerts.remember(&without).unwrap();
    assert_eq!(alerts.take_ticket(other), Ok(None));
}

#[test]
fn a_computer_is_forgotten_with_everything_of_it() {
    let folder = Folder::new();
    let alerts = alerts(&folder);
    let (studio, laptop) = (studio(), ComputerKey::from("laptop"));
    let key = ([1; 8], [2; 32]);
    for computer in [&studio, &laptop] {
        let its = alerts.put_sender_keys(&named(computer, Some("box"), &[key]));
        assert_eq!(its, Ok(true));
        assert_eq!(alerts.sender_keys(computer, 1), Ok(vec![key]));
        assert_eq!(alerts.sender_keys(computer, 2), Ok(vec![]));
        for tag in [computer.as_str(), "of both"] {
            alerts.new_ticket(&ticket(tag, computer, 1)).unwrap();
        }
    }
    // Until the alert is handled, there are two lines for one tag, and the later one is on the screen.
    let newest = alerts.new_ticket(&ticket("studio", &studio, 1)).unwrap();
    alerts.remember(&handled("a", 5, 1)).unwrap();
    assert_eq!(alerts.senders([1; 8]).unwrap().len(), 2);
    let gone = alerts.forget(&studio, 1).unwrap();
    assert_eq!(gone.len(), 2);
    assert!(gone.contains(&("studio".into(), newest)));
    let left = alerts.senders([1; 8]).unwrap();
    assert_eq!((left.len(), &left[0].computer), (1, &laptop));
    assert_eq!(alerts.sender_keys(&studio, 1), Ok(vec![]));
    assert_eq!(alerts.newest(&[studio], "a"), Ok(None));
    assert!(alerts.shown("laptop").unwrap().is_some());
    let shown = alerts.shown("of both").unwrap().unwrap();
    assert_eq!(shown.computer, Some(laptop));
}

/// What is wrong in a file shows only when a row is read. A change is then made in the new file.
#[test]
fn damage_that_shows_later_makes_a_new_file() {
    let folder = Folder::new();
    let store = alerts(&folder);
    store
        .put_phone_keys(&known_key(), WRAPPED, &[secret(1)])
        .unwrap();
    store
        .put_sender_keys(&named(&studio(), Some("box"), &[([1; 8], [2; 32])]))
        .unwrap();
    drop(store);
    (folder.sqlite("alerts.db"))
        .execute_batch("UPDATE computers SET machine = CAST(x'FF' AS TEXT)")
        .unwrap();
    let store = alerts(&folder);
    assert_eq!(store.wrapped_key().unwrap().as_deref(), Some(WRAPPED));
    assert_eq!(store.senders([1; 8]), Err(Error::Damaged));
    assert_eq!(store.wrapped_key(), Ok(None));
    store
        .put_sender_keys(&named(&studio(), None, &[([1; 8], [2; 32])]))
        .unwrap();
    assert_eq!(store.senders([1; 8]).unwrap()[0].machine, None);
}
