//! A text as a screen has it, from its first letter to the moment when it's stored.

use occipital_blocks as library;

use crate::block::{Block, Code, Numbered, Styled, Written};
use crate::change::{Change, Inside, inside, one};
use crate::differs::differs;
use crate::limits::{BLOCKS, MAY_BE_TOO_MUCH};
use crate::make::{Anchor, Around, At, Level, Make};
use crate::step::Step;
use crate::tags::{CARD, Checked, Tags, clean};

/// So much of a text is read by the rules for replies.
const REPLY: usize = cortexkit_rich_ui_syntax::REPLY_BYTES;

/// A text whose words a screen has, and which can still grow.
///
/// It's made from what has arrived, in pieces of any size, and each step gives what has changed for the screen. What it has is always
/// the same as if all of it had come in one piece.
#[derive(Default)]
pub struct Growing {
    tags: Tags,
    /// `None` once it's stored.
    live: Option<Live>,
    written: Written,
    /// Where each block begins in the source.
    begins: Vec<usize>,
    /// How many units of UTF-16 the words have.
    letters: u32,
    /// The number of the next new block.
    next: u32,
    checked: Checked,
    work: usize,
}

/// What is needed to go on from the last step.
#[derive(Default)]
struct Live {
    library: library::Growing,
    /// The beginning of a letter whose other bytes haven't come yet.
    half: Vec<u8>,
    /// For each of the library's blocks, where it begins, and how many of ours stand before it. Those that aren't shown because the
    /// text has too many count as one each.
    places: Vec<(usize, usize)>,
    /// How many of ours the last one makes.
    last: usize,
    spine: Vec<Level>,
    /// For the last paragraph, heading or piece of code, if it doesn't stand inside of something.
    anchor: Anchor,
    released: usize,
    holds: bool,
    /// The last of all pieces of code hasn't ended yet, so it has no colors.
    is_code_open: bool,
    /// From here on the text is more than the library reads. The rest is plain words.
    rest: Option<usize>,
}

/// What the library says of the block that was its last one.
#[derive(Clone, Copy)]
enum Known {
    /// Everything before this place of its text is as it was.
    Words(usize),
    /// Anything can have changed.
    Other,
}

impl Growing {
    /// Nothing has come yet.
    pub fn new(tags: Tags) -> Self {
        Self {
            tags,
            live: Some(Live::default()),
            ..Self::default()
        }
    }

    /// A text that is there as a whole.
    pub fn stored(source: &str, tags: Tags, around: &dyn Around) -> Self {
        let mut text = Self {
            tags,
            ..Self::default()
        };
        text.is_stored(source, around);
        text
    }

    /// What the screen has after all changes.
    pub fn written(&self) -> &Written {
        &self.written
    }

    /// The same for a text that doesn't change any more.
    pub fn into_written(self) -> Written {
        self.written
    }

    /// How many units of UTF-16 the words have.
    pub fn letters(&self) -> u32 {
        self.letters
    }

    /// How many bytes of the text were looked at so far, for a test that counts them.
    pub fn work(&self) -> usize {
        self.work
    }

    /// Everything that has come, except for the beginning of a letter. `None` once it's stored.
    pub fn source(&self) -> Option<&str> {
        self.live.as_ref().map(|live| live.library.source())
    }

    /// Whether words wait here only because the next ones could make something else of them. They would show if no more came.
    pub fn holds(&self) -> bool {
        self.live.as_ref().is_some_and(|live| live.holds)
    }

    /// Takes the next piece.
    pub fn push(&mut self, bytes: &[u8], around: &dyn Around) -> Vec<Change> {
        let Some(live) = &mut self.live else {
            return Vec::new();
        };
        live.half.extend_from_slice(bytes);
        let piece = whole_letters(&mut live.half);
        let before = live.library.blocks().len();
        let mut first = before;
        let mut last = Known::Words(usize::MAX);
        for change in live.library.push(&piece) {
            let (at, known) = match change {
                library::Change::Cut { blocks, .. } => (blocks, Known::Other),
                library::Change::Put { block, .. } => (block, Known::Other),
                library::Change::Replace { block, .. } => (block, Known::Other),
                library::Change::Words { block, from, .. } => (block, Known::Words(from)),
                _ => (0, Known::Other),
            };
            first = first.min(at);
            if at + 1 == before {
                last = known;
            }
        }
        self.goes_on(first, last, around)
    }

