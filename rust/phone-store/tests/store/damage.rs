//! Files that a broken storage has changed.

use std::fs;

use phone_store::{
    AnswerPhotos, CacheStart, Counter, Error, Known, NewCommand, Opened, Reason, sort,
};
use phone_views::{BellOrder, Part, StoreAction};

use crate::child;
use crate::support::*;

/// So many lines of each kind are in the files.
const LINES: u8 = 8;

/// Writes something of every kind into both files.
fn fill(store: &Opened, round: i64) {
    let sent = &store.sent;
    unlock(sent);
    let studio = "studio".into();
    let actions = vec![
        StoreAction::Dock {
            order: (0..8)
                .map(|fonso| format!("fonso-{fonso}").into())
                .collect(),
            chosen: Some("fonso-3".into()),
        },
        StoreAction::BellOrder(BellOrder::NewestFirst),
        StoreAction::LastAnswer {
            computer: studio,
            at: round,
        },
        StoreAction::Part {
            computer: "studio".into(),
            part: Part::Names,
            body: vec![b'n'; 20_000],
        },
        StoreAction::Board(phone_views::KeptBoard {
            computer: "studio".into(),
            fonso: "fonso-3".into(),
            version: Some(format!("v{round}")),
            body: vec![b'b'; 20_000],
            seen: phone_views::BoardSeen {
                at: round,
                row: Some(round),
                used: round,
            },
        }),
        StoreAction::Memory(phone_views::SavedMemory {
            holders: (0..50)
                .map(|fonso| phone_merge::SavedHolder {
                    fonso: format!("fonso-{fonso}"),
                    computer: "studio".into(),
                    epoch: round,
                })
                .collect(),
            ..Default::default()
        }),
    ];
    let (settings, cache) = sort(actions);
    sent.write_settings(&settings).unwrap();
    store.cache.write(&cache).unwrap();
    sent.next_number(Counter::Changes).unwrap();
    let studio = "studio".into();
    for line in 0..LINES {
        let id = format!("{line}");
        let words = format!("words {line} of round {round}");
        sent.save_draft(&field(&id), &studio, &draft(&words))
            .unwrap();
        sent.save_answer(
            &id.as_str().into(),
            &studio,
            words.as_bytes(),
            round,
            AnswerPhotos::default(),
            &[],
        )
        .unwrap();
        sent.use_code(&[line; 32], round).unwrap();
        let command = NewCommand {
            id: &id,
            kind: "rename_room",
            computer: Some(&studio),
            at: round,
        };
        sent.start_command(&command).unwrap();
        if line < LINES / 2 {
            sent.end_command(&id, words.as_bytes(), round);
        }
    }
    sent.write_waiting().unwrap();
}

/// Everything that was filled in, value by value.
fn everything_sent(store: &Opened) -> Vec<String> {
    let sent = &store.sent;
    unlock(sent);
    let mut all = vec![
        format!("{:?}", sent.identity()),
        format!("{:?}", store.saved.dock),
        format!("{:?}", store.saved.chosen),
        format!("{:?}", store.saved.bell_order),
        format!("{:?}", sent.next_number(Counter::Changes).unwrap()),
    ];
    for line in 0..LINES {
        let id = format!("{line}");
        let draft = sent.draft(&field(&id)).unwrap();
        all.push(format!("{:?}", draft.map(|draft| (draft.text, draft.at))));
        let answer = match sent.answer(&id.as_str().into()) {
            Err(Error::SealBroken) => None,
            answer => answer.unwrap(),
        };
        all.push(format!(
            "{:?}",
            answer.map(|answer| (answer.content, answer.at))
        ));
        all.push(format!("{:?}", sent.is_code_used(&[line; 32]).unwrap()));
        all.push(match sent.command(&id).unwrap() {
            Some(Known::Ended(reply)) => format!("{reply:?}"),
            other => format!("{other:?}"),
        });
    }
    all
}

fn everything_cached(store: &Opened) -> Vec<String> {
    (store.restored.iter().map(|part| format!("{part:?}")))
        .chain((store.saved.memory.holders.iter()).map(|holder| format!("{holder:?}")))
        .collect()
}

struct Whole {
    files: Vec<(String, Vec<u8>)>,
    sent: Vec<String>,
    cached: Vec<String>,
}

