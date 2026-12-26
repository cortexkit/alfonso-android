//! From Chat Views' blocks to finished ones: what a text says, and what lies over its words.

use std::cmp::Reverse;
use std::ops::Range;

use occipital_blocks as library;
use occipital_refs::{Project, Repository, references};
use pulldown_cmark::{Event, Options, Parser, Tag as MarkdownTag};

use crate::Target;
use crate::block::{
    Align, Block, ListItem, Named, OBJECT, Style, Styled, StyledText, TableRow, in_order, units,
};
use crate::limits::{BEHIND_A_LINK, LINES, LOOKS_BACK, ROWS};
use crate::tags::{CARD, Checked, Tag, Tags, clean};

/// What only the caller knows about the words of a text.
pub trait Around {
    /// Whom the words `@name` mean here. Without an answer they are only words.
    fn who(&self, name: &str) -> Option<Named>;

    /// The repository of the project that the text belongs to: its host, its owner and its name. "PR 12" is a link only with it.
    fn repository(&self) -> Option<(&str, &str, &str)>;

    /// Whether the id of a question or an artifact that stands among the words is a link.
    fn links_ids(&self) -> bool;

    /// The [`Style::Ink`]s of this piece of code in the language with this word. It's asked only for code that is closed. As long as
    /// nobody has worked them out it's `None`, and [`Growing::colored`](crate::Growing::colored) takes them later.
    fn inks(&self, _language: &str, _code: &str) -> Option<Vec<Styled>> {
        None
    }
}

/// Nobody is known, and there's no project.
#[derive(Clone, Copy, Debug, Default)]
pub struct Alone;

impl Around for Alone {
    fn who(&self, _name: &str) -> Option<Named> {
        None
    }

    fn repository(&self) -> Option<(&str, &str, &str)> {
        None
    }

    fn links_ids(&self) -> bool {
        false
    }
}

/// How far a text was made that still grows. Everything before this place is settled, so the next words are made from here on.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Anchor {
    /// The place in the library's text, in bytes, and how many of its styles begin before it.
    pub of: usize,
    pub of_styles: usize,
    /// The same in our text, in bytes, units and styles.
    pub bytes: usize,
    pub units: u32,
    pub styles: usize,
    /// How many lines of code end before it, and whether those that are shown end before it, too.
    pub lines: usize,
    pub is_cut: bool,
    /// Up to here in the source there's no end of a line in the text.
    pub no_break_before: usize,
}

/// The words of a text behind an [`Anchor`], and what lies over them.
#[derive(Debug, Default)]
pub(crate) struct Piece {
    pub text: String,
    pub styles: Vec<Styled>,
    /// For code: how many lines there are altogether, when that's more than are shown.
    pub of: Option<u32>,
    pub next: Anchor,
}

/// The last block, item or row of something that still grows: how many of them the library had, where the last one begins, and how
/// many of ours stand before it. The library's last one isn't always one of ours, because an unfinished one can be held back, and the
/// words of a tag that isn't allowed stand in its place.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Level {
    pub count: usize,
    pub begins: usize,
    pub before: usize,
}

/// A block, and where it begins in the source.
pub(crate) type At = (usize, Block);

pub(crate) struct Make<'a> {
    pub source: &'a str,
    pub tags: Tags,
    pub around: &'a dyn Around,
    pub checked: &'a mut Checked,
    /// Up to here nothing is held back any more, though the text still grows.
    pub released: usize,
    /// It's a document, so nobody is looked for in it.
    pub is_document: bool,
    /// All of it is wanted, however long.
    pub is_whole: bool,
    /// Blocks without words are kept, too. A person's note on a document names a block and a text by their numbers in the list of
    /// `occipital_blocks`, so the finished list may not be shorter.
    pub keeps_all: bool,
    /// The blocks are those of a text that grows. Then the library gives a sign that is written as `&amp;` as it was written.
    pub is_live: bool,
    /// Something is held back that would be shown if no more words came.
    pub holds: bool,
    /// The way to the end of the text, from the outside to the inside.
    pub spine: Vec<Level>,
    /// The last piece of code that was made is still open.
    pub is_code_open: bool,
    /// How many bytes of the text were looked at.
    pub work: usize,
}

/// The longest name of a sign, with the signs around it. `&CounterClockwiseContourIntegral;` is the longest one that there is.
const LONGEST_NAME: usize = 33;

/// Something that stands in the place of some of the library's words.
type Instead = (Range<usize>, String);
/// The same as [`Styled`], in bytes of the library's words.
type Over = (Range<usize>, Style);

