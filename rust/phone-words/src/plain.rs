//! The words of a text without anything over them: for a screen reader, for copying and quoting, and for a line that has no room for
//! more.

use std::ops::Range;

use occipital_blocks as library;
use unicode_segmentation::UnicodeSegmentation;

use crate::block::{
    Align, Block, ListItem, OBJECT, Style, Styled, StyledText, TableRow, Tone, byte_at,
};
use crate::make::{Around, Make};
use crate::tags::{Checked, Tags};
use crate::{Alone, Undrawn};

/// A place between two letters of a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    /// The number of the block.
    pub block: u32,
    /// The place among the texts of the block, as [`Block::texts`] lists them.
    pub text: u32,
    /// So many units of UTF-16 of the text stand before it.
    pub letter: u32,
}

impl StyledText {
    /// The words as somebody would say them: a badge is what stands on it.
    pub fn words(&self) -> String {
        self.part(0..u32::MAX)
    }

    /// The same for a part, in units of UTF-16.
    pub fn part(&self, letters: Range<u32>) -> String {
        words_between(&self.text, &self.styles, letters, 0)
    }
}

/// The words between two places in units of UTF-16, with badges' words and without signs for what has none. `styles` and
/// `letters` are in a common count of units, `text` holds them beginning at `base` units.
pub(crate) fn words_between(
    text: &str,
    styles: &[Styled],
    letters: Range<u32>,
    base: u32,
) -> String {
    let end = byte_at(text, letters.end).unwrap_or(text.len());
    let start = byte_at(text, letters.start).unwrap_or(end).min(end);
    let local = |at: u32| at.saturating_sub(base);
    let mut badges = styles.iter().filter_map(|its| match &its.style {
        Style::Badge { words, .. } if letters.contains(&local(its.letters.start)) => {
            Some(words.as_str())
        }
        _ => None,
    });
    if badges.clone().next().is_none() && !text[start..end].contains(OBJECT) {
        return text[start..end].to_owned();
    }
    let mut out = String::new();
    let mut unit = letters.start;
    let mut next = badges.next();
    let mut places = styles.iter().filter_map(|its| match &its.style {
        Style::Badge { .. } => {
            let at = local(its.letters.start);
            letters.contains(&at).then_some(at)
        }
        _ => None,
    });
    let mut at = places.next();
    for sign in text[start..end].chars() {
        if at == Some(unit) {
            out.push_str(next.unwrap_or(""));
            (at, next) = (places.next(), badges.next());
        } else if sign != OBJECT {
            out.push(sign);
        }
        unit += sign.len_utf16() as u32;
    }
    out
}

/// A text of a block, with what stands before it when it's written down as plain words.
struct Line<'a> {
    /// What parts it from the text before.
    apart: &'static str,
    /// Its bullet or number, with the blanks before it.
    mark: String,
    text: &'a StyledText,
    /// Words that aren't among the texts: the address of a card.
    more: Option<&'a str>,
}

const NEW_LINE: &str = "\n";
const NEW_BLOCK: &str = "\n\n";
const NEW_CELL: &str = "\t";

fn lines<'a>(blocks: impl Iterator<Item = &'a Block>, deep: usize, out: &mut Vec<Line<'a>>) {
    for (nth, block) in blocks.enumerate() {
        let apart = match (out.is_empty(), nth == 0) {
            (true, _) => "",
            (_, true) => NEW_LINE,
            // Inside of a list the lines stand closer.
            _ if deep > 0 => NEW_LINE,
            _ => NEW_BLOCK,
        };
        block_lines(block, apart, deep, out);
    }
}

