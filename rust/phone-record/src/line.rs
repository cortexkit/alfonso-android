//! One line, and what may stand in it.

use std::fmt::{self, Write as _};

use sha2::{Digest as _, Sha256};

/// A line has at most so many bytes. Only a list of operations comes near it.
const LONGEST: usize = 500;
/// The longest code that is a code.
const LONGEST_CODE: usize = 80;

/// A computer in a line. It's the hash of its key, so that nobody who reads the memory of the app finds the key here. In the record it's a
/// number.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Computer(pub(crate) [u8; 32]);

impl Computer {
    /// The computer with this key, in whatever form the key is written. The same form gives the same computer.
    pub fn of(key: &str) -> Self {
        Self(Sha256::digest(key).into())
    }
}

impl fmt::Debug for Computer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Computer")
    }
}

/// Something that has happened, in finished words. **It can't be made from a text that isn't in the code of the app,** except for a
/// [code](Self::code).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub(crate) computer: Option<Computer>,
    pub(crate) words: String,
}

impl Line {
    /// Begins with these words.
    pub fn new(words: &'static str) -> Self {
        Self {
            computer: None,
            words: words.to_owned(),
        }
    }

    /// The line is about this computer: "computer 2: " stands before it.
    #[must_use]
    pub fn about(mut self, computer: Computer) -> Self {
        self.computer = Some(computer);
        self
    }

    /// Adds these words behind a space.
    #[must_use]
    pub fn and(self, words: &'static str) -> Self {
        self.push(words)
    }

    /// Adds these words as they are.
    #[must_use]
    pub fn then(mut self, words: &'static str) -> Self {
        self.words.push_str(words);
        self
    }

    /// Adds a number behind a space.
    #[must_use]
    pub fn number(self, number: impl TryInto<u64>) -> Self {
        match number.try_into() {
            Ok(number) => self.push(&number.to_string()),
            Err(_) => self.push("a number below zero"),
        }
    }

    /// Adds how long something took, given in milliseconds: "after 340 ms", "after 12.5 s", "after 3 min".
    #[must_use]
    pub fn after(self, millis: u64) -> Self {
        let line = self.push("after");
        match millis {
            0..1_000 => line.push(&format!("{millis} ms")),
            1_000..60_000 => line.push(&format!("{}.{} s", millis / 1_000, millis % 1_000 / 100)),
            _ => line.push(&format!("{} min", millis / 60_000)),
        }
    }

    /// Adds a code of a service, or the name of a state in this app or in a library, behind a space.
    ///
    /// Such a word comes as a text, and nobody can prove what is in one. So it gets in only when it looks like a code through and
    /// through: names in the manner of `not_paired` or `NotPaired(TooSlow)`, or one of the few single words that are known here. A name
    /// of a person or of a computer, an address, a key and a sentence don't. In their place stands that there was something.
    #[must_use]
    pub fn code(self, code: &str) -> Self {
        match readable(code) {
            Some(code) => self.push(&code),
            None => self.push("(a word that isn't known here)"),
        }
    }

    /// Adds a place in the code, as `file!()` and `line!()` name it. Only the end of the path, because the beginning names the folder of
    /// whoever has built the app.
    #[must_use]
    pub fn place(self, file: &str, line: u32) -> Self {
        let file = file.rsplit("/src/").next().unwrap_or(file);
        let is_good = |sign: char| matches!(sign, 'a'..='z' | '0'..='9' | '_' | '/');
        let is_a_file = file
            .strip_suffix(".rs")
            .is_some_and(|name| !name.starts_with('/') && name.chars().all(is_good));
        match is_a_file && file.len() < LONGEST_CODE {
            true => self.push(&format!("{file}:{line}")),
            false => self.push("a place in a library"),
        }
    }

    fn push(mut self, words: &str) -> Self {
        if !self.words.is_empty() && !self.words.ends_with(' ') {
            self.words.push(' ');
        }
        self.words.push_str(words);
        self
    }