    /// No letter has come for a while, so nothing waits for the next one any more.
    pub fn rests(&mut self, around: &dyn Around) -> Vec<Change> {
        let until = self.source().map_or(0, str::len);
        self.release(until, around)
    }

    /// Nothing before this byte of the source waits any more.
    pub fn release(&mut self, until: usize, around: &dyn Around) -> Vec<Change> {
        let Some(live) = &mut self.live else {
            return Vec::new();
        };
        live.released = live.released.max(until);
        self.goes_on(usize::MAX, Known::Words(usize::MAX), around)
    }

    /// The text is final: it was stored, or whoever wrote it has stopped. `whole` is all of it, which can differ from what has come.
    pub fn is_stored(&mut self, whole: &str, around: &dyn Around) -> Vec<Change> {
        self.live = None;
        self.checked.forget();
        let (blocks, count) = read(whole, self.tags, around, &mut self.checked);
        self.checked.forget();
        let mut out = Vec::new();
        self.fit(0, blocks, &mut out);
        self.has_so_many(count, &mut out);
        out
    }

    /// Somebody is known now, or is called otherwise. `source` is the whole text of one that is stored.
    pub fn again(&mut self, source: &str, around: &dyn Around) -> Vec<Change> {
        if self.live.is_none() {
            return self.is_stored(source, around);
        }
        let mut out = Vec::new();
        self.begins_anew(0, around, &mut out);
        self.adds_to_the_rest(&mut out);
        self.says_how_many(&mut out);
        out
    }

    /// The pieces of code that have ended, each with the number of its block.
    pub fn codes(&self) -> Vec<(u32, Code<'_>)> {
        let blocks = self.written.blocks.iter();
        let codes =
            blocks.flat_map(|its| its.block.codes().into_iter().map(|code| (its.number, code)));
        let mut codes: Vec<_> = codes.collect();
        if self.live.as_ref().is_some_and(|live| live.is_code_open) {
            codes.pop();
        }
        codes
    }

    /// The [`Style::Ink`](crate::Style::Ink)s of this piece of code are known now. Every one with the same words gets them. If the text
    /// has none any more, nothing happens.
    pub fn colored(&mut self, language: &str, code: &str, inks: &[Styled]) -> Vec<Change> {
        let same = self.codes().into_iter().filter(|(_, its)| {
            its.language == language && its.text.text == code && its.text.styles != inks
        });
        let changes = same.map(|(block, its)| Change::Styles {
            block,
            within: its.within,
            styles: inks.to_vec(),
        });
        let changes: Vec<Change> = changes.collect();
        for change in &changes {
            one(&mut self.written, change);
        }
        changes
    }

