//! Takes the lines, and has them written.

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use crate::LINES;
use crate::files::{Files, Kept};
use crate::line::{Computer, Line};
use crate::shown::Shown;

/// A line is in its file after so long at the latest, if the storage takes it.
pub const GATHERS: Duration = Duration::from_secs(3);

/// While the app is in the back, Android can stop it at any moment without a word. So between two lines there no more than this counts as
/// time in which it ran.
const IN_THE_BACK: i64 = 10_000;

/// What a clock says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Moment {
    /// Milliseconds on a clock that never goes back and stands still while the phone sleeps.
    pub awake: i64,
    /// The time of day in Unix milliseconds.
    pub real: i64,
}

/// Asks the clock.
pub type Now = Arc<dyn Fn() -> Moment + Send + Sync>;

/// How far the phone's own time is ahead of UTC at this time of day, in minutes. It's asked on the thread that writes.
pub type Zone = Arc<dyn Fn(i64) -> i32 + Send + Sync>;

/// A line in memory.
struct Waiting {
    /// For how long this run of the app has lasted.
    ran: i64,
    real: i64,
    line: Line,
}

#[derive(Default)]
struct Pending {
    lines: VecDeque<Waiting>,
    /// When the last line came or the app has changed its place, and how long this run had lasted by then.
    last: Option<i64>,
    ran: i64,
    is_in_front: bool,
    /// Whom the driver means by its numbers.
    of_driver: HashMap<u32, Computer>,
    /// The recorder is gone.
    is_over: bool,
}

impl Pending {
    /// Counts the time until now.
    fn runs(&mut self, awake: i64) {
        let since = awake.saturating_sub(self.last.unwrap_or(awake)).max(0);
        self.ran += match self.is_in_front {
            true => since,
            false => since.min(IN_THE_BACK),
        };
        self.last = Some(awake);
    }
}

/// The record of one app. **There is one for each folder in the whole process:** two would write into the same files.
pub struct Recorder(Arc<Inner>);

/// What the thread has, too.
struct Inner {
    folder: PathBuf,
    now: Now,
    zone: Zone,
    pending: Mutex<Pending>,
    /// Rings when a line has come and when the recorder ends.
    bell: Condvar,
    /// `None` until somebody has waited for the storage once.
    files: Mutex<Option<Files>>,
}

impl Recorder {
    /// Nothing is read or written before one of the functions is called that wait for the storage. The folder is made when there's
    /// something to write, and nothing else may lie in it.
    pub fn new(folder: PathBuf, now: Now, zone: Zone) -> Self {
        Self(Arc::new(Inner {
            folder,
            now,
            zone,
            pending: Mutex::default(),
            bell: Condvar::new(),
            files: Mutex::default(),
        }))
    }

    /// The same with the thread that writes. It ends when the recorder is dropped, and writes what it still has before. When the phone has
    /// no room for one more thread, the lines are written whenever somebody else waits for the storage.
    pub fn with_a_thread(folder: PathBuf, now: Now, zone: Zone) -> Self {
        let recorder = Self::new(folder, now, zone);
        let its = recorder.0.clone();
        let thread = thread::Builder::new().name("core-record".into());
        drop(thread.spawn(move || its.gathers()));
        recorder
    }

    /// Notes that this has happened now. It never waits for the storage, so any thread may call it.
    pub fn write(&self, line: Line) {
        let Moment { awake, real } = (self.0.now)();
        let mut pending = lock(&self.0.pending);
        pending.runs(awake);
        if pending.lines.len() == LINES {
            pending.lines.pop_front();
        }
        let ran = pending.ran;
        pending.lines.push_back(Waiting { ran, real, line });
        // The thread sleeps as long as there is nothing, and after the first line it waits for more by itself.
        if pending.lines.len() == 1 {
            self.0.bell.notify_all();
        }
    }

    /// The driver calls this computer by this number from now on, until it says something else about the number.
    pub fn driver_calls(&self, number: u32, computer: Computer) {
        lock(&self.0.pending).of_driver.insert(number, computer);
    }

    /// Whom the driver means by this number.
    pub fn of_driver(&self, number: u32) -> Option<Computer> {
        lock(&self.0.pending).of_driver.get(&number).copied()
    }

    /// The app is in front, or has left it. It decides how the time of a run counts.
    pub fn is_in_front(&self, is_in_front: bool) {
        let awake = (self.0.now)().awake;
        let mut pending = lock(&self.0.pending);
        pending.runs(awake);
        pending.is_in_front = is_in_front;
    }

    // What waits for the storage

    /// Writes everything that has gathered. To be called when the app leaves the front, because Android may end it from then on.
    pub fn flush(&self) {
        self.0.with_files(|_, _| ());
    }

    /// The record as it is now.
    pub fn shown(&self) -> Shown {
        self.0.with_files(|files, ran| Shown::new(&files.read(ran)))
    }

    /// The name of the file for whoever shares the record now.
    pub fn file_name(&self) -> String {
        let real = (self.0.now)().real;
        crate::file_name(real, (self.0.zone)(real))
    }

    /// How much room the record takes.
    pub fn bytes(&self) -> u64 {
        self.0.with_files(|files, _| files.bytes())
    }

    /// Deletes everything, also what isn't written yet.
    pub fn clear(&self) {
        let mut held = lock(&self.0.files);
        lock(&self.0.pending).lines.clear();
        held.get_or_insert_with(|| Files::open(&self.0.folder))
            .clear();
    }
}

impl Inner {
    /// Brings the files up to date first. `does` gets how long the app has run until now, over all of its runs.
    fn with_files<T>(&self, does: impl FnOnce(&mut Files, i64) -> T) -> T {
        let mut held = lock(&self.files);
        let files = held.get_or_insert_with(|| {
            let mut files = Files::open(&self.folder);
            files.end_the_last_line();
            files
        });
        let (lines, ran) = {
            let awake = (self.now)().awake;
            let mut pending = lock(&self.pending);
            pending.runs(awake);
            (std::mem::take(&mut pending.lines), pending.ran)
        };
        let before = files.ran_before;
        let run = files.run;
        let lines: Vec<Kept> = (lines.into_iter())
            .map(|waiting| {
                let number = (waiting.line.computer).map(|computer| files.number(computer));
                Kept {
                    ran: before + waiting.ran,
                    real: waiting.real,
                    ahead: (self.zone)(waiting.real),
                    run,
                    words: waiting.line.finish(number),
                }
            })
            .collect();
        files.append(&lines);
        does(files, before + ran)
    }

    /// The thread. It sleeps until the first line comes, waits for more, and writes them together.
    fn gathers(&self) {
        loop {
            let is_over = {
                let waits = |pending: &mut Pending| pending.lines.is_empty() && !pending.is_over;
                let waited = self.bell.wait_while(lock(&self.pending), waits);
                waited.unwrap_or_else(PoisonError::into_inner).is_over
            };
            if !is_over {
                thread::sleep(GATHERS);
            }
            self.with_files(|_, _| ());
            if is_over {
                return;
            }
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        lock(&self.0.pending).is_over = true;
        self.0.bell.notify_all();
    }
}

impl fmt::Debug for Recorder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Recorder")
    }
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}
