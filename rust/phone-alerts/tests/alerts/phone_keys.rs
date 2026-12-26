//! The phone's own keys: which one a computer hears of, and how long an earlier one stays.

use std::collections::BTreeMap;

use cortexkit_push_seal::PresharedSecret;
use phone_alerts::{
    Acknowledgement, Alerts, Error, OpenKey, PhoneKey, SenderKey, SenderKeys, SenderSecret,
    Zeroizing,
};
use phone_merge::ComputerKey;
use rusqlite::Connection;

use crate::support::*;
use crate::system::runs_faster;

const KEPT: i64 = 7 * 24 * HOUR;

fn key(number: u8) -> PhoneKey {
    phone_key([number + 0x40; 32])
}

fn public(number: u8) -> String {
    key(number).public
}

fn put_keys(alerts: &Alerts, keys: &[u8]) {
    let keys: Vec<PhoneKey> = keys.iter().map(|number| key(*number)).collect();
    alerts.put_phone_keys(&known_key(), WRAPPED, &keys).unwrap();
}

/// The first computer has said what its key is, and whether it takes the phone's.
fn session(alerts: &Alerts, takes_seal_key: bool, steady: i64) -> Option<Acknowledgement> {
    let answer = SenderKeys {
        computer: &computer(STUDIO),
        pairing: PAIRING,
        machine: None,
        keys: &[SenderKey {
            id: &FIRST.id(),
            public_key: FIRST.public,
        }],
        takes_seal_key,
        steady,
    };
    alerts.put_sender_keys(&answer).unwrap()
}

fn takes(alerts: &Alerts, number: u8) {
    (alerts.phone_key_was_taken(&computer(STUDIO), PAIRING, &public(number))).unwrap();
}

/// Those that go now, as the numbers from 0 on.
fn goes(alerts: &Alerts, paired: &[(ComputerKey, i64)], steady: i64) -> Vec<u8> {
    let mut gone = Vec::new();
    let delete = |keys: &[String]| {
        gone.extend((0..10).filter(|number| keys.contains(&public(*number))));
        Ok(())
    };
    alerts.let_old_keys_go(paired, steady, delete).unwrap();
    gone
}

fn studio() -> Vec<(ComputerKey, i64)> {
    vec![(computer(STUDIO), PAIRING)]
}

// The acknowledgement

#[test]
fn a_computer_hears_the_newest_key_that_is_in_the_file_if_it_takes_one() {
    let folder = Folder::new();
    let alerts = Alerts::new(folder.path(), APP);
    let ids = vec![FIRST.id()];
    // An older one hears what it always did, also before the phone's own key is in the file.
    let without = Acknowledgement {
        ids: ids.clone(),
        seal_key: None,
        secret_ids: Vec::new(),
    };
    assert_eq!(session(&alerts, false, 0), Some(without));
    // The other one waits for the key. Without it in there, the computer would ask the service again.
    assert_eq!(session(&alerts, true, 0), None);
    let now = || {
        alerts
            .acknowledgement(&computer(STUDIO), PAIRING, None)
            .unwrap()
    };
    assert_eq!(now(), None);
    let with = |number| {
        Some(Acknowledgement {
            ids: ids.clone(),
            seal_key: Some(public(number)),
            secret_ids: Vec::new(),
        })
    };
    put_keys(&alerts, &[1]);
    assert_eq!(now(), with(1));
    put_keys(&alerts, &[2, 1]);
    assert_eq!(now(), with(2));
    assert_eq!(session(&alerts, true, 0), with(2));
    // Of another pairing nothing is known.
    let other = alerts.acknowledgement(&computer(STUDIO), PAIRING + 1, None);
    assert_eq!(other, Ok(None));
}