fn block_lines<'a>(block: &'a Block, apart: &'static str, deep: usize, out: &mut Vec<Line<'a>>) {
    let blanks = "  ".repeat(deep);
    let line = |apart, text| Line {
        apart,
        mark: blanks.clone(),
        text,
        more: None,
    };
    match block {
        Block::Paragraph(text) | Block::Heading { text, .. } | Block::Code { text, .. } => {
            out.push(line(apart, text));
        }
        Block::List { start, items } => {
            for (nth, item) in items.iter().enumerate() {
                let before = out.len();
                lines(item.blocks.iter(), deep + 1, out);
                if let Some(first) = out.get_mut(before) {
                    first.apart = if nth == 0 { apart } else { NEW_LINE };
                    first.mark = format!("{blanks}{}", mark(*start, nth, item));
                }
            }
        }
        Block::Quote(blocks) => {
            let before = out.len();
            lines(blocks.iter(), deep, out);
            if let Some(first) = out.get_mut(before) {
                first.apart = apart;
            }
        }
        Block::Callout { title, blocks, .. } => {
            let before = out.len();
            out.extend(title.iter().map(|title| line(apart, title)));
            lines(blocks.iter(), deep, out);
            if let Some(first) = out.get_mut(before) {
                first.apart = apart;
            }
        }
        Block::Table { head, rows, .. } => {
            let rows = rows.iter().map(|row| &row.cells);
            for (nth, cells) in std::iter::once(head).chain(rows).enumerate() {
                for (place, cell) in cells.iter().enumerate() {
                    let apart = match (nth, place) {
                        (0, 0) => apart,
                        (_, 0) => NEW_LINE,
                        _ => NEW_CELL,
                    };
                    out.push(Line {
                        mark: String::new(),
                        ..line(apart, cell)
                    });
                }
            }
        }
        Block::LinkCard {
            address,
            title,
            about,
            ..
        } => {
            out.push(line(apart, title));
            out.extend(about.iter().map(|about| line(NEW_LINE, about)));
            if let Some(last) = out.last_mut() {
                last.more = Some(address);
            }
        }
        Block::NotDrawn { words, .. } => out.extend(words.iter().map(|text| line(apart, text))),
        Block::Other(texts) => {
            for (nth, text) in texts.iter().enumerate() {
                out.push(line(if nth == 0 { apart } else { NEW_LINE }, text));
            }
        }
        Block::Rule => {}
    }
}

fn mark(start: Option<u64>, nth: usize, item: &ListItem) -> String {
    match (item.task, start) {
        (Some(true), _) => "\u{2611} ".to_owned(),
        (Some(false), _) => "\u{2610} ".to_owned(),
        (None, Some(start)) => format!("{}. ", start.saturating_add(nth as u64)),
        (None, None) => "\u{2022} ".to_owned(),
    }
}

/// All the words of some blocks, each on lines of its own: for copying a whole text.
pub fn plain<'a>(blocks: impl IntoIterator<Item = &'a Block>) -> String {
    let mut all = Vec::new();
    lines(blocks.into_iter(), 0, &mut all);
    let mut out = String::new();
    for line in all {
        out.push_str(line.apart);
        out.push_str(&line.mark);
        out.push_str(&line.text.words());
        if let Some(more) = line.more {
            out.push_str(NEW_LINE);
            out.push_str(more);
        }
    }
    out
}

impl crate::Written {
    /// All of its words, for copying it whole.
    pub fn plain(&self) -> String {
        plain(self.blocks.iter().map(|its| &its.block))
    }
}

/// The words that a person has marked, across all blocks between two places, in either order. It's what "Copy", "Share" and "Quote"
/// take. The first piece has no bullet, because its beginning can be anywhere in its line.
pub fn marked(written: &crate::Written, one: Place, other: Place) -> String {
    let (from, to) = (one.min(other), one.max(other));
    let mut out = String::new();
    let mut is_first = true;
    let blocks = written.blocks.iter();
    for its in blocks.filter(|its| (from.block..=to.block).contains(&its.number)) {
        let mut all = Vec::new();
        block_lines(&its.block, NEW_BLOCK, 0, &mut all);
        for (nth, line) in all.iter().enumerate() {
            let here = (its.number, nth as u32);
            if here < (from.block, from.text) || here > (to.block, to.text) {
                continue;
            }
            let start = if here == (from.block, from.text) {
                from.letter
            } else {
                0
            };
            let end = if here == (to.block, to.text) {
                to.letter
            } else {
                u32::MAX
            };
            if start >= end {
                continue;
            }
            let words = line.text.part(start..end);
            if !is_first {
                out.push_str(line.apart);
                out.push_str(&line.mark);
            }
            is_first = false;
            out.push_str(&words);
        }
    }
    out
}

/// The words for what has none, from whoever has the sentences.
pub trait Aloud {
    /// What a tone means: "success".
    fn tone(&self, tone: Tone) -> &str;

    /// What a box says: "done" or "not done".
    fn task(&self, is_done: bool) -> &str;

