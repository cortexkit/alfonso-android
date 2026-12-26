//! The keys of the computers, over many answers, starts, pairings and jumps of the clock.

use std::collections::BTreeMap;

use cortexkit_push_seal::sender_key_id;
use phone_alerts::{Alerts, KeysRefused, SenderKey, SenderKeys};
use phone_merge::ComputerKey;
use rusqlite::Connection;

use crate::support::*;
use crate::system::runs_faster;

const KEPT: i64 = 7 * 24 * HOUR;

/// A key that nobody has the other half of. Here it only has to be named.
fn key(number: u8) -> (String, String) {
    let public = [number + 1; 32];
    (hex(&sender_key_id(&public)), hex(&public))
}

struct World {
    folder: Folder,
    alerts: Alerts,
    /// The time that has really passed. Nobody in the app knows it.
    now: i64,
    /// When the phone was last started, by that time.
    started: i64,
    /// The number of the pairing with each computer, and whether it's over.
    pairings: BTreeMap<&'static str, (i64, bool)>,
    /// What each computer was last told that the phone has.
    told: BTreeMap<&'static str, Vec<String>>,
    /// When the phone has last said so of each key, in the pairing that is there now.
    said: BTreeMap<(&'static str, String), i64>,
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        Self {
            alerts: Alerts::new(folder.path(), APP),
            folder,
            now: 100 * HOUR,
            started: 0,
            pairings: BTreeMap::from([(STUDIO, (1, false)), (LAPTOP, (2, false))]),
            told: BTreeMap::new(),
            said: BTreeMap::new(),
        }
    }

    fn answer(
        &self,
        of: &str,
        pairing: i64,
        keys: &[(String, String)],
    ) -> Result<Vec<String>, KeysRefused> {
        let computer: ComputerKey = of.into();
        let keys: Vec<SenderKey> = (keys.iter())
            .map(|(id, public_key)| SenderKey { id, public_key })
            .collect();
        let answer = SenderKeys {
            computer: &computer,
            pairing,
            machine: None,
            keys: &keys,
            takes_seal_key: false,
            steady: self.now - self.started,
        };
        self.alerts.put_sender_keys(&answer).map(ids_alone)
    }

    /// An answer in the pairing that is there. What comes back is acknowledged at once.
    fn hears(&mut self, of: &'static str, keys: &[(String, String)]) {
        let (pairing, is_over) = self.pairings[of];
        let Ok(kept) = self.answer(of, pairing, keys) else {
            return;
        };
        assert!(!is_over);
        assert!(!kept.is_empty());
        for id in &kept {
            assert!(keys.iter().any(|key| key.0 == *id), "it wasn't named");
            self.said.insert((of, id.clone()), self.now);
        }
        self.told.insert(of, kept);
    }

    fn sql(&self, change: &str) {
        let connection = Connection::open(self.folder.file("alerts.db")).unwrap();
        connection.execute_batch(change).unwrap();
    }

    /// The short ids of the keys that open an alert of this computer.
    fn in_the_file(&self, of: &str) -> Vec<String> {
        let connection = Connection::open(self.folder.file("alerts.db")).unwrap();
        let query = "SELECT hex(key_id) FROM sender_keys WHERE computer = ?1";
        let Ok(mut statement) = connection.prepare(query) else {
            return Vec::new();
        };
        let ids = statement.query_map([of], |row| row.get::<_, String>(0));
        ids.unwrap().map(|id| id.unwrap().to_lowercase()).collect()
    }

    /// Whether anything of this pairing has come into the file. Before that, nobody could know there that an older one is over.
    fn has_heard_of(&self, of: &str, pairing: i64) -> bool {
        let connection = Connection::open(self.folder.file("alerts.db")).unwrap();
        let query = "SELECT EXISTS (SELECT 1 FROM computers WHERE computer = ?1 AND pairing = ?2)";
        let has = connection.query_row(query, rusqlite::params![of, pairing], |row| row.get(0));
        has.unwrap()
    }

