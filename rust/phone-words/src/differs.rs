//! What is different between two states of one block, when nobody knows where to look.

use crate::block::Block;
use crate::change::{Adds, Change, Differs, Since, difference, leaf};
use crate::step::same_ones;

/// The changes that make `new` of the block with this number.
pub(crate) fn differs(number: u32, old: &Block, new: Block) -> Vec<Change> {
    let mut out = Vec::new();
    if !walk(number, &mut Vec::new(), old, &new, &mut out) {
        let block = crate::Numbered { number, block: new };
        return vec![Change::Replace { block }];
    }
    out
}

/// Says no when it's another block altogether.
fn walk(
    block: u32,
    within: &mut Vec<u32>,
    old: &Block,
    new: &Block,
    out: &mut Vec<Change>,
) -> bool {
    if old == new {
        return true;
    }
    match (old, new) {
        (Block::Paragraph(_), Block::Paragraph(_)) => {}
        (Block::Heading { level: a, .. }, Block::Heading { level: b, .. }) if a == b => {}
        (
            Block::Code {
                language: a,
                of: before,
                ..
            },
            Block::Code {
                language: b, of, ..
            },
        ) if a == b => {
            if before != of {
                out.push(Change::Long {
                    block,
                    within: within.clone(),
                    of: *of,
                });
            }
        }
        (
            Block::List {
                start: a,
                items: old,
            },
            Block::List {
                start: b,
                items: new,
            },
        ) if a == b => {
            let mut keeps = same_ones(old, new);
            while let (Some(a), Some(b)) = (old.get(keeps), new.get(keeps))
                && a.task == b.task
            {
                within.push(keeps as u32);
                blocks(block, within, &a.blocks, &b.blocks, out);
                within.pop();
                keeps += 1;
            }
            if keeps < old.len() || keeps < new.len() {
                out.push(Change::Adds {
                    block,
                    within: within.clone(),
                    keeps: keeps as u32,
                    adds: Adds::Items(new[keeps..].to_vec()),
                });
            }
            return true;
        }
        (Block::Quote(old), Block::Quote(new)) => {
            blocks(block, within, old, new, out);
            return true;
        }
        (
            Block::Callout {
                tone: a,
                title: b,
                blocks: old,
            },
            Block::Callout {
                tone,
                title,
                blocks: new,
            },
        ) if a == tone && b == title => {
            blocks(block, within, old, new, out);
            return true;
        }
        (
            Block::Table {
                columns: a,
                head: b,
                rows: old,
                of: before,
            },
            Block::Table {
                columns,
                head,
                rows: new,
                of,
            },
        ) if a == columns && b == head => {
            let keeps = same_ones(old, new);
            if keeps < old.len() || keeps < new.len() {
                out.push(Change::Adds {
                    block,
                    within: within.clone(),
                    keeps: keeps as u32,
                    adds: Adds::Rows(new[keeps..].to_vec()),
                });
            }
            if before != of {
                out.push(Change::Long {
                    block,
                    within: within.clone(),
                    of: *of,
                });
            }
            return true;
        }
        _ => return false,
    }
    let (Some(old), Some(new)) = (leaf(old), leaf(new)) else {
        return false;
    };
    let since = Since {
        bytes: 0,
        letters: 0,
        styles: 0,
    };
    match difference(old, &since, &new.text, &new.styles) {
        None => {}
        Some(Differs::Words {
            from,
            words,
            styles,
        }) => out.push(Change::Words {
            block,
            within: within.clone(),
            from,
            words,
            styles,
        }),
        Some(Differs::Styles) => out.push(Change::Styles {
            block,
            within: within.clone(),
            styles: new.styles.clone(),
        }),
    }
    true
}

fn blocks(block: u32, within: &mut Vec<u32>, old: &[Block], new: &[Block], out: &mut Vec<Change>) {
    let mut keeps = same_ones(old, new);
    while let (Some(a), Some(b)) = (old.get(keeps), new.get(keeps)) {
        within.push(keeps as u32);
        let is_same_one = walk(block, within, a, b, out);
        within.pop();
        if !is_same_one {
            break;
        }
        keeps += 1;
    }
    if keeps < old.len() || keeps < new.len() {
        out.push(Change::Adds {
            block,
            within: within.clone(),
            keeps: keeps as u32,
            adds: Adds::Blocks(new[keeps..].to_vec()),
        });
    }
}
