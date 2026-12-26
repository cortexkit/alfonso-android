//! A passage of a document: making it from a place in the source, and finding it again in another version.
//!
//! What is sent is a quote of the **source** and not of what is drawn, together with what stands around it. A passage is
//! found again only where that is certain. A note that hangs on a similar place would say something about words that
//! nobody has meant.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use unicode_segmentation::{GraphemeCursor, UnicodeSegmentation};

/// The longest quote in bytes.
const QUOTE: usize = 4_096;
/// So many letters are taken along on each side of the quote,
const AROUND_LETTERS: usize = 32;
/// and at most so many bytes.
const AROUND_BYTES: usize = 256;

/// One version of a document: its text, and its checksum, by which the computers name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    version: Arc<str>,
    text: Arc<str>,
    /// Where each line begins.
    lines: Arc<[usize]>,
}

impl Text {
    /// Takes the text whose bytes have this SHA-256, in 64 hex digits. It's read once, to know its lines.
    pub fn new(version: impl Into<Arc<str>>, text: impl Into<Arc<str>>) -> Self {
        let text = text.into();
        let mut lines = vec![0];
        let mut after_return = false;
        for (at, letter) in text.char_indices() {
            if ends_a_line(letter) {
                let next = at + letter.len_utf8();
                if letter == '\n' && after_return {
                    // The two signs of Windows are one end of a line.
                    lines.pop();
                }
                lines.push(next);
            }
            after_return = letter == '\r';
        }
        Self {
            version: version.into(),
            text,
            lines: lines.into(),
        }
    }

    /// The SHA-256 of its bytes.
    pub fn version(&self) -> &Arc<str> {
        &self.version
    }

    /// The text itself.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The number of the line that this byte belongs to, counted from one.
    fn line(&self, at: usize) -> u32 {
        let before = self.lines.partition_point(|start| *start <= at);
        u32::try_from(before.max(1)).unwrap_or(u32::MAX)
    }

    /// How many lines it has. The end of the last line doesn't begin another one.
    pub(crate) fn line_count(&self) -> usize {
        self.lines.len() - usize::from(self.lines.last() == Some(&self.text.len()))
    }

    /// From where to where this line goes with its end.
    fn whole_line(&self, line: u32) -> Range<usize> {
        let start = |line: usize| self.lines.get(line).copied().unwrap_or(self.text.len());
        let line = line as usize;
        start(line.saturating_sub(1))..start(line)
    }

    /// The bytes of this line without its end. Lines are counted from one.
    pub(crate) fn line_bytes(&self, line: u32) -> Range<usize> {
        let whole = self.whole_line(line);
        whole.start..whole.end - self.line_end(line).len()
    }

    /// With what this line ends. Nothing at the end of a text that stops in the middle of one.
    pub(crate) fn line_end(&self, line: u32) -> &str {
        let whole = &self.text[self.whole_line(line)];
        if whole.ends_with("\r\n") {
            return "\r\n";
        }
        let last = whole.char_indices().next_back();
        last.filter(|(_, sign)| ends_a_line(*sign))
            .map_or("", |(at, _)| &whole[at..])
    }

    /// The beginning of these bytes, at most so many of them, and never a part of a letter.
    pub(crate) fn whole_letters(&self, bytes: Range<usize>, most: usize) -> Range<usize> {
        if bytes.len() <= most {
            return bytes;
        }
        let cut = bytes.start + most;
        // A row of a thousand accents isn't a letter.
        let near = (cut.saturating_sub(200).max(bytes.start + 1)..=cut).rev();
        let end = (near.clone().find(|at| self.is_between_letters(*at)))
            .or_else(|| near.clone().find(|at| self.text.is_char_boundary(*at)));
        bytes.start..end.unwrap_or(bytes.start)
    }

    /// These bytes, and the rest of a letter that they only have in part. A phone and this crate can see letters differently,
    /// for example a new emoji, and a selection shouldn't fail for that.
    pub fn with_whole_letters(&self, bytes: Range<usize>) -> Range<usize> {
        // A row of a thousand accents isn't a letter.
        const NEAR: usize = 200;
        let end = bytes.end.min(self.text.len());
        let start = bytes.start.min(end);
        let before = (start.saturating_sub(NEAR)..=start).rev();
        let behind = end..=end.saturating_add(NEAR).min(self.text.len());
        let first = before.into_iter().find(|at| self.is_between_letters(*at));
        let last = behind.into_iter().find(|at| self.is_between_letters(*at));
        first.unwrap_or(start)..last.unwrap_or(end)
    }

