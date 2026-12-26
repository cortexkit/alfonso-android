//! From a source to a drawing.

use std::ops::RangeInclusive;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use rune_mermaid::{DiagramStyle, try_render_svg_bare_with};

use crate::words::{Asked, Words};
use crate::{Drawing, svg};

/// The longest source, in bytes. The iPhone has the same limit.
pub const LONGEST_SOURCE: usize = 16 * 1024;

/// How wide a diagram may be asked for.
pub const WIDTHS: RangeInclusive<f32> = 160.0..=2_048.0;

/// So many nodes, arrows and frames together. Rune's own default, and the iPhone's.
const MOST_ITEMS: usize = 400;

/// A diagram with more shapes isn't drawn. Each dash of a dashed line is one, so an ordinary sequence with a few people has
/// several hundred.
pub const MOST_SHAPES: usize = 4_000;

/// A diagram with more lines of text isn't drawn.
pub const MOST_TEXTS: usize = 400;

/// Lays a diagram out for so much room, and gives what is to be drawn. One that doesn't fit is made smaller, but only as far
/// as its words can be read. So it can be wider than what was asked for.
///
/// `None` if it can't be drawn exactly, or when [`Words::go_on`] says no. It can take a second or two, so nobody calls it on a
/// thread that draws.
pub fn draw(
    source: &str,
    width: f32,
    is_dark: bool,
    words: impl Words + 'static,
) -> Option<Drawing> {
    if source.is_empty() || source.len() > LONGEST_SOURCE || !WIDTHS.contains(&width) {
        return None;
    }
    let asked = Rc::new(Asked::new(words));
    let mut style = DiagramStyle::neutral(is_dark).max_items(MOST_ITEMS);
    style.max_width = width;
    // Rune catches its own mistakes, and keeps nothing between two calls.
    let svg = try_render_svg_bare_with(source, &style, asked.clone()).ok()?;
    read_with(&svg, &asked)
}

/// Reads an SVG that Rune has written, as [`draw`] does it. For tests, and for drawings that were recorded elsewhere.
pub fn read(svg: &str, words: impl Words) -> Option<Drawing> {
    read_with(svg, &Asked::new(words))
}

fn read_with(svg: &str, asked: &Asked<impl Words>) -> Option<Drawing> {
    // Nothing is shared with a drawing that ends in the middle.
    let drawing = catch_unwind(AssertUnwindSafe(|| svg::read(svg, asked))).ok()??;
    // A width that nobody could say is none, so what was drawn with it is wrong.
    (!asked.is_missing()).then_some(drawing)
}
