//! The record of the app: what has happened in the last 30 minutes in which it ran, in words that a person understands without the
//! code. It lies in the cache folder of the phone, and nobody sends it anywhere: the person can look at it and share it as a file.
//!
//! ```text
//! 2026-12-25
//! 09:14:02 run 7: computer 2: it doesn't answer at any address
//! 09:14:09 run 7: computer 2: there is a session
//! ```
//!
//! # What can't get in
//!
//! **A name, an address, a key or a word of anybody's.** A [`Line`] has no place for a text. It's made of sentences that stand in the
//! code of this app, of numbers, and of [codes](Line::code), which pass only in the form and with the words of a code. A computer is
//! its number: [`Computer`] holds a hash of its key, and even that one doesn't get into the record.
//!
//! # Who waits for whom
//!
//! [`Recorder::write`] puts the line into memory and returns. A thread of its own ([`Recorder::with_a_thread`]) writes everything that has
//! gathered after [`GATHERS`] at the latest. When the lines come faster than the storage takes them, the oldest go, because they
//! would be the first to go from the files, too. [`Recorder::flush`], [`Recorder::shown`], [`Recorder::bytes`] and [`Recorder::clear`] wait
//! for the storage, so they are for a thread that may wait.
//!
//! # The files
//!
//! In a folder of its own: pieces of at most [`PIECE_LINES`] lines, `000001.txt`, `000002.txt` and so on, and `computers`. A piece is only ever
//! appended to, and the oldest one goes as a whole. So nothing is ever written anew, and an end of the app costs the end of one line at
//! most. That line is left out when it's read.

mod files;
mod line;
mod recorder;
mod shown;

pub use line::{Computer, Line};
pub use recorder::{GATHERS, Moment, Now, Recorder, Zone};
pub use shown::{Shown, file_name};

/// The record reaches so far back, in milliseconds of the time in which the app ran.
pub const AGE: i64 = 30 * 60 * 1_000;
/// It has no more lines than this.
pub const LINES: usize = 4_000;
/// And no more bytes.
pub const BYTES: u64 = 1_000_000;
/// One file has no more lines than this, and no more than its share of the bytes.
pub const PIECE_LINES: usize = LINES / 8;