    fn place(&self, bytes: Range<usize>) -> Place {
        Place {
            first_line: self.line(bytes.start),
            // A quote that takes the end of its line along ends on that line and not on the next.
            last_line: self.line(bytes.start.max(bytes.end.saturating_sub(1))),
            bytes,
        }
    }

    /// Whether a letter begins here, as a person sees letters. It's also true for the end of the text.
    fn is_between_letters(&self, at: usize) -> bool {
        self.text.is_char_boundary(at)
            && GraphemeCursor::new(at, self.text.len(), true)
                .is_boundary(&self.text, 0)
                .unwrap_or(false)
    }
}

/// Everything that ends a line for the apps of the computers and the iPhone.
fn ends_a_line(sign: char) -> bool {
    matches!(sign, '\n'..='\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// Where a passage stands in a version of the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// Its bytes in the source.
    pub bytes: Range<usize>,
    /// The line where it begins, counted from one.
    pub first_line: u32,
    /// The line where it ends.
    pub last_line: u32,
}

/// Why no note can be written on a passage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CannotQuote {
    /// It has more than 4,096 bytes. It's refused and not cut: the quote is what the Fonso reads.
    TooLong,
    /// It's empty, ends beyond the text, or cuts a letter in two.
    NotAPassage,
}

/// A quote of the source, with what stands around it.
///
/// The places in it are of this phone, in bytes of UTF-8, and are only there in a passage that was made here. Another
/// app may count otherwise, so those of its notes aren't even read.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passage {
    exact: Arc<str>,
    prefix: Arc<str>,
    suffix: Arc<str>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    made: Option<Made>,
}

/// Where a passage stood in the version that it was made from.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Made {
    pub start: usize,
    pub end: usize,
    pub first_line: u32,
    pub last_line: u32,
}

/// Without the words, which are private.
impl std::fmt::Debug for Passage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Passage({} bytes)", self.exact.len())
    }
}

impl Passage {
    /// Makes a passage of these bytes of the source.
    ///
    /// # Errors
    ///
    /// When there can't be a note on them.
    pub fn of(text: &Text, bytes: Range<usize>) -> Result<Self, CannotQuote> {
        let source = &*text.text;
        if bytes.is_empty()
            || bytes.end > source.len()
            || !text.is_between_letters(bytes.start)
            || !text.is_between_letters(bytes.end)
        {
            return Err(CannotQuote::NotAPassage);
        }
        if bytes.len() > QUOTE {
            return Err(CannotQuote::TooLong);
        }
        let before = around(source[..bytes.start].graphemes(true).rev());
        let after = around(source[bytes.end..].graphemes(true));
        let place = text.place(bytes.clone());
        Ok(Self {
            exact: source[bytes.clone()].into(),
            prefix: source[bytes.start - before..bytes.start].into(),
            suffix: source[bytes.end..bytes.end + after].into(),
            made: Some(Made {
                start: bytes.start,
                end: bytes.end,
                first_line: place.first_line,
                last_line: place.last_line,
            }),
        })
    }

    /// A passage of a note that has come from a computer.
    pub(crate) fn quoted(exact: Arc<str>, prefix: Arc<str>, suffix: Arc<str>) -> Self {
        Self {
            exact,
            prefix,
            suffix,
            made: None,
        }
    }

    /// The quote.
    pub fn exact(&self) -> &Arc<str> {
        &self.exact
    }

    /// What stands before it.
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// What stands after it.
    pub fn suffix(&self) -> &str {
        &self.suffix
    }

    pub(crate) fn made(&self) -> Option<&Made> {
        self.made.as_ref()
    }

    /// Where it stands if these are the very bytes that it was made from: at its own place, also when the same words
    /// stand elsewhere, too. `None` if other words are there.
    pub(crate) fn at_its_own_place(&self, text: &Text, start: usize) -> Option<Place> {
        let source = text.text.as_bytes();
        let end = start.checked_add(self.exact.len())?;
        let is_there = source.get(start..end)? == self.exact.as_bytes()
            && source[..start].ends_with(self.prefix.as_bytes())
            && source[end..].starts_with(self.suffix.as_bytes());
        is_there.then(|| text.place(start..end))
    }

