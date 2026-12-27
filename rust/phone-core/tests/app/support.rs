//! Small helpers: folders, random numbers, and a clock that moves only when a test says so.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use phone_core::{Alarm, Clock, Millis, Moment, Time};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
pub const HOUR: Millis = 60 * MINUTE;
pub const DAY: Millis = 24 * HOUR;

/// The time of day at which every test begins.
pub const START: Millis = 1_800_000_000_000;

/// A folder of its own for one test, deleted at the end.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("phone-core-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("a folder for the test");
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    /// True once in `times`.
    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn between(&mut self, least: Millis, most: Millis) -> Millis {
        least + self.below((most - least + 1) as usize) as Millis
    }

    pub fn one_of<T: Clone>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())].clone()
    }
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `PHONE_CORE_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_CORE_CASE={} cargo test -p phone-core {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_CORE_CASE") {
        return run(only);
    }
    let count = number("PHONE_CORE_CASES").unwrap_or(count);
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

/// The three clocks of a phone in a test. It wakes a thread when its moment has come, and never before.
pub struct TestClock(Mutex<Clocks>);

struct Clocks {
    time: Time,
    sleepers: Vec<(Millis, Arc<Alarm>)>,
    /// How often a sleep with a moment was begun.
    sleeps: u64,
    stop: Option<Stop>,
    /// When the app last went on after a [`Stop`].
    went_on: Millis,
}

/// Android stops the app in the middle of something.
struct Stop {
    /// Just before the app reads the clock once more after so many times.
    after: usize,
    span: Millis,
    /// What happens in the moment in which the app goes on, before the thread has done anything.
    then: Box<dyn FnOnce() + Send>,
}

impl TestClock {
    pub fn new() -> Arc<Self> {
        Arc::new(Self(Mutex::new(Clocks {
            // Far from each other, so that a mixed up clock shows at once.
            time: Time::unanchored(5_000_000, 1_000_000, START),
            sleepers: Vec::new(),
            sleeps: 0,
            stop: None,
            went_on: 0,
        })))
    }

    /// Time goes by.
    pub fn advance(&self, span: Millis) {
        self.pass(span, span);
    }

    /// The phone sleeps, and no thread runs.
    pub fn sleep_through(&self, span: Millis) {
        self.pass(span, 0);
    }

    fn pass(&self, steady: Millis, awake: Millis) {
        let mut clocks = self.0.lock().expect("nobody panics with it");
        clocks.time.steady += steady;
        clocks.time.real += steady;
        clocks.time.awake += awake;
        let now = clocks.time.awake;
        let (due, asleep) = std::mem::take(&mut clocks.sleepers)
            .into_iter()
            .partition(|(at, _)| *at <= now);
        clocks.sleepers = asleep;
        drop(clocks);
        let due: Vec<(Millis, Arc<Alarm>)> = due;
        for (_, alarm) in due {
            alarm.ring();
        }
    }

    /// The time, without counting as a look of the app.
    pub fn time(&self) -> Time {
        self.0.lock().expect("nobody panics with it").time
    }

    /// Android stops the app for this long in the middle of a turn, just before the app reads the clock once more after so
    /// many times. `then` happens when it goes on.
    pub fn stop_after(&self, after: usize, span: Millis, then: impl FnOnce() + Send + 'static) {
        let then = Box::new(then);
        let stop = Stop { after, span, then };
        self.0.lock().expect("nobody panics with it").stop = Some(stop);
    }

    /// Whether a stop that was asked for hasn't come. It won't come any more.
    pub fn takes_back_the_stop(&self) -> bool {
        let mut clocks = self.0.lock().expect("nobody panics with it");
        clocks.stop.take().is_some()
    }

    /// Somebody has set the time of day.
    pub fn set_real(&self, real: Millis) {
        self.0.lock().expect("nobody panics with it").time.real = real;
    }

    /// Only after the app has ended, so there is no alarm from the previous boot.
    pub fn reboot(&self, steady: Millis, real: Millis) {
        let mut clocks = self.0.lock().expect("nobody panics with it");
        clocks.sleepers.clear();
        clocks.time = Time::unanchored(steady, steady, real);
    }

    /// When the app last went on after Android had stopped it in the middle of a turn.
    pub fn went_on(&self) -> Millis {
        self.0.lock().expect("nobody panics with it").went_on
    }

    pub fn sleeps(&self) -> u64 {
        self.0.lock().expect("nobody panics with it").sleeps
    }
}

impl Clock for TestClock {
    fn now(&self) -> Time {
        let mut clocks = self.0.lock().expect("nobody panics with it");
        if let Some(stop) = &mut clocks.stop {
            if stop.after > 0 {
                stop.after -= 1;
            } else if let Some(Stop { span, then, .. }) = clocks.stop.take() {
                clocks.time.steady += span;
                clocks.time.real += span;
                clocks.time.awake += span;
                clocks.went_on = clocks.time.steady;
                then();
            }
        }
        clocks.time
    }

    fn sleep(&self, until: Moment, alarm: &Arc<Alarm>) -> Option<Duration> {
        let mut clocks = self.0.lock().expect("nobody panics with it");
        let now = clocks.time.awake;
        let at = match until {
            Moment::Awake(at) => at,
            Moment::Steady(at) => now + (at - clocks.time.steady),
        };
        if at <= now {
            return Some(Duration::ZERO);
        }
        clocks.sleeps += 1;
        clocks.sleepers.push((at, alarm.clone()));
        None
    }

    fn is_up(&self, alarm: &Arc<Alarm>) {
        let mut clocks = self.0.lock().expect("nobody panics with it");
        clocks.sleepers.retain(|(_, its)| !Arc::ptr_eq(its, alarm));
    }
}
