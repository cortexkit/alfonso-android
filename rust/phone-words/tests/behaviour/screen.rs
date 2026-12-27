//! A screen that has nothing but what the changes have told it, and what holds for it at every moment.

use std::collections::HashMap;

use phone_words::{Around, Block, Change, Growing, Named, Style, Tags, Written, apply};

/// Two Fonsos and a project.
pub struct Fonsos;

impl Around for Fonsos {
    fn who(&self, name: &str) -> Option<Named> {
        match &*name.to_lowercase() {
            "juniper" => Some(Named::Fonso("fonso-1".into())),
            "bo" => Some(Named::Fonso("fonso-2".into())),
            "all" => Some(Named::Everybody),
            _ => None,
        }
    }

    fn repository(&self) -> Option<(&str, &str, &str)> {
        Some(("github.com", "cortexkit", "occipital"))
    }

    fn links_ids(&self) -> bool {
        true
    }
}

pub struct Screen {
    pub text: Growing,
    pub has: Written,
    pub source: String,
    tags: Tags,
    bytes: Vec<u8>,
    highest: Option<u32>,
    seen: String,
    /// A tag that turns out to be none takes words away again, and so does code whose upright line parts two columns.
    pub may_take_back: bool,
    /// Also compares with a text that came in one piece. It costs as much as the whole text each time.
    pub is_compared: bool,
}

/// The blocks without the numbers that only this screen has given them.
pub fn renumbered(written: &Written) -> Written {
    let mut written = written.clone();
    for (nth, its) in written.blocks.iter_mut().enumerate() {
        its.number = nth as u32;
    }
    written
}

/// Every sign that a person sees except for blanks, in reading order.
pub fn signs(written: &Written) -> String {
    let mut out = String::new();
    for its in &written.blocks {
        for text in its.block.texts() {
            out.push_str(&text.words());
        }
        if let Block::LinkCard { host, .. } = &its.block {
            out.push_str(host);
        }
    }
    out.retain(|sign| !sign.is_whitespace());
    out
}

/// Whether all signs of `few` stand in `all` in the same order.
fn are_among(few: &str, all: &str) -> bool {
    let mut all = all.chars();
    few.chars().all(|sign| all.any(|other| other == sign))
}

fn letters(signs: &str) -> String {
    signs
        .chars()
        .filter(|sign| sign.is_alphanumeric())
        .collect()
}

impl Screen {
    pub fn new(tags: Tags) -> Self {
        Self {
            text: Growing::new(tags),
            has: Written::default(),
            source: String::new(),
            tags,
            bytes: Vec::new(),
            highest: None,
            seen: String::new(),
            may_take_back: false,
            is_compared: true,
        }
    }

    pub fn push(&mut self, bytes: &[u8]) -> Vec<Change> {
        self.bytes.extend_from_slice(bytes);
        let changes = self.text.push(bytes, &Fonsos);
        self.source = self.text.source().expect("it still grows").to_owned();
        self.take(&changes);
        if self.is_compared {
            let mut whole = Growing::new(self.tags);
            whole.push(&self.bytes, &Fonsos);
            assert_eq!(
                renumbered(self.text.written()),
                renumbered(whole.written()),
                "in pieces and in one, after {:?}",
                self.source
            );
            assert_eq!(self.text.holds(), whole.holds(), "after {:?}", self.source);
        }
        changes
    }

    pub fn take(&mut self, changes: &[Change]) {
        // A number is given once.
        for change in changes {
            if let Change::Put { block } = change {
                assert!(
                    self.highest.is_none_or(|highest| block.number > highest),
                    "the number {} comes back after {:?}",
                    block.number,
                    self.source
                );
                self.highest = Some(block.number);
            }
        }
        apply(&mut self.has, changes).expect("a change leads on from what the screen has");
        assert_eq!(
            self.has,
            *self.text.written(),
            "after {:?}: {changes:#?}",
            self.source
        );
        let count: u32 = (self.has.blocks.iter())
            .map(|its| its.block.letters())
            .sum();
        assert_eq!(self.text.letters(), count, "after {:?}", self.source);
        check(&self.has, &self.source);
        let seen = letters(&signs(&self.has));
        if !self.may_take_back {
            assert!(
                seen.starts_with(&self.seen),
                "words have gone after {:?}:\n{}\n{seen}",
                self.source,
                self.seen
            );
        }
        self.seen = seen;
    }