#[test]
fn a_key_that_the_computer_would_refuse_is_never_named() {
    for bad in [
        "00".repeat(32),
        "A1".repeat(32),
        "a1".repeat(31),
        String::new(),
    ] {
        let folder = Folder::new();
        let alerts = Alerts::new(folder.path(), APP);
        let bad = PhoneKey {
            public: bad,
            ..key(1)
        };
        alerts
            .put_phone_keys(&known_key(), WRAPPED, &[bad])
            .unwrap();
        assert_eq!(session(&alerts, true, 0), None);
    }
}

/// The write says that it's done, and the key isn't there, or isn't what was written.
#[test]
fn a_key_that_cant_be_read_back_is_never_in_the_file() {
    for trigger in [
        "BEFORE INSERT ON phone_keys BEGIN SELECT RAISE(IGNORE); END",
        "AFTER INSERT ON phone_keys BEGIN UPDATE phone_keys SET sealed = zeroblob(72); END",
    ] {
        let folder = Folder::new();
        let alerts = Alerts::new(folder.path(), APP);
        put_keys(&alerts, &[1]);
        let sql = |change: &str| {
            let connection = Connection::open(folder.file("alerts.db")).unwrap();
            connection.execute_batch(change).unwrap();
        };
        sql(&format!("CREATE TRIGGER strange {trigger}"));
        let keys = [key(2), key(1)];
        let put = alerts.put_phone_keys(&known_key(), b"another", &keys);
        assert_eq!(put, Err(Error::SealBroken));
        sql("DROP TRIGGER strange");
        // Everything is as it was.
        assert_eq!(alerts.key().unwrap().as_deref(), Some(WRAPPED));
        assert_eq!(alerts.has_phone_keys(&[public(1)]), Ok(true));
        let named = session(&alerts, true, 0).unwrap().seal_key;
        assert_eq!(named, Some(public(1)));
    }
}

// How long an earlier key stays

#[test]
fn an_earlier_key_goes_seven_days_after_the_last_computer_has_taken_a_newer_one() {
    let folder = Folder::new();
    let alerts = Alerts::new(folder.path(), APP);
    put_keys(&alerts, &[1]);
    session(&alerts, true, 0);
    takes(&alerts, 1);
    put_keys(&alerts, &[2, 1]);
    // It's away for a month and still seals with the first one.
    assert_eq!(goes(&alerts, &studio(), 30 * 24 * HOUR), [0; 0]);
    let met = 31 * 24 * HOUR;
    session(&alerts, true, met);
    assert_eq!(
        goes(&alerts, &studio(), met + KEPT),
        [0; 0],
        "it hasn't said that it has it"
    );
    let met = met + KEPT;
    takes(&alerts, 2);
    assert_eq!(goes(&alerts, &studio(), met), [0; 0]);
    assert_eq!(goes(&alerts, &studio(), met + KEPT - 1), [0; 0]);
    assert_eq!(goes(&alerts, &studio(), met + KEPT), [1]);
    // Once, and never the newest one.
    assert_eq!(goes(&alerts, &studio(), met + 9 * KEPT), [0; 0]);
    assert_eq!(alerts.has_phone_keys(&[public(2)]), Ok(true));
}

/// It asks the service for the key, and the service has the newest one as soon as the file has it.
#[test]
fn a_computer_that_takes_no_key_holds_nothing_back_until_it_does() {
    let folder = Folder::new();
    let alerts = Alerts::new(folder.path(), APP);
    put_keys(&alerts, &[1]);
    session(&alerts, false, 0);
    put_keys(&alerts, &[2, 1]);
    assert_eq!(goes(&alerts, &studio(), HOUR), [0; 0]);
    assert_eq!(goes(&alerts, &studio(), HOUR + KEPT - 1), [0; 0]);
    // An update of the computer. It counts like the others now, and the seven days begin anew.
    session(&alerts, true, HOUR + KEPT - 1);
    assert_eq!(goes(&alerts, &studio(), 3 * KEPT), [0; 0]);
    takes(&alerts, 2);
    assert_eq!(goes(&alerts, &studio(), 3 * KEPT), [0; 0]);
    // An older version comes back there. It can't read what the newer one has noted, but the next update will.
    put_keys(&alerts, &[3, 2, 1]);
    session(&alerts, false, 4 * KEPT);
    assert_eq!(
        goes(&alerts, &studio(), 9 * KEPT),
        [1],
        "it has taken the second one"
    );
    assert_eq!(goes(&alerts, &studio(), 19 * KEPT), [0; 0]);
}

