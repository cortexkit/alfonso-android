//! Every recorded card with each of its parts made strange. A template can't be written that way, because the check refuses it.
//! But the check belongs to a library that can learn new parts before this crate does.

use std::sync::Arc;

use occipital_lang::{DiagnosticCode, DisplayText, Tree, TreeNode, TreeValue};

use crate::card::Page;
use crate::events::CallName;
use crate::facts::{Call, PageCall, Seen};
use crate::opens::CanOpen;
use crate::template::{Design, Document, Side};
use crate::{page, row};

#[allow(dead_code)]
#[path = "../tests/behaviour/support.rs"]
mod support;

/// What is done to a part.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Change {
    Unknown,
    Broken,
    TooLong,
    Empty,
    Bare,
    OtherValues,
    Childless,
}

const LONG: usize = 30_000;

/// Changes the part with this number, counted from the top. Parts that stand in a member count, too.
fn change(nodes: &mut [TreeNode], left: &mut usize, how: Change) -> bool {
    for node in nodes {
        if *left == 0 {
            *left = usize::MAX;
            changed(node, how);
            return true;
        }
        *left -= 1;
        let is_done = match node {
            TreeNode::Component {
                props, children, ..
            } => {
                let mut held: Vec<&mut TreeNode> = Vec::new();
                for (_, value) in props.iter_mut() {
                    match value {
                        TreeValue::Node(node) => held.push(node),
                        TreeValue::List(list) => {
                            held.extend(list.iter_mut().filter_map(|value| match value {
                                TreeValue::Node(node) => Some(&mut **node),
                                _ => None,
                            }));
                        }
                        _ => {}
                    }
                }
                let mut held = held.into_iter();
                held.any(|node| change(std::slice::from_mut(node), left, how))
                    || change(children, left, how)
            }
            TreeNode::Markdown { children, .. } => change(children, left, how),
            _ => false,
        };
        if is_done {
            return true;
        }
    }
    false
}

fn changed(node: &mut TreeNode, how: Change) {
    let long = || DisplayText::new(&"long \u{202E}".repeat(LONG / 6));
    match (how, node) {
        (Change::Unknown, node) => {
            *node = TreeNode::Component {
                name: DisplayText::new("FromTomorrow"),
                props: Vec::new(),
                children: Vec::new(),
                streaming: None,
            };
        }
        (Change::Broken, node) => *node = TreeNode::ErrorMarker(DiagnosticCode::Fuel),
        (Change::TooLong, TreeNode::Text(text)) => *text = long(),
        (Change::Empty, TreeNode::Text(text)) => *text = DisplayText::new(""),
        (Change::Bare, TreeNode::Component { props, .. }) => props.clear(),
        (
            Change::Childless,
            TreeNode::Component { children, .. } | TreeNode::Markdown { children, .. },
        ) => children.clear(),
        (_, TreeNode::Component { props, .. }) => {
            for (_, value) in props {
                strange_value(value, how, &long);
            }
        }
        _ => {}
    }
}

fn strange_value(value: &mut TreeValue, how: Change, long: &dyn Fn() -> DisplayText) {
    match value {
        TreeValue::List(list) if how == Change::Empty => list.clear(),
        TreeValue::List(list) => {
            for value in list {
                strange_value(value, how, long);
            }
        }
        TreeValue::Record(members) => {
            for (_, value) in members {
                strange_value(value, how, long);
            }
        }
        TreeValue::String(text) => match how {
            Change::TooLong => *text = long(),
            Change::Empty => *text = DisplayText::new(""),
            _ => *value = TreeValue::Boolean(true),
        },
        TreeValue::Number(_) | TreeValue::Boolean(_) if how == Change::OtherValues => {
            *value = TreeValue::Record(Vec::new());
        }
        _ => {}
    }
}

