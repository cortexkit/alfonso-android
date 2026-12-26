//! The row of a call: its line, and the box below.

use occipital_lang::{MarkdownKind, Tree, TreeNode};

use crate::card::{Below, Form, Header, Holds, RowCard, RowEnd, Width};
use crate::facts::Call;
use crate::limits::{BELOW_LINES, SHORT};
use crate::opens::CanOpen;
use crate::parts::{Made, Maker, Members, Strange, header, most_lines, slot_box, slot_width};
use crate::seen;
use crate::template::Side;

/// How high the plain row of a call is.
pub(crate) fn plain_form(call: &Call) -> Form {
    Form::plain(call.plain_below)
}

impl Form {
    /// How high the plain row is that has so many lines below its first one.
    pub fn plain(lines_below: u8) -> Self {
        let below = match u32::from(lines_below).min(BELOW_LINES) {
            0 => Below::Nothing,
            lines => Below::Lines { count: lines as u8 },
        };
        Self { below }
    }
}

/// The card that the maker's tree says, and how high it is. `None` if something in it is strange, or if it doesn't say what was
/// done.
pub(crate) fn row(tree: &Tree, call: &Call, previews: bool) -> Option<(RowCard, Form)> {
    made(tree, call, previews).ok()
}

fn made(tree: &Tree, call: &Call, previews: bool) -> Made<(RowCard, Form)> {
    let (first, preview) = match tree.blocks.as_slice() {
        [first] => (first, None),
        [first, preview] => (first, Some(preview)),
        _ => return Err(Strange),
    };
    // The line can stand in a slot, so that its words can come from the record.
    let first = match component(first) {
        Some(("Slot", _, [inner])) => inner,
        _ => first,
    };
    let Some(("ToolHeader", members, end)) = component(first) else {
        return Err(Strange);
    };
    let Header {
        sign,
        title,
        detail,
        cut_middle,
        failed,
    } = header(members)?;
    if title.trim().is_empty() {
        return Err(Strange);
    }
    let end = match end {
        [] => None,
        [end] => row_end(end)?.filter(|_| call.can_say_how_it_stands()),
        _ => return Err(Strange),
    };
    // Looked at also when nobody wants to see it: a card that is wrong in one place isn't trusted in another.
    let empty = if call.is_over() {
        Holds::NotKept
    } else {
        Holds::Comes
    };
    let preview = preview.map(|node| below(node, empty)).transpose()?;
    // The plain row's own text below the line, such as the question that was asked, is never taken away for a maker's.
    let is_free = previews && call.plain_below == 0;
    let (form, below) = match preview.filter(|_| is_free) {
        Some((below, parts)) => (Form { below }, Some(parts)),
        None => (plain_form(call), None),
    };
    let card = RowCard {
        sign,
        title,
        detail,
        cut_middle,
        failed: failed || call.has_failed(),
        end,
        below,
    };
    Ok((card, form))
}

/// Puts a card into a row that has its height already. What stands below its line can be left out, because the line says by
/// itself what was done. `None` if the card doesn't fit.
pub(crate) fn fit(mut card: RowCard, its: Form, held: Form, call: &Call) -> Option<RowCard> {
    if its == held || card.below.is_none() {
        return Some(card);
    }
    card.below = None;
    let is_free = held.below == Below::Nothing || held == plain_form(call);
    is_free.then_some(card)
}

fn component(node: &TreeNode) -> Option<(&str, Members<'_>, &[TreeNode])> {
    match node {
        TreeNode::Component {
            name,
            props,
            children,
            ..
        } => Some((name.as_str(), Members(props), children)),
        _ => None,
    }
}

/// What the card says about how the call stands. `None` if it says nothing: its slot waits or is empty.
fn row_end(node: &TreeNode) -> Made<Option<RowEnd>> {
    let Some(("Slot", members, children)) = component(node) else {
        return Err(Strange);
    };
    let (_, _, waits) = slot_box(members)?;
    let width = slot_width(members)?.unwrap_or(Width::Share);
    let nothing = CanOpen::default();
    let mut maker = Maker::new(Side::Row, &nothing, None);
    maker.blocks(children, None)?;
    let parts = maker.parts;
    Ok((!waits && !parts.is_empty()).then_some(RowEnd { width, parts }))
}

/// The box below the line, with its height. The height comes from what the maker has written around the content, and never from
/// a content that can still come.
fn below(node: &TreeNode, empty: Holds) -> Made<(Below, Vec<crate::card::Part>)> {
    let nothing = CanOpen::default();
    let mut maker = Maker::new(Side::Row, &nothing, None);
    maker.empty = empty;
    if let Some(("Slot", members, children)) = component(node) {
        // The box itself is this slot.
        let (lines, code, _) = slot_box(members)?;
        slot_width(members)?;
        maker.blocks(children, None)?;
        let below = if code {
            Below::Code { lines }
        } else {
            Below::Lines { count: lines }
        };
        return Ok((below, maker.parts));
    }
    maker.block(node, None, Width::Whole)?;
    let lines = height(node)?.div_ceil(LINE_HEIGHT).clamp(1, BELOW_LINES);
    Ok((Below::Lines { count: lines as u8 }, maker.parts))
}

