//! Code that's read line by line, as far as somebody has asked.

use std::ops::Range;

use rune_highlights::{
    HighlightSession, LineBytePos, LineStatus, SessionConfig, SessionEdit, Token,
};

use crate::Language;

/// A line with more bytes has no parts. Nobody reads such a line, and it can have a hundred thousand of them.
pub const LONGEST_LINE: usize = 2_000;

/// So much text of one [`Code`] is read. What comes behind it has no parts.
pub const MOST_TEXT: usize = 512 * 1024;

/// What a part of a line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Kind(Token);

impl Kind {
    /// Its name, from the general to the special: "string", "string.escape". A table of colors that doesn't have a name
    /// takes the color of the name without its last word.
    pub fn name(self) -> &'static str {
        self.0.name()
    }

    /// Its place in [`Kind::all`]. It's the same in a whole version of the app and can be another one in the next, so it
    /// may cross to the screen, but not into a file.
    pub fn number(self) -> u8 {
        // There are 73 of them.
        self.0.index() as u8
    }

    /// All kinds. The first is "none", which no part has.
    pub fn all() -> impl Iterator<Item = Self> {
        Token::all().map(Self)
    }
}

/// A part of a line that has a kind. What lies between two parts has none. The spaces behind a word mostly belong to it, so
/// a kind can have a color of its letters, but no background and no line below them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// From where to where in the line, in units of UTF-16, which is how Android counts.
    pub units: Range<u32>,
    /// What it is.
    pub kind: Kind,
}

/// Lines of code, and how far they have been read.
///
/// A line can only be read rightly when those before it have been: a remark can begin a hundred lines above. So the first
/// line that's added should be the first of the text, or one where nothing is open.
pub struct Code {
    session: HighlightSession,
    /// Lines that nobody has asked for yet. They go into the session together, because each change of it costs something.
    waiting: String,
    /// All lines that were added.
    count: usize,
    /// The first line that is no longer read, because there was too much text before it.
    ends: Option<usize>,
    /// All bytes that were taken, with one for the end of each line.
    size: usize,
    read: usize,
}

impl Code {
    /// Code without a line.
    pub fn new(language: Language) -> Self {
        let config = SessionConfig::new().with_max_line_bytes(Some(LONGEST_LINE));
        Self {
            session: HighlightSession::with_config(language.0, "", config),
            waiting: String::new(),
            count: 0,
            ends: None,
            size: 0,
            read: 0,
        }
    }

    /// Adds a line, without its end.
    ///
    /// A line that is too long has no parts, but it's read, because a remark can begin or end in it.
    pub fn add(&mut self, line: &str) {
        let is_full = self.size + line.len() >= MOST_TEXT;
        if self.ends.is_none() && is_full {
            self.ends = Some(self.count);
        }
        self.count += 1;
        if self.ends.is_some() {
            return;
        }
        self.size += line.len() + 1;
        // For Rune these two end a line, and then the numbers of all lines behind this one would be wrong. A space is as
        // long as they are.
        for piece in line.split_inclusive(['\r', '\n']) {
            let text = piece.trim_end_matches(['\r', '\n']);
            self.waiting.push_str(text);
            if text.len() < piece.len() {
                self.waiting.push(' ');
            }
        }
        self.waiting.push('\n');
    }

    /// Adds a line of which only the beginning is known. It has no parts, and the next line is read as if this one were
    /// empty.
    pub fn add_unknown(&mut self) {
        self.add("");
    }

    /// How many lines were added.
    pub fn count(&self) -> usize {
        self.count
    }

    /// So much text has come that nothing behind it is read.
    pub fn is_full(&self) -> bool {
        self.ends.is_some()
    }

    /// The parts of these lines, counted from zero, in their order. There's an entry for each line that was added, and none
    /// for others.
    pub fn parts(&mut self, lines: Range<usize>) -> Vec<Vec<Part>> {
        let end = lines.end.min(self.count);
        let start = lines.start.min(end);
        let known = end.min(self.ends.unwrap_or(end));
        if start < known {
            self.take_waiting();
            self.read += self.session.flush_through(known).lines_processed;
        }
        let mut found = Vec::new();
        (start..end)
            .map(|line| {
                let status = if line < known {
                    self.session.line_tokens_into(line, &mut found)
                } else {
                    None
                };
                if status != Some(LineStatus::Ready) || found.is_empty() {
                    return Vec::new();
                }
                let text = self.session.line_text(line).unwrap_or_default();
                in_units(text, &found)
            })
            .collect()
    }

    /// A line that was read, as Rune has it. All of its letters stand where they stood.
    pub(crate) fn line(&mut self, line: usize) -> &str {
        self.session.line_text(line).unwrap_or_default()
    }

    /// How often a line has been read since the beginning. For tests, which count work and not time.
    pub fn lines_read(&self) -> usize {
        self.read
    }

    /// About how many bytes this takes in memory.
    pub fn memory(&self) -> usize {
        self.session.memory_bytes() + self.waiting.capacity()
    }

    fn take_waiting(&mut self) {
        if self.waiting.is_empty() {
            return;
        }
        // The text in the session always ends with the end of a line, so its last line is an empty one, and the new text
        // goes there.
        let last = LineBytePos::new(self.session.line_count().saturating_sub(1), 0);
        // This fails only when Rune has given up on an earlier line. Then no line has a kind any more, and that's right.
        let _ = self
            .session
            .apply_edit(SessionEdit::from_line_bytes(last, last, &self.waiting));
        self.waiting = String::new();
    }
}

/// Bytes turned into units of UTF-16, with neighbours of the same kind joined.
fn in_units(text: &str, found: &[(Range<usize>, Token)]) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::with_capacity(found.len());
    let (mut byte, mut unit) = (0, 0);
    let mut unit_at = |to: usize| {
        let units: usize = text
            .get(byte..to)
            .unwrap_or_default()
            .chars()
            .map(char::len_utf16)
            .sum();
        (byte, unit) = (to, unit + units as u32);
        unit
    };
    for (bytes, token) in found {
        let units = unit_at(bytes.start)..unit_at(bytes.end);
        let kind = Kind(*token);
        match parts.last_mut() {
            Some(last) if last.kind == kind && last.units.end == units.start => {
                last.units.end = units.end
            }
            _ => parts.push(Part { units, kind }),
        }
    }
    parts
}