impl Make<'_> {
    /// `is_open` says that the last of these blocks still grows.
    pub fn blocks(&mut self, from: &[library::Block], is_open: bool) -> Vec<At> {
        let mut out = Vec::with_capacity(from.len());
        for (nth, block) in from.iter().enumerate() {
            let is_open = is_open && nth + 1 == from.len();
            if is_open {
                self.spine.push(Level {
                    count: from.len(),
                    begins: block.source.start,
                    before: out.len(),
                });
            }
            out.extend(self.block(block, is_open));
        }
        out
    }

    pub fn inner(&mut self, from: &[library::Block], is_open: bool) -> Vec<Block> {
        let blocks = self.blocks(from, is_open).into_iter();
        blocks.map(|(_, block)| block).collect()
    }

    /// Nearly always it's one block. One without anything to see is none, and a card that isn't allowed leaves its words.
    pub fn block(&mut self, from: &library::Block, is_open: bool) -> Vec<At> {
        use library::Kind;
        let begins = from.source.start;
        let block = match &from.kind {
            Kind::Paragraph(text) => Block::Paragraph(self.words(text, is_open, true)),
            Kind::Heading(level, text) => Block::Heading {
                level: *level,
                text: self.words(text, is_open, false),
            },
            Kind::Code { language, text } => {
                let piece = self.code(text, Anchor::default());
                let styles = self.inks(language, &piece.text, begins, is_open);
                return vec![(
                    begins,
                    Block::Code {
                        language: language.clone(),
                        text: StyledText {
                            text: piece.text,
                            styles,
                        },
                        of: piece.of,
                    },
                )];
            }
            Kind::List { start, items } => Block::List {
                start: *start,
                items: self.items(items, 0, is_open),
            },
            Kind::Quote(blocks) => {
                let blocks = self.inner(blocks, is_open);
                if blocks.is_empty() && !self.keeps_all {
                    return Vec::new();
                }
                Block::Quote(blocks)
            }
            Kind::Table {
                columns,
                head,
                rows,
            } => {
                let count = self.rows(from, rows, is_open);
                Block::Table {
                    columns: columns.iter().map(align).collect(),
                    head: self.cells(head),
                    rows: self.some_rows(rows, 0, count),
                    of: self.long(count, ROWS),
                }
            }
            Kind::Rule => Block::Rule,
            Kind::Component { name, open, blocks } => {
                return self.component(from, name, *open, blocks, is_open);
            }
            _ => {
                let texts = from.texts().into_iter();
                Block::Other(texts.map(|text| self.words(text, false, false)).collect())
            }
        };
        let is_empty = match &block {
            Block::Paragraph(text) | Block::Heading { text, .. } => text.text.is_empty(),
            _ => false,
        };
        if is_empty && !self.keeps_all {
            Vec::new()
        } else {
            vec![(begins, block)]
        }
    }

    /// The items from `first` on.
    pub fn items(&mut self, items: &[library::Item], first: usize, is_open: bool) -> Vec<ListItem> {
        let mut out = Vec::with_capacity(items.len().saturating_sub(first));
        for (nth, item) in items.iter().enumerate().skip(first) {
            let is_open = is_open && nth + 1 == items.len();
            if is_open {
                self.spine.push(Level {
                    count: items.len(),
                    begins: item.source.start,
                    before: nth,
                });
            }
            let blocks = if is_open && self.may_become_a_box(item) {
                Vec::new()
            } else {
                self.inner(&item.blocks, is_open)
            };
            out.push(ListItem {
                task: item.task,
                blocks,
            });
        }
        out
    }

    /// Whether the words of an item are the beginning of a box to be checked, and nobody can say yet whether they stay words.
    pub fn may_become_a_box(&mut self, item: &library::Item) -> bool {
        let [library::Block { kind, .. }] = &item.blocks[..] else {
            return false;
        };
        let library::Kind::Paragraph(text) = kind else {
            return false;
        };
        let is_one = item.task.is_none()
            && ["[ ] ", "[x] ", "[X] "]
                .iter()
                .any(|its| !text.is_empty() && its.starts_with(text.as_str()));
        is_one && !self.is_escaped(text, 0)
    }

    pub fn cells(&mut self, cells: &[library::Text]) -> Vec<StyledText> {
        cells
            .iter()
            .map(|cell| self.words(cell, false, false))
            .collect()
    }

    /// The rows from `first` on, of `count` that can be shown.
    pub fn some_rows(
        &mut self,
        rows: &[Vec<library::Text>],
        first: usize,
        count: usize,
    ) -> Vec<TableRow> {
        let most = if self.is_whole { usize::MAX } else { ROWS };
        let last = count.min(most).min(rows.len());
        let rows = rows.get(first..last).unwrap_or_default().iter();
        rows.map(|row| TableRow {
            cells: self.cells(row),
        })
        .collect()
    }

    pub fn long(&self, count: usize, most: usize) -> Option<u32> {
        (count > most && !self.is_whole).then(|| u32::try_from(count).unwrap_or(u32::MAX))
    }

    /// How many rows of a table can be shown. The last one waits until its line has ended.
    pub fn rows(
        &mut self,
        table: &library::Block,
        rows: &[Vec<library::Text>],
        is_open: bool,
    ) -> usize {
        if !is_open {
            return rows.len();
        }
        let begins = table.source.start;
        let its = self.source.get(begins..).unwrap_or_default();
        let last = begins + its.rfind('\n').map_or(0, |at| at + 1);
        let line = &self.source[last..];
        self.work += line.len();
        let is_ended = line.trim_matches([' ', '\t', '>']).is_empty();
        if is_ended || last < self.released {
            return rows.len();
        }
        self.holds = true;
        let is_of_this_line = rows.last().is_some_and(|row| {
            let mut places = row.iter().filter_map(first_place);
            match places.next() {
                Some(place) => place >= last,
                // No cell has a word yet, so where it stands is found by counting. The line with the names of the columns and the one
                // below it are no rows.
                None => its.bytes().filter(|byte| *byte == b'\n').count() < rows.len() + 2,
            }
        });
        rows.len() - usize::from(is_of_this_line)
    }

    fn component(
        &mut self,
        from: &library::Block,
        name: &str,
        has_no_end: bool,
        blocks: &[library::Block],
        is_open: bool,
    ) -> Vec<At> {
        let begins = from.source.start;
        let at = from.source.clone();
        if has_no_end {
            let card = (name == CARD && self.tags != Tags::None)
                .then(|| self.checked.open_card(self.source, begins));
            return match card {
                Some(card) => self.card(begins, card, blocks, is_open),
                None if is_open => {
                    // It's going to be text, as soon as it's clear where it ends. Its words don't wait for that.
                    self.blocks(blocks, true)
                }
                None => {
                    let first = blocks.first().map_or(at.end, |block| block.source.start);
                    let mut out = vec![self.as_text(begins..first)];
                    out.extend(self.blocks(blocks, false));
                    out
                }
            };
        }
        if self.tags == Tags::None {
            return vec![self.as_text(at)];
        }
        let tag = self.checked.tag(self.source, &at);
        let is_ours = self.tags == Tags::Ours;
        let one = |style: Style| StyledText {
            text: OBJECT.to_string(),
            styles: vec![Styled {
                letters: 0..1,
                style,
            }],
        };
        let paragraph = |text: String| Block::Paragraph(StyledText::plain(text));
        let block = match tag {
            Tag::Callout { .. } => return self.card(begins, tag, blocks, false),
            Tag::Wrong(_) if name == CARD => return self.card(begins, tag, blocks, false),
            Tag::Wrong(_) => return vec![self.as_text(at)],
            Tag::Badge { words, tone } if is_ours => {
                Block::Paragraph(one(Style::Badge { words, tone }))
            }
            Tag::Badge { words, .. } => paragraph(words),
            Tag::Styled(tone, words) => {
                let mut text = StyledText::plain(words);
                if is_ours {
                    text.styles.push(Styled {
                        letters: 0..units(&text.text),
                        style: Style::Toned(tone),
                    });
                }
                Block::Paragraph(text)
            }
            Tag::Source if is_ours => Block::Paragraph(one(Style::Source)),
            Tag::Source => return Vec::new(),
            Tag::LinkCard {
                address,
                title,
                about,
            } if is_ours => {
                let misled = link_words::misled(&title, &address).map(Into::into);
                Block::LinkCard {
                    host: host(&address).to_owned(),
                    address,
                    title: StyledText::plain(title),
                    about: about.map(StyledText::plain),
                    misled,
                }
            }
            Tag::LinkCard { address, title, .. } => paragraph(format!("{title} ({address})")),
            Tag::NotDrawn(what, words) => Block::NotDrawn {
                what,
                words: words.map(StyledText::plain),
            },
        };
        let has_words = !matches!(&block, Block::Paragraph(text) if text.text.is_empty());
        has_words.then_some((begins, block)).into_iter().collect()
    }

    /// A card, or only its words when it isn't allowed. Those stand where they stood on it.
    fn card(
        &mut self,
        begins: usize,
        card: Tag,
        blocks: &[library::Block],
        is_open: bool,
    ) -> Vec<At> {
        let (tone, title, about) = match card {
            Tag::Callout { tone, title, about } if self.tags == Tags::Ours => (tone, title, about),
            Tag::Callout { title, about, .. } => {
                return self.only_words(begins, title.into_iter().chain(about), blocks, is_open);
            }
            Tag::Wrong(said) => return self.only_words(begins, said.into_iter(), blocks, is_open),
            _ => return Vec::new(),
        };
        let about = about.map(|words| Block::Paragraph(StyledText::plain(words)));
        let mut inside: Vec<Block> = about.into_iter().collect();
        if inside.is_empty() {
            inside = self.inner(blocks, is_open);
        }
        vec![(
            begins,
            Block::Callout {
                tone,
                title: title.map(StyledText::plain),
                blocks: inside,
            },
        )]
    }

    fn only_words(
        &mut self,
        begins: usize,
        said: impl Iterator<Item = String>,
        blocks: &[library::Block],
        is_open: bool,
    ) -> Vec<At> {
        let said = said.map(|words| (begins, Block::Paragraph(StyledText::plain(words))));
        let mut out: Vec<At> = said.collect();
        out.extend(self.blocks(blocks, is_open));
        out
    }

    /// A part of the source as it was written.
    fn as_text(&self, at: Range<usize>) -> At {
        let words = self.source.get(at.clone()).unwrap_or_default();
        let words = clean(&words.replace("\r\n", "\n"));
        (
            at.start,
            Block::Paragraph(StyledText::plain(words.trim_end())),
        )
    }

    fn words(&mut self, from: &library::Text, is_open: bool, is_paragraph: bool) -> StyledText {
        let piece = self.text(from, is_open, is_paragraph, Anchor::default());
        StyledText {
            text: piece.text,
            styles: piece.styles,
        }
    }

    /// Whether the sign at this byte of the words has a backslash before it in the source.
    fn is_escaped(&self, from: &library::Text, at: usize) -> bool {
        let end = from.as_str()[at..].chars().next().map_or(0, char::len_utf8);
        let source = from.source(at..at + end);
        source.is_some_and(|source| self.source[..source.start].ends_with('\\'))
    }

    /// Where the words end that can be shown. The first line of a paragraph can be the names of a table's columns, and then its
    /// upright lines were never words. The next line decides that, so until then nothing is shown from the first of them on. One
    /// inside of code holds nothing back: such code is common, and the names of columns hardly ever have any.
    fn held(&mut self, from: &library::Text, since: &mut Anchor) -> usize {
        let words = from.as_str();
        let first = since.of;
        let Some(begins) = first_place(from) else {
            return words.len();
        };
        let begins = begins.max(since.no_break_before);
        let its = self.source.get(begins..).unwrap_or_default();
        let next = its.split_once('\n').map(|(_, next)| next);
        since.no_break_before = next.map_or(self.source.len(), |_| begins);
        self.work += its.len() - next.map_or(0, str::len);
        let is_decided = next.is_some_and(|next| {
            next.contains(|c: char| !matches!(c, ' ' | '\t' | '\r' | '>' | '|' | '-' | ':'))
        });
        if is_decided {
            return words.len();
        }
        let is_mark = |at: usize| {
            let source = from.source(at..at + 1);
            let is_new = source.is_some_and(|source| source.start >= self.released);
            let is_inside = from.styles()[since.of_styles..].iter().any(|its| {
                let is_code = matches!(
                    its.style,
                    library::Style::Code | library::Style::Component { .. }
                );
                is_code && its.range.contains(&at)
            });
            is_new && !is_inside && !self.is_escaped(from, at)
        };
        let marks = words[first..].match_indices('|');
        let mark = marks.map(|(at, _)| first + at).find(|at| is_mark(*at));
        self.holds |= mark.is_some();
        mark.unwrap_or(words.len())
    }

    /// The words of a text behind `since`. `is_open` says that it still grows, and `is_paragraph` that it can still become a table.
    pub fn text(
        &mut self,
        from: &library::Text,
        is_open: bool,
        is_paragraph: bool,
        mut since: Anchor,
    ) -> Piece {
        let words = from.as_str();
        let first = since.of_styles;
        let mut end = words.len();
        self.work += end - since.of;
        if is_open {
            end = self.half_a_sign(from, first).unwrap_or(end);
        }
        if is_open && is_paragraph {
            end = end.min(self.held(from, &mut since));
        }
        let mut instead: Vec<Instead> = Vec::new();
        let mut over: Vec<Over> = Vec::new();
        for styled in &from.styles()[since.of_styles..] {
            let range = styled.range.start..styled.range.end.min(end);
            if range.start >= end {
                break;
            }
            // What lies over a tag that is shown as it was written, or over the words of a badge, has nothing to lie over any more.
            if (instead.last()).is_some_and(|(its, _)| its.contains(&range.start)) {
                continue;
            }
            self.style(from, styled, range, is_open, &mut instead, &mut over);
        }
        if self.is_live {
            self.named_signs(from, first, since.of..end, &mut instead);
        }
        if is_open {
            self.open_marks(from, first, since.of..end, &mut instead, &mut over);
        }
        if !self.is_document {
            self.look_for_names(from, since.of..end, is_open, &instead, &mut over);
        }
        let mut piece = self.assemble(from, since, end, is_open, &instead, &over);
        // Only now do all the replacements of the words stand, so the rule reads just what a person sees. It runs once
        // for each link of a finished piece, and the words still decide nothing about where it leads.
        let links: Vec<_> = piece
            .styles
            .iter()
            .enumerate()
            .filter_map(|(at, its)| match &its.style {
                Style::Link { bare: false, .. } => Some((at, its.letters.clone())),
                _ => None,
            })
            .collect();
        for (at, letters) in links {
            let local = (letters.start - since.units)..(letters.end - since.units);
            let words = crate::plain::words_between(&piece.text, &piece.styles, local, since.units);
            if let Style::Link { target, .. } = &mut piece.styles[at].style {
                target.tell_words(&words);
            }
        }
        piece
    }

    fn style(
        &mut self,
        from: &library::Text,
        styled: &library::Styled,
        range: Range<usize>,
        is_open: bool,
        instead: &mut Vec<Instead>,
        over: &mut Vec<Over>,
    ) {
        use library::Style as Its;
        let words = &from.as_str()[range.clone()];
        match &styled.style {
            Its::Strong => over.push((range, Style::Strong)),
            Its::Emphasis => over.push((range, Style::Emphasis)),
            Its::Strikethrough => over.push((range, Style::Strikethrough)),
            Its::Code => over.push((range, Style::Code)),
            Its::Link { bare: true, .. } => {
                // An address goes on until something ends it, and until then nobody can say where it leads.
                let rest = &from.as_str()[range.end..];
                if !is_open || rest.contains(char::is_whitespace) {
                    over.extend(link(words, true).map(|link| (range, link)));
                }
            }
            Its::Link { to, .. } => {
                let to = to.clone().or_else(|| self.address(from, &range));
                over.extend(to.and_then(|to| link(&to, false)).map(|link| (range, link)));
            }
            Its::Image { to, .. } => {
                let to = to.clone().or_else(|| self.address(from, &range));
                let to = to.unwrap_or_default();
                // Nothing is loaded for it. One without a description is named by its address.
                if words == OBJECT.encode_utf8(&mut [0; 4]) {
                    instead.push((range.clone(), clean(&to)));
                }
                let is_inside = over.iter().any(|(its, style)| {
                    matches!(style, Style::Link { .. }) && its.end >= range.end
                });
                if !is_inside {
                    over.extend(link(&to, false).map(|link| (range, link)));
                }
            }
            Its::Component { name, source, .. } => {
                self.inline(name, source.clone(), range, instead, over);
            }
            Its::Reference { .. } => match self.tags {
                Tags::None => {
                    let source = from.source(range.clone());
                    let words = source.and_then(|source| self.source.get(source));
                    instead.push((range, words.unwrap_or_default().to_owned()));
                }
                Tags::Ours => over.push((range, Style::ToolOutput)),
                Tags::Others => instead.push((range, String::new())),
            },
            _ => {}
        }
    }

    /// Where a sign begins that is written with its name, if its name isn't whole yet.
    fn half_a_sign(&mut self, from: &library::Text, first_style: usize) -> Option<usize> {
        let words = from.as_str();
        // Such a name has only letters of one byte.
        let bytes = words.as_bytes();
        let before = bytes.len().saturating_sub(LONGEST_NAME);
        let name = before + bytes[before..].iter().rposition(|byte| *byte == b'&')?;
        let is_half = words[name + 1..]
            .chars()
            .all(|sign| sign == '#' || sign.is_ascii_alphanumeric());
        let source = from.source(name..name + 1);
        let is_new = source.is_some_and(|source| source.start >= self.released);
        let is_held = is_half && is_new && self.is_words(from, first_style, name..words.len());
        self.holds |= is_held;
        is_held.then_some(name)
    }

    /// Whether Markdown reads this part of the words, and nothing in it is meant as it stands there. Nothing that begins before the
    /// style with the number `first_style` lies over it.
    fn is_words(&self, from: &library::Text, first_style: usize, part: Range<usize>) -> bool {
        let is_inside = from.styles()[first_style..].iter().any(|its| {
            let is_other = matches!(
                its.style,
                library::Style::Code
                    | library::Style::Component { .. }
                    | library::Style::Link { bare: true, .. }
            );
            is_other && its.range.start < part.end && part.start < its.range.end
        });
        !is_inside && !self.is_escaped(from, part.start)
    }

    /// Puts signs in the place of their names: `&` where `&amp;` is written.
    fn named_signs(
        &self,
        from: &library::Text,
        first_style: usize,
        shown: Range<usize>,
        instead: &mut Vec<Instead>,
    ) {
        let words = &from.as_str()[..shown.end];
        let mut found = Vec::new();
        for (at, _) in words[shown.start..].match_indices('&') {
            let start = shown.start + at;
            let Some(length) = words[start..].find(';') else {
                break;
            };
            let part = start..start + length + 1;
            let name = &words[part.clone()];
            let is_name = name[1..name.len() - 1]
                .chars()
                .all(|sign| sign == '#' || sign.is_ascii_alphanumeric());
            if !is_name
                || part.len() > LONGEST_NAME
                || !self.is_words(from, first_style, part.clone())
            {
                continue;
            }
            let texts = Parser::new(name).filter_map(|event| match event {
                Event::Text(text) => Some(text.into_string()),
                _ => None,
            });
            let sign: String = texts.collect();
            // One that nobody knows is only words.
            if sign != name {
                found.push((part, clean(&sign)));
            }
        }
        if !found.is_empty() {
            instead.extend(found);
            instead.sort_by_key(|(range, _)| range.start);
        }
    }

    /// Bold and italic words show as what they are from their first letter on, although nobody knows yet whether the mark before them
    /// gets its other half. The library leaves such a mark among the words, and here it's taken out until the text ends without
    /// that. A single `~` stays: in front of a number or a path it's nearly always meant.
    fn open_marks(
        &self,
        from: &library::Text,
        first_style: usize,
        shown: Range<usize>,
        instead: &mut Vec<Instead>,
        over: &mut Vec<Over>,
    ) {
        let words = from.as_str();
        let mut at = shown.start;
        let mut found = Vec::new();
        while let Some(next) = words[at..shown.end].find(['*', '_', '~']) {
            let start = at + next;
            let mark = words[start..].chars().next().unwrap_or_default();
            let count = words[start..shown.end]
                .bytes()
                .take_while(|byte| char::from(*byte) == mark)
                .count();
            at = start + count;
            let is_inside = from.styles()[first_style..].iter().any(|its| {
                let is_plain = matches!(
                    its.style,
                    library::Style::Strong
                        | library::Style::Emphasis
                        | library::Style::Strikethrough
                );
                !is_plain && its.range.start < at && start < its.range.end
            });
            let is_open = !is_inside
                && (mark != '~' || count == 2)
                && opens(
                    mark,
                    words[..start].chars().next_back(),
                    words[at..].chars().next(),
                )
                && !self.is_escaped(from, start);
            if is_open {
                found.push((start..at, String::new()));
                let styles: &[Style] = match (mark, count) {
                    ('~', _) => &[Style::Strikethrough],
                    (_, 1) => &[Style::Emphasis],
                    (_, 2) => &[Style::Strong],
                    _ => &[Style::Strong, Style::Emphasis],
                };
                over.extend(styles.iter().map(|style| (at..shown.end, style.clone())));
            }
        }
        if !found.is_empty() {
            instead.extend(found);
            instead.sort_by_key(|(range, _)| range.start);
        }
    }

    /// A tag among words.
    fn inline(
        &mut self,
        name: &str,
        source: Range<usize>,
        range: Range<usize>,
        instead: &mut Vec<Instead>,
        over: &mut Vec<Over>,
    ) {
        let tag = match self.tags {
            Tags::None => Tag::Wrong(Vec::new()),
            _ => self.checked.tag(self.source, &source),
        };
        let is_ours = self.tags == Tags::Ours;
        match tag {
            Tag::Badge { words, tone } if is_ours => {
                instead.push((range.clone(), OBJECT.to_string()));
                over.push((range, Style::Badge { words, tone }));
            }
            Tag::Badge { words, .. } => instead.push((range, words)),
            Tag::Styled(tone, _) if is_ours => over.push((range, Style::Toned(tone))),
            Tag::Styled(..) => {}
            Tag::Source if is_ours => over.push((range, Style::Source)),
            Tag::Source => instead.push((range, String::new())),
            // The others stand on lines of their own, or not at all.
            Tag::Callout { .. } | Tag::LinkCard { .. } | Tag::NotDrawn(..) | Tag::Wrong(_) => {
                debug_assert!(!name.is_empty());
                let words = self.source.get(source).unwrap_or_default();
                let words = clean(words).replace(['\r', '\n'], " ");
                instead.push((range, words));
            }
        }
    }

    /// Where a link leads that has just been closed. The library says so only when the reply is stored.
    fn address(&self, from: &library::Text, range: &Range<usize>) -> Option<String> {
        let source = from.source(range.clone())?;
        if self.source[..source.start].ends_with('<') {
            return Some(from.as_str()[range.clone()].to_owned());
        }
        let own = &self.source[source.clone()];
        let rest = if own.starts_with("![") {
            // A picture without a description stands for all of its signs.
            &own[own.find("](")?..]
        } else {
            let mut end = self.source.len().min(source.end + BEHIND_A_LINK);
            while !self.source.is_char_boundary(end) {
                end -= 1;
            }
            // Behind the last word only marks can stand before the bracket.
            let rest = &self.source[source.end..end];
            &rest[rest.find(']')?..]
        };
        let rest = format!("[{rest}");
        let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
        let mut events = Parser::new_ext(&rest, options);
        events.find_map(|event| match event {
            Event::Start(MarkdownTag::Link { dest_url, .. }) => Some(dest_url.into_string()),
            _ => None,
        })
    }

    /// Finds mentions, issues and ids among the words.
    fn look_for_names(
        &mut self,
        from: &library::Text,
        shown: Range<usize>,
        is_open: bool,
        instead: &[Instead],
        over: &mut Vec<Over>,
    ) {
        let Some(source) = from.source(shown.clone()) else {
            return;
        };
        // The signs around the words decide, too: `_@Bo_` names nobody.
        let before = &self.source[..source.start];
        let begins = before.trim_end_matches(|c: char| !c.is_whitespace()).len();
        let after = &self.source[source.end..];
        let ends = after.find(char::is_whitespace).unwrap_or(after.len());
        let ends = source.end + ends;
        let project = Project {
            repository: self
                .around
                .repository()
                .map(|(host, owner, name)| Repository { host, owner, name }),
        };
        for found in references(&self.source[begins..ends], &project) {
            let (start, end) = (begins + found.start, begins + found.end);
            // The next letters can make another word of it.
            let next = &self.source[end..];
            if is_open && !next.starts_with(char::is_whitespace) && next.chars().nth(1).is_none() {
                continue;
            }
            let range = from.shown(start).max(shown.start)..from.shown(end).min(shown.end);
            let is_hidden = instead
                .iter()
                .any(|(its, _)| its.start < range.end && range.start < its.end);
            let is_linked = over.iter().any(|(its, style)| {
                matches!(style, Style::Link { .. })
                    && its.start < range.end
                    && range.start < its.end
            });
            if range.is_empty() || is_hidden || is_linked {
                continue;
            }
            let style = match found.kind {
                occipital_refs::MENTION => self.around.who(&found.target).map(Style::Mention),
                occipital_refs::ISSUE | occipital_refs::REPOSITORY_ISSUE => {
                    link(&found.target, false)
                }
                occipital_refs::ASK | occipital_refs::ARTIFACT if self.around.links_ids() => {
                    link(&found.target, false)
                }
                _ => None,
            };
            over.extend(style.map(|style| (range, style)));
        }
    }

    fn assemble(
        &self,
        from: &library::Text,
        since: Anchor,
        end: usize,
        is_open: bool,
        instead: &[Instead],
        over: &[Over],
    ) -> Piece {
        let words = from.as_str();
        let mut text = String::with_capacity(end - since.of);
        // Where a byte of the library's words has come to stand.
        let mut moved: Vec<(usize, isize)> = Vec::with_capacity(instead.len());
        let mut done = since.of;
        for (range, new) in instead {
            text.push_str(&words[done..range.start]);
            text.push_str(new);
            done = range.end;
            let by = (text.len() as isize) - (done - since.of) as isize;
            moved.push((done, by));
        }
        text.push_str(&words[done..end]);
        let at = |byte: usize| {
            let before = moved.partition_point(|(from, _)| *from <= byte);
            let by = before.checked_sub(1).map_or(0, |last| moved[last].1);
            ((byte - since.of) as isize + by) as usize
        };
        let mut places: Vec<usize> = (over.iter())
            .flat_map(|(range, _)| [at(range.start), at(range.end)])
            .collect();
        let settled = self.settled(from, since, end, is_open, instead, over);
        places.push(at(settled));
        let counted = Units::of(&text, places);
        let unit = |byte: usize| since.units + counted.at(byte);
        let styles = over.iter().map(|(range, style)| Styled {
            letters: unit(at(range.start))..unit(at(range.end)),
            style: style.clone(),
        });
        let mut styles: Vec<Styled> = styles.filter(|its| !its.letters.is_empty()).collect();
        in_order(&mut styles);
        let next = if settled == since.of {
            since
        } else {
            let units = unit(at(settled));
            let its = &from.styles()[since.of_styles..];
            Anchor {
                of: settled,
                of_styles: since.of_styles
                    + its.partition_point(|styled| styled.range.start < settled),
                bytes: since.bytes + at(settled),
                units,
                styles: since.styles + styles.partition_point(|its| its.letters.start < units),
                ..since
            }
        };
        Piece {
            text,
            styles,
            of: None,
            next,
        }
    }

    /// Up to where nothing can change any more unless the library says so: a place between two words, far enough from the end, with
    /// nothing lying across it, and without a sign before it that could still open something.
    fn settled(
        &self,
        from: &library::Text,
        since: Anchor,
        end: usize,
        is_open: bool,
        instead: &[Instead],
        over: &[Over],
    ) -> usize {
        let words = from.as_str();
        if !is_open || end < since.of + 2 * LOOKS_BACK {
            return since.of;
        }
        let between = |mut at: usize| {
            while !words.is_char_boundary(at) {
                at -= 1;
            }
            let before = words[since.of..at].rfind(char::is_whitespace);
            let blank = |at: usize| words[at..].chars().next().map_or(0, char::len_utf8);
            before.map(|at| since.of + at + blank(since.of + at))
        };
        let Some(mut place) = between(end - LOOKS_BACK) else {
            return since.of;
        };
        let its = from.styles()[since.of_styles..].iter();
        let mut across: Vec<Range<usize>> = its.map(|styled| styled.range.clone()).collect();
        let opens = words[since.of..place].match_indices(['<', '[', '`']);
        let opens = opens.map(|(at, _)| since.of + at);
        // One that was found to belong to words that are shown otherwise has done its work.
        let mut opens = opens.filter(|at| !across.iter().any(|its| its.contains(at)));
        if let Some(first) = opens.next() {
            across.push(first..words.len());
        }
        across.extend(instead.iter().map(|(range, _)| range.clone()));
        across.extend(over.iter().map(|(range, _)| range.clone()));
        while let Some(its) = across
            .iter()
            .find(|its| its.start < place && place <= its.end)
        {
            match between(its.start) {
                Some(before) if before > since.of => place = before,
                _ => return since.of,
            }
        }
        place
    }

    /// The lines of a piece of code behind `since`, as many as are shown.
    pub fn code(&mut self, from: &library::Text, since: Anchor) -> Piece {
        let words = from.as_str();
        let end = words
            .strip_suffix('\n')
            .unwrap_or(words)
            .len()
            .max(since.of);
        let new = &words[since.of..end];
        self.work += new.len();
        let mut lines = since.lines;
        let mut cut = since.is_cut.then_some(since.of);
        for (at, _) in new.match_indices('\n') {
            lines += 1;
            if lines == LINES && !self.is_whole {
                cut = Some(since.of + at);
            }
        }
        let shown = if since.is_cut {
            ""
        } else {
            &words[since.of..cut.unwrap_or(end)]
        };
        Piece {
            next: Anchor {
                of: end,
                bytes: since.bytes + shown.len(),
                units: since.units + units(shown),
                lines,
                is_cut: cut.is_some(),
                ..since
            },
            text: shown.to_owned(),
            styles: Vec::new(),
            of: self.long(lines + 1, LINES),
        }
    }
}

