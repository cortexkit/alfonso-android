//! What the crate promises.

mod hostile;
mod kinds;
mod measuring;
mod reading;
mod recorded;

use std::cell::Cell;
use std::rc::Rc;

use alfonso_diagram::{Break, Contour, Drawing, Face, Item, Widths, Words, draw};

/// Widths that somebody has made up: thin letters are thin and wide ones are wide. They never change, so a drawing with them
/// is the same everywhere.
#[derive(Clone, Default)]
struct MadeUp {
    asked: Rc<Cell<usize>>,
}

fn wide(sign: char, face: Face) -> f32 {
    let part = match sign {
        _ if face.is_code => 0.6,
        'i' | 'j' | 'l' | 't' | 'f' | 'r' | ' ' | '.' | ',' | ':' | '\'' => 0.3,
        'm' | 'w' | 'M' | 'W' => 0.85,
        'A'..='Z' => 0.65,
        '\u{2E80}'.. => 1.0,
        _ => 0.55,
    };
    let bold = if face.weight >= 600 { 1.05 } else { 1.0 };
    part * bold * face.size
}

fn width(text: &str, face: Face) -> f32 {
    text.chars().map(|sign| wide(sign, face)).sum()
}

impl Words for MadeUp {
    fn measure(&self, text: &str, face: Face) -> Option<Widths> {
        self.asked.set(self.asked.get() + 1);
        let behind_a_space = text.match_indices(' ').map(|(at, _)| at + 1);
        let places = behind_a_space.filter(|at| !text[*at..].starts_with(' ') && *at < text.len());
        let place = |at: usize| Break {
            at,
            width: width(&text[..at], face),
            seen: width(text[..at].trim_end(), face),
        };
        let breaks = places.chain([text.len()]).map(place).collect();
        Some(Widths {
            ascent: face.size * 0.93,
            descent: face.size * 0.24,
            breaks,
        })
    }
}

fn drawn(source: &str) -> Drawing {
    draw(source, 346.0, false, MadeUp::default())
        .unwrap_or_else(|| panic!("this isn't drawn:\n{source}"))
}

/// The words of a drawing, line by line.
fn texts(drawing: &Drawing) -> Vec<String> {
    let text = |item: &Item| match item {
        Item::Text(text) => Some(
            text.pieces
                .iter()
                .map(|piece| piece.text.as_str())
                .collect(),
        ),
        Item::Shape(_) => None,
    };
    drawing.items.iter().filter_map(text).collect()
}

/// What must hold for every drawing, whatever was in its source.
fn is_whole(drawing: &Drawing) {
    let real = |number: f32| assert!(number.is_finite() && number.abs() < 100_000.0, "{number}");
    drawing.size.into_iter().for_each(real);
    assert!(
        drawing
            .size
            .iter()
            .all(|side| *side > 0.0 && *side <= 4_096.0)
    );
    assert!(!drawing.items.is_empty());
    for item in &drawing.items {
        match item {
            Item::Shape(shape) => {
                assert!(shape.fill.is_some() || shape.stroke.is_some());
                assert!(shape.stroke.is_none_or(|stroke| stroke.width > 0.0));
                assert!(!shape.contours.is_empty());
                for Contour { points, .. } in &shape.contours {
                    assert!(!points.is_empty());
                    points.iter().flatten().copied().for_each(real);
                }
            }
            Item::Text(text) => {
                text.at.into_iter().for_each(real);
                assert!(text.scale > 0.0 && text.scale <= 1.0 && !text.pieces.is_empty());
                assert!(
                    text.pieces
                        .iter()
                        .all(|piece| !piece.text.is_empty() && !piece.text.contains('\n'))
                );
                // The words don't leave the drawing. A hair may be missing, because Rune writes two digits behind the point.
                let last = text.pieces.last().expect("a piece");
                let right = text.at[0] + (last.x + width(&last.text, last.face)) * text.scale;
                assert!(
                    text.at[0] >= -0.5 && right <= drawing.size[0] + 2.0,
                    "{last:?} from {} to {right} of {}",
                    text.at[0],
                    drawing.size[0]
                );
            }
        }
    }
}
