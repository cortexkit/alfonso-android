//! The end of the app at any moment. A child process writes without a pause and is killed from outside, again and again
//! in the same folder. The child says before each change what it's about to do, and afterwards that it's done.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead as _, BufReader, Write as _};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use phone_store::{
    AnswerPhotos, CacheStart, Counter, KeptNotes, KeptReview, Known, NewCommand, Opened, Start,
    sort,
};
use phone_views::{BellOrder, Input, Part, StoreAction};

use crate::child;
use crate::library::killed as library;
use crate::support::*;

/// How many children are killed. An ordinary run has fewer; `STORE_TEST_KILLS=1000` is for a change of how something is
/// written.
fn kills() -> usize {
    std::env::var("STORE_TEST_KILLS").map_or(200, |kills| kills.parse().expect("a number"))
}

/// So many are killed one after the other in one folder.
const LIVES: usize = 25;
const COUNTERS: [(&str, Counter); 2] = [
    ("changes", Counter::Changes),
    ("catalogs", Counter::Catalogs),
];

/// Everything that can be written with one number, so that the number tells which write it was.
const KINDS: [&str; 8] = [
    "settings", "draft", "answer", "notes", "review", "code", "ended", "cache",
];

fn order(number: i64) -> BellOrder {
    [BellOrder::OldestFirst, BellOrder::NewestFirst][number as usize % 2]
}

fn digest(number: i64) -> [u8; 32] {
    let mut digest = [0; 32];
    digest[..8].copy_from_slice(&number.to_le_bytes());
    digest
}

pub fn say(line: std::fmt::Arguments<'_>) {
    // In one piece, or a line could be cut in two by the end.
    let line = format!("{line}\n");
    std::io::stdout().write_all(line.as_bytes()).unwrap();
}

pub fn child(folder: &Path) {
    let mut random = Random(std::env::var("STORE_TEST_SEED").unwrap().parse().unwrap());
    let first: i64 = std::env::var("STORE_TEST_FIRST").unwrap().parse().unwrap();
    say(format_args!("\nbegan"));
    let store = open_at(folder).unwrap();
    unlock(&store.sent);
    let sent = Arc::new(store.sent);
    let mut library = library::Child::new(sent.clone(), first);
    let studio = "studio".into();
    for number in first.. {
        if random.below(3) == 0 {
            let (name, counter) = COUNTERS[random.below(2)];
            for _ in 0..random.below(600) {
                let number = sent.next_number(counter).unwrap();
                say(format_args!("number {name} {number}"));
            }
            continue;
        }
        if random.below(2) == 0 {
            library.write(number, &mut random);
            continue;
        }
        let kind = KINDS[random.below(KINDS.len())];
        say(format_args!("try {kind} {number}"));
        let text = number.to_string();
        match kind {
            "settings" => {
                let (settings, _) = sort(vec![
                    StoreAction::Dock {
                        order: (0..5).map(|_| text.as_str().into()).collect(),
                        chosen: Some(text.as_str().into()),
                    },
                    StoreAction::BellOrder(order(number)),
                ]);
                sent.write_settings(&settings).unwrap();
            }
            "draft" => sent
                .save_draft(&field("ada"), &studio, &draft(&text))
                .map(|_| ())
                .unwrap(),
            "answer" => {
                (sent.save_answer(
                    &"q".into(),
                    &studio,
                    text.as_bytes(),
                    number,
                    AnswerPhotos::default(),
                    &[],
                ))
                .unwrap();
            }
            "notes" => sent
                .save_notes(&KeptNotes {
                    document: "plan".into(),
                    computer: studio.clone(),
                    fonso: None,
                    record: text.clone().into(),
                })
                .unwrap(),
            "review" => store
                .cache
                .keep_review(&KeptReview {
                    review: "rv_1".into(),
                    document: "plan".into(),
                    computer: studio.clone(),
                    record: text.clone().into(),
                })
                .unwrap(),
            "code" => assert!(sent.use_code(&digest(number), number).unwrap()),
            "ended" => {
                let command = NewCommand {
                    id: &text,
                    kind: "rename_room",
                    computer: Some(&studio),
                    at: number,
                };
                assert_eq!(sent.start_command(&command).unwrap(), Start::First);
                say(format_args!("out {number}"));
                sent.end_command(&text, text.as_bytes(), number);
                if random.below(2) == 0 {
                    continue;
                }
                sent.write_waiting().unwrap();
            }
            "cache" => {
                let mut actions = vec![StoreAction::LastAnswer {
                    computer: studio.clone(),
                    at: number,
                }];
                for part in [Part::Names, Part::Rooms] {
                    actions.push(StoreAction::Part {
                        computer: studio.clone(),
                        part,
                        body: text.clone().into_bytes(),
                    });
                }
                store.cache.write(&sort(actions).1).unwrap();
            }
            kind => unreachable!("{kind}"),
        }
        say(format_args!("did {kind} {number}"));
    }
}

/// What the children of one folder have said.
#[derive(Default)]
pub struct Said {
    numbers: HashSet<String>,
    tried: HashMap<String, i64>,
    done: HashMap<String, i64>,
    out: Vec<i64>,
    ended: Vec<i64>,
    codes: Vec<i64>,
    last: i64,
    identity: Option<phone_store::Identity>,
    library: library::Said,
}

