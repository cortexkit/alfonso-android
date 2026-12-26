//! The steps from one state of a text to the next one, and what each does.

use crate::Target;
use crate::block::{
    Block, ListItem, Numbered, Styled, StyledText, TableRow, Written, targets, units, weight_of,
};

/// One step. A step names the block that it's about by its number, and has only what is new.
///
/// `within` leads from that block to one inside of it: the place of an item in its list, or of a block in its quote, its card or its
/// item, one after the other. For a block itself it's empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// The block with this number is gone, and all blocks behind it.
    Cut {
        /// The number.
        from: u32,
    },
    /// A new block, behind all others.
    Put {
        /// The block.
        block: Numbered,
    },
    /// Another block stands in the place of the one with this number.
    Replace {
        /// The block.
        block: Numbered,
    },
    /// The words of a paragraph, a heading or a piece of code go on, or have changed at their end.
    Words {
        /// The block.
        block: u32,
        /// The way to the text.
        within: Vec<u32>,
        /// So many units of UTF-16 stay.
        from: u32,
        /// What stands behind them now.
        words: String,
        /// Everything that lies over the words and doesn't end before `from`. What ends before stays as it is.
        styles: Vec<Styled>,
    },
    /// The words of such a block stay, and all that lies over them is this now.
    Styles {
        /// The block.
        block: u32,
        /// The way to the text.
        within: Vec<u32>,
        /// All of it.
        styles: Vec<Styled>,
    },
    /// A list, a table, a quote, a card or an item goes on, or has changed at its end.
    Adds {
        /// The block.
        block: u32,
        /// The way to what goes on.
        within: Vec<u32>,
        /// So many of its items, rows or blocks stay.
        keeps: u32,
        /// What stands behind them now.
        adds: Adds,
    },
    /// A piece of code or a table has so many lines or rows, and not all of them are shown.
    Long {
        /// The block.
        block: u32,
        /// The way to it.
        within: Vec<u32>,
        /// How many. `None` when all of them are shown after all.
        of: Option<u32>,
    },
    /// The text has so many blocks, and not all of them are shown.
    More {
        /// How many. `None` when all of them are shown after all.
        of: Option<u32>,
    },
}

/// What a block gets at its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Adds {
    /// Blocks of a quote, a card or an item.
    Blocks(Vec<Block>),
    /// Items of a list.
    Items(Vec<ListItem>),
    /// Rows of a table.
    Rows(Vec<TableRow>),
}

/// What a change says that can't be right: it names something that isn't there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Astray(pub String);

impl Change {
    /// The number of the block that has to be there for it.
    pub fn block(&self) -> Option<u32> {
        match self {
            Self::Cut { from } => Some(*from),
            Self::Put { block } | Self::Replace { block } => Some(block.number),
            Self::Words { block, .. }
            | Self::Styles { block, .. }
            | Self::Adds { block, .. }
            | Self::Long { block, .. } => Some(*block),
            Self::More { .. } => None,
        }
    }

    /// About how many bytes it takes on its way to a screen.
    pub fn weight(&self) -> usize {
        24 + match self {
            Self::Cut { .. } | Self::Long { .. } | Self::More { .. } => 0,
            Self::Put { block } | Self::Replace { block } => block.block.weight(),
            Self::Words { words, styles, .. } => weight_of(words, styles),
            Self::Styles { styles, .. } => weight_of("", styles),
            Self::Adds { adds, .. } => adds.weight(),
        }
    }

    /// Everything that lies over the words that it brings.
    pub fn styles(&self) -> Vec<&Styled> {
        fn of<'a>(blocks: impl Iterator<Item = &'a Block>) -> Vec<&'a Styled> {
            let texts = blocks.flat_map(Block::texts);
            texts.flat_map(|text| &text.styles).collect()
        }
        match self {
            Self::Put { block } | Self::Replace { block } => of(std::iter::once(&block.block)),
            Self::Words { styles, .. } | Self::Styles { styles, .. } => styles.iter().collect(),
            Self::Adds { adds, .. } => match adds {
                Adds::Blocks(blocks) => of(blocks.iter()),
                Adds::Items(items) => of(items.iter().flat_map(|its| &its.blocks)),
                Adds::Rows(rows) => {
                    let cells = rows.iter().flat_map(|row| &row.cells);
                    cells.flat_map(|cell| &cell.styles).collect()
                }
            },
            Self::Cut { .. } | Self::Long { .. } | Self::More { .. } => Vec::new(),
        }
    }

    /// Where the links in what it brings lead, each once.
    pub fn targets(&self) -> Vec<&Target> {
        targets(self.styles().into_iter())
    }

    /// How many bytes of words it has.
    pub fn letters(&self) -> usize {
        let of = |block: &Block| {
            let mut letters = 0;
            block.each_text(&mut |text| letters += text.text.len());
            letters
        };
        match self {
            Self::Put { block } | Self::Replace { block } => of(&block.block),
            Self::Words { words, .. } => words.len(),
            Self::Adds { adds, .. } => match adds {
                Adds::Blocks(blocks) => blocks.iter().map(of).sum(),
                Adds::Items(items) => items.iter().flat_map(|its| &its.blocks).map(of).sum(),
                Adds::Rows(rows) => {
                    let cells = rows.iter().flat_map(|row| &row.cells);
                    cells.map(|cell| cell.text.len()).sum()
                }
            },
            Self::Cut { .. } | Self::Styles { .. } | Self::Long { .. } | Self::More { .. } => 0,
        }
    }
}