#[test]
fn one_that_is_unpaired_holds_nothing_and_one_that_is_unknown_holds_everything() {
    let folder = Folder::new();
    let alerts = Alerts::new(folder.path(), APP);
    put_keys(&alerts, &[1]);
    session(&alerts, true, 0);
    takes(&alerts, 1);
    put_keys(&alerts, &[2, 1]);
    let other = (computer(LAPTOP), PAIRING + 1);
    // The file has never heard of the second one.
    alerts.forget_computer(&computer(STUDIO), PAIRING).unwrap();
    let only_other = [other.clone()];
    assert_eq!(goes(&alerts, &only_other, 0), [0; 0]);
    assert_eq!(goes(&alerts, &only_other, 3 * KEPT), [0; 0]);
    // It's unpaired, too, and nobody has told the file yet.
    assert_eq!(goes(&alerts, &[], 3 * KEPT), [0; 0]);
    // A new one within the seven days.
    assert_eq!(goes(&alerts, &only_other, 4 * KEPT - 1), [0; 0]);
    assert_eq!(goes(&alerts, &[], 4 * KEPT), [0; 0]);
    assert_eq!(goes(&alerts, &[], 5 * KEPT), [1]);
}

#[test]
fn what_a_computer_has_taken_in_an_earlier_pairing_counts_no_more() {
    let folder = Folder::new();
    let alerts = Alerts::new(folder.path(), APP);
    put_keys(&alerts, &[2, 1]);
    session(&alerts, true, 0);
    takes(&alerts, 2);
    let again = [(computer(STUDIO), PAIRING + 1)];
    assert_eq!(goes(&alerts, &again, 0), [0; 0]);
    // The answer from before comes late.
    takes(&alerts, 2);
    assert_eq!(goes(&alerts, &again, 9 * KEPT), [0; 0]);
}

/// Only the file of the alerts knows what the computers have taken. Without it, all of them may have any key.
#[test]
fn a_lost_file_lets_no_key_go() {
    let folder = Folder::new();
    let alerts = Alerts::new(folder.path(), APP);
    put_keys(&alerts, &[3, 1, 2]);
    assert_eq!(goes(&alerts, &studio(), 9 * KEPT), [0; 0]);
    session(&alerts, true, 9 * KEPT);
    takes(&alerts, 3);
    assert_eq!(goes(&alerts, &studio(), 9 * KEPT), [0; 0]);
    let mut gone = goes(&alerts, &studio(), 10 * KEPT);
    gone.sort();
    assert_eq!(gone, [1, 2]);
}

/// The originals go first. Whatever ends in between, the same keys are found again.
#[test]
fn a_key_that_couldnt_be_deleted_where_it_belongs_stays_here_too() {
    let folder = Folder::new();
    let alerts = Alerts::new(folder.path(), APP);
    put_keys(&alerts, &[2, 1]);
    assert_eq!(goes(&alerts, &[], 0), [0; 0]);
    let refused = alerts.let_old_keys_go(&[], KEPT, |_| Err(Error::Full));
    assert_eq!(refused, Err(Error::Full));
    assert_eq!(alerts.has_phone_keys(&[public(2), public(1)]), Ok(true));
    assert_eq!(goes(&alerts, &[], KEPT), [1]);
}

// Whatever happens

