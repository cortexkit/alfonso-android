//! The meaning of a Fonso's board.
//!
//! A Fonso is an AI partner on a person's computer. It keeps a board: the threads it works on, called lanes, with their
//! items, and what each item waits for. This crate turns a board, as the computer sends it, into finished rows. The person
//! looks at them for two seconds and has to know whether something waits for them, whether something is late, and what is
//! going on. So a wrong mark is worse than none, and nothing ever looks finished that may not be.
//!
//! It has no connection, clock, thread or file, and no sentences either: what comes out are codes, moments, numbers and
//! the Fonso's own words: [`OwnWords`], and [`StyledText`] where it may have written links. Its caller works like this:
//!
//! 1. Give the bytes of `board.state` to [`read_board`], once, and keep the [`Board`]. The answer can also be that the
//!    kept one is still right.
//! 2. Ask it for its [`page`](Board::page) with the time of day, the phone's names, and the questions that the person has put
//!    off.
//! 3. Do that again at [`Page::changes_at`], when a name has changed, when a question was put off or taken back, and when the
//!    phone's clock was set. That is cheap.
//!
//! Between two boards the computer only says which version is there now. [`read_versions`] reads that.
//!
//! When the board was read, whether the last reading has failed, and whether there ever was one, only the caller knows.
//!
//! ```
//! use phone_board::{Bead, Reading, read_board};
//!
//! let answer = br#"{"version":"v1","laneBlocks":[{"id":"l","title":"Release","updated_at_ms":1000,"items":[
//!     {"id":"a","text":"Run the checks","state":"done"},
//!     {"id":"b","text":"Write the notes","state":"active","eta_ms":5000}]}]}"#;
//! let Reading::Board(board) = read_board(answer)? else {
//!     panic!("a whole board");
//! };
//! let page = board.page(5_000, |_| None, |_| None);
//! assert_eq!(page.lanes[0].finished, 1);
//! assert_eq!(page.lanes[0].items[1].bead, Bead::Active);
//! // Its time is over a millisecond later.
//! assert_eq!(page.changes_at, Some(5_001));
//! assert_eq!(board.page(5_001, |_| None, |_| None).lanes[0].items[1].bead, Bead::Overdue);
//! # Ok::<(), phone_board::Unexpected>(())
//! ```
//!
//! # The rules in short
//!
//! - **Lanes that wait for the person come first,** then those with something overdue, then the others. In each group the
//!   one that changed last leads.
//! - **A lane rests** when each of its open items waits for something that comes in more than a day by its own word. A
//!   time that somebody has guessed isn't enough, and a lane that waits for the person never rests.
//! - **A question that the person has put off needs nothing from them now.** An item that waits for it is one like all others
//!   that wait, and its line says that the question is put off.
//! - **A wait that has ended is said to have ended** until the Fonso clears it, and no longer needs the person.
//! - **An id is never a name.**
//! - **What can't be read is counted.** Rows are private texts, and their `Debug` shows them, so they don't belong in a
//!   log. [`Unexpected`] does.

mod json;
mod page;
mod read;
mod rows;
mod versions;
mod wait;

pub use json::Unexpected;
pub use read::{Board, Reading, read_board};
pub use rows::{
    Bead, ChainEnd, ChainTarget, Item, Lane, LaterLane, Meta, OwnWords, Page, Parked, Running,
    Target, WhichFonso, WorkKind,
};
pub use versions::{Told, read_versions};
pub use wait::{WaitedFor, waited_for};

/// The types of the crate below that the rows are made of.
pub use phone_merge::{FonsoId, Millis, QuestionId};
pub use phone_words::StyledText;
