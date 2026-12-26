//! The app's own record, in a file: what the work loop and the driver say about themselves, and nothing of this program.

use std::fmt::Debug;
use std::fs::File;
use std::io::Write as _;
use std::sync::{Arc, Mutex, PoisonError};

use crate::clock;

/// Keys and fingerprints are longer than this, and nothing else in the record is.
const LONGEST_NUMBER: usize = 20;

/// Where the lines go. `None` when nobody wants them.
#[derive(Clone)]
pub struct Log(Option<Arc<Mutex<File>>>);

impl Log {
    pub fn new(file: Option<File>) -> Self {
        Self(file.map(|file| Arc::new(Mutex::new(file))))
    }

    /// Writes a line at once. It's called on the core's threads, which on a phone must never wait for a file. Here the last lines
    /// before an end are worth more than the time.
    pub fn line(&self, whose: &str, line: &impl Debug) {
        let Some(file) = &self.0 else { return };
        let line = without_keys(&format!("{line:?}"));
        let line = format!("{} {whose}: {line}\n", clock::real());
        let mut file = file.lock().unwrap_or_else(PoisonError::into_inner);
        // A full disk mustn't end the test.
        let _ = file.write_all(line.as_bytes());
    }
}

/// Leaves the first four characters of each public key, enough to tell two computers apart.
fn without_keys(line: &str) -> String {
    let mut short = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        let run = rest
            .find(|its: char| !its.is_ascii_hexdigit())
            .unwrap_or(rest.len());
        if run > LONGEST_NUMBER {
            short.push_str(&rest[..4]);
            short.push('…');
            rest = &rest[run..];
            continue;
        }
        let same = if run == 0 { first.len_utf8() } else { run };
        short.push_str(&rest[..same]);
        rest = &rest[same..];
    }
    short
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_key_is_in_a_line() {
        let key = "ab12".repeat(16);
        let line = format!("Up(\"{key}\", 1798000000000, \"wörter\")");
        assert_eq!(
            without_keys(&line),
            "Up(\"ab12…\", 1798000000000, \"wörter\")"
        );
    }
}
