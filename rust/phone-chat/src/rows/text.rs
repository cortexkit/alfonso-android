//! The one place that knows which text a row has, and what the screen has of it.
//!
//! There are two kinds. What a Fonso has written is Markdown, which `phone-words` turns into blocks, also while it's still being
//! written: [`Told`] keeps such a text for as long as the row is on the screen. What the person has typed and the lines of the app are
//! plain, and only how much of them has gone out has to be known.

use alfonso_chat::rows::items::{Entry, Item, Said};
use alfonso_chat::rows::steps::{Row as SharedRow, What};
use phone_words::{Around, Block, Change, Growing, Numbered, Styled, Tags, Written};

use super::Line;

/// The words of a Fonso in this row, as they were written, and how the tags in them are to be read.
pub(crate) fn markdown(line: &Line) -> Option<(&str, Tags)> {
    let Line::Shared(row) = line else { return None };
    match &row.what {
        What::Item(item) => match &**item {
            Item::Said(said) | Item::Reply(said) => Some((&said.markdown, tags(said))),
            Item::Commentary { text, .. } => Some((text, Tags::None)),
            _ => None,
        },
        What::Entry(entry) => match &**entry {
            Entry::Reasoning(reasoning) => Some((&reasoning.text, Tags::None)),
            _ => None,
        },
        _ => None,
    }
}

fn tags(said: &Said) -> Tags {
    let stamp = said.rich.as_ref();
    stamp.map_or(Tags::None, |(stamp, _)| {
        Tags::of(&stamp.dialect, &stamp.catalog_digest)
    })
}

/// The text of a row that was typed by the person, or that is a line of the app.
pub(crate) fn typed(line: &Line) -> Option<&str> {
    match line {
        Line::Shared(row) | Line::Waits(row, _) => typed_of(row),
        // What was sent and what is stored can differ, so the words stay those that the person has written.
        Line::Sent(_, own) | Line::Own(_, own) => Some(&own.says.text),
    }
}

fn typed_of(row: &SharedRow) -> Option<&str> {
    match &row.what {
        What::Item(item) => match &**item {
            Item::User(user) => Some(&user.text),
            Item::Line(line) => Some(&line.text),
            _ => None,
        },
        What::Entry(entry) => match &**entry {
            Entry::Notice(notice) => Some(&notice.text),
            _ => None,
        },
        _ => None,
    }
}

/// Whether words can be added to the text of this row while somebody looks. Whatever the person has written, and a line of the
/// app, is there as a whole.
pub(crate) fn can_grow(line: &Line) -> bool {
    markdown(line).is_some()
}

/// What the screen gets of a plain text, from one byte to another. Both are the beginnings of letters.
pub(crate) fn shown(text: &str, from: usize, to: usize) -> String {
    text.get(from..to.min(text.len()))
        .unwrap_or_default()
        .to_owned()
}

/// The last place at which a text can be cut so that at most `most` bytes of it stay.
pub(crate) fn cut(text: &str, most: usize) -> usize {
    if text.len() <= most {
        return text.len();
    }
    (0..=most)
        .rev()
        .find(|at| text.is_char_boundary(*at))
        .unwrap_or(0)
}

/// How long a text is for the screen, which counts in UTF-16 units.
pub(crate) fn units(text: &str) -> u32 {
    let units: usize = text.chars().map(char::len_utf16).sum();
    u32::try_from(units).unwrap_or(u32::MAX)
}

/// Whether two rows with the words of a Fonso say the same beside these words. Then the screen can keep what it has, and only the words
/// go on. The time that a message gets when it's stored makes a difference, for example.
pub(crate) fn are_alike(old: &Line, new: &Line) -> bool {
    let (Line::Shared(old), Line::Shared(new)) = (old, new) else {
        return false;
    };
    (&old.above, &old.stretch, old.show_standing) == (&new.above, &new.stretch, new.show_standing)
        // The words that the person has stopped are the same as before, and only their look is another.
        && old.stopped == new.stopped
        && is_the_same_kind(old, new)
        && match (&old.what, &new.what) {
            (What::Item(old), What::Item(new)) => match (&**old, &**new) {
                (Item::Said(old), Item::Said(new)) | (Item::Reply(old), Item::Reply(new)) => {
                    old.quote == new.quote && old.about == new.about && old.time == new.time
                }
                _ => true,
            },
            (What::Entry(old), What::Entry(new)) => match (&**old, &**new) {
                (Entry::Reasoning(old), Entry::Reasoning(new)) => {
                    old.dropped.is_some() == new.dropped.is_some()
                }
                _ => true,
            },
            _ => true,
        }
}

