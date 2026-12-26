//! Small helpers for the tests: invented documents, and random numbers.

use phone_merge::Millis;
use sha2::{Digest, Sha256};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
pub const HOUR: Millis = 60 * MINUTE;
pub const DAY: Millis = 24 * HOUR;

/// The time of day at the beginning of each test.
pub const REAL: Millis = 1_800_000_000_000;

pub const KIB: usize = 1024;
pub const MIB: usize = 1024 * KIB;

pub fn sha(bytes: &[u8]) -> String {
    let sum = Sha256::digest(bytes);
    sum.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The beginning of a PNG of this size, filled up to so many bytes. Its size is all that anybody here reads.
pub fn png(width: u32, height: u32, bytes: usize) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1A\n\0\0\0\x0DIHDR".to_vec();
    png.extend(width.to_be_bytes());
    png.extend(height.to_be_bytes());
    png.resize(bytes.max(33), 7);
    png
}

/// An archive with entries of these names and these contents, as `zip` makes it without compressing.
pub fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = Vec::new();
    let mut list = Vec::new();
    for (name, content) in entries {
        let at = zip.len() as u32;
        let sizes = [(content.len() as u32).to_le_bytes(); 2].concat();
        let length = (name.len() as u16).to_le_bytes();
        zip.extend(b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0\0\0\0\0");
        zip.extend(&sizes);
        zip.extend(length);
        zip.extend([0; 2]);
        zip.extend(name.as_bytes());
        zip.extend(*content);
        list.extend(b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\0\0\0\0\0\0");
        list.extend(&sizes);
        list.extend(length);
        list.extend([0; 12]);
        list.extend(at.to_le_bytes());
        list.extend(name.as_bytes());
    }
    let (at, count) = (zip.len() as u32, (entries.len() as u16).to_le_bytes());
    let length = list.len() as u32;
    zip.extend(list);
    zip.extend(b"PK\x05\x06\0\0\0\0");
    zip.extend([count, count].concat());
    zip.extend(length.to_le_bytes());
    zip.extend(at.to_le_bytes());
    zip.extend([0; 2]);
    zip
}

/// An app package. What says so stands behind `before` bytes of something else.
pub fn package(before: usize) -> Vec<u8> {
    zip(&[
        ("res/raw/song.ogg", &vec![5; before]),
        ("AndroidManifest.xml", b"\x03\0\x08\0"),
        ("classes.dex", b"dex\n035\0"),
    ])
}

/// So many bytes of text, in lines of different lengths.
pub fn text(seed: usize, bytes: usize) -> Vec<u8> {
    let mut text = String::new();
    let mut number = seed;
    while text.len() < bytes {
        number += 1;
        text += &format!(
            "line {number} of {seed}{}\n",
            " and more".repeat(number % 5)
        );
    }
    text.truncate(bytes);
    text.into_bytes()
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
/// `PHONE_DOCUMENTS_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_DOCUMENTS_CASE={} cargo test -p phone-documents {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_DOCUMENTS_CASE") {
        return run(only);
    }
    let count = number("PHONE_DOCUMENTS_CASES").unwrap_or(count);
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