    fn make<'a>(
        live: &'a Live,
        tags: Tags,
        around: &'a dyn Around,
        checked: &'a mut Checked,
    ) -> Make<'a> {
        Make {
            source: live.library.source(),
            tags,
            around,
            checked,
            released: live.released,
            is_document: false,
            is_whole: false,
            keeps_all: false,
            is_live: true,
            holds: false,
            spine: Vec::new(),
            is_code_open: false,
            work: 0,
        }
    }

    /// Brings the blocks up to what the library has now. All of its blocks before `first` are as they were.
    fn goes_on(&mut self, first: usize, last: Known, around: &dyn Around) -> Vec<Change> {
        let mut out = Vec::new();
        let Some(live) = &self.live else { return out };
        if live.rest.is_none() {
            let blocks = live.library.blocks();
            let had = live.places.len();
            let is_same_one = had > 0
                && first.saturating_add(1) >= had
                && blocks.len() >= had
                && blocks[had - 1].source.start == live.places[had - 1].0;
            if is_same_one {
                // The last block of before goes on or has ended, even when the library says nothing about it: something of it may
                // have waited for what comes behind it.
                self.last_goes_on(last, around, &mut out);
                self.adds_blocks(around, &mut out);
            } else {
                // The library takes back more than its last block, or that one begins elsewhere now.
                self.begins_anew(first.min(had.saturating_sub(1)), around, &mut out);
            }
        }
        self.adds_to_the_rest(&mut out);
        self.says_how_many(&mut out);
        out
    }

    /// Makes everything from one of the library's blocks on anew, and says what is different.
    fn begins_anew(&mut self, first: usize, around: &dyn Around, out: &mut Vec<Change>) {
        let Some(live) = &mut self.live else { return };
        let before = live.places.get(first).map_or(0, |(_, before)| *before);
        live.places.truncate(first);
        let mut make = Self::make(live, self.tags, around, &mut self.checked);
        let (new, places, last) = all(&mut make, live.library.blocks(), first, before, true);
        let (spine, holds, is_code_open) = (make.spine, make.holds, make.is_code_open);
        self.work += make.work;
        live.places.extend(places);
        (live.spine, live.holds, live.last) = (spine, holds, last);
        live.is_code_open = is_code_open;
        live.anchor = Anchor::default();
        self.fit(before, new, out);
    }

    fn last_goes_on(&mut self, known: Known, around: &dyn Around, out: &mut Vec<Change>) {
        let Some(live) = &mut self.live else { return };
        let at = live.places.len() - 1;
        let before = live.places[at].1;
        if before >= BLOCKS {
            return;
        }
        let block = &live.library.blocks()[at];
        let is_open = at + 1 == live.library.blocks().len();
        if live.last == 1 && self.written.blocks.len() == before + 1 {
            let mut step = Step {
                make: Self::make(live, self.tags, around, &mut self.checked),
                number: self.written.blocks[before].number,
                written: &mut self.written,
                letters: &mut self.letters,
                spine: &live.spine,
                anchor: match known {
                    Known::Words(from) if from >= live.anchor.of => live.anchor,
                    _ => Anchor::default(),
                },
                out,
            };
            let is_done = step.block(block, &mut Vec::new(), 0, is_open);
            let (anchor, spine, holds) = (step.anchor, step.make.spine, step.make.holds);
            let is_code_open = step.make.is_code_open;
            self.work += step.make.work;
            if is_done {
                (live.spine, live.holds, live.anchor) = (spine, holds, anchor);
                live.is_code_open = is_code_open;
                return;
            }
        }
        let mut make = Self::make(live, self.tags, around, &mut self.checked);
        let new = make.block(block, is_open);
        let (spine, holds, is_code_open) = (make.spine, make.holds, make.is_code_open);
        self.work += make.work;
        (live.spine, live.holds, live.last) = (spine, holds, new.len());
        live.is_code_open = is_code_open;
        live.anchor = Anchor::default();
        self.fit(before, new, out);
    }

    /// Takes the blocks that the library has got.
    fn adds_blocks(&mut self, around: &dyn Around, out: &mut Vec<Change>) {
        let Some(live) = &mut self.live else { return };
        let first = live.places.len();
        if first == live.library.blocks().len() {
            return;
        }
        let before = live.places.last().map_or(0, |(_, before)| *before) + live.last;
        let mut make = Self::make(live, self.tags, around, &mut self.checked);
        let (new, places, last) = all(&mut make, live.library.blocks(), first, before, true);
        let (spine, holds, is_code_open) = (make.spine, make.holds, make.is_code_open);
        self.work += make.work;
        live.places.extend(places);
        (live.spine, live.holds, live.last) = (spine, holds, last);
        live.is_code_open = is_code_open;
        live.anchor = Anchor::default();
        self.fit(before, new, out);
    }

    /// What stands there already stays when the text gets longer than the library reads, and the rest follows as plain words.
    fn adds_to_the_rest(&mut self, out: &mut Vec<Change>) {
        let Some(live) = &mut self.live else { return };
        let source = live.library.source();
        if source.len() <= REPLY {
            return;
        }
        let end = (live.library.blocks().last()).map_or(0, |block| block.source.end);
        let rest = *live.rest.get_or_insert(end);
        live.holds = false;
        if live.places.last().is_none_or(|(begins, _)| *begins != rest) {
            let before = live.places.last().map_or(0, |(_, before)| *before) + live.last;
            live.places.push((rest, before));
        }
        let before = live.places.last().map_or(0, |(_, before)| *before);
        let new = rest_of(source, rest);
        live.last = new.iter().len();
        self.fit(before, new.into_iter().collect(), out);
    }

    fn says_how_many(&mut self, out: &mut Vec<Change>) {
        let Some(live) = &self.live else { return };
        let count = live.places.last().map_or(0, |(_, before)| *before) + live.last;
        self.has_so_many(count, out);
    }

    fn has_so_many(&mut self, count: usize, out: &mut Vec<Change>) {
        let of = (count > BLOCKS).then(|| u32::try_from(count).unwrap_or(u32::MAX));
        if self.written.of != of {
            self.written.of = of;
            out.push(Change::More { of });
        }
    }

    /// Makes `new` of the blocks from `from` on. A block keeps its number as long as it begins at the same place, or says the same.
    fn fit(&mut self, from: usize, new: Vec<At>, out: &mut Vec<Change>) {
        let mut at = from;
        for (begins, block) in new.into_iter().take(BLOCKS.saturating_sub(from)) {
            if let Some(Numbered { number, block: old }) = self.written.blocks.get(at) {
                if self.begins[at] == begins || *old == block {
                    self.begins[at] = begins;
                    let changes = differs(*number, old, block);
                    if !changes.is_empty() {
                        self.letters -= old.letters();
                        for change in &changes {
                            one(&mut self.written, change);
                        }
                        self.letters += self.written.blocks[at].block.letters();
                        out.extend(changes);
                    }
                    at += 1;
                    continue;
                }
                self.cut(at, out);
            }
            self.letters += block.letters();
            self.begins.push(begins);
            let block = Numbered {
                number: self.next,
                block,
            };
            self.next += 1;
            self.written.blocks.push(block.clone());
            out.push(Change::Put { block });
            at += 1;
        }
        self.cut(at, out);
    }

    /// Everything from this block on goes.
    fn cut(&mut self, at: usize, out: &mut Vec<Change>) {
        let Some(gone) = self
            .written
            .blocks
            .get(at..)
            .filter(|gone| !gone.is_empty())
        else {
            return;
        };
        out.push(Change::Cut {
            from: gone[0].number,
        });
        self.letters -= gone.iter().map(|its| its.block.letters()).sum::<u32>();
        self.begins.truncate(at);
        self.written.blocks.truncate(at);
    }
}