impl Adds {
    fn weight(&self) -> usize {
        let of = |blocks: &[Block]| blocks.iter().map(Block::weight).sum::<usize>();
        match self {
            Self::Blocks(blocks) => of(blocks),
            Self::Items(items) => items.iter().map(|its| 16 + of(&its.blocks)).sum(),
            Self::Rows(rows) => {
                let cells = rows.iter().flat_map(|row| &row.cells);
                cells.map(|its| weight_of(&its.text, &its.styles)).sum()
            }
        }
    }
}

/// A block, or the blocks of an item.
pub(crate) enum Inside<'a> {
    Block(&'a Block),
    Blocks(&'a Vec<Block>),
}

enum InsideMut<'a> {
    Block(&'a mut Block),
    Blocks(&'a mut Vec<Block>),
}

/// What stands at the end of this way.
pub(crate) fn inside<'a>(block: &'a Block, within: &[u32]) -> Option<Inside<'a>> {
    let mut at = Inside::Block(block);
    for step in within {
        let step = *step as usize;
        at = match at {
            Inside::Block(Block::List { items, .. }) => Inside::Blocks(&items.get(step)?.blocks),
            Inside::Block(Block::Quote(blocks) | Block::Callout { blocks, .. })
            | Inside::Blocks(blocks) => Inside::Block(blocks.get(step)?),
            Inside::Block(_) => return None,
        };
    }
    Some(at)
}

fn inside_mut<'a>(block: &'a mut Block, within: &[u32]) -> Option<InsideMut<'a>> {
    let mut at = InsideMut::Block(block);
    for step in within {
        let step = *step as usize;
        at = match at {
            InsideMut::Block(Block::List { items, .. }) => {
                InsideMut::Blocks(&mut items.get_mut(step)?.blocks)
            }
            InsideMut::Block(Block::Quote(blocks) | Block::Callout { blocks, .. })
            | InsideMut::Blocks(blocks) => InsideMut::Block(blocks.get_mut(step)?),
            InsideMut::Block(_) => return None,
        };
    }
    Some(at)
}

/// The one text of a block that can go on letter by letter.
pub(crate) fn leaf(block: &Block) -> Option<&StyledText> {
    match block {
        Block::Paragraph(text) | Block::Heading { text, .. } | Block::Code { text, .. } => {
            Some(text)
        }
        _ => None,
    }
}

fn leaf_mut(block: &mut Block) -> Option<&mut StyledText> {
    match block {
        Block::Paragraph(text) | Block::Heading { text, .. } | Block::Code { text, .. } => {
            Some(text)
        }
        _ => None,
    }
}

/// The text that `within` leads to, as in [`Change::Words`].
pub(crate) fn leaf_inside<'a>(block: &'a mut Block, within: &[u32]) -> Option<&'a mut StyledText> {
    match inside_mut(block, within)? {
        InsideMut::Block(block) => leaf_mut(block),
        InsideMut::Blocks(_) => None,
    }
}

/// Does the changes to a text that a screen has. This is what they mean.
///
/// # Errors
///
/// When a change names a block that isn't there, or a place that a block doesn't have.
pub fn apply(written: &mut Written, changes: &[Change]) -> Result<(), Astray> {
    for change in changes {
        one(written, change).ok_or_else(|| Astray(format!("{change:?} leads nowhere")))?;
    }
    Ok(())
}

