//! The library's part of the test in which the app ends at any moment.

use std::collections::BTreeMap;

use cortexkit_fed_client::control::RegistryStore as _;
use cortexkit_fed_client::enrollment::EnrollmentStore as _;
use cortexkit_fed_client::{ClientStore as _, CredentialStore as _, SendLogState};
use phone_store::sort;

use super::*;
use crate::killed::say;

const KINDS: [&str; 9] = [
    "change", "change", "change", "list", "grant", "ending", "account", "pending", "tidied",
];
/// The computers of the account's list. Those that are paired have other numbers.
const LISTED: [i64; 3] = [-1, -2, -3];

fn machine_id(number: i64) -> [u8; 16] {
    i128::from(number).to_le_bytes()
}

pub struct Child {
    store: LibraryStore,
    clock: Arc<AtomicI64>,
    /// The computers that this child has paired.
    paired: Vec<i64>,
}

impl Child {
    pub fn new(sent: Arc<Sent>, number: i64) -> Self {
        let clock = Arc::new(AtomicI64::new(BEGINNING + number));
        let time = clock.clone();
        let store = LibraryStore::new(sent, Arc::new(move || time.load(Ordering::Relaxed)));
        let me = store.device_keys_or_new().unwrap().public();
        say(format_args!("me {}", me.to_hex()));
        Self {
            store,
            clock,
            paired: vec![],
        }
    }

    pub fn write(&mut self, number: i64, random: &mut Random) {
        // Each number is some minutes after the last one, so that there is something to tidy up.
        self.clock
            .store(BEGINNING + number * HOUR / 20, Ordering::Relaxed);
        let store = &self.store;
        let kind = KINDS[random.below(KINDS.len())];
        if kind == "ending" && self.paired.is_empty() {
            return;
        }
        say(format_args!("try {kind} {number}"));
        match kind {
            "change" => {
                let effect = intent(
                    store,
                    &peer(number % 40, &format!("epoch-{}", number / 400)),
                );
                say(format_args!("number changes {}", effect.seq));
                say(format_args!("sent {}", effect.seq));
                if random.below(20) > 0 {
                    answer(store, &effect, effect.seq.to_string().as_bytes());
                    say(format_args!("settled {}", effect.seq));
                }
            }
            "list" => {
                let rows = LISTED.map(|computer| row(key(computer), &number.to_string()));
                store.apply_unverified(ACCOUNT, &list(rows.into())).unwrap();
            }
            "grant" => {
                let made_for = challenge(number);
                store.offer_proof_key(key(number), &made_for).unwrap();
                let receipt = reach_receipt(store, key(number), SystemTime::now());
                say(format_args!("granting {number}"));
                let accepted = PairingProofOutcome::Accepted;
                store.settle_proof_key(&made_for, accepted).unwrap();
                let id = machine_id(number);
                assert!(
                    store
                        .commit_pairing_grant_with_machine_id(&receipt, Some(&id))
                        .unwrap()
                );
                store.learn_address(key(number), "192.0.2.1:9444").unwrap();
                say(format_args!("granted {number}"));
                self.paired.push(number);
            }
            "ending" => {
                let computer = self.paired.swap_remove(random.below(self.paired.len()));
                say(format_args!("ending {computer}"));
                if random.below(2) == 0 {
                    store.unpair(key(computer), &sort(vec![]).0).unwrap();
                } else {
                    store
                        .apply_unverified(ACCOUNT, &removal(key(computer), 1))
                        .unwrap();
                }
                say(format_args!("ended {computer}"));
            }
            "account" => {
                let known = store.account_pin().unwrap();
                match known {
                    Some((account, _)) if random.below(2) == 0 => {
                        let old = store.renewal_token().unwrap();
                        let new = token(&account, &number.to_string());
                        assert!(store.renew(&old, new).unwrap());
                    }
                    _ => {
                        let name = format!("account-{number}");
                        store
                            .publish_sign_in(token(&name, &number.to_string()), pin(&name))
                            .unwrap();
                    }
                }
            }
            "pending" => store.write_pending(number.to_string().as_bytes()).unwrap(),
            "tidied" => store.tidy().unwrap(),
            kind => unreachable!("{kind}"),
        }
        say(format_args!("did {kind} {number}"));
    }
}

/// What the children of one folder have said about the library's part.
#[derive(Default)]
pub struct Said {
    me: Option<String>,
    /// Each change that may have gone out, and whether it's known to be settled.
    changes: BTreeMap<u64, bool>,
    computers: BTreeMap<i64, Pairing>,
}

