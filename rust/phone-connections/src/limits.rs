//! How much of anything is taken from outside. A computer that sends more is broken, and the phone has little memory.
//!
//! What is over a limit is never dropped without a word: it's counted as something that can't be read, or, for a text, cut
//! where the reader sees it.

/// A whole answer in bytes.
pub(crate) const ANSWER: usize = 8 * 1024 * 1024;
/// The rows of any list in one answer.
pub(crate) const ROWS: usize = 10_000;
/// An id, a revision or a value that is only compared and sent back, in bytes.
pub(crate) const ID: usize = 4_096;
/// A name in characters.
pub(crate) const NAME: usize = 200;
/// What a server says about its own tool, in characters.
pub(crate) const DESCRIPTION: usize = 2_000;
/// What the person types into the draft of a rule, in characters. A mail address has 320 at most.
pub(crate) const TYPED: usize = 1_000;
/// The tools of one approval. The computer has the same number.
pub(crate) const BATCH: usize = 1_024;
/// The uses on the page of a connection.
pub(crate) const RECENT: usize = 5;
/// The uses that one page of the history asks for.
pub(crate) const PAGE: usize = 50;