impl Whole {
    fn new() -> Self {
        let folder = Folder::new();
        fill(&folder.open(), 1);
        let files = |folder: &Folder| {
            let names = ["sent.db", "cache.db"].map(String::from).into_iter();
            names
                .map(|name| {
                    let bytes = fs::read(folder.file(&name)).unwrap();
                    (name, bytes)
                })
                .collect()
        };
        let files = files(&folder);
        let store = folder.open();
        Self {
            files,
            sent: everything_sent(&store),
            cached: everything_cached(&store),
        }
    }

    /// The files in a new folder, one of them changed.
    fn with(&self, name: &str, change: impl FnOnce(&mut Vec<u8>)) -> Folder {
        let folder = Folder::new();
        let mut change = Some(change);
        for (file, bytes) in &self.files {
            let mut bytes = bytes.clone();
            if file == name {
                change.take().unwrap()(&mut bytes);
            }
            fs::write(folder.file(file), bytes).unwrap();
        }
        folder
    }

    /// Opens a folder with a damaged file, and says whether that file was still used.
    fn check(&self, folder: &Folder, name: &str) -> bool {
        let store = folder.open();
        // A name with another letter can stand in another place, so the order says nothing.
        let differences = |found: Vec<String>, whole: &[String]| {
            // Only `cache.db` may lose something: a part without the moment of the last answer isn't used.
            assert!(found.len() == whole.len() || name == "cache.db");
            whole.len() - found.len() + found.iter().filter(|value| !whole.contains(value)).count()
        };
        let used = if name == "sent.db" {
            assert_eq!(differences(everything_cached(&store), &self.cached), 0);
            match &store.put_aside {
                None => {
                    // One value can have another letter, but none is missing.
                    assert!(differences(everything_sent(&store), &self.sent) <= 1);
                    true
                }
                Some(aside) => {
                    assert!(aside.path.exists());
                    assert_ne!(aside.reason, Reason::KeyGone);
                    assert_eq!(store.saved.dock, []);
                    assert_eq!(store.sent.unfinished_commands(), Ok(vec![]));
                    false
                }
            }
        } else {
            assert_eq!(store.put_aside, None);
            assert_eq!(differences(everything_sent(&store), &self.sent), 0);
            if store.cache_start == CacheStart::Kept {
                assert!(differences(everything_cached(&store), &self.cached) <= 1);
                true
            } else {
                assert_eq!(everything_cached(&store), [""; 0]);
                false
            }
        };
        // Whatever is there now can be written, and the next start finds nothing to complain about.
        fill(&store, 2);
        assert!(store.put_aside.is_none() || store.sent.forget_put_aside().is_ok());
        drop(store);
        let mut store = folder.open();
        assert_eq!(store.put_aside, None);
        if name == "cache.db" && store.cache_start == CacheStart::Damaged {
            // SQLite's check doesn't see every wrong cell pointer. With the file as `fill` makes it, eight such bytes are known: one in
            // `computers` (offset 9 of its page) and seven in `memory` (offsets 47, 49, 57, 59, 84, 91 and 104). The file is used then, and
            // the first write into that page brings it to light. Everything in this file can be asked for again, so it's enough that the
            // next start has a whole one. For `sent.db` it wouldn't be.
            drop(store);
            store = folder.open();
        }
        assert_eq!(store.cache_start, CacheStart::Kept);
        used
    }
}

/// Runs a check in many places at once. The place is printed when one fails.
pub fn everywhere(places: usize, check: impl Fn(usize) -> bool + Sync) -> usize {
    let check = &check;
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..8)
            .map(|thread| {
                scope.spawn(move || {
                    (thread..places)
                        .step_by(8)
                        .filter(|place| {
                            let checked = std::panic::AssertUnwindSafe(|| check(*place));
                            std::panic::catch_unwind(checked)
                                .unwrap_or_else(|_| panic!("in place {place}"))
                        })
                        .count()
                })
            })
            .collect();
        threads
            .into_iter()
            .map(|thread| thread.join().unwrap())
            .sum()
    })
}

/// How many places a test tries. A longer look asks for more.
pub fn places() -> usize {
    std::env::var("STORE_TEST_PLACES").map_or(500, |places| places.parse().expect("a number"))
}

