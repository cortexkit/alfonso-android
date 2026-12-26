//! The secret that a computer and this phone alone have: which alerts open with it, how long it stays, and what a computer hears of it.

use std::fs;

use phone_alerts::{
    Acknowledgement, Alerts, Error, NotOpened, OpenKey, PhoneKey, SenderKey, SenderKeys,
    SenderSecret, Target, Zeroizing,
};
use phone_merge::ComputerKey;
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::support::*;

const DAY: i64 = 24 * HOUR;
const KEPT: i64 = 7 * DAY;

type Secret = [u8; 32];

/// A phone whose one computer has named these keys, and which has these secrets of it.
struct Scene {
    phone: Phone,
}

impl Scene {
    fn new(secrets: &[(Signer, Secret)]) -> Self {
        let scene = Self {
            phone: Phone::unpaired(),
        };
        scene.names(STUDIO, &[FIRST, SECOND], 0);
        scene.brings(STUDIO, secrets);
        scene
    }

    fn names(&self, computer: &str, keys: &[Signer], steady: i64) {
        let ids: Vec<String> = keys.iter().map(Signer::id).collect();
        let keys: Vec<SenderKey> = (ids.iter().zip(keys))
            .map(|(id, key)| SenderKey {
                id,
                public_key: key.public,
            })
            .collect();
        let answer = SenderKeys {
            computer: &computer.into(),
            pairing: PAIRING,
            machine: None,
            keys: &keys,
            takes_seal_key: true,
            steady,
        };
        self.phone.alerts.put_sender_keys(&answer).unwrap();
    }

    fn brings(&self, computer: &str, secrets: &[(Signer, Secret)]) {
        self.tries_to_bring(computer, secrets).unwrap();
    }

    fn tries_to_bring(&self, computer: &str, secrets: &[(Signer, Secret)]) -> Result<(), Error> {
        let secrets: Vec<SenderSecret> = (secrets.iter())
            .map(|(signer, secret)| SenderSecret {
                key_id: signer.id(),
                secret: Zeroizing::new(*secret),
            })
            .collect();
        let computer: ComputerKey = computer.into();
        let alerts = &self.phone.alerts;
        alerts.put_secrets(&known_key(), WRAPPED, &computer, PAIRING, &secrets)
    }

    fn told(&self, computer: &str) -> Acknowledgement {
        let alerts = &self.phone.alerts;
        let what = alerts.acknowledgement(&computer.into(), PAIRING, Some(&known_key()));
        what.unwrap().expect("there's something to say")
    }

    /// The computer says that it has taken this.
    fn takes(&self, computer: &str, told: &Acknowledgement, steady: i64) {
        let alerts = &self.phone.alerts;
        let taken = alerts.secrets_were_taken(&computer.into(), PAIRING, &told.secret_ids, steady);
        taken.unwrap();
    }

    /// Why an alert that is sealed like this shows its fixed text. `None` when it shows its own.
    fn why(&self, signer: Signer, secret: Secret) -> Option<NotOpened> {
        let text = with(&question("a", 5, "Which?"), json!({"machineId": null}));
        let sealed = signer.seal_with(PHONE, secret, text.to_string().as_bytes());
        let sent = envelope("delivery", "a", &base64(&sealed));
        shown(self.phone.ask(&sent).action).not_opened
    }

    fn sql(&self, change: &str) {
        let connection = Connection::open(self.phone.folder.file("alerts.db")).unwrap();
        connection.execute_batch(change).unwrap();
    }

    fn count(&self) -> i64 {
        let connection = Connection::open(self.phone.folder.file("alerts.db")).unwrap();
        let query = "SELECT count(*) FROM sender_secrets";
        connection.query_row(query, [], |row| row.get(0)).unwrap()
    }
}

fn secret(number: u8) -> Secret {
    [number; 32]
}

fn bytes_of(value: &Value) -> Secret {
    from_hex(value.as_str().unwrap()).try_into().unwrap()
}

// The recordings

