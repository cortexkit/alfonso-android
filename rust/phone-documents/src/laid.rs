//! From what somebody marks on the screen to the bytes of the file, and back.
//!
//! A person marks letters as they are drawn. A note quotes the file as it's written, where the same words have stars around
//! them or stand in a link. So whoever lays a document out gives its text in pieces and knows for each where it came from.
//! That's all that has to be known here, and [`LaidOut`] is the one entrance for every way of laying out.

use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;

use occipital_blocks::{Block, Blocks, Kind};

use crate::lines::{Line, Lines};

/// A piece of a document: one text of a block. The order is the one in which one reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Piece {
    /// The number of the block. In a plain text it's the number of the line, counted from one. In Markdown it's the place in
    /// [`Markdown::blocks`], counted from zero.
    pub block: u64,
    /// The place among the texts of the block, as `Block::texts` lists them, counted from zero.
    pub text: u32,
}

/// A document as it's drawn: pieces of text, one below or beside the other.
///
/// The places here are in bytes of UTF-8, except in [`Spot`] and [`Marked`]: those are the screen's, which counts otherwise.
pub trait LaidOut {
    /// What is drawn of this piece, or `None` if there's no such piece. A line across the text is a piece without words.
    fn text(&self, piece: Piece) -> Option<Cow<'_, str>>;

    /// Where the block stands in the file, for a piece of which only the whole block can be marked: a table, a line across
    /// the text, a line of a program.
    fn whole(&self, piece: Piece) -> Option<Range<usize>>;

    /// Where these bytes of what is drawn come from.
    fn source(&self, piece: Piece, shown: Range<usize>) -> Option<Range<usize>>;

    /// The piece before this one.
    fn before(&self, piece: Piece) -> Option<Piece>;

    /// The piece after this one.
    fn after(&self, piece: Piece) -> Option<Piece>;

    /// Where these bytes of the file are drawn, for the tint under a passage.
    fn marked(&self, source: Range<usize>) -> Vec<Marked>;
}

/// A place between two letters on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Spot {
    /// The piece.
    pub piece: Piece,
    /// So many units of UTF-16 of the piece stand before it, which is how Android counts.
    pub letter: u32,
}

/// A part of a piece.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marked {
    /// The piece.
    pub piece: Piece,
    /// From where to where, in units of UTF-16.
    pub letters: Range<u32>,
}

impl Marked {
    fn of(piece: Piece, text: &str, shown: Range<usize>) -> Option<Self> {
        let units = |text: &str| u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX);
        let start = units(text.get(..shown.start)?);
        let letters = start..start.saturating_add(units(text.get(shown)?));
        Some(Self { piece, letters })
    }
}

/// The bytes of the file between two places on the screen, in either order. `None` if nothing is between them.
///
/// The signs around marked words belong to it only when the selection goes across them. A selection that only touches the
/// end of one piece or the beginning of another one takes nothing of it.
pub fn selected(document: &dyn LaidOut, one: Spot, other: Spot) -> Option<Range<usize>> {
    let (mut from, mut to) = (one.min(other), one.max(other));
    while from.piece < to.piece && to.letter == 0 {
        to = Spot {
            piece: document.before(to.piece)?,
            letter: u32::MAX,
        };
    }
    while from.piece < to.piece {
        let text = document.text(from.piece)?;
        let is_at_its_end = byte_at(&text, from.letter) == text.len();
        let has_no_words = text.is_empty() && document.whole(from.piece).is_some();
        if !is_at_its_end || has_no_words {
            break;
        }
        from = Spot {
            piece: document.after(from.piece)?,
            letter: 0,
        };
    }
    let part = |piece: Piece, from: u32, to: u32| {
        let text = document.text(piece)?;
        let shown = byte_at(&text, from)..byte_at(&text, to);
        document.whole(piece).or_else(|| match shown.is_empty() {
            true => None,
            false => document.source(piece, shown),
        })
    };
    let bytes = if from.piece == to.piece {
        part(from.piece, from.letter, to.letter)?
    } else {
        // A piece without words at one of the ends can't say where it stands, so the next one does.
        let mut first = part(from.piece, from.letter, u32::MAX);
        while first.is_none() && from.piece < to.piece {
            from.piece = document.after(from.piece)?;
            first = part(
                from.piece,
                0,
                if from.piece == to.piece {
                    to.letter
                } else {
                    u32::MAX
                },
            );
        }
        let mut last = part(to.piece, 0, to.letter);
        while last.is_none() && from.piece < to.piece {
            to.piece = document.before(to.piece)?;
            last = part(to.piece, 0, u32::MAX);
        }
        first?.start..last?.end
    };
    (bytes.start < bytes.end).then_some(bytes)
}