    /// The text is final. Gives what was still different.
    pub fn end(&mut self, whole: &str) -> Vec<Change> {
        let changes = self.text.is_stored(whole, &Fonsos);
        self.source = whole.to_owned();
        self.take(&changes);
        let stored = Growing::stored(whole, self.tags, &Fonsos);
        assert_eq!(
            renumbered(&self.has),
            renumbered(stored.written()),
            "after the end of {whole:?}"
        );
        changes
    }
}

/// What holds for every text at every moment.
fn check(written: &Written, source: &str) {
    for its in &written.blocks {
        for text in its.block.texts() {
            let units = text.text.encode_utf16().count() as u32;
            let mut before = (0, u32::MAX);
            let borders: HashMap<u32, ()> = {
                let mut unit = 0;
                let signs = text.text.chars().map(|sign| {
                    let at = unit;
                    unit += sign.len_utf16() as u32;
                    (at, ())
                });
                signs.chain([(units, ())]).collect()
            };
            for styled in &text.styles {
                let its = &styled.letters;
                assert!(
                    its.start < its.end && its.end <= units,
                    "{styled:?} in {source:?}"
                );
                assert!(borders.contains_key(&its.start) && borders.contains_key(&its.end));
                assert!(
                    (before.0, u32::MAX - before.1) <= (its.start, u32::MAX - its.end),
                    "not in their order: {:?} in {source:?}",
                    text.styles
                );
                before = (its.start, its.end);
                if let Style::Link { target, .. } = &styled.style {
                    assert_ne!(*target, phone_words::Target::Nothing);
                }
            }
        }
    }
    let numbers: Vec<u32> = written.blocks.iter().map(|its| its.number).collect();
    assert!(numbers.is_sorted_by(|a, b| a < b), "{numbers:?}");
}

/// Plays a text in these pieces, and says what was still different at its end.
///
/// On the way, no sign may show that isn't in the finished text either.
pub fn play<'a>(
    whole: &str,
    tags: Tags,
    may_take_back: bool,
    pieces: impl Iterator<Item = &'a [u8]>,
) -> Vec<Change> {
    let stored = Growing::stored(whole, tags, &Fonsos);
    let finished = signs(stored.written());
    let mut screen = Screen::new(tags);
    screen.may_take_back = may_take_back;
    for piece in pieces {
        screen.push(piece);
        let now = signs(&screen.has);
        assert!(
            may_take_back || are_among(&now, &finished),
            "a sign that isn't in the text, after {:?}:\n{now}\n{finished}",
            screen.source
        );
    }
    screen.end(whole)
}

/// A small generator, so that a failure repeats.
pub struct Dice(pub u64);

impl Dice {
    pub fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides as u64) as usize
    }

    /// The text cut anywhere, also within a letter.
    pub fn pieces<'a>(&mut self, text: &'a str, most: usize) -> Vec<&'a [u8]> {
        let mut rest = text.as_bytes();
        let mut out = Vec::new();
        while !rest.is_empty() {
            let (piece, after) = rest.split_at((1 + self.roll(most)).min(rest.len()));
            out.push(piece);
            rest = after;
        }
        out
    }
}

/// The blocks as one string, so that a test can be read.
pub fn drawn(written: &Written) -> String {
    let blocks: Vec<&Block> = written.blocks.iter().map(|its| &its.block).collect();
    let more = written.of.map_or(String::new(), |of| format!(" of {of}"));
    blocks_drawn(&blocks) + &more
}

