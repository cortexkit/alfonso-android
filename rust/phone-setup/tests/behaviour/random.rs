//! Everything at once: random worlds, with the promises of the crate looked at after every event.

use std::collections::BTreeSet;
use std::sync::Mutex;

use crate::support::{MINUTE, Random, SECOND};
use crate::world::World;

fn any_time(random: &mut Random) -> i64 {
    match random.below(20) {
        0..9 => random.between(0, SECOND),
        9..17 => random.between(0, 6 * SECOND),
        17..19 => random.between(0, 30 * SECOND),
        _ => random.between(0, 3 * MINUTE),
    }
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `PHONE_SETUP_CASES` asks for another number of them, for a longer search than fits into every test run.
fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_SETUP_CASE={} cargo test -p phone-setup {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_SETUP_CASE") {
        return run(only);
    }
    let count = number("PHONE_SETUP_CASES").unwrap_or(count);
    const THREADS: u64 = 4;
    std::thread::scope(|scope| {
        for first in 0..THREADS {
            let run = &run;
            scope.spawn(move || {
                for case in (first..count).step_by(THREADS as usize) {
                    let _repeat = Repeat(test, case);
                    run(case);
                }
            });
        }
    });
}

#[test]
fn whatever_happens_the_promises_hold() {
    let seen = Mutex::new(BTreeSet::new());
    cases("whatever_happens", 1_500, |case| {
        let mut world = World::new(case);
        for _ in 0..150 {
            match world.random.below(20) {
                0..5 => world.something_happens(),
                5 => world.network(),
                _ => world.person(),
            }
            let time = any_time(&mut world.random);
            world.run(time);
        }
        world.comes_to_rest();
        let mut seen = seen.lock().expect("no other thread panicked");
        seen.extend(world.seen.iter().copied());
    });
    // A world in which something never happens proves nothing about it.
    if std::env::var("PHONE_SETUP_CASE").is_err() {
        let seen = seen.into_inner().expect("no thread panicked");
        for word in [
            "a plan is applied",
            "another plan has taken its place",
            "it can't wait now",
            "a plan that wasn't applied",
            "nothing waits",
            "the latest plan",
            "a move with a notice",
            "a move without a notice",
            "a refused start",
            "a start that never left",
            "a start that nobody knows of",
            "it moves",
            "it's stuck",
            "it's done",
            "it has stopped",
            "a stop",
            "a stop that nobody knows of",
            "too late",
        ] {
            assert!(seen.contains(word), "never seen: {word}");
        }
    }
}