/// The byte of this unit of UTF-16. One beyond the text is its end, and one in the middle of a sign is where the sign
/// begins.
fn byte_at(text: &str, letter: u32) -> usize {
    let mut units = 0;
    for (at, sign) in text.char_indices() {
        units += sign.len_utf16() as u32;
        if units > letter {
            return at;
        }
    }
    text.len()
}

/// A text without a layout: each line is a piece, and only whole lines can be marked.
#[derive(Clone, Debug)]
pub struct Plain {
    text: Arc<str>,
    lines: Lines,
}

impl Plain {
    /// Takes the whole text and reads it once.
    pub fn new(text: Arc<str>) -> Self {
        let Ok(lines) = Lines::open(&mut text.as_bytes(), None);
        Self { text, lines }
    }

    fn line(&self, piece: Piece) -> Option<Line> {
        let number = (piece.text == 0).then_some(piece.block)?;
        let Ok(line) = self.lines.line_of(&mut self.text.as_bytes(), number);
        line
    }

    fn piece(&self, number: u64) -> Option<Piece> {
        let is_there = (1..=self.lines.count()).contains(&number);
        is_there.then_some(Piece {
            block: number,
            text: 0,
        })
    }
}

/// The places of a text in memory are smaller than its length, which is a `usize`.
fn of_memory(bytes: &Range<u64>) -> Range<usize> {
    bytes.start as usize..bytes.end as usize
}

impl LaidOut for Plain {
    fn text(&self, piece: Piece) -> Option<Cow<'_, str>> {
        self.line(piece).map(|line| line.text.into())
    }

    fn whole(&self, piece: Piece) -> Option<Range<usize>> {
        self.line(piece).map(|line| of_memory(&line.bytes))
    }

    fn source(&self, piece: Piece, shown: Range<usize>) -> Option<Range<usize>> {
        let start = of_memory(&self.line(piece)?.bytes).start;
        Some(start + shown.start..start + shown.end)
    }

    fn before(&self, piece: Piece) -> Option<Piece> {
        self.piece(piece.block.checked_sub(1)?)
    }

    fn after(&self, piece: Piece) -> Option<Piece> {
        self.piece(piece.block.checked_add(1)?)
    }

    fn marked(&self, source: Range<usize>) -> Vec<Marked> {
        let mut bytes = self.text.as_bytes();
        let Ok(first) = self.lines.at(&mut bytes, source.start as u64);
        // Its last byte, because the end of a line belongs to it.
        let last = source.end.saturating_sub(1).max(source.start);
        let Ok(last) = self.lines.at(&mut bytes, last as u64);
        let pieces = (first..=last).filter_map(|number| self.piece(number));
        let marked = pieces.filter_map(|piece| {
            let line = self.line(piece)?;
            Marked::of(piece, &line.text, 0..line.text.len())
        });
        marked.collect()
    }
}

/// A Markdown document, laid out by the crate that all three apps share.
#[derive(Clone, Debug)]
pub struct Markdown {
    source: Arc<str>,
    blocks: Blocks,
}

/// One text of a block.
struct Within<'a> {
    /// `None` for a line across the text.
    text: Option<&'a occipital_blocks::Text>,
    /// The table that it stands in, or the line across the text.
    whole: Option<Range<usize>>,
}

impl Markdown {
    /// Takes the whole file and lays it out. It takes a moment for a long one, so never do it where the screen waits.
    pub fn new(source: Arc<str>) -> Self {
        let blocks = occipital_blocks::document(&source);
        Self { source, blocks }
    }