    /// The sentence for something that isn't drawn.
    fn not_drawn(&self, what: Undrawn) -> &str;
}

/// A block as a screen reader says it, one piece after the other. A row of a table is one piece, with the name of each column before what
/// stands in it.
pub fn aloud(block: &Block, says: &dyn Aloud) -> Vec<String> {
    let mut out = Vec::new();
    say(block, says, &mut out);
    out.retain(|piece| !piece.is_empty());
    out
}

fn say(block: &Block, says: &dyn Aloud, out: &mut Vec<String>) {
    let text = |text: &StyledText| said(text, says);
    match block {
        Block::Paragraph(its)
        | Block::Heading { text: its, .. }
        | Block::Code { text: its, .. } => {
            out.push(text(its));
        }
        Block::List { start, items } => {
            for (nth, item) in items.iter().enumerate() {
                let before = out.len();
                for block in &item.blocks {
                    say(block, says, out);
                }
                let mark = match (item.task, start) {
                    (Some(is_done), _) => says.task(is_done).to_owned(),
                    (None, Some(start)) => format!("{}.", start.saturating_add(nth as u64)),
                    (None, None) => continue,
                };
                match out.get_mut(before) {
                    Some(first) => *first = format!("{mark} {first}"),
                    None => out.push(mark),
                }
            }
        }
        Block::Quote(blocks) => blocks.iter().for_each(|block| say(block, says, out)),
        Block::Table { head, rows, .. } => {
            if rows.is_empty() {
                out.push(head.iter().map(text).collect::<Vec<_>>().join(", "));
            }
            let names: Vec<String> = head.iter().map(text).collect();
            for TableRow { cells } in rows {
                let cells = cells.iter().enumerate().map(|(nth, cell)| {
                    let name = names.get(nth).filter(|name| !name.is_empty());
                    match name {
                        Some(name) => format!("{name}: {}", text(cell)),
                        None => text(cell),
                    }
                });
                out.push(cells.collect::<Vec<_>>().join(", "));
            }
        }
        Block::Callout {
            tone,
            title,
            blocks,
        } => {
            let tone = says.tone(*tone);
            out.push(match title {
                Some(title) => format!("{}, {tone}", text(title)),
                None => tone.to_owned(),
            });
            blocks.iter().for_each(|block| say(block, says, out));
        }
        Block::LinkCard {
            host, title, about, ..
        } => {
            out.push(text(title));
            out.extend(about.iter().map(text));
            out.push(host.clone());
        }
        Block::NotDrawn { what, words } => {
            out.extend(words.iter().map(text));
            out.push(says.not_drawn(*what).to_owned());
        }
        Block::Other(texts) => out.extend(texts.iter().map(text)),
        Block::Rule => {}
    }
}

/// A badge says its words and then what it means.
fn said(text: &StyledText, says: &dyn Aloud) -> String {
    let mut text = text.clone();
    for its in &mut text.styles {
        if let Style::Badge { words, tone } = &mut its.style
            && *tone != Tone::Neutral
        {
            *words = format!("{words}, {}", says.tone(*tone));
        }
    }
    text.words()
}

/// A text on one line, and where some of its bytes have come to stand.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OneLine {
    /// The words, with a blank where a line or a block ended.
    pub text: String,
    /// The places, in bytes of these words, by where they begin. Those that touched are one.
    pub marks: Vec<Range<usize>>,
}