    /// The finished words. Everything in them is ASCII but for our own sentences, so a cut can only fall into one of those.
    pub(crate) fn finish(&self, computer: Option<u32>) -> String {
        let mut words = String::with_capacity(self.words.len() + 16);
        if let Some(number) = computer {
            // Writing to a text can't fail.
            let _ = write!(words, "computer {number}: ");
        }
        // Nobody writes a line break into a sentence, but one would make two lines of it, the second without a time.
        words.extend(self.words.chars().map(|sign| match sign {
            '\n' | '\r' | '\t' => ' ',
            sign => sign,
        }));
        if words.len() > LONGEST {
            words.truncate(words.floor_char_boundary(LONGEST));
            words.push('…');
        }
        words
    }
}

/// The single words that are codes. Any other single word could be the name of a person or of a computer.
const SINGLE: [&str; 66] = [
    "accepted",
    "active",
    "answered",
    "away",
    "blocked",
    "busy",
    "cancelled",
    "closed",
    "compared",
    "confirmed",
    "conflict",
    "connected",
    "connecting",
    "damaged",
    "declined",
    "dialing",
    "done",
    "empty",
    "ended",
    "expired",
    "failed",
    "false",
    "forbidden",
    "full",
    "given",
    "gone",
    "internal",
    "invalid",
    "kept",
    "local",
    "locked",
    "lost",
    "malformed",
    "missing",
    "mismatch",
    "moved",
    "none",
    "offline",
    "online",
    "overloaded",
    "paired",
    "pending",
    "present",
    "proved",
    "ran",
    "refused",
    "rejected",
    "removed",
    "restarting",
    "revoked",
    "running",
    "saved",
    "silent",
    "stale",
    "stopped",
    "stored",
    "system",
    "timeout",
    "transport",
    "true",
    "unauthorized",
    "unavailable",
    "unknown",
    "unreachable",
    "updating",
    "waiting",
];

/// The code as a person reads it, or `None` if it may be something else. `NotPaired(TooSlow)` becomes "not paired: too slow". A code of a
/// service stays as it is, because somebody will look for it there.
fn readable(code: &str) -> Option<String> {
    if code.is_empty() || code.len() > LONGEST_CODE {
        return None;
    }
    if code.bytes().all(|byte| byte.is_ascii_digit()) {
        return (code.len() <= 9).then(|| code.to_owned());
    }
    let mut words = String::new();
    // Debug writes what stands in parentheses behind the name, and our own code sometimes puts a colon there.
    for part in code
        .split(['(', ')', ':', ',', ' '])
        .filter(|part| !part.is_empty())
    {
        if !words.is_empty() {
            words.push_str(": ");
        }
        words.push_str(&name(part)?);
    }
    // A text with a space that isn't behind a colon or a comma is a sentence, and a sentence can say anything.
    let is_a_sentence = code
        .match_indices(' ')
        .any(|(at, _)| !code[..at].ends_with([':', ',']));
    (!words.is_empty() && !is_a_sentence).then_some(words)
}