/// The recorded texts are no alerts. So one that opens ends at `NoText`, and any other end says that it didn't open.
#[test]
fn the_recorded_envelopes_open_and_the_others_dont() {
    let recorded = fixture("push-seal-v3/push-sealed-payload-v3.json");
    let ends = |case: &Value, known: Secret| {
        let scene = Scene {
            phone: Phone::unpaired(),
        };
        scene.names(STUDIO, &[FIRST], 0);
        scene.brings(STUDIO, &[(FIRST, known)]);
        let envelope_of_it = from_hex(case["envelope_hex"].as_str().unwrap());
        let sent = envelope("delivery", "a", &base64(&envelope_of_it));
        let end = shown(scene.phone.ask(&sent).action).not_opened;
        assert_eq!(scene.count(), 1, "an alert changes nothing in the file");
        end.expect("it's no alert")
    };
    let opens = recorded["opens"].as_array().unwrap();
    assert_eq!(opens.len(), 4);
    for case in opens {
        let known = bytes_of(&case["psk_hex"]);
        assert_eq!(ends(case, known), NotOpened::NoText, "{}", case["name"]);
        // The same without the right secret.
        assert_eq!(ends(case, secret(9)), NotOpened::Broken, "{}", case["name"]);
    }
    let known = bytes_of(&recorded["secrets"]["phone"]["psk_hex"]);
    let others = recorded["must_not_open"].as_array().unwrap();
    assert_eq!(others.len(), 13);
    for case in others {
        // The phone has the secret that this case is opened with, or the ordinary one.
        let known = match case["psk_hex"].as_str() {
            Some(_) => bytes_of(&case["psk_hex"]),
            None => known,
        };
        let expected = match case["name"].as_str().unwrap() {
            "another-sender-key" => NotOpened::UnknownSender,
            "cut-inside-enc" => NotOpened::NoEnvelope,
            _ => NotOpened::Broken,
        };
        assert_eq!(ends(case, known), expected, "{}", case["name"]);
    }
}

#[test]
fn the_id_of_each_recorded_secret_is_the_one_that_its_vault_works_out() {
    let recorded = fixture("push-secret-v1/cases.json");
    let derivation = recorded["derivation"].as_array().unwrap();
    assert_eq!(derivation.len(), 5);
    for its in derivation {
        let text = |name: &str| its[name].as_str().unwrap();
        let phone = Phone::unpaired();
        let computer: ComputerKey = STUDIO.into();
        let answer = SenderKeys {
            computer: &computer,
            pairing: PAIRING,
            machine: None,
            keys: &[SenderKey {
                id: text("key_id"),
                public_key: text("sender_public_key"),
            }],
            takes_seal_key: false,
            steady: 0,
        };
        phone.alerts.put_sender_keys(&answer).unwrap();
        let secrets = [SenderSecret {
            key_id: text("key_id").to_owned(),
            secret: Zeroizing::new(bytes_of(&its["psk_hex"])),
        }];
        let key = known_key();
        (phone.alerts)
            .put_secrets(&key, WRAPPED, &computer, PAIRING, &secrets)
            .unwrap();
        let told = phone.alerts.acknowledgement(&computer, PAIRING, Some(&key));
        let expected = (text("key_id").to_owned(), text("psk_id").to_owned());
        assert_eq!(told.unwrap().unwrap().secret_ids, [expected]);
    }
}

// Opening

#[test]
fn an_alert_with_a_secret_needs_exactly_that_one() {
    let scene = Scene::new(&[(FIRST, secret(1))]);
    assert_eq!(scene.why(FIRST, secret(1)), None);
    assert_eq!(scene.why(FIRST, secret(2)), Some(NotOpened::Broken));
    // The other key has none. The fixed text shows, and nobody tries it without one.
    assert_eq!(scene.why(SECOND, secret(1)), Some(NotOpened::NoSecret));
    // An alert without a secret opens as before, also for a key that has one.
    let text = question("b", 5, "Which?").to_string();
    let sent = envelope("delivery", "b", &base64(&FIRST.seal(text.as_bytes())));
    assert_eq!(shown(scene.phone.ask(&sent).action).text, "Which?");
}