/// A computer, as it is and as the phone doesn't know it.
struct Computer {
    name: &'static str,
    /// The number of its pairing, if it's paired.
    pairing: Option<i64>,
    /// Its version takes the key of the phone from the phone.
    takes: bool,
    /// The key that the phone has told it. An older version doesn't look at it and doesn't lose it either.
    note: Option<u8>,
    /// The secret that its vault has for this phone, if it has one.
    secret: Option<Secret>,
    /// The one that the phone has told it. It goes along with `note`.
    secret_note: Option<Secret>,
    /// The secrets that the phone has got from it, the newest last.
    brought: Vec<Secret>,
    /// Those of them that the file has lost since, with everything that was sealed with it.
    lost: Vec<Secret>,
    /// The file has lost what it knew of this computer, and they haven't met since.
    is_forgotten: bool,
    /// Until when it could have sealed with each key, and with which secret.
    sealed: BTreeMap<(u8, Option<Secret>), i64>,
}

type Secret = [u8; 32];

impl Computer {
    /// The phone promises to open what is sealed with it.
    fn may_be_asked_for(&self, secret: &Secret) -> bool {
        let newer = self.brought.iter().rev().position(|its| its == secret);
        // The one that counts, and eight earlier ones.
        newer.is_some_and(|newer| newer <= 8) && !self.lost.contains(secret)
    }

    /// Nobody can open any of its secrets any more. It goes on with the one that it has noted until they meet.
    fn has_lost_its_secrets(&mut self) {
        self.lost = self.brought.clone();
    }
}

struct World {
    folder: Folder,
    alerts: Alerts,
    now: i64,
    started: i64,
    computers: Vec<Computer>,
    /// The keys in `sent.db`, the newest first. The service has that one.
    phone: Vec<u8>,
    /// Those that were in the file of the alerts at some time. Before that, an alert shows its fixed text.
    known: Vec<u8>,
    last_key: u8,
    last_pairing: i64,
    last_secret: u64,
    /// The key of the file. Android can lose it, and then there's another one.
    file_key: u8,
}

impl World {
    fn new(computers: usize) -> Self {
        let folder = Folder::new();
        let names = [STUDIO, LAPTOP, "ab"];
        let computers = (names.into_iter().zip(1..).take(computers))
            .map(|(name, pairing)| Computer {
                name,
                pairing: Some(pairing),
                takes: pairing != 2,
                note: None,
                secret: None,
                secret_note: None,
                brought: Vec::new(),
                lost: Vec::new(),
                is_forgotten: false,
                sealed: BTreeMap::new(),
            })
            .collect();
        let mut world = Self {
            alerts: Alerts::new(folder.path(), APP),
            folder,
            now: 100 * HOUR,
            started: 0,
            computers,
            phone: vec![0],
            known: Vec::new(),
            last_key: 0,
            last_pairing: 3,
            last_secret: 0,
            file_key: 1,
        };
        world.puts_its_keys();
        world
    }

    fn steady(&self) -> i64 {
        self.now - self.started
    }

    fn paired(&self) -> Vec<(ComputerKey, i64)> {
        let paired = self.computers.iter();
        paired
            .filter_map(|its| Some((its.name.into(), its.pairing?)))
            .collect()
    }

    /// Each paired computer could seal right now.
    fn seals(&mut self) {
        for computer in &mut self.computers {
            if computer.pairing.is_some() {
                let key = computer.note.filter(|_| computer.takes);
                let key = key.unwrap_or(self.phone[0]);
                let secret = computer.secret_note.filter(|_| computer.takes);
                computer.sealed.insert((key, secret), self.now);
            }
        }
    }

    /// The core has looked whether the copies are there.
    fn puts_its_keys(&mut self) {
        let names: Vec<String> = self.phone.iter().map(|key| public(*key)).collect();
        if !self.alerts.has_phone_keys(&names).unwrap() {
            let (key, wrapped) = self.key_of_the_file();
            let keys: Vec<PhoneKey> = self.phone.iter().map(|number| self::key(*number)).collect();
            self.alerts.put_phone_keys(&key, &wrapped, &keys).unwrap();
        }
        self.known.extend(&self.phone);
    }