    /// Where it stands in the very version that it was written on, if its quote is there only once on the lines that were
    /// written down with it. Everybody counts lines alike, so this is no guess, also when the same words stand elsewhere.
    pub(crate) fn on_its_lines(&self, text: &Text, lines: (u32, u32)) -> Option<Place> {
        let exact = &*self.exact;
        let (first, last) = lines;
        if exact.is_empty() || last as usize > text.line_count() {
            return None;
        }
        let from = text.whole_line(first).start;
        let to = text.whole_line(last).end;
        // Quotes can overlap, as "aa" does in "aaa", and then nobody knows which one is meant.
        let mut found = (from..=to.checked_sub(exact.len())?)
            .filter(|at| text.text.as_bytes()[*at..].starts_with(exact.as_bytes()))
            .map(|at| text.place(at..at + exact.len()))
            .filter(|place| (place.first_line, place.last_line) == lines);
        let place = found.next()?;
        found.next().is_none().then_some(place)
    }

    /// Finds it in a version of the document. It's found when there is exactly one place where the quote and what stands
    /// around it fit. If there isn't, exactly one place with the quote is enough. Otherwise it isn't found, and nobody
    /// guesses.
    pub fn find(&self, text: &Text) -> Option<Place> {
        find_all(text, &[self]).places.pop().flatten()
    }
}

/// The bytes of whole letters, the nearest first, up to the limits. It stops before a letter that doesn't fit and never
/// leaves one out, so that what is taken along always touches the quote.
fn around<'a>(letters: impl Iterator<Item = &'a str>) -> usize {
    let mut bytes = 0;
    for letter in letters.take(AROUND_LETTERS) {
        if bytes + letter.len() > AROUND_BYTES {
            break;
        }
        bytes += letter.len();
    }
    bytes
}

/// What [`find_all`] has found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The place of each passage, in the order given.
    pub places: Vec<Option<Place>>,
    /// So many bytes of the document were looked at for it.
    pub read: usize,
}

/// Finds many passages, each by the rule of [`Passage::find`], and reads the text only once.
pub fn find_all(text: &Text, passages: &[&Passage]) -> Found {
    let mut finder = Finder::of(passages);
    let source = text.text.as_bytes();
    let mut read = 0;
    if !finder.quotes.is_empty() {
        read = source.len();
        let mut node = Finder::ROOT;
        for (at, byte) in source.iter().enumerate() {
            node = finder.next(node, *byte);
            read += finder.look_at(node, source, at + 1);
        }
    }
    let mut places = vec![None; passages.len()];
    for candidate in finder.quotes.into_iter().flat_map(|quote| quote.wanted) {
        places[candidate.index] = candidate.found().map(|start| {
            let end = start + passages[candidate.index].exact.len();
            text.place(start..end)
        });
    }
    Found { places, read }
}

/// All quotes in one tree of bytes, in which each node knows where to go on when the next byte doesn't fit (the way of
/// Aho and Corasick). So each byte of the document is taken once, however many quotes there are.
struct Finder<'a> {
    nodes: Vec<Node>,
    /// The children of the root by their byte. Most of a document is read there.
    first: [u32; 256],
    quotes: Vec<Quote<'a>>,
}

struct Node {
    byte: u8,
    child: u32,
    sibling: u32,
    /// The node of the longest end of this one's bytes that is a beginning of a quote.
    shorter: u32,
    /// The quote that ends here,
    quote: u32,
    /// and the nearest node on the way of `shorter` where another one ends.
    also: u32,
}

/// One quote, and everybody who looks for it.
struct Quote<'a> {
    length: usize,
    wanted: Vec<Candidate<'a>>,
}

struct Candidate<'a> {
    index: usize,
    passage: &'a Passage,
    /// The first place of the quote, and how many there are.
    first: usize,
    count: u32,
    /// The same with what stands around it.
    first_around: usize,
    count_around: u32,
}

impl Candidate<'_> {
    fn found(&self) -> Option<usize> {
        if self.count_around == 1 {
            return Some(self.first_around);
        }
        (self.count == 1).then_some(self.first)
    }

    /// Whatever comes, it isn't found any more.
    fn is_hopeless(&self) -> bool {
        self.count_around > 1
    }
}

/// No node, or no quote.
const NONE: u32 = u32::MAX;

impl<'a> Finder<'a> {
    const ROOT: u32 = 0;