/// One was restored from the other's backup, and has another secret since.
#[test]
fn two_computers_with_the_same_key_have_a_secret_each() {
    let mut scene = Scene::new(&[(FIRST, secret(1))]);
    scene.names(LAPTOP, &[FIRST], 0);
    // As long as the second one has none, it may have sealed what doesn't open.
    assert_eq!(scene.why(FIRST, secret(2)), Some(NotOpened::NoSecret));
    scene.brings(LAPTOP, &[(FIRST, secret(2))]);
    assert_eq!(scene.why(FIRST, secret(3)), Some(NotOpened::Broken));
    for (number, name) in [(1, STUDIO), (2, LAPTOP)] {
        let text = with(&question("a", 5, "Which?"), json!({"machineId": null}));
        let sealed = FIRST.seal_with(PHONE, secret(number), text.to_string().as_bytes());
        scene.phone.screen.clear();
        let sent = envelope("delivery", "a", &base64(&sealed));
        let show = shown(scene.phone.get(&sent));
        // The secret alone says which of the two it was, so a tap goes there.
        let target = scene.phone.alerts.tap(&show.ticket.unwrap().to_hex());
        let Some(Target::Question { computer, .. }) = target else {
            panic!("{target:?}");
        };
        assert_eq!(computer.as_str(), name);
    }
}

// What a computer hears

#[test]
fn only_a_secret_that_can_be_opened_is_named_and_only_beside_its_key() {
    let scene = Scene::new(&[(FIRST, secret(1)), (SECOND, secret(2))]);
    let named = |scene: &Scene| -> Vec<String> {
        let told = scene.told(STUDIO).secret_ids;
        told.into_iter().map(|(key, _)| key).collect()
    };
    let mut both = vec![FIRST.id(), SECOND.id()];
    both.sort();
    assert_eq!(named(&scene), both);
    // Whoever doesn't take them hears of none.
    let alerts = &scene.phone.alerts;
    let without = alerts.acknowledgement(&STUDIO.into(), PAIRING, None);
    assert_eq!(without.unwrap().unwrap().secret_ids, []);
    // Another key than the file's opens nothing.
    let other = Alerts::new_key().unwrap();
    let told = alerts.acknowledgement(&STUDIO.into(), PAIRING, Some(&other));
    assert_eq!(told.unwrap().unwrap().secret_ids, []);
    // One line is damaged.
    let change = format!(
        "UPDATE sender_secrets SET sealed = zeroblob(72) WHERE hex(key) = '{}'",
        FIRST.public.to_uppercase()
    );
    scene.sql(&change);
    assert_eq!(named(&scene), [SECOND.id()]);
    // The next answer mends it, although it's the same secret.
    scene.brings(STUDIO, &[(FIRST, secret(1))]);
    assert_eq!(named(&scene), both);
    // The computer doesn't name the first key any more.
    scene.names(STUDIO, &[SECOND], 0);
    assert_eq!(named(&scene), [SECOND.id()]);
    assert_eq!(scene.why(FIRST, secret(1)), None, "it's still on its way");
}

/// Each secret is sealed for its line. Moved to another one, it doesn't open there.
#[test]
fn a_secret_that_was_moved_to_another_line_is_none() {
    let scene = Scene::new(&[(FIRST, secret(1))]);
    scene.names(LAPTOP, &[FIRST], 0);
    scene.sql(&format!("UPDATE sender_secrets SET computer = '{LAPTOP}'"));
    assert_eq!(scene.told(LAPTOP).secret_ids, []);
    assert_eq!(scene.why(FIRST, secret(1)), Some(NotOpened::NoSecret));
}

#[test]
fn an_answer_changes_only_what_it_names() {
    let scene = Scene::new(&[(FIRST, secret(1))]);
    let before = scene.told(STUDIO);
    scene.brings(STUDIO, &[]);
    assert_eq!(scene.told(STUDIO), before);
    // A key that the computer hasn't named itself is passed over.
    scene.names(STUDIO, &[FIRST], 0);
    scene.brings(STUDIO, &[(SECOND, secret(2))]);
    assert_eq!(
        (scene.told(STUDIO), scene.count()),
        (before.clone().without(SECOND), 1)
    );
    // So is everything from another pairing, and from a computer that nobody knows.
    let alerts = &scene.phone.alerts;
    for (name, pairing) in [(STUDIO, PAIRING + 1), (LAPTOP, PAIRING)] {
        let new = [SenderSecret {
            key_id: FIRST.id(),
            secret: Zeroizing::new(secret(3)),
        }];
        let put = alerts.put_secrets(&known_key(), WRAPPED, &name.into(), pairing, &new);
        assert_eq!(put, Ok(()));
    }
    assert_eq!(scene.count(), 1);
}