    /// The key itself, and what Android has made of it.
    fn key_of_the_file(&self) -> (OpenKey, Vec<u8>) {
        let key = OpenKey::from_unwrapped(Zeroizing::new(vec![self.file_key; 32]));
        (key.unwrap(), vec![self.file_key])
    }

    /// Asks the vault for its secrets, in a session that is safe enough for it.
    fn asks_for_the_secret(&mut self, at: usize) {
        let (key, wrapped) = self.key_of_the_file();
        let computer = &mut self.computers[at];
        let Some(secret) = computer.secret else {
            return;
        };
        let secrets = [SenderSecret {
            key_id: FIRST.id(),
            secret: Zeroizing::new(secret),
        }];
        let (its, pairing) = (computer.name.into(), computer.pairing.unwrap());
        self.alerts
            .put_secrets(&key, &wrapped, &its, pairing, &secrets)
            .unwrap();
        computer.brought.retain(|its| *its != secret);
        computer.brought.push(secret);
        computer.lost.retain(|its| *its != secret);
    }

    /// Whether an alert shows its text that this computer seals like this.
    fn opens(&self, key: &str, secret: Option<Secret>) -> bool {
        let text = with(
            &question("a", 5, "Which?"),
            serde_json::json!({"machineId": null}),
        );
        let text = text.to_string();
        let sealed = match secret {
            Some(secret) => FIRST.seal_with(key, secret, text.as_bytes()),
            None => FIRST.seal_to(key, text.as_bytes()),
        };
        let sent = envelope("delivery", "a", &base64(&sealed));
        let now = phone_alerts::Now {
            steady: self.steady(),
            real: NOW,
        };
        let tags: [&str; 0] = [];
        let key = self.key_of_the_file().0;
        let answer = self.alerts.alert(&sent, Some(&key), &tags, now);
        shown(answer.action).not_opened.is_none()
    }

    /// The app can end before the originals are deleted, after that, or not at all.
    fn lets_keys_go(&mut self, random: &mut Random) {
        let ends = random.below(6);
        let paired = self.paired();
        let phone = &mut self.phone;
        let gone = self
            .alerts
            .let_old_keys_go(&paired, self.now - self.started, |keys| {
                if ends != 0 {
                    phone.retain(|key| !keys.contains(&public(*key)));
                }
                match ends {
                    0 | 1 => Err(Error::Full),
                    _ => Ok(()),
                }
            });
        assert!(gone.is_ok() || ends < 2);
    }

    fn in_the_file(&self) -> Vec<String> {
        let connection = Connection::open(self.folder.file("alerts.db")).unwrap();
        let mut statement = connection.prepare("SELECT public FROM phone_keys").unwrap();
        let rows = statement.query_map([], |row| row.get(0)).unwrap();
        rows.map(Result::unwrap).collect()
    }