    fn forgets(&mut self, of: &'static str) {
        self.told.remove(of);
        self.said.retain(|(computer, _), _| *computer != of);
    }

    fn check(&self, what: &str) {
        for of in [STUDIO, LAPTOP] {
            let file = self.in_the_file(of);
            for id in self.told.get(of).into_iter().flatten() {
                assert!(
                    file.contains(id),
                    "told of a key that isn't there, after {what}"
                );
            }
            for ((computer, id), at) in &self.said {
                if *computer == of && self.now - at < KEPT {
                    assert!(file.contains(id), "a key went too early, after {what}");
                }
            }
            if self.pairings[of].1 {
                assert_eq!(
                    file.len(),
                    0,
                    "a key of a pairing that is over, after {what}"
                );
            }
        }
    }

    fn step(&mut self, random: &mut Random) -> &'static str {
        let of = [STUDIO, LAPTOP][random.below(2)];
        let (pairing, is_over) = self.pairings[of];
        let some = |random: &mut Random| -> Vec<(String, String)> {
            let first = random.below(5) as u8;
            let count = 1 + random.below(3) as u8;
            (first..first + count)
                .map(|number| key(number % 5))
                .collect()
        };
        match random.below(14) {
            0..4 => {
                let keys = some(random);
                self.hears(of, &keys);
                "an answer"
            }
            4..6 => {
                self.now += random.below(100 * HOUR as usize) as i64;
                "some hours"
            }
            6 => {
                // It was switched off for a while.
                self.now += random.below(140 * HOUR as usize) as i64;
                self.started = self.now - random.below(HOUR as usize) as i64;
                self.alerts = Alerts::new(&self.folder.file("elsewhere"), APP);
                self.alerts = Alerts::new(self.folder.path(), APP);
                "a start of the phone"
            }
            7 => {
                let mut keys = some(random);
                keys[0].0 = "00".repeat(8);
                assert_eq!(self.answer(of, pairing, &keys), Err(KeysRefused::NotAKey));
                assert_eq!(self.answer(of, pairing, &[]), Err(KeysRefused::NoKeys));
                "an answer that can't be read"
            }
            8 => {
                // From the beginning, or after some of the lines were written.
                let table = ["computers", "sender_keys"][random.below(2)];
                self.sql(&format!(
                    "CREATE TRIGGER fails BEFORE INSERT ON {table}
                     BEGIN SELECT RAISE(ABORT, 'a test wants it so'); END"
                ));
                let before = self.in_the_file(of);
                let refused = self.answer(of, pairing, &some(random));
                assert!(matches!(
                    refused,
                    Err(KeysRefused::File(_) | KeysRefused::OldPairing)
                ));
                assert_eq!(self.in_the_file(of), before);
                self.sql("DROP TRIGGER fails");
                "a write that failed"
            }
            9 => {
                // The write says that it's done, and one of the keys isn't there.
                let keys = some(random);
                self.sql(&format!(
                    "CREATE TRIGGER swallows BEFORE INSERT ON sender_keys WHEN hex(NEW.key) = '{}'
                     BEGIN SELECT RAISE(IGNORE); END",
                    keys[0].1.to_uppercase()
                ));
                if keys.len() > 1 {
                    self.hears(of, &keys);
                }
                self.sql("DROP TRIGGER swallows");
                "a write that swallowed a key"
            }
            10 if self.has_heard_of(of, pairing) => {
                // Everything from before, and an answer of the pairing that is over.
                let old = random.below(pairing as usize) as i64;
                let before = self.in_the_file(of);
                let late = self.answer(of, old, &some(random));
                assert_eq!(late, Err(KeysRefused::OldPairing));
                assert_eq!(self.alerts.forget_computer(&of.into(), old), Ok(vec![]));
                assert_eq!(self.in_the_file(of), before);
                "an answer from an older pairing"
            }
            11 if !is_over => {
                self.alerts.forget_computer(&of.into(), pairing).unwrap();
                self.pairings.insert(of, (pairing, true));
                self.forgets(of);
                let late = self.answer(of, pairing, &some(random));
                assert_eq!(late, Err(KeysRefused::OldPairing));
                "the end of a pairing"
            }
            12 => {
                // Also one whose end the file has never heard of, because the app ended just then.
                let highest = self.pairings.values().map(|its| its.0).max().unwrap();
                self.pairings.insert(of, (highest + 1, false));
                self.forgets(of);
                let keys = some(random);
                self.hears(of, &keys);
                assert_eq!(self.in_the_file(of).len(), keys.len());
                "a new pairing"
            }
            _ if random.below(4) == 0 => {
                // The next answer makes the file whole again.
                self.alerts.delete_everything().unwrap();
                self.alerts.key().unwrap();
                for of in [STUDIO, LAPTOP] {
                    self.forgets(of);
                    if self.pairings[of].1 {
                        self.alerts
                            .forget_computer(&of.into(), self.pairings[of].0)
                            .unwrap();
                    }
                }
                "a lost file"
            }
            _ => "nothing",
        }
    }
}

