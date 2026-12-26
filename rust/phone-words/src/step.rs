//! One step of the last block of a text that grows. Only what is at its end is made, however long the block is.

use occipital_blocks as library;

use crate::block::{Block, StyledText, Written, units};
use crate::change::{
    Adds, Change, Differs, Inside, Since, difference, inside, leaf, leaf_inside, one,
};
use crate::limits::ROWS;
use crate::make::{Anchor, Level, Make, Piece, align};
use crate::tags::{CARD, Tag, Tags};

pub(crate) struct Step<'a, 'm> {
    pub make: Make<'m>,
    /// The last block of `written` is the one that goes on, and this is its number.
    pub written: &'a mut Written,
    pub number: u32,
    pub letters: &'a mut u32,
    /// The way to the end as it was before.
    pub spine: &'a [Level],
    pub anchor: Anchor,
    pub out: &'a mut Vec<Change>,
}

impl Step<'_, '_> {
    fn at(&self, within: &[u32]) -> Option<Inside<'_>> {
        inside_of(self.written, within)
    }

    /// The blocks that stand at this place.
    fn blocks_at(&self, within: &[u32]) -> &[Block] {
        match self.at(within) {
            Some(
                Inside::Blocks(blocks)
                | Inside::Block(Block::Quote(blocks) | Block::Callout { blocks, .. }),
            ) => blocks,
            _ => &[],
        }
    }

    fn does(&mut self, change: Change) {
        one(self.written, &change);
        self.out.push(change);
    }

    /// Takes a block to what the library has of it now. Says no when it's another one now, and has to be made anew. `depth` is how
    /// many containers it stands in.
    pub fn block(
        &mut self,
        from: &library::Block,
        within: &mut Vec<u32>,
        depth: usize,
        is_open: bool,
    ) -> bool {
        use library::Kind;
        let Some(Inside::Block(mine)) = self.at(within) else {
            return false;
        };
        match (&from.kind, mine) {
            (Kind::Paragraph(text), Block::Paragraph(_)) => self.text(text, within, is_open, true),
            (Kind::Heading(level, text), Block::Heading { level: mine, .. }) if level == mine => {
                self.text(text, within, is_open, false)
            }
            (
                Kind::Code { language, text },
                Block::Code {
                    language: mine, of, ..
                },
            ) if language == mine => {
                let of = *of;
                self.code(from, text, within, of, is_open)
            }
            (Kind::List { start, items }, Block::List { start: mine, .. }) if start == mine => {
                self.items(items, within, depth, is_open)
            }
            (Kind::Quote(blocks), Block::Quote(_)) => {
                self.blocks(blocks, within, depth, is_open);
                !self.blocks_at(within).is_empty()
            }
            (
                Kind::Table {
                    columns,
                    head,
                    rows,
                },
                Block::Table {
                    columns: mine,
                    head: names,
                    ..
                },
            ) => {
                let is_same = columns.iter().map(align).eq(mine.iter().copied());
                let names = names.clone();
                is_same && self.table(from, head, rows, &names, within, is_open)
            }
            (Kind::Rule, Block::Rule) => true,
            (
                Kind::Component {
                    name, open, blocks, ..
                },
                Block::Callout { tone, title, .. },
            ) if name == CARD && self.make.tags == Tags::Ours => {
                let mine = (*tone, title.as_ref().map(|title| title.text.clone()));
                let source = self.make.source;
                let card = if *open {
                    self.make.checked.open_card(source, from.source.start)
                } else {
                    self.make.checked.tag(source, &from.source)
                };
                let is_same = match card {
                    Tag::Callout {
                        tone,
                        title,
                        about: None,
                    } => (tone, title) == mine,
                    _ => false,
                };
                if is_same {
                    self.blocks(blocks, within, depth, is_open);
                }
                is_same
            }
            _ => {
                // It's there as a whole, or it's another one.
                let new = self.make.block(from, is_open);
                match (&new[..], self.at(within)) {
                    ([(_, new)], Some(Inside::Block(mine))) => new == mine,
                    _ => false,
                }
            }
        }
    }

    fn text(
        &mut self,
        from: &library::Text,
        within: &[u32],
        is_open: bool,
        is_paragraph: bool,
    ) -> bool {
        // Only the way to a text at the top is remembered. One inside of a list or a quote is made whole each time.
        let since = match within.is_empty() {
            true => self.anchor,
            false => Anchor::default(),
        };
        let piece = self.make.text(from, is_open, is_paragraph, since);
        if since.bytes == 0 && piece.text.is_empty() {
            return false;
        }
        self.words(within, since, piece);
        true
    }

    fn code(
        &mut self,
        block: &library::Block,
        from: &library::Text,
        within: &[u32],
        had: Option<u32>,
        is_open: bool,
    ) -> bool {
        let since = match within.is_empty() {
            true => self.anchor,
            false => Anchor::default(),
        };
        let piece = self.make.code(from, since);
        let of = piece.of;
        let Some(Inside::Block(Block::Code { text, .. })) = self.at(within) else {
            return false;
        };
        if !text.styles.is_empty() && text.text[since.bytes..] != piece.text {
            // It had ended and goes on all the same, so its colors are those of another text.
            return false;
        }
        self.words(within, since, piece);
        if of != had {
            self.does(Change::Long {
                block: self.number,
                within: within.to_vec(),
                of,
            });
        }
        let Some(Inside::Block(Block::Code { language, text, .. })) =
            inside_of(self.written, within)
        else {
            return false;
        };
        let begins = block.source.start;
        let styles = self.make.inks(language, &text.text, begins, is_open);
        if text.styles != styles {
            self.does(Change::Styles {
                block: self.number,
                within: within.to_vec(),
                styles,
            });
        }
        true
    }

    fn words(&mut self, within: &[u32], since: Anchor, piece: Piece) {
        if within.is_empty() {
            self.anchor = piece.next;
        }
        let Some(Inside::Block(mine)) = self.at(within) else {
            return;
        };
        let Some(old) = leaf(mine) else { return };
        let before = Since {
            bytes: since.bytes,
            letters: since.units,
            styles: since.styles,
        };
        // Of code only the words are looked at here. What lies over it hasn't come from the source.
        let is_code = matches!(mine, Block::Code { .. });
        let styles = match is_code {
            true => &old.styles[..],
            false => &piece.styles[..],
        };
        let Some(differs) = difference(old, &before, &piece.text, styles) else {
            return;
        };
        let gone = units(&old.text[since.bytes..]);
        let change = match differs {
            Differs::Words {
                from,
                words,
                styles,
            } => Change::Words {
                block: self.number,
                within: within.to_vec(),
                from,
                words,
                styles,
            },
            Differs::Styles => Change::Styles {
                block: self.number,
                within: within.to_vec(),
                styles: [&old.styles[..since.styles], styles].concat(),
            },
        };
        *self.letters = *self.letters - gone + units(&piece.text);
        let block = self.written.blocks.last_mut();
        if let Change::Words {
            from,
            words,
            styles,
            ..
        } = &change
            && let Some(mine) = block.and_then(|its| leaf_inside(&mut its.block, within))
        {
            // It does what `one` does, but looks for the place only behind the settled part, so a long text costs no more.
            mine.goes_on((since.bytes, since.units), *from, words, styles);
            self.out.push(change);
        } else {
            self.does(change);
        }
    }

    fn items(
        &mut self,
        items: &[library::Item],
        within: &mut Vec<u32>,
        depth: usize,
        is_open: bool,
    ) -> bool {
        let had = match self.at(within) {
            Some(Inside::Block(Block::List { items, .. })) => items.len(),
            _ => return false,
        };
        let old = self.spine.get(depth).copied().filter(|old| {
            let last = old.count.checked_sub(1).and_then(|last| items.get(last));
            had == old.count && last.is_some_and(|last| last.source.start == old.begins)
        });
        let mut first = 0;
        if let Some(old) = old {
            first = old.count - 1;
            let item = &items[first];
            let is_last = is_open && old.count == items.len();
            if is_last {
                self.make.spine.push(Level {
                    count: items.len(),
                    ..old
                });
            }
            let waits = is_last && self.make.may_become_a_box(item);
            let is_same = match self.at(within) {
                Some(Inside::Block(Block::List { items, .. })) => items[first].task == item.task,
                _ => false,
            };
            if is_same && !waits {
                within.push(first as u32);
                self.blocks(&item.blocks, within, depth + 1, is_last);
                within.pop();
                first += 1;
            } else {
                self.make.spine.truncate(depth);
            }
        }
        let new = self.make.items(items, first, is_open);
        let Some(Inside::Block(Block::List { items: mine, .. })) = self.at(within) else {
            return false;
        };
        let same = same_ones(&mine[first..], &new);
        if same < new.len() || first + same < mine.len() {
            let gone = mine[first + same..].iter().flat_map(|its| &its.blocks);
            let gone: u32 = gone.map(Block::letters).sum();
            let adds = new[same..].to_vec();
            let came = adds.iter().flat_map(|its| &its.blocks);
            *self.letters = *self.letters - gone + came.map(Block::letters).sum::<u32>();
            self.does(Change::Adds {
                block: self.number,
                within: within.clone(),
                keeps: (first + same) as u32,
                adds: Adds::Items(adds),
            });
        }
        true
    }

    /// The blocks inside of a quote, a card or an item.
    fn blocks(
        &mut self,
        blocks: &[library::Block],
        within: &mut Vec<u32>,
        depth: usize,
        is_open: bool,
    ) {
        let had = self.blocks_at(within).len();
        let old = self.spine.get(depth).copied().filter(|old| {
            let last = old.count.checked_sub(1).and_then(|last| blocks.get(last));
            old.before <= had && last.is_some_and(|last| last.source.start == old.begins)
        });
        let (mut first, mut keeps) = (0, 0);
        if let Some(old) = old {
            (first, keeps) = (old.count - 1, old.before);
            let is_last = is_open && old.count == blocks.len();
            if is_last {
                self.make.spine.push(Level {
                    count: blocks.len(),
                    ..old
                });
            }
            let is_done = had == keeps + 1 && {
                within.push(keeps as u32);
                let is_done = self.block(&blocks[first], within, depth + 1, is_last);
                within.pop();
                is_done
            };
            if is_done {
                (first, keeps) = (first + 1, keeps + 1);
            } else {
                self.make.spine.truncate(depth);
            }
        }
        let mut new: Vec<Block> = Vec::new();
        for (nth, block) in blocks.iter().enumerate().skip(first) {
            let is_last = is_open && nth + 1 == blocks.len();
            if is_last {
                self.make.spine.push(Level {
                    count: blocks.len(),
                    begins: block.source.start,
                    before: keeps + new.len(),
                });
            }
            let its = self.make.block(block, is_last).into_iter();
            new.extend(its.map(|(_, block)| block));
        }
        let mine = &self.blocks_at(within)[keeps..];
        let same = same_ones(mine, &new);
        if same < new.len() || same < mine.len() {
            let gone: u32 = mine[same..].iter().map(Block::letters).sum();
            let adds = new.split_off(same);
            let came: u32 = adds.iter().map(Block::letters).sum();
            *self.letters = *self.letters - gone + came;
            self.does(Change::Adds {
                block: self.number,
                within: within.clone(),
                keeps: (keeps + same) as u32,
                adds: Adds::Blocks(adds),
            });
        }
    }

    fn table(
        &mut self,
        table: &library::Block,
        head: &[library::Text],
        rows: &[Vec<library::Text>],
        names: &[StyledText],
        within: &[u32],
        is_open: bool,
    ) -> bool {
        if self.make.cells(head) != names {
            return false;
        }
        let count = self.make.rows(table, rows, is_open);
        let of = self.make.long(count, ROWS);
        let (had, long) = match self.at(within) {
            Some(Inside::Block(Block::Table { rows, of, .. })) => (rows.len(), *of),
            _ => return false,
        };
        let first = had.saturating_sub(1).min(count);
        let new = self.make.some_rows(rows, first, count);
        let Some(Inside::Block(Block::Table { rows: mine, .. })) = self.at(within) else {
            return false;
        };
        let same = same_ones(&mine[first..], &new);
        if same < new.len() || first + same < mine.len() {
            let letters = |rows: &[crate::TableRow]| -> u32 {
                let cells = rows.iter().flat_map(|row| &row.cells);
                cells.map(|cell| units(&cell.text)).sum()
            };
            let gone = letters(&mine[first + same..]);
            let adds = new[same..].to_vec();
            *self.letters = *self.letters - gone + letters(&adds);
            self.does(Change::Adds {
                block: self.number,
                within: within.to_vec(),
                keeps: (first + same) as u32,
                adds: Adds::Rows(adds),
            });
        }
        if of != long {
            self.does(Change::Long {
                block: self.number,
                within: within.to_vec(),
                of,
            });
        }
        true
    }
}

fn inside_of<'a>(written: &'a Written, within: &[u32]) -> Option<Inside<'a>> {
    inside(&written.blocks.last()?.block, within)
}

/// How many at the beginning are the same.
pub(crate) fn same_ones<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    a.iter().zip(b).take_while(|(a, b)| a == b).count()
}
