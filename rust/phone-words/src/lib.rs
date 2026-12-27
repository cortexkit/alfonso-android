//! What a text in Markdown says: finished blocks for a screen, also while the text is still being written.
//!
//! A Fonso writes its words in Markdown, with a few tags for what Markdown has no form for. A person never sees a sign that belongs to
//! the writing, never misses a word because something couldn't be drawn, and nothing that they are reading moves. Chat Views' libraries read
//! the text, as in the other apps; here it gets the form that a screen draws, with everything over the words that has a meaning.
//! There's no connection, clock, thread or sentence here.
//!
//! ```
//! use phone_words::{Alone, Block, Change, Growing, Tags, Written, apply, plain};
//!
//! let mut reply = Growing::new(Tags::Ours);
//! let mut screen = Written::default();
//! for piece in ["The **te", "sts** are ", "[he", "re](https://example.org/t"] {
//!     apply(&mut screen, &reply.push(piece.as_bytes(), &Alone)).unwrap();
//! }
//! // Nothing is seen of a link before it's whole.
//! assert_eq!(plain(screen.blocks.iter().map(|its| &its.block)), "The tests are ");
//!
//! // The stored reply takes its place, and only what is different is told.
//! let whole = "The **tests** are [here](https://example.org/tests).";
//! apply(&mut screen, &reply.is_stored(whole, &Alone)).unwrap();
//! assert_eq!(screen, *Growing::stored(whole, Tags::Ours, &Alone).written());
//! ```
//!
//! # What a caller has to know
//!
//! - **[`Growing`]** is one text of one row. [`push`](Growing::push) takes its next piece, cut anywhere, and
//!   [`is_stored`](Growing::is_stored) its end, also when the Fonso was stopped. Each gives the [`Change`]s for the screen, and
//!   [`apply`] is what they mean.
//! - **A number belongs to one block.** The screen can keep the height that it has measured for it.
//! - **What is held back.** Of an unfinished tag, link or piece of code among words nothing is seen. The first line of a table waits at its
//!   first upright line, and a row until its line has ended. When no letter has come for a second, say [`rests`](Growing::rests), if
//!   [`holds`](Growing::holds) says that something waits. When the text is final, everything shows.
//! - **A card** ([`Block::Callout`]) is the one tag that shows before its end. When it turns out not to be allowed, its words stay.
//! - **Who somebody is** is asked through [`Around`]. When the answer has changed, [`again`](Growing::again) says what is different.
//! - **Colors of code** come after the code: a piece that has ended is among [`Growing::codes`], whoever knows its colors says
//!   [`colored`](Growing::colored), and from then on [`Around::inks`] has to give them, too, so that nothing that is made anew loses them.
//! - **Too long:** at most [`BLOCKS`] blocks of a text, [`LINES`] lines of a piece of code and [`ROWS`] rows of a table are given out,
//!   with how many there are. [`whole`] gives such a block with everything in it, and [`whole_reply`] all blocks.
//! - **Widths of columns** aren't guessed here. They follow from the cells as they are drawn.
//! - **A few words that are no reply,** such as a step on a board, have only marks among the words: [`among_words`].
//! - A document has the same form ([`document`]), but no tags, names or limits.
//!
//! # The way through the crate
//!
//! `block` has the finished form and `change` the steps, `make` turns Chat Views' blocks into it, and `tags` asks Chat Views' library about each
//! tag. `reply` keeps a text while it grows; `step` finds what one more piece has changed in the last block, and `differs` compares two
//! blocks when nobody knows where to look. `line` reads a few words, `target` says where a link leads, `plain` gives words without a form, `signs` knows letters
//! that can't be seen, and `limits` has the numbers.

mod block;
mod change;
mod differs;
mod limits;
mod line;
mod make;
mod plain;
mod reply;
pub mod signs;
mod step;
mod tags;
mod target;

pub use block::{
    Align, Block, Code, Ink, ListItem, Named, Numbered, OBJECT, Style, Styled, StyledText,
    TableRow, Tone, Undrawn, Written,
};
pub use change::{Adds, Astray, Change, apply};
pub use limits::{BLOCKS, LINES, ROWS};
pub use line::among_words;
pub use make::{Alone, Around};
pub use plain::{Aloud, OneLine, Place, aloud, marked, one_line, plain, table, whole};
pub use reply::{Growing, document, whole_reply};
pub use tags::Tags;
pub use target::{ADDRESS, Link, Misled, Target, is_id, links};