#[test]
fn what_is_acknowledged_is_there_and_stays_for_seven_days_whatever_happens() {
    if runs_faster(
        "senders::what_is_acknowledged_is_there_and_stays_for_seven_days_whatever_happens",
    ) {
        return;
    }
    for case in 0..30 {
        let mut random = Random(case);
        let mut world = World::new();
        world.alerts.key().unwrap();
        // For the message: what has happened last in this case.
        let mut story = Vec::new();
        for _ in 0..80 {
            story.push(world.step(&mut random));
            world.check(&format!("{case}: {story:?}"));
        }
    }
}

/// Time counts only while the phone surely ran.
#[test]
fn a_key_that_isnt_named_any_more_goes_after_seven_days() {
    let mut world = World::new();
    let (old, new) = ([key(1), key(2)], [key(2)]);
    world.hears(STUDIO, &old);
    world.hears(STUDIO, &new);
    let has_both = |world: &World| world.in_the_file(STUDIO).len() == 2;
    world.now += KEPT - 1;
    world.hears(STUDIO, &new);
    assert!(has_both(&world));
    // The answer of any computer looks after all of them.
    world.now += 1;
    world.hears(LAPTOP, &new);
    assert_eq!(world.in_the_file(STUDIO), [new[0].0.clone()]);

    // Over starts of the phone, and it was off for days in between.
    world.hears(STUDIO, &old);
    world.hears(STUDIO, &new);
    for hours in [55, 50, 40, 21] {
        world.now += 7 * 24 * HOUR;
        world.started = world.now - hours * HOUR;
        world.hears(STUDIO, &new);
        assert!(has_both(&world), "166 hours at most");
    }
    world.now += 2 * HOUR;
    world.hears(STUDIO, &new);
    assert!(!has_both(&world));
}

#[test]
fn a_key_that_is_named_again_counts_anew() {
    let mut world = World::new();
    let (both, one) = ([key(1), key(2)], [key(2)]);
    for _ in 0..3 {
        world.hears(STUDIO, &both);
        world.now += KEPT - HOUR;
        world.hears(STUDIO, &one);
        world.now += KEPT - HOUR;
    }
    world.hears(STUDIO, &both);
    assert_eq!(world.told[STUDIO].len(), 2);
}

/// Two answers can reach the storage in another order than their moments were taken. That isn't a start of the phone.
#[test]
fn moments_that_overtake_each_other_take_no_key_away() {
    let mut world = World::new();
    world.hears(STUDIO, &[key(1), key(2)]);
    world.hears(STUDIO, &[key(2)]);
    for back in [1, 1_000, 30_000] {
        world.now -= back;
        world.hears(LAPTOP, &[key(3)]);
        world.now += back;
    }
    assert_eq!(world.in_the_file(STUDIO).len(), 2);
}