impl Said {
    fn hear(&mut self, line: &str) {
        let words: Vec<&str> = line.split(' ').collect();
        let [what, kind, number] = words[..] else {
            match words[..] {
                ["out", number] => self.out.push(number.parse().unwrap()),
                [what, about] => self.library.hear(what, about),
                _ => {}
            }
            return;
        };
        if what == "number" {
            assert!(
                self.numbers.insert(format!("{kind} {number}")),
                "{line} twice"
            );
            return;
        }
        let number: i64 = number.parse().unwrap();
        self.last = self.last.max(number);
        if what == "try" {
            self.tried.insert(kind.into(), number);
            return;
        }
        assert_eq!(what, "did");
        self.done.insert(kind.into(), number);
        match kind {
            "ended" => self.ended.push(number),
            "code" => self.codes.push(number),
            _ => {}
        }
    }

    /// What is in the file is the last write that was done, or the one that was under way.
    pub fn check_one(&mut self, kind: &str, found: Option<i64>) {
        let (done, tried) = (self.done.get(kind).copied(), self.tried.get(kind).copied());
        assert!(
            found == done || (found == tried && found.is_some()),
            "{kind}: found {found:?}, done {done:?}, tried {tried:?}"
        );
        // From here on it's done, and later children can't take it back.
        self.done
            .extend(found.map(|found| (kind.to_owned(), found)));
    }

    fn check(&mut self, store: Opened) {
        assert_eq!(store.put_aside, None);
        let sent = &store.sent;
        let identity = self.identity.get_or_insert_with(|| sent.identity());
        assert_eq!(*identity, sent.identity());
        unlock(sent);

        let settings = store
            .saved
            .chosen
            .as_ref()
            .map(|it| it.as_str().parse().unwrap());
        self.check_one("settings", settings);
        if let Some(number) = settings {
            assert_eq!(
                store.saved.dock,
                vec![number.to_string().as_str().into(); 5]
            );
            assert_eq!(store.saved.bell_order, order(number));
        }
        let draft = sent.draft(&field("ada")).unwrap();
        self.check_one("draft", draft.map(|draft| draft.text.parse().unwrap()));
        let answer = sent.answer(&"q".into()).unwrap();
        if let Some(answer) = &answer {
            assert_eq!(*answer.content, answer.at.to_string().into_bytes());
        }
        self.check_one("answer", answer.map(|answer| answer.at));

        let number = |record: Vec<u8>| String::from_utf8(record).unwrap().parse().unwrap();
        let notes = sent.notes_on("plan").unwrap();
        self.check_one("notes", notes.map(|notes| number(notes.record)));
        let mut reviews = store.cache.reviews_of("plan").unwrap();
        assert!(reviews.len() < 2);
        self.check_one("review", reviews.pop().map(|review| number(review.record)));

        for number in &self.codes {
            assert!(sent.is_code_used(&digest(*number)).unwrap());
        }
        for number in &self.out {
            assert!(
                sent.command(&number.to_string()).unwrap().is_some(),
                "no line for {number}"
            );
        }
        for number in &self.ended {
            let id = number.to_string();
            let reply = Known::Ended(id.clone().into_bytes());
            assert_eq!(sent.command(&id).unwrap(), Some(reply));
        }

        // The end of a process takes nothing from `cache.db` either. Only its beginning can be cut in two.
        let answers: Vec<i64> = (store.restored.iter())
            .map(|restored| match restored {
                Input::Restored {
                    body, last_answer, ..
                } => {
                    assert_eq!(*body, last_answer.to_string().into_bytes());
                    *last_answer
                }
                other => panic!("{other:?}"),
            })
            .collect();
        assert!(answers.is_empty() || answers.len() == 2);
        self.check_one("cache", answers.first().copied());
        if self.done.contains_key("cache") {
            assert_eq!(store.cache_start, CacheStart::Kept);
        }
        self.check_library(store.sent);
    }

    fn check_library(&mut self, sent: phone_store::Sent) {
        // Taken out, because it needs what is said about each kind.
        let mut library = std::mem::take(&mut self.library);
        library.check(self, Arc::new(sent));
        self.library = library;
    }
}

fn one_life(folder: &Folder, said: &mut Said, random: &mut Random) {
    let mut command = child::command("killed", folder.path());
    child::through_our_system(&mut command);
    let mut child = command
        .env("STORE_TEST_SEED", random.below(usize::MAX).to_string())
        .env("STORE_TEST_FIRST", (said.last + 1).to_string())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    while lines.next().expect("the child has begun").unwrap() != "began" {}
    // One in five ends while it still opens the files. The others get some way, and then a random moment further.
    if random.below(5) > 0 {
        for _ in 0..random.below(60) {
            said.hear(
                &lines
                    .next()
                    .expect("the child writes until it's killed")
                    .unwrap(),
            );
        }
    }
    let end = Instant::now() + Duration::from_micros(random.below(25_000) as u64);
    while Instant::now() < end {
        std::hint::spin_loop();
    }
    child.kill().unwrap();
    for line in lines {
        said.hear(&line.unwrap());
    }
    child.wait().unwrap();
}

#[test]
fn after_the_end_at_any_moment_everything_that_was_done_is_there() {
    if child::runs_faster("killed::after_the_end_at_any_moment_everything_that_was_done_is_there") {
        return;
    }
    let folders = kills().div_ceil(LIVES);
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                loop {
                    let number = next.fetch_add(1, Ordering::Relaxed);
                    if number >= folders {
                        return;
                    }
                    let mut random = Random(number as u64);
                    let folder = Folder::new();
                    let mut said = Said::default();
                    for _ in 0..LIVES {
                        one_life(&folder, &mut said, &mut random);
                        said.check(folder.open());
                    }
                }
            });
        }
    });
}
