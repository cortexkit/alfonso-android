//! Draws the diagrams of a reply, as far as that goes without a screen: from a source in Mermaid's language to a flat
//! [`Drawing`] of shapes and texts with places and colors.
//!
//! Rune reads the source and lays it out, the same way as on the iPhone and on the computers. It says the result as an SVG,
//! which [`read`] turns into the list. The widths of all words come from whoever draws them later
//! ([`Words`]), because no typeface comes with this library.
//!
//! **A diagram is drawn exactly or not at all.** Everything that isn't understood, takes too long or is too much ends as
//! `None`, and then the reply shows the source as code. No panic leaves [`draw`].
//!
//! ```
//! use alfonso_diagram::{Break, Face, Item, Widths, Words, draw};
//!
//! /// Every letter has the same width, and a line may break behind each space.
//! struct Even;
//!
//! impl Words for Even {
//!     fn measure(&self, text: &str, face: Face) -> Option<Widths> {
//!         let place = |at: usize| {
//!             let width = |text: &str| text.chars().count() as f32 * face.size / 2.0;
//!             Break { at, width: width(&text[..at]), seen: width(text[..at].trim_end()) }
//!         };
//!         let spaces = text.match_indices(' ').map(|(at, _)| at + 1).filter(|at| *at < text.len());
//!         let breaks = spaces.chain([text.len()]).map(place).collect();
//!         Some(Widths { ascent: face.size, descent: face.size / 4.0, breaks })
//!     }
//! }
//!
//! let drawing = draw("flowchart LR\n A[Boat] --> B[Harbour]", 346.0, false, Even).expect("a drawing");
//! let texts = drawing.items.iter().filter_map(|item| match item {
//!     Item::Text(text) => Some(text.pieces[0].text.as_str()),
//!     Item::Shape(_) => None,
//! });
//! assert_eq!(texts.collect::<Vec<_>>(), ["Boat", "Harbour"]);
//! assert!(draw("a poem and no diagram", 346.0, false, Even).is_none());
//! ```

mod bytes;
mod layout;
mod list;
mod svg;
mod words;

pub use layout::{LONGEST_SOURCE, MOST_SHAPES, MOST_TEXTS, WIDTHS, draw, read};
pub use list::{Color, Contour, Drawing, Ends, Item, Piece, Shape, Stroke, Text};
pub use words::{Break, Face, MOST_MEASURED, MOST_MEASURED_BYTES, Widths, Words};