    fn session(&mut self, at: usize, random: &mut Random, always: bool) -> &'static str {
        let computer = &mut self.computers[at];
        let Some(pairing) = computer.pairing else {
            return "a computer that isn't paired";
        };
        let answer = SenderKeys {
            computer: &computer.name.into(),
            pairing,
            machine: None,
            keys: &[SenderKey {
                id: &FIRST.id(),
                public_key: FIRST.public,
            }],
            takes_seal_key: computer.takes,
            steady: self.now - self.started,
        };
        let what = self.alerts.put_sender_keys(&answer).unwrap().unwrap();
        assert_eq!(what.seal_key.is_some(), computer.takes);
        assert_eq!(what.secret_ids, []);
        let is_forgotten = std::mem::take(&mut computer.is_forgotten);
        let Some(named) = what.seal_key else {
            if is_forgotten {
                // The file was lost while an older version ran there. It can't know that a newer one has once noted a key, so
                // it doesn't keep that key, and this test doesn't ask for it.
                computer.note = None;
                computer.secret_note = None;
            }
            return "a session with an older computer";
        };
        assert!(self.in_the_file().contains(&named), "it isn't in the file");
        // Not every session is safe enough to ask, and the question can get lost.
        if always || random.below(2) == 0 {
            self.asks_for_the_secret(at);
        }
        let its: ComputerKey = self.computers[at].name.into();
        let file_key = self.key_of_the_file().0;
        let what = self.alerts.acknowledgement(&its, pairing, Some(&file_key));
        let secret_ids = what.unwrap().unwrap().secret_ids;
        let computer = &self.computers[at];
        let id_of = |secret: &Secret| hex(&PresharedSecret::from_bytes(secret).id());
        let told = computer
            .brought
            .last()
            .filter(|its| !computer.lost.contains(its));
        let expected = told.map(|secret| (FIRST.id(), id_of(secret)));
        assert_eq!(secret_ids, Vec::from_iter(expected));
        let told = told.copied();
        if let Some(secret) = told {
            assert!(
                self.opens(&named, Some(secret)),
                "nobody can open what is sealed with it"
            );
        }
        let ends = if always { 3 } else { random.below(4) };
        if ends == 0 {
            return "a session whose acknowledgement gets lost";
        }
        let taken = self.phone.iter().find(|key| public(**key) == named);
        let computer = &mut self.computers[at];
        computer.note = Some(*taken.expect("it's one of the phone's"));
        computer.secret_note = told;
        if ends == 1 {
            return "a session whose answer gets lost";
        }
        (self
            .alerts
            .phone_key_was_taken(&computer.name.into(), pairing, &named))
        .unwrap();
        let steady = self.now - self.started;
        (self
            .alerts
            .secrets_were_taken(&its, pairing, &secret_ids, steady))
        .unwrap();
        self.lets_keys_go(random);
        "a session"
    }

    fn step(&mut self, random: &mut Random) -> &'static str {
        let at = random.below(self.computers.len());
        match random.below(19) {
            0..5 => self.session(at, random, false),
            5..8 => {
                self.now += random.below(60 * HOUR as usize) as i64;
                "some hours"
            }
            8 => {
                self.now += random.below(100 * HOUR as usize) as i64;
                self.started = self.now - random.below(30 * HOUR as usize) as i64;
                self.starts();
                self.lets_keys_go(random);
                self.puts_its_keys();
                "a start of the phone"
            }
            9 | 10 => {
                self.starts();
                self.lets_keys_go(random);
                self.puts_its_keys();
                "a start of the app"
            }
            11 if self.phone.len() < 6 => {
                self.last_key += 1;
                self.phone.insert(0, self.last_key);
                if random.below(4) == 0 {
                    return "a new key that isn't in the file yet";
                }
                self.puts_its_keys();
                "a new key"
            }
            12 => {
                let computer = &mut self.computers[at];
                computer.takes = !computer.takes;
                "another version on a computer"
            }
            13 => {
                let computer = &mut self.computers[at];
                let Some(pairing) = computer.pairing.take() else {
                    return "nothing";
                };
                computer.note = None;
                computer.secret_note = None;
                computer.brought.clear();
                computer.sealed.clear();
                // The app can end before the file hears of it.
                if random.below(3) > 0 {
                    (self.alerts.forget_computer(&computer.name.into(), pairing)).unwrap();
                }
                "the end of a pairing"
            }
            14 => {
                self.last_pairing += 1;
                let computer = &mut self.computers[at];
                computer.pairing = Some(self.last_pairing);
                computer.note = None;
                computer.secret_note = None;
                // The file throws away what it has of the pairing before, as soon as it hears of this one.
                computer.has_lost_its_secrets();
                "a new pairing"
            }
            15 if random.below(3) == 0 => {
                self.alerts.delete_everything().unwrap();
                self.puts_its_keys();
                for computer in &mut self.computers {
                    computer.is_forgotten = true;
                    computer.has_lost_its_secrets();
                }
                "a lost file"
            }
            16 | 17 => {
                self.last_secret += 1;
                let mut secret = [0; 32];
                secret[..8].copy_from_slice(&self.last_secret.to_be_bytes());
                let computer = &mut self.computers[at];
                if random.below(5) == 0 {
                    computer.secret = None;
                    return "a vault without a secret";
                }
                computer.secret = Some(secret);
                "another secret in a vault"
            }
            18 if random.below(3) == 0 => {
                // Android says that it's gone for good.
                self.file_key += 1;
                let (key, wrapped) = self.key_of_the_file();
                let keys: Vec<PhoneKey> =
                    self.phone.iter().map(|number| self::key(*number)).collect();
                self.alerts.put_phone_keys(&key, &wrapped, &keys).unwrap();
                self.known.extend(&self.phone);
                for computer in &mut self.computers {
                    computer.has_lost_its_secrets();
                }
                "a lost key of the file"
            }
            _ => "nothing",
        }
    }

    fn starts(&mut self) {
        self.alerts = Alerts::new(&self.folder.file("elsewhere"), APP);
        self.alerts = Alerts::new(self.folder.path(), APP);
    }

    fn check(&self, random: &mut Random, story: &[&str]) {
        let file = self.in_the_file();
        for computer in self.computers.iter().filter(|its| its.pairing.is_some()) {
            for ((key, secret), at) in &computer.sealed {
                if self.now - at >= KEPT || !self.known.contains(key) {
                    continue;
                }
                let name = public(*key);
                assert!(file.contains(&name), "key {key} is gone after {story:?}");
                if secret.is_some_and(|its| !computer.may_be_asked_for(&its)) {
                    continue;
                }
                // To open each of them would take too long.
                let (its, pairing) = (computer.name.into(), computer.pairing.unwrap());
                let is_known = self.alerts.acknowledgement(&its, pairing, None).unwrap();
                let often = if secret.is_some() { 4 } else { 20 };
                if is_known.is_some() && random.below(often) == 0 {
                    assert!(self.opens(&name, *secret), "{secret:?} after {story:?}");
                }
            }
        }
    }

    /// How many secrets the file has.
    fn secrets(&self) -> usize {
        let connection = Connection::open(self.folder.file("alerts.db")).unwrap();
        let query = "SELECT count(*) FROM sender_secrets";
        let count: i64 = connection.query_row(query, [], |row| row.get(0)).unwrap();
        count as usize
    }
}