    fn of(passages: &[&'a Passage]) -> Self {
        let mut finder = Self {
            nodes: Vec::new(),
            first: [NONE; 256],
            quotes: Vec::new(),
        };
        finder.add_node(0);
        let mut known: HashMap<&str, usize> = HashMap::new();
        for (index, passage) in passages.iter().enumerate() {
            if passage.exact.is_empty() {
                continue;
            }
            let quote = *known.entry(&passage.exact).or_insert_with(|| {
                finder.quotes.push(Quote {
                    length: passage.exact.len(),
                    wanted: Vec::new(),
                });
                finder.quotes.len() - 1
            });
            finder.quotes[quote].wanted.push(Candidate {
                index,
                passage,
                first: 0,
                count: 0,
                first_around: 0,
                count_around: 0,
            });
            if finder.quotes[quote].wanted.len() == 1 {
                finder.add_quote(passage.exact.as_bytes(), quote as u32);
            }
        }
        finder.link();
        finder
    }

    fn add_node(&mut self, byte: u8) -> u32 {
        self.nodes.push(Node {
            byte,
            child: NONE,
            sibling: NONE,
            shorter: Self::ROOT,
            quote: NONE,
            also: NONE,
        });
        (self.nodes.len() - 1) as u32
    }

    fn add_quote(&mut self, bytes: &[u8], quote: u32) {
        let mut node = Self::ROOT;
        for byte in bytes {
            node = match self.child(node, *byte) {
                Some(child) => child,
                None => {
                    let child = self.add_node(*byte);
                    let sibling = std::mem::replace(&mut self.nodes[node as usize].child, child);
                    self.nodes[child as usize].sibling = sibling;
                    if node == Self::ROOT {
                        self.first[usize::from(*byte)] = child;
                    }
                    child
                }
            };
        }
        self.nodes[node as usize].quote = quote;
    }

    fn child(&self, node: u32, byte: u8) -> Option<u32> {
        if node == Self::ROOT {
            let child = self.first[usize::from(byte)];
            return (child != NONE).then_some(child);
        }
        let mut child = self.nodes[node as usize].child;
        while child != NONE {
            let its = &self.nodes[child as usize];
            if its.byte == byte {
                return Some(child);
            }
            child = its.sibling;
        }
        None
    }

    /// Fills in `shorter` and `also`, the nodes nearest to the root first.
    fn link(&mut self) {
        let mut waiting = vec![Self::ROOT];
        let mut next = 0;
        while let Some(node) = waiting.get(next).copied() {
            next += 1;
            let mut child = self.nodes[node as usize].child;
            while child != NONE {
                let (byte, sibling) = {
                    let its = &self.nodes[child as usize];
                    (its.byte, its.sibling)
                };
                if node != Self::ROOT {
                    let shorter = self.next(self.nodes[node as usize].shorter, byte);
                    let ends = &self.nodes[shorter as usize];
                    let also = if ends.quote == NONE {
                        ends.also
                    } else {
                        shorter
                    };
                    let its = &mut self.nodes[child as usize];
                    its.shorter = shorter;
                    its.also = also;
                }
                waiting.push(child);
                child = sibling;
            }
        }
    }

    /// The node after one more byte.
    fn next(&self, mut node: u32, byte: u8) -> u32 {
        loop {
            if let Some(child) = self.child(node, byte) {
                return child;
            }
            if node == Self::ROOT {
                return Self::ROOT;
            }
            node = self.nodes[node as usize].shorter;
        }
    }

    /// Notes each quote that ends here. Places that overlap count, too: "aa" stands twice in "aaa". It says how many bytes
    /// around them it has looked at.
    fn look_at(&mut self, mut node: u32, source: &[u8], end: usize) -> usize {
        let mut read = 0;
        while node != NONE {
            let its = &self.nodes[node as usize];
            node = its.also;
            if its.quote == NONE {
                continue;
            }
            let quote = &mut self.quotes[its.quote as usize];
            let start = end - quote.length;
            for candidate in &mut quote.wanted {
                if candidate.is_hopeless() {
                    continue;
                }
                if candidate.count == 0 {
                    candidate.first = start;
                }
                candidate.count = candidate.count.saturating_add(1);
                let passage = candidate.passage;
                read += passage.prefix.len() + passage.suffix.len();
                if source[..start].ends_with(passage.prefix.as_bytes())
                    && source[end..].starts_with(passage.suffix.as_bytes())
                {
                    if candidate.count_around == 0 {
                        candidate.first_around = start;
                    }
                    candidate.count_around += 1;
                }
            }
        }
        read
    }
}
