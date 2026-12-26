//! How much of anything is taken from outside. A computer that sends more is broken, and the phone has little memory.
//!
//! What is over a limit is never dropped without a word: a row is counted as one that can't be read, and a text is cut where
//! the reader sees it.

/// A whole answer in bytes.
pub(crate) const ANSWER: usize = 8 * 1024 * 1024;
/// The rows of one computer.
pub(crate) const ROWS: usize = 5_000;
/// Something that is only compared and sent back, in bytes.
pub(crate) const ID: usize = 1_024;
/// A name, a label or a mail address in characters. The contract has 80 for names and 254 bytes for addresses.
pub(crate) const NAME: usize = 254;
/// The permissions on one row.
pub(crate) const PERMISSIONS: usize = 1_000;
/// The versions of one key. There's one for each computer at the most.
pub(crate) const VERSIONS: usize = 256;
/// A page of a provider, in bytes.
pub(crate) const LINK: usize = 2_048;
/// The plans of all providers in one answer.
pub(crate) const PRICES: usize = 2_000;
/// Readings of one computer that wait for their answer.
pub(crate) const OPEN_ASKS: usize = 16;
/// The words of a search.
pub(crate) const WORDS: usize = 16;
/// The text of a search in characters.
pub(crate) const SEARCH: usize = 200;

/// **Rule.** For so long after a list nothing is said about its age.
pub(crate) const FRESH: i64 = 5 * 60 * 1_000;