#[test]
fn what_any_computer_could_have_sealed_in_the_last_seven_days_can_be_opened() {
    if runs_faster(
        "phone_keys::what_any_computer_could_have_sealed_in_the_last_seven_days_can_be_opened",
    ) {
        return;
    }
    let (mut replaced, mut with_a_secret) = (0, 0);
    for case in 0..60 {
        let mut random = Random(case);
        let mut world = World::new(2 + case as usize % 2);
        let mut story = Vec::new();
        for _ in 0..120 {
            world.seals();
            story.push(world.step(&mut random));
            world.seals();
            let last = &story[story.len().saturating_sub(12)..];
            world.check(&mut random, last);
        }
        // And in the end every earlier key goes, or they would pile up.
        world.puts_its_keys();
        for at in 0..world.computers.len() {
            world.computers[at].takes = true;
            world.session(at, &mut random, true);
        }
        for _ in 0..20 {
            world.now += KEPT;
            world.lets_keys_go(&mut random);
        }
        for at in 0..world.computers.len() {
            world.session(at, &mut random, true);
        }
        assert!(world.secrets() <= world.computers.len(), "case {case}");
        with_a_secret += world.secrets();
        assert_eq!(world.phone.len(), 1, "case {case}: {story:?}");
        assert_eq!(world.in_the_file(), [public(world.phone[0])]);
        replaced += u32::from(world.last_key);
    }
    assert!(replaced > 100, "only {replaced} keys were ever replaced");
    assert!(
        with_a_secret > 60,
        "only {with_a_secret} computers had a secret"
    );
}
