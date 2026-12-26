//! What may be forgotten. The questions that decide whether a change runs twice must get the same answers with `tidy` as
//! without it.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{Duration, UNIX_EPOCH};

use cortexkit_fed_client::{
    ClientStore as _, SendLogState, SettlementTransition, UnrecordedSettlement,
};

use super::*;

/// What is left of a change: `None` when its line is gone.
fn left(store: &LibraryStore, effect: &EffectRef) -> Option<&'static str> {
    store.effect(effect).unwrap().map(|row| match row.state {
        SendLogState::Unsettled => "open",
        SendLogState::Recorded { body: Some(_), .. } => "with its body",
        SendLogState::Recorded { body: None, .. } => "without its body",
        SendLogState::NotSent => "not sent",
        SendLogState::Ambiguous => "unknown",
    })
}

/// Each history has its changes for one computer in their order: the epoch, the end, and how many hours ago that was.
#[test]
fn small_histories() {
    let month = 30 * 24;
    let with = Some("with its body");
    let without = Some("without its body");
    type Change = (&'static str, &'static str, i64, Option<&'static str>);
    let histories: Vec<(&str, Vec<Change>)> = vec![
        ("an hour isn't over", vec![("a", "answer", 0, with)]),
        (
            "the last answer stays without its body",
            vec![("a", "answer", 1, without)],
        ),
        (
            "of several answers only the last one stays",
            vec![
                ("a", "answer", 9, None),
                ("a", "answer", 5, None),
                ("a", "answer", 1, without),
            ],
        ),
        (
            "an answer behind an open change stays whole",
            vec![
                ("a", "answer", 90, None),
                ("a", "answer", 80, without),
                ("a", "open", 0, Some("open")),
                ("a", "answer", 70, with),
                ("a", "not sent", 60, Some("not sent")),
            ],
        ),
        (
            "the last end without an answer stays beside the last answer",
            vec![
                ("a", "answer", 9, without),
                ("a", "not sent", 8, None),
                ("a", "unknown", 7, None),
                ("a", "not sent", 6, Some("not sent")),
            ],
        ),
        (
            "ends without an answer before an open change",
            vec![
                ("a", "unknown", 9, None),
                ("a", "unknown", 8, Some("unknown")),
                ("a", "open", 0, Some("open")),
            ],
        ),
        (
            "an old epoch keeps its last answer for 30 days",
            vec![
                ("a", "answer", month - 1, None),
                ("a", "answer", month - 1, without),
                ("b", "answer", 9, without),
            ],
        ),
        (
            "and not longer",
            vec![("a", "answer", month, None), ("b", "answer", 9, without)],
        ),
        (
            "the newest epoch keeps it for good, also when it's only named by an open change",
            vec![
                ("a", "answer", 9 * month, None),
                ("b", "answer", 9 * month, without),
                ("b", "open", 0, Some("open")),
            ],
        ),
        (
            "an old epoch behind an open change keeps all",
            vec![
                ("a", "open", 0, Some("open")),
                ("a", "answer", 9 * month, with),
                ("b", "answer", 9 * month, with),
            ],
        ),
        (
            "the last line stays, whatever its epoch",
            vec![("a", "answer", 9 * month, without)],
        ),
    ];
    for (what, history) in histories {
        let phone = Phone::new();
        let store = phone.start();
        // Another computer with an open change must make no difference.
        intent(&store, &peer(2, "a"));
        let effects: Vec<_> = (history.iter())
            .map(|(epoch, ..)| intent(&store, &peer(1, epoch)))
            .collect();
        for (effect, (_, end, hours, _)) in effects.iter().zip(&history) {
            phone.jump(-hours * HOUR);
            match *end {
                "open" => {}
                "answer" => assert_eq!(
                    answer(&store, effect, b"yes"),
                    SettlementTransition::Applied
                ),
                end => {
                    let end = match end {
                        "not sent" => UnrecordedSettlement::NotSent,
                        "unknown" => UnrecordedSettlement::Ambiguous,
                        other => panic!("{other}"),
                    };
                    store.settle_without_outcome(effect, end).unwrap();
                }
            }
            phone.jump(hours * HOUR);
        }
        drop(store);
        let store = phone.start();
        for _ in ["once", "and once more"] {
            store.tidy().unwrap();
            let found: Vec<_> = effects.iter().map(|effect| left(&store, effect)).collect();
            let expected: Vec<_> = history.iter().map(|change| change.3).collect();
            assert_eq!(found, expected, "{what}");
        }
    }
}

#[test]
fn the_same_end_is_still_known_when_the_body_is_gone() {
    use SettlementTransition::{AlreadyTerminal, Conflict};
    let phone = Phone::new();
    let store = phone.start();
    let effect = intent(&store, &peer(1, "a"));
    answer(&store, &effect, b"yes");
    phone.wait(HOUR);
    store.tidy().unwrap();
    assert_eq!(left(&store, &effect), Some("without its body"));
    assert_eq!(answer(&store, &effect, b"yes"), AlreadyTerminal);
    assert_eq!(answer(&store, &effect, b"no"), Conflict);
    let not_sent = store.settle_without_outcome(&effect, UnrecordedSettlement::NotSent);
    assert_eq!(not_sent.unwrap(), Conflict);
    assert_eq!(left(&store, &effect), Some("without its body"));
}

/// A phone that starts with a wrong clock corrects it as soon as it has a network. Somebody may still wait for the end of
/// a change then, and the library takes a line that isn't there for a change that never went out.
#[test]
fn a_clock_that_jumps_ahead_takes_nothing_from_who_still_waits() {
    let phone = Phone::new();
    let store = phone.start();
    let to = peer(1, "a");
    let effects = [(); 4].map(|()| intent(&store, &to));
    answer(&store, &effects[0], b"yes");
    let end = UnrecordedSettlement::Ambiguous;
    store.settle_without_outcome(&effects[1], end).unwrap();
    answer(&store, &effects[2], b"yes");
    answer(&store, &effects[3], b"yes");
    let whole = [
        Some("with its body"),
        Some("unknown"),
        Some("with its body"),
        Some("with its body"),
    ];
    let found = |store: &LibraryStore| effects.each_ref().map(|effect| left(store, effect));
    phone.jump(365 * DAY);
    store.tidy().unwrap();
    assert_eq!(found(&store), whole);
    phone.wait(HOUR - 1);
    store.tidy().unwrap();
    assert_eq!(found(&store), whole);
    phone.wait(1);
    store.tidy().unwrap();
    assert_eq!(found(&store), [None, None, None, Some("without its body")]);
}

#[test]
fn after_a_new_start_nobody_waits_any_more() {
    let phone = Phone::new();
    let store = phone.start();
    let effect = intent(&store, &peer(1, "a"));
    answer(&store, &effect, b"yes");
    phone.jump(HOUR);
    drop(store);
    let store = phone.start();
    store.tidy().unwrap();
    assert_eq!(left(&store, &effect), Some("without its body"));
}

#[test]
fn an_end_from_the_future_counts_from_now_on() {
    let phone = Phone::new();
    let store = phone.start();
    let effect = intent(&store, &peer(1, "a"));
    answer(&store, &effect, b"yes");
    phone.jump(-365 * DAY);
    drop(store);
    let store = phone.start();
    store.tidy().unwrap();
    phone.wait(HOUR - 1);
    store.tidy().unwrap();
    assert_eq!(left(&store, &effect), Some("with its body"));
    phone.wait(1);
    store.tidy().unwrap();
    assert_eq!(left(&store, &effect), Some("without its body"));
}

#[test]
fn without_anything_to_throw_away_nothing_is_written() {
    let phone = Phone::new();
    let store = phone.start();
    let effect = intent(&store, &peer(1, "a"));
    answer(&store, &effect, b"yes");
    reach_receipt(&store, key(1), SystemTime::now());
    let log = || std::fs::read(phone.folder.file("sent.db-wal")).unwrap();
    let before = log();
    store.tidy().unwrap();
    assert!(log() == before);
}

#[test]
fn receipts_go_when_the_library_would_not_ask_for_them_any_more() {
    let phone = Phone::new();
    let store = phone.start();
    let at = |time: i64| UNIX_EPOCH + Duration::from_millis(time as u64);
    let is_there = |computer| store.pairing_record(key(computer)).unwrap().is_some();
    reach_receipt(&store, key(1), at(BEGINNING - DAY + 1));
    reach_receipt(&store, key(2), at(BEGINNING - DAY));
    reach_receipt(&store, key(3), at(BEGINNING + 9 * DAY));
    let start = PairingStart {
        id: [1; 32],
        target: key(4),
        class: Class::App,
    };
    store.begin_pairing(start).unwrap();
    // One that nobody can read stops nothing.
    reach_receipt(&store, key(5), at(BEGINNING - 2 * DAY));
    let broken = "UPDATE pairings SET record = '{' WHERE computer = ?1";
    (phone.folder.sqlite("sent.db"))
        .execute(broken, [key(5).to_hex()])
        .unwrap();
    store.tidy().unwrap();
    assert_eq!([1, 2, 3, 4].map(is_there), [true, false, true, true]);
    assert!(store.pairing_record(key(5)).is_err());
    store
        .begin_pairing(PairingStart {
            target: key(5),
            ..start
        })
        .unwrap();
    assert!(is_there(5));
}

/// A send log that never forgets.
#[derive(Default)]
struct Model {
    changes: BTreeMap<u64, Change>,
    /// Highest answers of epochs that weren't the newest one at some moment a month later. Only these may be forgotten, and
    /// an epoch that comes back doesn't bring its own back.
    may_be_gone: HashSet<u64>,
}

struct Change {
    computer: i64,
    epoch: String,
    /// When it was settled, and whether with an answer.
    end: Option<(i64, bool)>,
}

impl Model {
    fn of(&self, computer: i64) -> impl DoubleEndedIterator<Item = (u64, &Change)> {
        let its = move |(_, change): &(&u64, &Change)| change.computer == computer;
        self.changes
            .iter()
            .filter(its)
            .map(|(seq, change)| (*seq, change))
    }

    fn open(&self, computer: i64) -> Vec<u64> {
        let open = self.of(computer).filter(|(_, change)| change.end.is_none());
        open.map(|(seq, _)| seq).collect()
    }

    /// Call it before each `tidy`.
    fn note_what_may_go(&mut self, computer: i64, now: i64) {
        let newest = self.of(computer).last().map(|(_, change)| &change.epoch);
        let old: Vec<u64> = (self.of(computer))
            .filter(|(_, change)| Some(&change.epoch) != newest)
            .filter(|(_, change)| change.end.is_some_and(|(at, _)| now - at >= 30 * DAY))
            .map(|(seq, _)| seq)
            .collect();
        self.may_be_gone.extend(old);
    }

    fn watermark(&self, computer: i64) -> Option<u64> {
        let settled = self
            .of(computer)
            .take_while(|(_, change)| change.end.is_some());
        settled.last().map(|(seq, _)| seq)
    }

    /// The highest answer of an epoch, and when it came.
    fn sentinel(&self, computer: i64, epoch: &str) -> Option<(u64, i64)> {
        self.of(computer)
            .rev()
            .find_map(|(seq, change)| match change.end {
                Some((at, true)) if change.epoch == epoch => Some((seq, at)),
                _ => None,
            })
    }
}

#[test]
fn the_library_gets_the_same_answers_as_from_a_log_that_never_forgets() {
    if crate::child::runs_faster(
        "library::tidy::the_library_gets_the_same_answers_as_from_a_log_that_never_forgets",
    ) {
        return;
    }
    const COMPUTERS: usize = 3;
    let gone: usize = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..8)
            .map(|seed| {
                scope.spawn(move || {
                    (0..4)
                        .map(|round| one_history(seed * 4 + round))
                        .sum::<usize>()
                })
            })
            .collect();
        threads.into_iter().map(|it| it.join().unwrap()).sum()
    });
    assert!(
        gone > 1_000,
        "only {gone} lines have gone, so this has shown little"
    );

    fn one_history(seed: u64) -> usize {
        let mut random = Random(seed);
        let phone = Phone::new();
        let mut store = phone.start();
        let mut model = Model::default();
        let mut epochs: HashMap<i64, Vec<String>> = HashMap::new();
        for step in 0..600 {
            let computer = random.below(COMPUTERS) as i64;
            let its_epochs = epochs.entry(computer).or_insert_with(|| vec!["e0".into()]);
            match random.below(20) {
                0..8 => {
                    let epoch = its_epochs.last().unwrap().clone();
                    let effect = intent(&store, &peer(computer, &epoch));
                    let end = None;
                    let change = Change {
                        computer,
                        epoch,
                        end,
                    };
                    model.changes.insert(effect.seq, change);
                }
                8..15 => {
                    // Mostly the oldest open change, as the library does it, and sometimes another one.
                    let open = model.open(computer);
                    if open.is_empty() {
                        continue;
                    }
                    let seq = open[if random.below(4) == 0 {
                        random.below(open.len())
                    } else {
                        0
                    }];
                    let incarnation = store.local_identity().unwrap().incarnation;
                    let effect = EffectRef { incarnation, seq };
                    let answered = random.below(3) > 0;
                    if answered {
                        answer(&store, &effect, &seq.to_le_bytes());
                    } else {
                        let end = [
                            UnrecordedSettlement::NotSent,
                            UnrecordedSettlement::Ambiguous,
                        ];
                        store
                            .settle_without_outcome(&effect, end[random.below(2)])
                            .unwrap();
                    }
                    model.changes.get_mut(&seq).unwrap().end = Some((phone.now(), answered));
                }
                15 => {
                    // A computer that was set up anew, or that has an old epoch back from a backup.
                    let next = if random.below(4) == 0 {
                        its_epochs[random.below(its_epochs.len())].clone()
                    } else {
                        format!("e{step}")
                    };
                    its_epochs.push(next);
                }
                16 | 17 => phone.wait(random.below(3 * HOUR as usize) as i64),
                18 => phone.wait(random.below(12 * DAY as usize) as i64),
                _ => {
                    drop(store);
                    store = phone.start();
                }
            }
            if random.below(3) == 0 {
                for computer in 0..COMPUTERS as i64 {
                    model.note_what_may_go(computer, phone.now());
                }
                store.tidy().unwrap();
            }
            for computer in 0..COMPUTERS as i64 {
                let fingerprint = key(computer).fingerprint();
                let open: Vec<u64> = (store.unsettled(&fingerprint).unwrap().iter())
                    .map(|row| row.seq)
                    .collect();
                assert_eq!(open, model.open(computer), "seed {seed}, step {step}");
                assert_eq!(store.has_unsettled(&fingerprint).unwrap(), !open.is_empty());
                let watermark = store.settled_watermark(&fingerprint).unwrap();
                assert_eq!(
                    watermark.map(|effect| effect.seq),
                    model.watermark(computer),
                    "seed {seed}, step {step}"
                );
                for epoch in epochs.get(&computer).into_iter().flatten() {
                    let found = store.recorded_sentinel(&fingerprint, epoch).unwrap();
                    let expected = model.sentinel(computer, epoch);
                    let may_be_gone =
                        expected.is_some_and(|(seq, _)| model.may_be_gone.contains(&seq));
                    if found.is_some() || !may_be_gone {
                        assert_eq!(
                            found.map(|effect| effect.seq),
                            expected.map(|(seq, _)| seq),
                            "seed {seed}, step {step}, {epoch}"
                        );
                    }
                }
            }
        }
        // What is left has the right end, and what is gone was old enough.
        let incarnation = store.local_identity().unwrap().incarnation;
        let mut gone = 0;
        for (seq, change) in &model.changes {
            let effect = EffectRef {
                incarnation: incarnation.clone(),
                seq: *seq,
            };
            let end = left(&store, &effect);
            match change.end {
                None => assert_eq!(end, Some("open")),
                Some((at, answered)) => match end {
                    None | Some("without its body") => {
                        gone += usize::from(end.is_none());
                        assert!(phone.now() - at >= HOUR);
                    }
                    Some(end) => assert_eq!(end == "with its body", answered),
                },
            }
        }
        gone
    }
}
