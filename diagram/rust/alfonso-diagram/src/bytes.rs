//! The drawing as Kotlin reads it, in one array, because each single thing that crosses to Java costs as much as a hundred of
//! them. `Bytes.kt` in `diagram/` reads it. Both sides are built together, so there's no number for its version.
//!
//! Numbers of four bytes begin with the lowest one. A text is its length in bytes and then UTF-8.
//!
//! ```text
//! drawing  width f32, height f32, how many items u32, items
//! item     0 u8, shape | 1 u8, text
//! shape    fill u32, color of the line u32, its width f32, ends u8, corners u8, how many contours u32, contours
//! contour  closed u8, how many points u32, points of two f32
//! text     x f32, y f32, scale f32, color u32, goes on u8, how many pieces u32, pieces
//! piece    x f32, size f32, weight u32, slanted u8, code u8, the words
//! ```
//!
//! A shape that isn't filled has the color 0, and one without a line the width 0.

use crate::{Contour, Drawing, Item, Piece, Shape, Text};

impl Drawing {
    /// The drawing in the form that crosses to Kotlin.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Out(Vec::with_capacity(1024));
        for length in self.size {
            out.real(length);
        }
        out.count(self.items.len());
        for item in &self.items {
            match item {
                Item::Shape(shape) => {
                    out.0.push(0);
                    out.shape(shape);
                }
                Item::Text(text) => {
                    out.0.push(1);
                    out.text(text);
                }
            }
        }
        out.0
    }
}

struct Out(Vec<u8>);

impl Out {
    fn number(&mut self, number: u32) {
        self.0.extend(number.to_le_bytes());
    }

    fn real(&mut self, number: f32) {
        self.0.extend(number.to_le_bytes());
    }

    /// Everything here is counted far below this limit.
    fn count(&mut self, count: usize) {
        self.number(u32::try_from(count).unwrap_or(u32::MAX));
    }

    fn shape(&mut self, shape: &Shape) {
        self.number(shape.fill.map_or(0, |color| color.0));
        self.number(shape.stroke.map_or(0, |stroke| stroke.color.0));
        self.real(shape.stroke.map_or(0.0, |stroke| stroke.width));
        self.0
            .push(shape.stroke.map_or(0, |stroke| stroke.ends as u8));
        self.0
            .push(shape.stroke.map_or(0, |stroke| stroke.corners as u8));
        self.count(shape.contours.len());
        for Contour { points, is_closed } in &shape.contours {
            self.0.push(u8::from(*is_closed));
            self.count(points.len());
            for [x, y] in points {
                self.real(*x);
                self.real(*y);
            }
        }
    }

    fn text(&mut self, text: &Text) {
        for place in text.at {
            self.real(place);
        }
        self.real(text.scale);
        self.number(text.color.0);
        self.0.push(u8::from(text.goes_on));
        self.count(text.pieces.len());
        for Piece { text, face, x } in &text.pieces {
            self.real(*x);
            self.real(face.size);
            self.number(face.weight.into());
            self.0.push(u8::from(face.is_slanted));
            self.0.push(u8::from(face.is_code));
            self.count(text.len());
            self.0.extend(text.as_bytes());
        }
    }
}