fn is_the_same_kind(old: &SharedRow, new: &SharedRow) -> bool {
    match (&old.what, &new.what) {
        (What::Item(old), What::Item(new)) => matches!(
            (&**old, &**new),
            (Item::Said(_), Item::Said(_))
                | (Item::Reply(_), Item::Reply(_))
                | (Item::Commentary { .. }, Item::Commentary { .. })
        ),
        (What::Entry(old), What::Entry(new)) => {
            matches!((&**old, &**new), (Entry::Reasoning(_), Entry::Reasoning(_)))
        }
        _ => false,
    }
}

/// Whether the words of `new` can take the place of those of `old` step by step, whatever else is different.
pub(crate) fn goes_on(old: &Line, new: &Line) -> bool {
    let (Line::Shared(before), Line::Shared(now)) = (old, new) else {
        return false;
    };
    is_the_same_kind(before, now)
        && matches!((markdown(old), markdown(new)), (Some((_, a)), Some((_, b))) if a == b)
}

/// A text isn't begun with less than this left in a batch. It would only make one more change.
pub(crate) const TOO_SMALL: usize = 4 * 1024;

/// The words of a Fonso in one row, and what of them the screen has.
pub(crate) struct Told {
    text: Growing,
    /// The number of the last block that has gone to the screen. A long text goes out in several batches, block by block.
    last: Option<u32>,
    /// Steps for the blocks up to there that the screen hasn't got yet.
    pending: Vec<Change>,
}

impl std::fmt::Debug for Told {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.debug_struct("Told")
            .field("last", &self.last)
            .field("pending", &self.pending)
            .finish_non_exhaustive()
    }
}

impl Told {
    /// Nothing of it is on the screen. `released` is how much of a text that still grows was shown although nobody could say yet what
    /// becomes of it, because no more came for a while.
    pub fn new(
        source: &str,
        tags: Tags,
        grows: bool,
        released: usize,
        around: &dyn Around,
    ) -> Self {
        let text = if grows {
            let mut text = Growing::new(tags);
            text.push(source.as_bytes(), around);
            if released > 0 {
                text.release(released, around);
            }
            text
        } else {
            Growing::stored(source, tags, around)
        };
        Self {
            text,
            last: None,
            pending: Vec::new(),
        }
    }

    /// The same words as they are now. Says no when they can't go on from what is here: another text has begun in the same row.
    pub fn follows(&mut self, source: &str, grows: bool, around: &dyn Around) -> bool {
        let changes = match (self.text.source(), grows) {
            (Some(before), true) => {
                let Some(new) = source.strip_prefix(before) else {
                    return false;
                };
                if new.is_empty() {
                    return true;
                }
                self.text.push(new.as_bytes(), around)
            }
            (_, false) => self.text.is_stored(source, around),
            // It was finished, and now it goes on.
            (None, true) => return false,
        };
        self.owes(changes);
        true
    }

    /// Somebody is known by a name in it now, or not any more.
    pub fn names_somebody(&mut self, source: &str, around: &dyn Around) {
        let changes = self.text.again(source, around);
        self.owes(changes);
    }

    /// The pieces of code that have ended, by their languages and their words.
    pub fn codes(&self) -> impl Iterator<Item = (String, String)> {
        let codes = self.text.codes().into_iter();
        codes.map(|(_, code)| (code.language.to_owned(), code.text.text.clone()))
    }

    /// Such a piece has these colors.
    pub fn colored(&mut self, language: &str, text: &str, inks: &[Styled]) {
        let changes = self.text.colored(language, text, inks);
        self.owes(changes);
    }

    /// No word has come for a while. Whatever waits for the next one shows now.
    pub fn rests(&mut self, around: &dyn Around) {
        let changes = self.text.rests(around);
        self.owes(changes);
    }