trait Without {
    fn without(self, key: Signer) -> Self;
}

impl Without for Acknowledgement {
    fn without(mut self, key: Signer) -> Self {
        self.ids.retain(|id| *id != key.id());
        self
    }
}

/// The write says that it's done, and the secret isn't there, or isn't what was written.
#[test]
fn a_secret_that_cant_be_read_back_is_never_in_the_file() {
    for trigger in [
        "BEFORE INSERT ON sender_secrets BEGIN SELECT RAISE(IGNORE); END",
        "AFTER INSERT ON sender_secrets BEGIN UPDATE sender_secrets SET sealed = zeroblob(72); END",
    ] {
        let scene = Scene::new(&[(FIRST, secret(1))]);
        let before = scene.told(STUDIO);
        scene.sql(&format!("CREATE TRIGGER strange {trigger}"));
        let put = scene.tries_to_bring(STUDIO, &[(SECOND, secret(2))]);
        assert_eq!(put, Err(Error::SealBroken));
        scene.sql("DROP TRIGGER strange");
        assert_eq!((scene.told(STUDIO), scene.count()), (before, 1));
    }
}

#[test]
fn a_secret_is_nowhere_in_the_open() {
    let marked: Secret = std::array::from_fn(|at| at as u8 ^ 0xA5);
    let scene = Scene::new(&[(FIRST, marked)]);
    let names = ["alerts.db", "alerts.db-wal"];
    let bytes = names
        .map(|name| fs::read(scene.phone.folder.file(name)).unwrap_or_default())
        .concat();
    // Any eight bytes in a row would be too many.
    for part in marked.windows(8) {
        assert!(!bytes.windows(8).any(|other| other == part));
    }
}

// How long one stays

#[test]
fn an_earlier_secret_goes_seven_days_after_the_computer_has_surely_let_go_of_it() {
    let scene = Scene::new(&[(FIRST, secret(1))]);
    let first = scene.told(STUDIO);
    scene.takes(STUDIO, &first, 0);
    // The computer has another one, and nobody knows whether it has heard that the phone knows it.
    scene.brings(STUDIO, &[(FIRST, secret(2))]);
    let second = scene.told(STUDIO);
    assert_ne!(first, second);
    let away = 40 * DAY;
    scene.names(STUDIO, &[FIRST, SECOND], away);
    // The answer to the earlier acknowledgement comes late.
    scene.takes(STUDIO, &first, away);
    scene.names(STUDIO, &[FIRST, SECOND], away + KEPT);
    assert_eq!(scene.why(FIRST, secret(1)), None);
    // Now it's sure. What was counted before doesn't count.
    let sure = away + KEPT + 3 * DAY;
    scene.takes(STUDIO, &second, sure);
    scene.names(STUDIO, &[FIRST, SECOND], sure + KEPT - 1);
    assert_eq!(scene.why(FIRST, secret(1)), None);
    scene.names(STUDIO, &[FIRST, SECOND], sure + KEPT);
    assert_eq!(scene.why(FIRST, secret(1)), Some(NotOpened::Broken));
    // The one that counts never goes by time, not even when the computer has taken an acknowledgement without it.
    let none = Acknowledgement {
        secret_ids: Vec::new(),
        ..second.clone()
    };
    scene.takes(STUDIO, &none, sure + KEPT);
    scene.names(STUDIO, &[FIRST, SECOND], sure + 9 * KEPT);
    assert_eq!((scene.told(STUDIO), scene.count()), (second, 1));
}