pub(crate) fn one(written: &mut Written, change: &Change) -> Option<()> {
    let blocks = &mut written.blocks;
    // Nearly always it's the last one.
    let place = |blocks: &[Numbered], number: u32| match blocks.last() {
        Some(last) if last.number == number => Some(blocks.len() - 1),
        _ => blocks.binary_search_by_key(&number, |its| its.number).ok(),
    };
    match change {
        Change::Cut { from } => blocks.truncate(place(blocks, *from)?),
        Change::Put { block } => {
            if blocks
                .last()
                .is_some_and(|last| last.number >= block.number)
            {
                return None;
            }
            blocks.push(block.clone());
        }
        Change::Replace { block } => {
            let at = place(blocks, block.number)?;
            blocks[at] = block.clone();
        }
        Change::Words {
            block,
            within,
            from,
            words,
            styles,
        } => {
            let at = place(blocks, *block)?;
            let InsideMut::Block(block) = inside_mut(&mut blocks[at].block, within)? else {
                return None;
            };
            leaf_mut(block)?
                .goes_on((0, 0), *from, words, styles)
                .then_some(())?;
        }
        Change::Styles {
            block,
            within,
            styles,
        } => {
            let at = place(blocks, *block)?;
            let InsideMut::Block(block) = inside_mut(&mut blocks[at].block, within)? else {
                return None;
            };
            leaf_mut(block)?.styles.clone_from(styles);
        }
        Change::Adds {
            block,
            within,
            keeps,
            adds,
        } => {
            let at = place(blocks, *block)?;
            let at = inside_mut(&mut blocks[at].block, within)?;
            let keeps = *keeps as usize;
            match (at, adds) {
                (
                    InsideMut::Blocks(blocks)
                    | InsideMut::Block(Block::Quote(blocks) | Block::Callout { blocks, .. }),
                    Adds::Blocks(new),
                ) => goes_on(blocks, keeps, new)?,
                (InsideMut::Block(Block::List { items, .. }), Adds::Items(new)) => {
                    goes_on(items, keeps, new)?;
                }
                (InsideMut::Block(Block::Table { rows, .. }), Adds::Rows(new)) => {
                    goes_on(rows, keeps, new)?;
                }
                _ => return None,
            }
        }
        Change::Long { block, within, of } => {
            let at = place(blocks, *block)?;
            match inside_mut(&mut blocks[at].block, within)? {
                InsideMut::Block(Block::Code { of: long, .. } | Block::Table { of: long, .. }) => {
                    *long = *of
                }
                _ => return None,
            }
        }
        Change::More { of } => written.of = *of,
    }
    Some(())
}

fn goes_on<T: Clone>(all: &mut Vec<T>, keeps: usize, new: &[T]) -> Option<()> {
    if keeps > all.len() {
        return None;
    }
    all.truncate(keeps);
    all.extend_from_slice(new);
    Some(())
}

/// Where the words of a text have changed, behind the first `bytes`, `letters` and `styles` of the old one, which have not.
pub(crate) struct Since {
    pub bytes: usize,
    pub letters: u32,
    pub styles: usize,
}

/// What makes the new words of the old ones: from which unit on, the words, and what lies over them. `new` are the words behind
/// `since`, and what lies over these. `None` when nothing has changed.
pub(crate) fn difference(
    old: &StyledText,
    since: &Since,
    new: &str,
    styles: &[Styled],
) -> Option<Differs> {
    let before = &old.text[since.bytes..];
    let over = &old.styles[since.styles..];
    let same = common(before, new);
    let words_differ = same < before.len() || same < new.len();
    if !words_differ && over == styles {
        return None;
    }
    let mut from = since.letters + units(&new[..same]);
    if !words_differ {
        return Some(Differs::Styles);
    }
    // Whatever lies over the words differently has to be named again, so nothing of it may end before this place.
    let first = over.iter().zip(styles).take_while(|(a, b)| a == b).count();
    for its in over[first..].iter().chain(&styles[first..]) {
        from = from.min(its.letters.end);
    }
    let from = from.max(since.letters);
    let at = byte_at_from(new, from - since.letters);
    // One that ends right where the unchanged part does would go with the new words, so it's named, too.
    let named = old.styles[..since.styles].iter().chain(styles);
    let named = named.filter(|its| its.letters.end >= from);
    Some(Differs::Words {
        from,
        words: new[at..].to_owned(),
        styles: named.cloned().collect(),
    })
}

pub(crate) enum Differs {
    Words {
        from: u32,
        words: String,
        styles: Vec<Styled>,
    },
    Styles,
}

/// How many bytes at the beginning are the same, up to the border of a sign.
fn common(a: &str, b: &str) -> usize {
    let mut same = a.bytes().zip(b.bytes()).take_while(|(a, b)| a == b).count();
    while !a.is_char_boundary(same) || !b.is_char_boundary(same) {
        same -= 1;
    }
    same
}

/// The byte at which this unit begins. What lies over words never begins or ends inside of a sign, and neither does a change.
fn byte_at_from(text: &str, unit: u32) -> usize {
    let mut units = 0;
    for (at, sign) in text.char_indices() {
        units += sign.len_utf16() as u32;
        if units > unit {
            return at;
        }
    }
    text.len()
}