fn one_byte(name: &str) {
    let places = places();
    let whole = Whole::new();
    let used = everywhere(places, |place| {
        let mut random = Random(place as u64);
        let folder = whole.with(name, |bytes| {
            let at = random.below(bytes.len());
            bytes[at] ^= 1 + random.below(255) as u8;
        });
        whole.check(&folder, name)
    });
    // Both happen, or the test looks at only one of them.
    assert!(used > 0 && used < places, "{used} of {places} were used");
}

#[test]
fn with_one_wrong_byte_sent_db_is_used_whole_or_put_aside() {
    if child::runs_faster("damage::with_one_wrong_byte_sent_db_is_used_whole_or_put_aside") {
        return;
    }
    one_byte("sent.db");
}

#[test]
fn with_one_wrong_byte_cache_db_is_used_whole_or_begun_anew() {
    if child::runs_faster("damage::with_one_wrong_byte_cache_db_is_used_whole_or_begun_anew") {
        return;
    }
    one_byte("cache.db");
}

/// The rules of the tables stand in the file as text. A wrong letter there breaks no row, so nothing else finds it, and later
/// a change would be refused for a reason that nobody understands.
#[test]
fn with_a_wrong_letter_in_a_rule_sent_db_is_put_aside() {
    let whole = Whole::new();
    for rule in [
        "'to_delete'",
        "length(challenge) = 32",
        "CREATE TABLE outbox",
    ] {
        let folder = whole.with("sent.db", |bytes| {
            let found = |at: &usize| bytes[*at..].starts_with(rule.as_bytes());
            // SQLite also leaves old copies behind in places that it doesn't use any more.
            let places: Vec<_> = (0..bytes.len()).filter(found).collect();
            assert!(!places.is_empty(), "{rule}");
            for at in places {
                // Such as `'to_dglete'`.
                bytes[at + 5] += 2;
            }
        });
        assert!(!whole.check(&folder, "sent.db"), "{rule}");
    }
}

/// What a broken storage really does: a block is lost, or the end of the file.
#[test]
fn a_file_with_a_lost_block_or_end_is_never_used_in_part() {
    if child::runs_faster("damage::a_file_with_a_lost_block_or_end_is_never_used_in_part") {
        return;
    }
    let whole = Whole::new();
    for (name, bytes) in &whole.files {
        let blocks = bytes.len() / 4096;
        everywhere(2 * blocks, |place| {
            let block = place / 2 * 4096;
            let folder = whole.with(name, |bytes| {
                if place % 2 == 0 {
                    bytes[block..block + 4096].fill(0);
                } else {
                    bytes.truncate(block);
                }
            });
            // An empty file is a new one: nothing says that there was another.
            if place == 1 {
                folder.open();
                return false;
            }
            let used = whole.check(&folder, name);
            // `cache.db` isn't looked through. A block that doesn't matter at the start is found when it's needed.
            assert!(!used || name == "cache.db", "without block {block}");
            used
        });
    }
}

/// The file says of itself which programs may write it. One that says no would be read and never written again.
#[test]
fn a_file_that_says_it_must_not_be_written_is_not_used() {
    if child::runs_faster("damage::a_file_that_says_it_must_not_be_written_is_not_used") {
        return;
    }
    let whole = Whole::new();
    for (name, _) in &whole.files {
        let folder = whole.with(name, |bytes| bytes[18] = 230);
        assert!(!whole.check(&folder, name));
    }
}

/// The log has check sums, so SQLite takes it up to the damage and no further.
#[test]
fn with_a_wrong_byte_in_the_log_an_earlier_state_is_there_whole() {
    if child::runs_faster("damage::with_a_wrong_byte_in_the_log_an_earlier_state_is_there_whole") {
        return;
    }
    let running = Folder::new();
    drop(running.open());
    let store = running.open();
    for round in 1..=3 {
        fill(&store, round);
    }
    let files =
        ["sent.db", "sent.db-wal"].map(|name| (name, fs::read(running.file(name)).unwrap()));
    everywhere(100, |place| {
        let mut random = Random(place as u64);
        let folder = Folder::new();
        for (name, bytes) in &files {
            let mut bytes = bytes.clone();
            if name.ends_with("wal") {
                let at = random.below(bytes.len());
                bytes[at] ^= 1 + random.below(255) as u8;
            }
            fs::write(folder.file(name), bytes).unwrap();
        }
        let store = folder.open();
        assert_eq!(store.put_aside, None);
        fill(&store, 4);
        true
    });
}