/// A vault that was set back to an earlier state has its earlier secret again.
#[test]
fn a_secret_that_comes_back_counts_again() {
    let scene = Scene::new(&[(FIRST, secret(1))]);
    let first = scene.told(STUDIO);
    scene.brings(STUDIO, &[(FIRST, secret(2))]);
    scene.takes(STUDIO, &scene.told(STUDIO), 0);
    scene.names(STUDIO, &[FIRST, SECOND], 5 * DAY);
    scene.brings(STUDIO, &[(FIRST, secret(1))]);
    assert_eq!(scene.told(STUDIO), first);
    scene.names(STUDIO, &[FIRST, SECOND], 30 * DAY);
    for number in [1, 2] {
        assert_eq!(scene.why(FIRST, secret(number)), None, "{number}");
    }
}

#[test]
fn a_computer_that_never_confirms_fills_no_file() {
    let scene = Scene::new(&[(FIRST, secret(1)), (SECOND, secret(50))]);
    scene.names(LAPTOP, &[FIRST], 0);
    scene.brings(LAPTOP, &[(FIRST, secret(60))]);
    for number in 2..=12 {
        scene.brings(STUDIO, &[(FIRST, secret(number)), (SECOND, secret(50))]);
    }
    // The one that counts for each key, eight earlier ones, and that of the other computer.
    assert_eq!(scene.count(), 2 + 8 + 1);
    let opens = |number| scene.why(FIRST, secret(number)).is_none();
    let there: Vec<u8> = (1..=12).filter(|number| opens(*number)).collect();
    assert_eq!(there, Vec::from_iter(4..=12));
    assert_eq!(scene.why(SECOND, secret(50)), None);
    assert!(opens(60));
}

#[test]
fn a_secret_goes_with_its_key_and_with_its_computer() {
    let scene = Scene::new(&[(FIRST, secret(1)), (SECOND, secret(2))]);
    scene.names(STUDIO, &[SECOND], 0);
    scene.names(STUDIO, &[SECOND], KEPT - 1);
    assert_eq!(scene.why(FIRST, secret(1)), None);
    scene.names(STUDIO, &[SECOND], KEPT);
    assert_eq!(scene.why(FIRST, secret(1)), Some(NotOpened::UnknownSender));
    assert_eq!(scene.count(), 1);
    let studio: ComputerKey = STUDIO.into();
    scene
        .phone
        .alerts
        .forget_computer(&studio, PAIRING)
        .unwrap();
    assert_eq!(scene.count(), 0);
}

// The key of the file

/// The phone has joined its account anew. Under a new key for the file, no alert could be opened that is on its way with a secret.
#[test]
fn a_new_key_of_the_phone_comes_in_under_the_files_own_key_and_the_secrets_stay() {
    let scene = Scene::new(&[(FIRST, secret(1))]);
    let keys = [phone_key([0x44; 32]), phone_key(PHONE_KEY)];
    let alerts = &scene.phone.alerts;
    alerts.put_phone_keys(&known_key(), WRAPPED, &keys).unwrap();
    assert_eq!(scene.why(FIRST, secret(1)), None);
    assert_eq!(scene.told(STUDIO).secret_ids.len(), 1);
}

#[test]
fn when_android_has_lost_the_files_key_the_secrets_go_and_come_again() {
    let scene = Scene::new(&[(FIRST, secret(1))]);
    let alerts = &scene.phone.alerts;
    let other = || OpenKey::from_unwrapped(Zeroizing::new(vec![7; 32])).unwrap();
    let keys: [PhoneKey; 1] = [phone_key(PHONE_KEY)];
    alerts.put_phone_keys(&other(), b"another", &keys).unwrap();
    assert_eq!(scene.count(), 0);
    let told = alerts.acknowledgement(&STUDIO.into(), PAIRING, Some(&other()));
    assert_eq!(told.unwrap().unwrap().secret_ids, []);
    // Something that was sealed with the old key never comes in.
    let late = scene.tries_to_bring(STUDIO, &[(FIRST, secret(1))]);
    assert_eq!((late, scene.count()), (Err(Error::SealBroken), 0));
    let new = [SenderSecret {
        key_id: FIRST.id(),
        secret: Zeroizing::new(secret(1)),
    }];
    let put = alerts.put_secrets(&other(), b"another", &STUDIO.into(), PAIRING, &new);
    assert_eq!((put, scene.count()), (Ok(()), 1));
}