impl Make<'_> {
    /// What lies over this piece of code, which begins at `begins` in the source. Nothing does while it's open: the next line can change
    /// what the ones above mean, and then colors would come and go.
    pub fn inks(
        &mut self,
        language: &str,
        code: &str,
        begins: usize,
        is_open: bool,
    ) -> Vec<Styled> {
        self.is_code_open = is_open && !is_fence_closed(&self.source[begins..]);
        match self.is_code_open {
            true => Vec::new(),
            false => self.around.inks(language, code).unwrap_or_default(),
        }
    }
}

/// Whether the last line of this text ends the piece of code with which it begins. That line has to have ended, too, because one more
/// letter in it would make it a line of the code.
fn is_fence_closed(text: &str) -> bool {
    let mark = text.chars().next().filter(|mark| matches!(mark, '`' | '~'));
    let Some(mark) = mark else {
        // Code that is only moved to the right has no end of its own.
        return false;
    };
    let length = |line: &str| line.len() - line.trim_start_matches(mark).len();
    // Inside of a quote or a list the empty lines have signs, too.
    let end = text.trim_end_matches([' ', '\t', '\r', '\n', '>']);
    let Some((_, last)) = end.rsplit_once('\n') else {
        return false;
    };
    let last = last.trim_start_matches([' ', '\t', '>']);
    text[end.len()..].contains('\n') && length(last) == last.len() && length(last) >= length(text)
}