#[derive(Clone, Copy, PartialEq)]
enum Pairing {
    /// The receipt is there, so the grant may be, too.
    MayBeThere,
    There,
    MayBeGone,
    Gone,
}

impl Said {
    pub fn hear(&mut self, what: &str, about: &str) {
        let number = || about.parse::<i64>().unwrap();
        match what {
            "me" => {
                let me = self.me.get_or_insert_with(|| about.into());
                assert_eq!(me, about, "the phone has a new key");
            }
            "sent" => drop(self.changes.insert(about.parse().unwrap(), false)),
            "settled" => drop(self.changes.insert(about.parse().unwrap(), true)),
            "granting" => drop(self.computers.insert(number(), Pairing::MayBeThere)),
            "granted" => drop(self.computers.insert(number(), Pairing::There)),
            "ending" => drop(self.computers.insert(number(), Pairing::MayBeGone)),
            "ended" => drop(self.computers.insert(number(), Pairing::Gone)),
            _ => {}
        }
    }

    pub fn check(&mut self, said: &mut crate::killed::Said, sent: Arc<Sent>) {
        let store = LibraryStore::new(sent, Arc::new(|| BEGINNING));
        let incarnation = store.local_identity().unwrap().incarnation;
        for (seq, settled) in &mut self.changes {
            let effect = EffectRef {
                incarnation: incarnation.clone(),
                seq: *seq,
            };
            match store.effect(&effect).unwrap().map(|row| row.state) {
                // Only one that was settled may be forgotten. One that has gone out without a line could go out twice.
                None => assert!(*settled, "no line for the change {seq}"),
                Some(SendLogState::Unsettled) => assert!(!*settled, "{seq} is open again"),
                Some(SendLogState::Recorded { body, .. }) => {
                    assert!(body.is_none_or(|body| body == seq.to_string().as_bytes()));
                    *settled = true;
                }
                Some(other) => panic!("{seq} is {other:?}"),
            }
        }

        let computers = store.computers().unwrap();
        for one in &computers {
            let known = self.computers.keys().any(|number| key(*number) == one.key);
            assert!(known, "a pairing without its grant");
        }
        for (number, pairing) in &mut self.computers {
            let its = key(*number);
            let line = computers.iter().find(|one| one.key == its);
            assert_eq!(store.is_pinned(its).unwrap(), line.is_some());
            match pairing {
                Pairing::There => assert!(line.is_some(), "the pairing with {number} is lost"),
                Pairing::Gone => assert!(line.is_none(), "{number} is paired again"),
                Pairing::MayBeThere | Pairing::MayBeGone => {}
            }
            if let Some(line) = line {
                assert_eq!(line.machine_id, Some(machine_id(*number)));
                assert_eq!(store.pairing_record(its).unwrap(), None);
                assert!(!store.is_tombstoned(its).unwrap());
                assert!(store.proof_key(its).unwrap().is_some());
                if *pairing != Pairing::MayBeThere {
                    assert_eq!(line.addresses.len(), 1);
                }
                *pairing = match pairing {
                    // Its address may be missing for good.
                    Pairing::MayBeThere => Pairing::MayBeThere,
                    _ => Pairing::There,
                };
            } else if matches!(pairing, Pairing::Gone | Pairing::MayBeGone) {
                assert_eq!(store.proof_key(its).unwrap(), None);
                *pairing = Pairing::Gone;
            }
        }

        let names = LISTED.map(|computer| {
            let row = store.registry_row(ACCOUNT, key(computer)).unwrap();
            row.map(|row| row.name.parse().unwrap())
        });
        assert_eq!(names, [names[0]; 3], "half a list");
        said.check_one("list", names[0]);

        let account = store.account_pin().unwrap();
        let seal = account.map(|(account, pin)| {
            assert_eq!(account, pin.key_id, "half a sign-in");
            let whole = store.renewal_token().unwrap();
            let (_, seal) = whole.split_once('.').unwrap();
            assert_eq!(whole, token(&account, seal), "half a sign-in");
            seal.parse().unwrap()
        });
        said.check_one("account", seal);
        let pending = store.read_pending().unwrap();
        let pending = pending.map(|bytes| String::from_utf8(bytes).unwrap().parse().unwrap());
        said.check_one("pending", pending);
    }
}