/// What the library's blocks from `first` on are, before which `before` of ours stand: ours, the place of each of the library's, and how
/// many the last one makes.
fn all(
    make: &mut Make,
    from: &[library::Block],
    first: usize,
    before: usize,
    is_open: bool,
) -> (Vec<At>, Vec<(usize, usize)>, usize) {
    let mut new: Vec<At> = Vec::new();
    let mut places = Vec::with_capacity(from.len() - first);
    let (mut count, mut last) = (before, 0);
    for (nth, block) in from.iter().enumerate().skip(first) {
        places.push((block.source.start, count));
        last = 1;
        if count < BLOCKS || make.is_whole {
            let its = make.block(block, is_open && nth + 1 == from.len());
            last = its.len();
            new.extend(its);
        }
        count += last;
    }
    (new, places, last)
}

/// The words behind what the library reads.
fn rest_of(source: &str, rest: usize) -> Option<At> {
    let words = clean(&source[rest..]);
    let words = words.trim();
    (!words.is_empty()).then(|| (rest, Block::Paragraph(words.to_owned().into())))
}

/// Takes everything out of `half` that is whole letters. Bytes that can't be part of any become the sign for that.
fn whole_letters(half: &mut Vec<u8>) -> String {
    let mut out = String::new();
    let mut rest = &half[..];
    let left = loop {
        match std::str::from_utf8(rest) {
            Ok(text) => {
                out.push_str(text);
                break 0;
            }
            Err(fault) => {
                let (good, bad) = rest.split_at(fault.valid_up_to());
                out.push_str(&String::from_utf8_lossy(good));
                match fault.error_len() {
                    None => break bad.len(),
                    Some(length) => {
                        out.push('\u{fffd}');
                        rest = &bad[length..];
                    }
                }
            }
        }
    };
    half.drain(..half.len() - left);
    out
}

/// Whether a card is open at the end of these blocks.
fn ends_on_a_card(blocks: &[library::Block]) -> bool {
    use library::Kind;
    match blocks.last().map(|block| &block.kind) {
        Some(Kind::Component {
            name, open, blocks, ..
        }) => (*open && name == CARD) || (*open && ends_on_a_card(blocks)),
        Some(Kind::Quote(blocks)) => ends_on_a_card(blocks),
        Some(Kind::List { items, .. }) => {
            items.last().is_some_and(|its| ends_on_a_card(&its.blocks))
        }
        _ => false,
    }
}