/// One name of a state or a code.
fn name(part: &str) -> Option<String> {
    let part = part.trim_matches('"');
    if part.len() <= 9 && !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()) {
        return Some(part.to_owned());
    }
    let is_plain = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    if !part.starts_with(|sign: char| sign.is_ascii_alphabetic()) || !part.bytes().all(is_plain) {
        return None;
    }
    // A key in hex or base64 has digits everywhere. A code has the number of a version at most.
    if part.bytes().filter(u8::is_ascii_digit).count() > 4 {
        return None;
    }
    let is_long_hex =
        |word: &str| word.len() > 12 && word.bytes().all(|byte| byte.is_ascii_hexdigit());
    if part.split('_').any(is_long_hex) {
        return None;
    }
    if part.contains('_') {
        let is_small = |byte: u8| !byte.is_ascii_uppercase();
        return part.bytes().all(is_small).then(|| part.to_owned());
    }
    let mut words = String::new();
    let mut humps = 0;
    for sign in part.chars() {
        if sign.is_ascii_uppercase() {
            humps += 1;
            if !words.is_empty() {
                words.push(' ');
            }
        }
        words.push(sign.to_ascii_lowercase());
    }
    let is_single = humps <= 1 && SINGLE.contains(&&*words);
    // Each part of the name of a state is a word. In `McKenzie` one isn't, and in a key in base64 hardly any.
    let is_a_word =
        |word: &str| word.len() > 2 || matches!(word, "no" | "is" | "in" | "to" | "of" | "by");
    let is_a_state = (2..=8).contains(&humps)
        && part.starts_with(|sign: char| sign.is_ascii_uppercase())
        && words.split(' ').all(is_a_word);
    (is_single || is_a_state).then_some(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_read_as_words_and_one_of_a_service_stays_as_it_is() {
        for (code, words) in [
            ("NotPaired", "not paired"),
            ("Away(NotAnswering)", "away: not answering"),
            ("Unknown: NoAnswer", "unknown: no answer"),
            ("\"timeout\"", "timeout"),
            ("fed_body_too_large", "fed_body_too_large"),
            ("refused", "refused"),
            ("426", "426"),
        ] {
            assert_eq!(readable(code).as_deref(), Some(words), "{code}");
        }
    }

    #[test]
    fn what_isnt_a_code_leaves_nothing_of_itself() {
        for text in [
            "",
            "Ada",
            "studio",
            "Ada Lovelace",
            "mila-macbook",
            "studio.local",
            "McKenzie",
            "ada@example.test",
            "192.0.2.7:9444",
            "2001:db8::1",
            "fe80::1",
            "/Users/ada/notes",
            "cannot reach ada",
            "not paired with Ada",
            "3f9ac0d2b1e84f7793aa",
            "deadbeefdeadbeef",
            "abcdefabcdefab_code",
            "eyJhbGciOiJFZERTQSJ9",
            "TmF0aGFuSXNOb3RIZXJl",
            "Some(\"Ada\")",
            "Refused(studio)",
            "zeile\numbruch",
            "ÄrgerMitUmlaut",
        ] {
            assert_eq!(readable(text), None, "{text}");
            let line = Line::new("it says").code(text);
            assert_eq!(line.words, "it says (a word that isn't known here)");
        }
    }

    #[test]
    fn numbers_and_places_are_written_out() {
        let line = Line::new("over").after(340);
        assert_eq!(line.words, "over after 340 ms");
        assert_eq!(Line::new("").after(12_590).words, "after 12.5 s");
        assert_eq!(Line::new("").after(200_000).words, "after 3 min");
        assert_eq!(Line::new("").number(-1_i64).words, "a number below zero");
        let place = |file| Line::new("at").place(file, 7).words;
        assert_eq!(
            place("/home/ada/.cargo/registry/client/src/link/dial.rs"),
            "at link/dial.rs:7"
        );
        assert_eq!(place("/home/ada/dial.rs"), "at a place in a library");
        assert_eq!(place("Ada.rs"), "at a place in a library");
    }

    #[test]
    fn a_line_is_one_line_and_not_a_long_one() {
        let line = Line::new("one\ntwo").finish(Some(3));
        assert_eq!(line, "computer 3: one two");
        let mut line = Line::new("a");
        for _ in 0..300 {
            line = line.and("’’");
        }
        let words = line.finish(None);
        assert!(words.len() <= LONGEST + '…'.len_utf8() && words.ends_with('…'));
    }

    #[test]
    fn nothing_of_a_key_is_in_the_debug_text() {
        let line = Line::new("up").about(Computer::of("a key"));
        assert_eq!(
            format!("{line:?}"),
            "Line { computer: Some(Computer), words: \"up\" }"
        );
    }
}