    pub fn holds(&self) -> bool {
        self.text.holds()
    }

    /// Keeps the steps for the blocks that the screen has. The others go out later, as they are then.
    fn owes(&mut self, changes: Vec<Change>) {
        for change in changes {
            let is_there = |number: u32| self.last.is_some_and(|last| number <= last);
            let is_for_it = match &change {
                Change::Put { .. } => false,
                Change::More { .. } => true,
                change => change.block().is_some_and(is_there),
            };
            if !is_for_it {
                continue;
            }
            if let Change::Cut { from } = change {
                // Numbers go up, so the one before stands for whatever is left.
                self.last = from.checked_sub(1);
            }
            self.pending.push(change);
        }
    }

    /// The blocks that the screen hasn't got.
    fn missing(&self) -> &[Numbered] {
        let all = &self.text.written().blocks;
        match (all.last(), self.last) {
            (Some(last), Some(told)) if last.number > told => {
                &all[all.partition_point(|its| its.number <= told)..]
            }
            (Some(_), None) => all,
            _ => &[],
        }
    }

    /// Where the block with this number stands among the others.
    pub fn place(&self, block: u32) -> Option<usize> {
        let all = &self.text.written().blocks;
        all.binary_search_by_key(&block, |its| its.number).ok()
    }

    /// The language's word of the piece of code at this place, if it's one and not a table, and whether something of it is left out.
    pub fn long(&self, place: usize, within: &[u32]) -> Option<(Option<String>, bool)> {
        match self
            .text
            .written()
            .blocks
            .get(place)?
            .block
            .inside(within)?
        {
            Block::Code { language, of, .. } => Some((Some(language.clone()), of.is_some())),
            Block::Table { of, .. } => Some((None, of.is_some())),
            _ => None,
        }
    }

    /// Everything of it is on the screen.
    pub fn is_whole(&self) -> bool {
        self.pending.is_empty() && self.missing().is_empty()
    }

    /// How many units of the words are on the screen, or on their way there.
    pub fn letters(&self) -> u32 {
        let missing = self.missing().iter().map(|its| its.block.letters());
        self.text.letters() - missing.sum::<u32>()
    }

    /// The beginning of the words, for a screen that has nothing of them: as many blocks as fit. `None` when there's no room to begin.
    pub fn begins(&mut self, left: usize, is_first: bool) -> Option<Written> {
        let all = self.text.written();
        let mut bytes = 0;
        let fits = all.blocks.iter().take_while(|its| {
            bytes += its.block.weight();
            bytes <= left
        });
        let mut count = fits.count();
        if count < all.blocks.len() {
            if left < TOO_SMALL && !is_first {
                return None;
            }
            // A block can't be cut. One that is larger than a batch goes alone.
            if count == 0 && !is_first {
                return None;
            }
            count = count.max(1);
        }
        self.pending.clear();
        let written = Written {
            blocks: all.blocks[..count].to_vec(),
            of: all.of,
        };
        self.last = written.blocks.last().map(|its| its.number);
        Some(written)
    }

    /// The next steps, as many as fit, and at least one if nothing else is in the batch.
    pub fn goes_on(&mut self, left: usize, is_first: bool) -> Vec<Change> {
        let mut bytes = 0;
        let mut fits = |change: &Change, count: usize| {
            bytes += change.weight();
            bytes <= left || (is_first && count == 0)
        };
        let mut out = Vec::new();
        while let Some(change) = self.pending.first() {
            if !fits(change, out.len()) {
                return out;
            }
            out.push(self.pending.remove(0));
        }
        let mut new = Vec::new();
        for block in self.missing() {
            let change = Change::Put {
                block: block.clone(),
            };
            if !fits(&change, out.len() + new.len()) {
                break;
            }
            new.push(change);
        }
        if let Some(Change::Put { block }) = new.last() {
            self.last = Some(block.number);
        }
        out.append(&mut new);
        out
    }
}

/// The words of a row as a screen would have them that has taken everything.
pub(crate) fn whole(line: &Line, grows: bool, released: usize, around: &dyn Around) -> Written {
    let Some((source, tags)) = markdown(line) else {
        return Written::default();
    };
    Told::new(source, tags, grows, released, around)
        .text
        .written()
        .clone()
}