/// The trees of all recorded calls: which call, whether it's a row, what the call is, and the tree.
fn trees() -> Vec<(String, Side, PageCall, Tree)> {
    let mut trees = Vec::new();
    for set in [
        support::aft(),
        support::providers(),
        support::magic_context(),
    ] {
        for (key, pin, call) in &set.calls {
            let Some(pin) = pin else { continue };
            let view = serde_json::to_vec(&set.views[pin]).unwrap();
            let view: alfonso_chat::tool_display::View = serde_json::from_slice(&view).unwrap();
            let reads = set.reads.get(key).map(|(name, value)| {
                let value = Arc::new(value.clone());
                (name.clone(), crate::facts::Answer::Ready(value))
            });
            let page = PageCall {
                name: CallName::from(key.as_str()),
                pin: Some(pin.as_str().into()),
                call: Arc::new(call.clone()),
                output: Some("one\ntwo".into()),
                detail: set.details.get(key).cloned().map(Arc::new),
                live: None,
                media: vec![support::picture("p1")],
                reads: reads.into_iter().collect(),
                title: None,
                zone: "UTC".into(),
                can_open: Arc::new(CanOpen::default()),
                words: None,
                rest: crate::facts::Rest::Nothing,
                tool: None,
            };
            for (side, digest) in [(Side::Row, &view.row), (Side::Page, &view.page)] {
                let Some(digest) = digest else { continue };
                let Some(body) = set.templates.get(digest) else {
                    continue;
                };
                let body: serde_json::Value = serde_json::from_slice(body).unwrap();
                let bytes = serde_json::to_vec(&body["result"]["template"]).unwrap();
                let document = Document::read(&bytes, digest).unwrap();
                let design = Design::new(&view, false, side, &document).unwrap();
                let seen = match side {
                    Side::Row => Seen::of_row(call, None),
                    Side::Page => Seen::of_page(&page, &design.needs.reads, 0),
                };
                let tree = design.tree(seen.unwrap()).unwrap();
                trees.push((key.clone(), side, page.clone(), tree));
            }
        }
    }
    trees
}

/// What the screen gets for this tree, if it isn't the plain one.
fn made(tree: &Tree, side: Side, page: &PageCall) -> Option<String> {
    let call: &Call = &page.call;
    match side {
        Side::Row => {
            let (card, form) = row::row(tree, call, true)?;
            assert!(!card.title.trim().is_empty());
            assert!(card.title.chars().count() <= 220 * 8);
            Some(format!("{card:?} {form:?}"))
        }
        Side::Page => match page::page(tree, page, None) {
            Page::Plain => None,
            other => Some(format!("{other:?}")),
        },
    }
}

#[test]
fn a_card_with_a_strange_part_is_the_plain_one_and_never_a_crash() {
    let (mut unknown, mut others) = (0, 0);
    for (key, side, page, tree) in trees() {
        assert!(made(&tree, side, &page).is_some(), "{key} {side:?}");
        for nth in 0.. {
            let with = |how: Change| {
                let mut tree = tree.clone();
                change(&mut tree.blocks, &mut { nth }, how).then_some(tree)
            };
            let Some(strange) = with(Change::Unknown) else {
                break;
            };
            assert_eq!(made(&strange, side, &page), None, "{key} {side:?} {nth}");
            let broken = with(Change::Broken).unwrap();
            assert_eq!(made(&broken, side, &page), None, "{key} {side:?} {nth}");
            unknown += 1;
            for how in [
                Change::TooLong,
                Change::Empty,
                Change::Bare,
                Change::OtherValues,
                Change::Childless,
            ] {
                let strange = with(how).unwrap();
                let Some(shown) = made(&strange, side, &page) else {
                    continue;
                };
                // Whatever is shown, nothing in it's hidden, and a row stays small.
                assert!(!shown.contains(r"\u{202e}"), "{key} {side:?} {nth} {how:?}");
                if side == Side::Row {
                    assert!(shown.len() < 40_000, "{key} {nth} {how:?} {}", shown.len());
                }
                others += 1;
            }
        }
    }
    assert!(unknown > 300 && others > 300, "{unknown} {others}");
}