/// Where the first letter of a text comes from.
fn first_place(text: &library::Text) -> Option<usize> {
    let first = text.as_str().chars().next()?;
    Some(text.source(0..first.len_utf8())?.start)
}

/// Whether words that are marked can begin behind this mark, by the rules of Markdown.
fn opens(mark: char, before: Option<char>, after: Option<char>) -> bool {
    let is_blank = |sign: Option<char>| sign.is_none_or(char::is_whitespace);
    let is_sign = |sign: Option<char>| {
        sign.is_some_and(|sign| !sign.is_alphanumeric() && !sign.is_whitespace())
    };
    // At the very end nobody knows what comes.
    let Some(after) = after else { return true };
    let after = Some(after);
    let goes_right = !is_blank(after) && (!is_sign(after) || is_blank(before) || is_sign(before));
    let goes_left = !is_blank(before) && (!is_sign(before) || is_blank(after) || is_sign(after));
    // An underline inside of a word is one of its letters.
    goes_right && (mark != '_' || !goes_left || is_sign(before))
}

fn link(address: &str, bare: bool) -> Option<Style> {
    let target = Target::of(address);
    (target != Target::Nothing).then_some(Style::Link { target, bare })
}

pub(crate) fn align(from: &library::Align) -> Align {
    match from {
        library::Align::None => Align::Unset,
        library::Align::Left => Align::Left,
        library::Align::Center => Align::Center,
        library::Align::Right => Align::Right,
    }
}

/// The computer that an address of the web names.
fn host(address: &str) -> &str {
    let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    host.rsplit('@').next().unwrap_or(host)
}

/// Places in a text, in bytes and in units of UTF-16. The text is gone through once, however many there are.
struct Units(Vec<(usize, u32)>);

impl Units {
    fn of(text: &str, mut places: Vec<usize>) -> Self {
        places.sort_unstable_by_key(|place| Reverse(*place));
        places.dedup();
        let (mut byte, mut counted) = (0, 0);
        let mut found = Vec::with_capacity(places.len());
        while let Some(place) = places.pop() {
            counted += units(text.get(byte..place).unwrap_or_default());
            byte = place;
            found.push((place, counted));
        }
        Self(found)
    }

    fn at(&self, byte: usize) -> u32 {
        let place = self.0.binary_search_by_key(&byte, |(byte, _)| *byte);
        place.map_or(0, |place| self.0[place].1)
    }
}