/// The height of an ordinary line, in the unit of the catalog's other sizes. Only what isn't text is compared with it: how
/// large the letters really are is known to Android alone, and it cuts at the box's edge.
const LINE_HEIGHT: u32 = 24;

/// About how high something is that isn't in a slot. It depends only on what the template says and on the call's arguments,
/// neither of which changes.
fn height(node: &TreeNode) -> Made<u32> {
    let Some((name, members, children)) = component(node) else {
        let TreeNode::Markdown {
            kind: MarkdownKind::Paragraph,
            ..
        } = node
        else {
            return Ok(LINE_HEIGHT);
        };
        return Ok(height_of_words(node));
    };
    Ok(match name {
        "Slot" => {
            let (lines, code, _) = slot_box(members)?;
            u32::from(lines) * LINE_HEIGHT + if code { 20 } else { 0 }
        }
        "ToolText" | "TextContent" => {
            let most = if members.word("width")? == Some("natural") {
                1
            } else {
                most_lines(members)?.into()
            };
            let text = members.text("text")?.unwrap_or_default();
            lines_of(&text, most) * LINE_HEIGHT
        }
        "Styled" => height_of_words(node),
        // A small line, a large one, and another small one.
        "Stat" => {
            let caption = members.get("caption").is_some();
            LINE_HEIGHT * if caption { 3 } else { 2 }
        }
        "Card" => {
            let gap = match members.word("gap")? {
                Some("none") => 0,
                Some("xs") => 2,
                Some("s") => 4,
                Some("l") => 16,
                _ => 8,
            };
            let mut heights = Vec::new();
            for child in children {
                heights.push(height(child)?);
            }
            let is_row = members.word("direction")? == Some("row") && !members.is("wrap")?;
            let content = if is_row {
                heights.into_iter().max().unwrap_or(0)
            } else {
                let gaps = heights.len().saturating_sub(1) as u32 * gap;
                heights.into_iter().sum::<u32>() + gaps
            };
            let is_card = members.word("appearance")? != Some("clear");
            content + if is_card { 24 } else { 0 }
        }
        _ => LINE_HEIGHT,
    })
}

fn height_of_words(node: &TreeNode) -> u32 {
    let mut words = String::new();
    letters(node, &mut words);
    lines_of(&words, BELOW_LINES) * LINE_HEIGHT
}

/// All letters of a paragraph.
fn letters(node: &TreeNode, out: &mut String) {
    match node {
        TreeNode::Text(text) => out.push_str(text.as_str()),
        TreeNode::Markdown { kind, children } => {
            match kind {
                MarkdownKind::Code(code) => out.push_str(code.as_str()),
                MarkdownKind::SoftBreak => out.push(' '),
                MarkdownKind::HardBreak => out.push('\n'),
                _ => {}
            }
            children.iter().for_each(|child| letters(child, out));
        }
        TreeNode::Component {
            props, children, ..
        } => {
            for name in ["text", "code", "id"] {
                out.push_str(Members(props).word(name).ok().flatten().unwrap_or_default());
            }
            children.iter().for_each(|child| letters(child, out));
        }
        _ => {}
    }
}

/// How many lines a text gets. Nobody measures it here. If each of its lines fits even on a narrow phone, it gets as many as it
/// has. Any other text may go on in the next line, so it gets all that it may have.
fn lines_of(text: &str, most: u32) -> u32 {
    let most = most.clamp(1, BELOW_LINES);
    let text = text.trim_end();
    let is_short = |line: &str| seen::columns(line) <= SHORT;
    if text.split('\n').all(is_short) {
        let lines = text.split('\n').count();
        u32::try_from(lines).unwrap_or(most).clamp(1, most)
    } else {
        most
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_gets_the_lines_that_it_can_need() {
        for (text, most, lines) in [
            ("", 3, 1),
            ("ls", 3, 1),
            ("ls\n", 3, 1),
            ("one\ntwo", 3, 2),
            ("one\ntwo", 1, 1),
            ("1\n2\n3\n4\n5", 24, 3),
            ("cargo test --workspace --locked", 2, 2),
            ("cargo test --workspace --locked", 24, 3),
            ("設定を読み込んでいます", 3, 1),
            ("設定を読み込んでいますしばらく", 3, 3),
        ] {
            assert_eq!(lines_of(text, most), lines, "{text:?} {most}");
        }
    }
}
