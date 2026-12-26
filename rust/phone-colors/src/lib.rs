//! What the parts of a line of code are: a keyword, a text, a number, a remark.
//!
//! The rules of the 80 languages come from Rune, the library with which the apps on the computers color their code. It knows 73
//! [`Kind`]s, and the screens draw sixteen colors, so each kind is one of the sixteen [`Ink`](phone_words::Ink)s, by the same table as
//! on the computers: a line looks the same everywhere. Which color an ink has belongs to the design, one for light and one for dark.
//!
//! It keeps four promises:
//!
//! 1. **The text is never touched.** A line that can't be read has no parts, and is drawn as it is.
//! 2. **Nothing is read that nobody asked for:** no line behind the last one that was wanted, and none twice.
//! 3. **It doesn't matter in which pieces the lines come.** The kinds are the same as if they had come at once.
//! 4. **Memory and work are limited:** a line over [`LONGEST_LINE`] has no parts, and neither has anything behind the
//!    first [`MOST_TEXT`] bytes.
//!
//! Everything here is plain work without a thread. It takes a few milliseconds for some thousand lines on a computer and
//! more on a cheap phone, so whoever calls it does that beside the main thread.
//!
//! ```
//! use phone_colors::{Code, Language};
//!
//! let mut code = Code::new(Language::of_word("js").expect("a language"));
//! code.add("let a = 1; /* it goes");
//! code.add("on */ a");
//! let lines = code.parts(0..2);
//! assert_eq!((lines[0][0].units.clone(), lines[0][0].kind.name()), (0..4, "keyword.declaration"));
//! assert_eq!((lines[1][0].units.clone(), lines[1][0].kind.name()), (0..6, "comment"));
//!
//! // A piece of code as a screen draws it: few parts, over the whole text.
//! let inks = phone_colors::inks(Language::of_word("js").expect("a language"), "// one\n  // two\n1");
//! assert_eq!(inks.len(), 2);
//! assert_eq!(inks[0].letters, 0..15);
//! ```

mod code;
mod inks;
mod language;

pub use code::{Code, Kind, LONGEST_LINE, MOST_TEXT, Part};
pub use inks::{MOST_PARTS, inks};
pub use language::Language;