    /// What is drawn. How each kind of block looks is the screen's affair.
    pub fn blocks(&self) -> &[Block] {
        &self.blocks.blocks
    }

    fn block(&self, number: u64) -> Option<&Block> {
        self.blocks().get(usize::try_from(number).ok()?)
    }

    fn find(&self, piece: Piece) -> Option<Within<'_>> {
        let block = self.block(piece.block)?;
        if let Kind::Rule = block.kind {
            return (piece.text == 0).then(|| Within {
                text: None,
                whole: Some(self.without_the_end(&block.source)),
            });
        }
        let number = piece.text as usize;
        Some(Within {
            text: Some(block.texts().get(number).copied()?),
            whole: table_of(block, number).map(|table| self.without_the_end(&table.source)),
        })
    }

    /// The end of the last line isn't quoted.
    fn without_the_end(&self, bytes: &Range<usize>) -> Range<usize> {
        let block = self.source.get(bytes.clone()).unwrap_or_default();
        bytes.start..bytes.start + block.trim_end().len()
    }

    fn last_text(&self, block: u64) -> Option<Piece> {
        let texts = self.block(block)?.texts().len();
        Some(Piece {
            block,
            text: u32::try_from(texts.saturating_sub(1)).unwrap_or(u32::MAX),
        })
    }
}

/// The innermost table that has this text of the block.
fn table_of(block: &Block, text: usize) -> Option<&Block> {
    let within = |blocks: &mut dyn Iterator<Item = &'_ Block>| -> Option<(usize, usize)> {
        let mut before = 0;
        for (place, block) in blocks.enumerate() {
            let its = block.texts().len();
            if text < before + its {
                return Some((place, before));
            }
            before += its;
        }
        None
    };
    match &block.kind {
        Kind::Table { .. } => Some(block),
        Kind::Quote(blocks) | Kind::Component { blocks, .. } => {
            let (place, before) = within(&mut blocks.iter())?;
            table_of(&blocks[place], text - before)
        }
        Kind::List { items, .. } => {
            let (place, before) = within(&mut items.iter().flat_map(|item| &item.blocks))?;
            let block = items.iter().flat_map(|item| &item.blocks).nth(place)?;
            table_of(block, text - before)
        }
        _ => None,
    }
}

impl LaidOut for Markdown {
    fn text(&self, piece: Piece) -> Option<Cow<'_, str>> {
        let within = self.find(piece)?;
        Some(within.text.map_or("", |text| text.as_str()).into())
    }

    fn whole(&self, piece: Piece) -> Option<Range<usize>> {
        self.find(piece)?.whole
    }

    fn source(&self, piece: Piece, shown: Range<usize>) -> Option<Range<usize>> {
        self.find(piece)?.text?.source(shown)
    }

    fn before(&self, piece: Piece) -> Option<Piece> {
        match piece.text.checked_sub(1) {
            Some(text) => Some(Piece { text, ..piece }),
            None => self.last_text(piece.block.checked_sub(1)?),
        }
    }

    fn after(&self, piece: Piece) -> Option<Piece> {
        let block = piece.block;
        let is_last = self.last_text(block)?.text <= piece.text;
        let next = match is_last {
            true => Piece {
                block: block.checked_add(1)?,
                text: 0,
            },
            false => Piece {
                text: piece.text + 1,
                ..piece
            },
        };
        self.block(next.block).map(|_| next)
    }

    fn marked(&self, source: Range<usize>) -> Vec<Marked> {
        let blocks = self.blocks();
        let mut texts = Vec::new();
        let mut of = None;
        let marks = occipital_blocks::marks(blocks, source).into_iter();
        let marked = marks.filter_map(|mark| {
            if of != Some(mark.block) {
                of = Some(mark.block);
                texts = blocks[mark.block].texts();
            }
            let piece = Piece {
                block: mark.block as u64,
                text: u32::try_from(mark.text).ok()?,
            };
            Marked::of(piece, texts[mark.text].as_str(), mark.shown)
        });
        marked.collect()
    }
}