/// Puts a text in Markdown on one line, without its marks. `marks` are places in the source, in bytes, that somebody wants to find
/// again. One that isn't in the text, or begins inside of a sign, says nothing.
pub fn one_line(source: &str, tags: Tags, marks: &[Range<usize>]) -> OneLine {
    let blocks = library::reply(source).blocks;
    let mut out = OneLine::default();
    let mut found: Vec<Option<Range<usize>>> = vec![None; marks.len()];
    let mut make = Make {
        source,
        tags,
        around: &Alone,
        checked: &mut Checked::default(),
        released: 0,
        is_document: true,
        is_whole: true,
        keeps_all: false,
        is_live: false,
        holds: false,
        spine: Vec::new(),
        is_code_open: false,
        work: 0,
    };
    for block in &blocks {
        let texts: Vec<&library::Text> = block.texts();
        // A tag on lines of its own has other words than the text of the library.
        if texts.is_empty() || matches!(block.kind, library::Kind::Component { .. }) {
            for (_, block) in make.block(block, false) {
                block.each_text(&mut |text| {
                    out.text.push_str(&text.words());
                    ends(&mut out.text);
                });
            }
            continue;
        }
        for text in texts {
            let begins = out.text.len();
            let made = make.text(text, false, false, Default::default());
            let made = StyledText {
                text: made.text,
                styles: made.styles,
            };
            let is_same = made.text == text.as_str() && !made.text.contains(OBJECT);
            out.text.push_str(&made.words());
            ends(&mut out.text);
            for (mark, found) in marks.iter().zip(&mut found) {
                let is_right = mark.start < mark.end
                    && source.is_char_boundary(mark.start)
                    && source.is_char_boundary(mark.end);
                if !is_right || !is_same {
                    continue;
                }
                let its = begins + text.shown(mark.start)..begins + text.shown(mark.end);
                if its.is_empty() {
                    continue;
                }
                // A word of which one half stands in another block is still one word.
                *found = Some(match found.take() {
                    Some(before) => before.start..its.end,
                    None => its,
                });
            }
        }
    }
    let text = out.text.replace(['\n', '\t'], " ");
    out.text = text.trim_end().to_owned();
    let end = out.text.len();
    let mut found: Vec<Range<usize>> = found
        .into_iter()
        .flatten()
        .map(|its| its.start.min(end)..its.end.min(end))
        .filter(|its| !its.is_empty())
        .collect();
    found.sort_by_key(|its| (its.start, its.end));
    for its in found {
        match out.marks.last_mut() {
            Some(last) if its.start <= last.end => last.end = last.end.max(its.end),
            _ => out.marks.push(its),
        }
    }
    out
}

/// Two blocks don't run into each other on their one line.
fn ends(text: &mut String) {
    if !text.is_empty() && !text.ends_with(char::is_whitespace) {
        text.push(' ');
    }
}

/// The whole of a piece of code, a table or another block of a text of which only a part is shown: the block that stands at this place
/// among the shown ones, or `within` it, as in [`Change`](crate::Change), with all of its lines and rows.
pub fn whole(
    source: &str,
    tags: Tags,
    around: &dyn Around,
    number: usize,
    within: &[u32],
) -> Option<Block> {
    crate::reply::whole(source, tags, around, number, within)
}

/// A table for the clipboard, as on the iPhone: each column is filled up with blanks on the side that its alignment asks for, two blanks
/// stand between two columns, and a line below the head. It looks right wherever all letters are equally wide.
pub fn table(columns: &[Align], head: &[StyledText], rows: &[TableRow]) -> String {
    let of = |cells: &[StyledText]| -> Vec<(String, usize)> {
        let words = cells.iter().map(StyledText::words);
        // A letter with its accent, or an emoji of several signs, takes one place.
        words
            .map(|words| {
                let count = words.graphemes(true).count();
                (words, count)
            })
            .collect()
    };
    let all: Vec<_> = std::iter::once(of(head))
        .chain(rows.iter().map(|row| of(&row.cells)))
        .collect();
    let mut widths = vec![0; all.iter().map(Vec::len).max().unwrap_or(0)];
    for (nth, (_, count)) in all.iter().flat_map(|cells| cells.iter().enumerate()) {
        widths[nth] = widths[nth].max(*count);
    }
    let mut out = String::new();
    let blanks = |out: &mut String, count: usize| out.extend(std::iter::repeat_n(' ', count));
    for (nth, cells) in all.iter().enumerate() {
        if nth > 0 {
            out.push('\n');
        }
        for (column, width) in widths.iter().enumerate() {
            if column > 0 {
                out.push_str("  ");
            }
            let (words, count) = cells
                .get(column)
                .map_or(("", 0), |(words, count)| (words, *count));
            let missing = width - count;
            let left = match columns.get(column) {
                Some(Align::Right) => missing,
                Some(Align::Center) => missing / 2,
                _ => 0,
            };
            blanks(&mut out, left);
            out.push_str(words);
            blanks(&mut out, missing - left);
        }
        if nth == 0 {
            let line = widths.iter().map(|width| "\u{2500}".repeat(*width));
            out.push('\n');
            out.push_str(&line.collect::<Vec<_>>().join("  "));
        }
    }
    out
}