fn blocks_drawn(blocks: &[&Block]) -> String {
    let some = |of: &Option<u32>| of.map_or(String::new(), |of| format!(" of {of}"));
    let mut out = Vec::new();
    for block in blocks {
        let inner = |blocks: &[Block]| blocks_drawn(&blocks.iter().collect::<Vec<_>>());
        out.push(match block {
            Block::Paragraph(text) => format!("P {}", text_drawn(text)),
            Block::Heading { level, text } => format!("H{level} {}", text_drawn(text)),
            Block::Code { language, text, of } => {
                format!("CODE({language}{}) {}", some(of), text_drawn(text))
            }
            Block::List { start, items } => {
                let items = items.iter().map(|item| {
                    let task = match item.task {
                        Some(true) => "x ",
                        Some(false) => "o ",
                        None => "",
                    };
                    format!("{task}{}", inner(&item.blocks))
                });
                let start = start.map(|start| start.to_string()).unwrap_or_default();
                format!("LIST{start}{{{}}}", items.collect::<Vec<_>>().join(" ; "))
            }
            Block::Quote(blocks) => format!("QUOTE{{{}}}", inner(blocks)),
            Block::Table { head, rows, of, .. } => {
                let row = |cells: &[phone_words::StyledText]| {
                    cells.iter().map(text_drawn).collect::<Vec<_>>().join("|")
                };
                let rows: Vec<String> = rows.iter().map(|its| row(&its.cells)).collect();
                format!("TABLE{}{{{} // {}}}", some(of), row(head), rows.join(" / "))
            }
            Block::Rule => "---".to_owned(),
            Block::Callout {
                tone,
                title,
                blocks,
            } => {
                let title = title.as_ref().map(text_drawn).unwrap_or_default();
                format!("CARD({tone:?}, {title}){{{}}}", inner(blocks))
            }
            Block::LinkCard {
                address,
                host,
                title,
                about,
                ..
            } => {
                let about = about.as_ref().map(text_drawn).unwrap_or_default();
                format!(
                    "LINKCARD({address}, {host}) {} / {about}",
                    text_drawn(title)
                )
            }
            Block::NotDrawn { what, words } => {
                let words = words.as_ref().map(text_drawn).unwrap_or_default();
                format!("NOT({what:?}) {words}")
            }
            Block::Other(texts) => format!("OTHER {}", texts.len()),
        });
    }
    out.join(" · ")
}

fn text_drawn(text: &phone_words::StyledText) -> String {
    let name = |style: &Style| match style {
        Style::Strong => "b".to_owned(),
        Style::Emphasis => "i".to_owned(),
        Style::Strikethrough => "s".to_owned(),
        Style::Code => "c".to_owned(),
        Style::Link { target, bare } => {
            let target = match target {
                phone_words::Target::Web { address: it, .. } => it.to_string(),
                target => format!("{target:?}"),
            };
            format!("a{}={target}", if *bare { "!" } else { "" })
        }
        Style::Mention(Named::Fonso(id)) => format!("@{id}"),
        Style::Mention(who) => format!("@{who:?}"),
        Style::Badge { words, tone } => format!("badge {tone:?} {words}"),
        Style::Toned(tone) => format!("{tone:?}"),
        Style::ToolOutput => "tool".to_owned(),
        Style::Source => "source".to_owned(),
        Style::Ink(ink) => format!("{ink:?}"),
    };
    let mut out = String::new();
    let mut open: Vec<u32> = Vec::new();
    let mut styles = text.styles.iter().peekable();
    let mut unit = 0;
    for sign in text.text.chars().map(Some).chain([None]) {
        while open.last().is_some_and(|end| *end <= unit) {
            open.pop();
            out.push(']');
        }
        while let Some(styled) = styles.next_if(|its| its.letters.start == unit) {
            out.push_str(&format!("[{}:", name(&styled.style)));
            open.push(styled.letters.end);
        }
        if let Some(sign) = sign {
            out.push(match sign {
                phone_words::OBJECT => '#',
                '\n' => '↵',
                sign => sign,
            });
            unit += sign.len_utf16() as u32;
        }
    }
    out
}
