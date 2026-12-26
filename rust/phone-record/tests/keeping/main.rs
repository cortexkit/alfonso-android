//! What is in the files after everything that can happen to an app.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use phone_record::{AGE, BYTES, Computer, LINES, Line, Moment, PIECE_LINES, Recorder};

const SECOND: i64 = 1_000;
const MINUTE: i64 = 60 * SECOND;
/// 25 December 2026, 9:14:02 in UTC.
const MORNING: i64 = 1_798_190_042_000;

/// A phone with a clock that a test moves.
struct Phone {
    folder: PathBuf,
    awake: Arc<AtomicI64>,
    real: Arc<AtomicI64>,
}

impl Phone {
    fn new(test: &str) -> Self {
        let program = std::env::current_exe().unwrap();
        let folder = program.with_file_name(format!("phone-record-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        Self {
            folder,
            awake: Arc::default(),
            real: Arc::new(MORNING.into()),
        }
    }

    /// The next run of the app, in front. Its clock begins at another place, as after a start of the phone.
    fn starts(&self) -> Recorder {
        self.awake.store(7 * SECOND, Ordering::Relaxed);
        let (awake, real) = (self.awake.clone(), self.real.clone());
        let now = move || Moment {
            awake: awake.load(Ordering::Relaxed),
            real: real.load(Ordering::Relaxed),
        };
        let recorder = Recorder::new(self.folder.join("record"), Arc::new(now), Arc::new(|_| 60));
        recorder.is_in_front(true);
        recorder
    }

    fn passes(&self, span: i64) {
        self.awake.fetch_add(span, Ordering::Relaxed);
        self.real.fetch_add(span, Ordering::Relaxed);
    }

    fn files(&self) -> Vec<PathBuf> {
        let files = fs::read_dir(self.folder.join("record"))
            .into_iter()
            .flatten();
        let mut files: Vec<_> = files.map(|file| file.unwrap().path()).collect();
        files.sort();
        files
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

fn text(recorder: &Recorder) -> String {
    recorder.shown().text.to_string()
}

/// Whether the record is within its limits, by the files alone.
fn is_within_the_limits(phone: &Phone) {
    let mut lines = 0;
    let mut bytes = 0;
    for file in phone.files() {
        let content = fs::read(&file).unwrap();
        bytes += content.len() as u64;
        if file.extension().is_some_and(|ending| ending == "txt") {
            lines += content.iter().filter(|byte| **byte == b'\n').count();
        }
    }
    assert!(lines <= LINES, "{lines} lines");
    assert!(bytes <= BYTES + 1_000, "{bytes} bytes");
}

#[test]
fn each_line_says_when_and_in_which_run_and_about_which_computer() {
    let phone = Phone::new("lines");
    let recorder = phone.starts();
    recorder.write(Line::new("the app has begun"));
    let [studio, attic] = ["a key", "another key"].map(Computer::of);
    recorder.driver_calls(1, attic);
    let attic = recorder.of_driver(1).unwrap();
    assert_eq!(recorder.of_driver(2), None);
    recorder.write(Line::new("there is a session").about(attic));
    phone.passes(12 * SECOND);
    recorder.write(Line::new("the session is over").after(12_000).about(attic));
    recorder.write(Line::new("it doesn't answer").about(studio));
    assert_eq!(
        phone.files(),
        [] as [PathBuf; 0],
        "nobody has waited for the storage"
    );
    let first = "2026-12-25\n\
        10:14:02 run 1: the app has begun\n\
        10:14:02 run 1: computer 1: there is a session\n\
        10:14:14 run 1: computer 1: the session is over after 12.0 s\n\
        10:14:14 run 1: computer 2: it doesn't answer\n";
    assert_eq!(text(&recorder), first);
    drop(recorder);

    // The driver counts anew in each run, and the record doesn't.
    let recorder = phone.starts();
    recorder.driver_calls(1, studio);
    let studio = recorder.of_driver(1).unwrap();
    recorder.write(Line::new("there is a session").about(studio));
    let second = "10:14:14 run 2: computer 2: there is a session\n";
    assert_eq!(text(&recorder), format!("{first}{second}"));
    let shown = recorder.shown();
    assert_eq!((shown.from, shown.lines), (Some(MORNING), 5));
    assert_eq!(shown.until, Some(MORNING + 12 * SECOND));
    assert_eq!(recorder.file_name(), "alfonso-record-2026-12-25.txt");
    let all: Vec<u8> = phone
        .files()
        .iter()
        .flat_map(|file| fs::read(file).unwrap())
        .collect();
    assert_eq!(recorder.bytes(), all.len() as u64);

    recorder.clear();
    assert_eq!((recorder.bytes(), text(&recorder)), (0, String::new()));
    let studio = recorder.of_driver(1).unwrap();
    recorder.write(Line::new("there is a session").about(studio));
    assert!(text(&recorder).ends_with("computer 1: there is a session\n"));
}

#[test]
fn only_the_last_half_hour_in_which_the_app_ran_stays() {
    let phone = Phone::new("age");
    let mut recorder = phone.starts();
    recorder.write(Line::new("the oldest"));
    // Nights between the runs count for nothing.
    for _ in 0..5 {
        phone.passes(5 * MINUTE);
        recorder.write(Line::new("five minutes later"));
        recorder.flush();
        drop(recorder);
        phone.passes(9 * 60 * MINUTE);
        recorder = phone.starts();
    }
    assert!(
        text(&recorder).contains("the oldest"),
        "25 minutes have run"
    );
    // In the back Android may have stopped the app for all of this time.
    recorder.is_in_front(false);
    phone.passes(3 * 60 * MINUTE);
    recorder.write(Line::new("in the back"));
    recorder.is_in_front(true);
    assert!(text(&recorder).contains("the oldest"));
    phone.passes(5 * MINUTE - 10 * SECOND);
    assert!(text(&recorder).contains("the oldest"));
    phone.passes(1);
    let shown = text(&recorder);
    assert!(!shown.contains("the oldest") && shown.contains("five minutes later"));

    // A piece whose last line is too old goes from the storage with the next line.
    phone.passes(AGE + 1);
    assert_eq!(text(&recorder), "");
    recorder.flush();
    for number in 0..=PIECE_LINES {
        recorder.write(Line::new("new").number(number));
    }
    recorder.flush();
    phone.passes(AGE + 1);
    recorder.write(Line::new("the newest"));
    let shown = recorder.shown();
    assert_eq!(shown.lines, 1);
    is_within_the_limits(&phone);
}

#[test]
fn a_hundred_thousand_lines_in_a_minute_stay_within_the_limits() {
    let phone = Phone::new("many");
    let recorder = phone.starts();
    let mut random = 7_u64;
    for number in 0..100_000_u64 {
        recorder.write(Line::new("line").number(number));
        phone.passes(i64::from(number % 5 < 3));
        random = random
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        if random >> 32 & 0xfff == 0 {
            recorder.flush();
            is_within_the_limits(&phone);
        }
    }
    let shown = recorder.shown();
    is_within_the_limits(&phone);
    let lines = usize::try_from(shown.lines).unwrap();
    assert!((LINES - PIECE_LINES..=LINES).contains(&lines), "{lines}");
    assert!(shown.text.ends_with("run 1: line 99999\n"));
    // The newest ones are all there.
    let first = format!("run 1: line {}\n", 100_000 - lines);
    assert!(shown.text.contains(&first));

    // Long lines reach the other limit first.
    for number in 0..LINES {
        let mut line = Line::new("a long one").number(number);
        for _ in 0..60 {
            line = line.and("operation");
        }
        recorder.write(line);
    }
    recorder.flush();
    is_within_the_limits(&phone);
    assert!(recorder.shown().lines > 1_500);
}

/// Whoever writes a line waits for nobody, also when the storage hangs.
#[test]
fn nobody_waits_for_the_storage() {
    let phone = Phone::new("hangs");
    let gate = Arc::new(Mutex::new(()));
    let (awake, real, its) = (phone.awake.clone(), phone.real.clone(), gate.clone());
    let now = move || Moment {
        awake: awake.load(Ordering::Relaxed),
        real: real.load(Ordering::Relaxed),
    };
    // The time zone is asked in the middle of the writing, so this one stands for a storage that hangs.
    let zone = move |_| {
        drop(its.lock());
        0
    };
    let recorder = Recorder::new(phone.folder.join("record"), Arc::new(now), Arc::new(zone));
    std::thread::scope(|scope| {
        let held = gate.lock().unwrap();
        recorder.write(Line::new("before"));
        let writes = scope.spawn(|| recorder.flush());
        for number in 0..3 * LINES {
            recorder.write(Line::new("meanwhile").number(number));
        }
        assert!(!writes.is_finished());
        drop(held);
    });
    let shown = recorder.shown();
    assert!(shown.text.ends_with("meanwhile 11999\n"));
    is_within_the_limits(&phone);
}

/// The thread ends with the recorder and has written everything by then.
#[test]
fn a_thread_writes_what_has_gathered() {
    let phone = Phone::new("thread");
    let folder = phone.folder.join("record");
    let now = Arc::new(|| Moment {
        awake: 0,
        real: MORNING,
    });
    let recorder = Recorder::with_a_thread(folder, now, Arc::new(|_| 0));
    recorder.write(Line::new("the last word"));
    drop(recorder);
    // It's another thread, so this takes a moment. Without it the test would never end.
    while !phone
        .files()
        .iter()
        .any(|file| fs::read_to_string(file).is_ok_and(|text| text.ends_with("the last word\n")))
    {
        std::thread::yield_now();
    }
}

/// A run can end after each byte. Then the next one finds everything but the cut line, and its own lines are whole.
#[test]
fn an_end_in_the_middle_of_a_line_costs_that_line() {
    let phone = Phone::new("cut");
    let recorder = phone.starts();
    recorder.write(Line::new("first"));
    recorder.write(Line::new("’second’"));
    recorder.flush();
    drop(recorder);
    let file = phone.folder.join("record/000001.txt");
    let whole = fs::read(&file).unwrap();
    let second = whole.iter().position(|byte| *byte == b'\n').unwrap() + 1;
    for length in 0..=whole.len() {
        fs::write(&file, &whole[..length]).unwrap();
        let recorder = phone.starts();
        recorder.write(Line::new("third"));
        let shown = text(&recorder);
        let has = |words: &str| shown.lines().filter(|line| line.ends_with(words)).count();
        // One that has lost nothing but its line break counts as cut, too.
        assert_eq!(
            has(": first"),
            usize::from(length >= second),
            "{length}: {shown}"
        );
        assert_eq!(
            has(": ’second’"),
            usize::from(length == whole.len()),
            "{length}: {shown}"
        );
        assert_eq!(has(": third"), 1, "{length}: {shown}");
    }
}

#[test]
fn a_clock_that_is_set_back_changes_neither_the_order_nor_what_stays() {
    let phone = Phone::new("clock");
    let recorder = phone.starts();
    recorder.write(Line::new("before"));
    phone.passes(MINUTE);
    phone
        .real
        .fetch_sub(400 * 24 * 60 * MINUTE, Ordering::Relaxed);
    recorder.write(Line::new("after"));
    phone.real.store(-5, Ordering::Relaxed);
    recorder.write(Line::new("long ago"));
    let expected = "2026-12-25\n10:14:02 run 1: before\n\
        2025-11-20\n10:15:02 run 1: after\n\
        1970-01-01\n00:59:59 run 1: long ago\n";
    assert_eq!(text(&recorder), expected);
    // The clock that counts can't go back. If it does all the same, no time has passed.
    phone.awake.store(0, Ordering::Relaxed);
    recorder.write(Line::new("still here"));
    assert_eq!(recorder.shown().lines, 4);
}

/// Android may empty the cache folder at any moment.
#[test]
fn a_record_whose_files_are_gone_begins_anew() {
    let phone = Phone::new("emptied");
    let recorder = phone.starts();
    let one = Computer::of("a key");
    recorder.write(Line::new("before").about(one));
    recorder.flush();
    fs::remove_dir_all(phone.folder.join("record")).unwrap();
    recorder.write(Line::new("after").about(one));
    assert!(text(&recorder).ends_with("run 1: computer 1: after\n"));
    drop(recorder);
    let recorder = phone.starts();
    assert!(text(&recorder).contains("computer 1: after"));
    drop(recorder);

    // Without the list of numbers the old lines could soon mean another computer.
    fs::remove_file(phone.folder.join("record/computers")).unwrap();
    let recorder = phone.starts();
    recorder.write(Line::new("new").about(Computer::of("another key")));
    assert!(!text(&recorder).contains("after"));
    // And where the record lies nothing can be written: nobody hears of it.
    recorder.clear();
    fs::write(phone.folder.join("record"), "a file").unwrap();
    recorder.write(Line::new("nowhere"));
    assert_eq!(text(&recorder), "");
}

#[test]
fn neither_file_has_anything_of_a_key() {
    let phone = Phone::new("keys");
    let recorder = phone.starts();
    let key = "3f9ac0d2b1e84f7793aa3f9ac0d2b1e84f7793aa";
    recorder.write(Line::new("up").about(Computer::of(key)).code(key));
    recorder.flush();
    assert_eq!(phone.files().len(), 2);
    for file in phone.files() {
        let content = fs::read(file).unwrap();
        for part in [
            key.as_bytes(),
            &key.as_bytes()[..8],
            &[0x3f, 0x9a, 0xc0, 0xd2],
        ] {
            assert!(!content.windows(part.len()).any(|its| its == part));
        }
    }
}