/// Reads a text that is there as a whole.
///
/// A reply is read by its own rules. The library gives those up for one that is over a limit, or that ends inside of a card, and then
/// its tags would stand there as they were written. Such a one is read as if it still grew, so that whatever a person has seen
/// while it was written stays as it was.
fn read(source: &str, tags: Tags, around: &dyn Around, checked: &mut Checked) -> (Vec<At>, usize) {
    read_all(source, tags, around, checked, false)
}

/// The same, and `is_whole` says that no line of code and no row of a table is left out.
fn read_all(
    source: &str,
    tags: Tags,
    around: &dyn Around,
    checked: &mut Checked,
    is_whole: bool,
) -> (Vec<At>, usize) {
    let is_too_long = source.len() > REPLY;
    let has_tags = tags != Tags::None && source.contains(['<', '$']);
    let is_too_much = || {
        let mode = cortexkit_rich_ui_syntax::Mode::Reply;
        source.len() >= MAY_BE_TOO_MUCH && cortexkit_rich_ui_syntax::parse(source, mode).fallback
    };
    let mut growing = None;
    if is_too_long || has_tags {
        let has_a_card = has_tags && source.contains("<Callout");
        if is_too_long || has_a_card || is_too_much() {
            let mut library = library::Growing::new();
            library.push(source);
            // An empty line ends everything that still waits for more.
            library.push("\n\n");
            if is_too_long || ends_on_a_card(library.blocks()) || is_too_much() {
                growing = Some(library);
            }
        }
    }
    let stored = growing.is_none().then(|| library::reply(source).blocks);
    let (source, blocks) = match (&growing, &stored) {
        (Some(library), _) => (library.source(), library.blocks()),
        (None, stored) => (source, stored.as_deref().unwrap_or_default()),
    };
    let mut make = Make {
        source,
        tags,
        around,
        checked,
        released: 0,
        is_document: false,
        is_whole,
        keeps_all: false,
        is_live: growing.is_some(),
        holds: false,
        spine: Vec::new(),
        is_code_open: false,
        work: 0,
    };
    let (mut new, places, last) = all(&mut make, blocks, 0, 0, false);
    let mut count = places.last().map_or(0, |(_, before)| *before) + last;
    if is_too_long {
        let end = blocks.last().map_or(0, |block| block.source.end);
        let rest = rest_of(source, end);
        count += rest.iter().len();
        new.extend(rest);
    }
    (new, count)
}

/// The finished form of a document's blocks: all of them, however long, with the places that they had.
pub fn document(blocks: &[library::Block]) -> Vec<Block> {
    let mut make = Make {
        source: "",
        tags: Tags::None,
        around: &crate::Alone,
        checked: &mut Checked::default(),
        released: 0,
        is_document: true,
        is_whole: true,
        keeps_all: true,
        is_live: false,
        holds: false,
        spine: Vec::new(),
        is_code_open: false,
        work: 0,
    };
    let one = |block: &library::Block| {
        let mut its = make.block(block, false).into_iter().map(|(_, its)| its);
        // A document's places are counted by its blocks, so one without words is there all the same.
        its.next()
            .unwrap_or_else(|| Block::Paragraph(Default::default()))
    };
    blocks.iter().map(one).collect()
}

/// See [`crate::whole`].
pub(crate) fn whole(
    source: &str,
    tags: Tags,
    around: &dyn Around,
    number: usize,
    within: &[u32],
) -> Option<Block> {
    let mut blocks = whole_reply(source, tags, around);
    let block = (number < blocks.len()).then(|| blocks.swap_remove(number))?;
    match inside(&block, within)? {
        Inside::Block(its) => Some(its.clone()),
        Inside::Blocks(_) => None,
    }
}

/// All blocks of a finished text with all of their lines and rows, for a page of its own.
pub fn whole_reply(source: &str, tags: Tags, around: &dyn Around) -> Vec<Block> {
    let (blocks, _) = read_all(source, tags, around, &mut Checked::default(), true);
    blocks.into_iter().map(|(_, block)| block).collect()
}
