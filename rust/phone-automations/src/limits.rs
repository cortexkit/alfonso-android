//! How much of anything is taken from outside, and how long this crate waits. A computer that sends more is broken, and the
//! phone has little memory.
//!
//! What is over a limit is never dropped without a word: a row is counted as one that can't be shown, and a text is cut where
//! the reader sees it.

use phone_merge::Millis;

/// A whole answer in bytes. 300 automations are 130 KB.
pub(crate) const ANSWER: usize = 8 * 1024 * 1024;
/// The automations or templates in one answer, and the removed ones that are held of one computer.
pub(crate) const ROWS: usize = 10_000;
/// An id in bytes.
pub(crate) const ID: usize = 1_024;
/// A name in characters.
pub(crate) const NAME: usize = 200;
/// What something does, in characters.
pub(crate) const TEXT: usize = 2_000;
/// What the author says about a version, in characters.
pub(crate) const PROSE: usize = 20_000;
/// A manifest in characters, as it's laid out for reading.
pub(crate) const MANIFEST: usize = 200_000;
/// The error of a run in characters. The computer cuts it at 200 bytes.
pub(crate) const ERROR: usize = 200;
/// The texts in the parameters of one copy that a search looks through, in characters.
pub(crate) const PARAMS: usize = 4_000;
/// Those of them that stand on the card.
pub(crate) const WORDS_ON_CARD: usize = 200;
/// The pieces of a name.
pub(crate) const PARTS: usize = 32;
/// The runs, installs, parameters, keys or makers of one thing. The contract has 50 for the runs.
pub(crate) const FEW: usize = 200;
/// The words of a search.
pub(crate) const SEARCH_WORDS: usize = 16;
/// The text of a search in characters.
pub(crate) const SEARCH: usize = 200;

/// How many removed ones are asked for at once.
pub(crate) const REMOVED_PAGE: usize = 50;
/// How many runs are asked for. The computer takes 1 to 50.
pub(crate) const RUNS: usize = 20;
/// The newest copies on the page of a template.
pub(crate) const NEWEST: usize = 3;

pub(crate) const SECOND: Millis = 1_000;
pub(crate) const MINUTE: Millis = 60 * SECOND;
/// Between two readings of a list that no watch keeps up to date.
pub(crate) const READ_EVERY: Millis = 30 * SECOND;
/// Between two readings of a list that is too long for the watch.
pub(crate) const HINT_EVERY: Millis = 10 * SECOND;
/// Between two readings of the templates.
pub(crate) const TEMPLATES_EVERY: Millis = MINUTE;
/// Between two readings of one automation.
pub(crate) const DETAILS_EVERY: Millis = 3 * SECOND;
/// How long after a change a watch has to show it. The computer puts together what happens within three seconds.
pub(crate) const SHOWS_WITHIN: Millis = 5 * SECOND;
/// How long after an answer a frame can still arrive that the computer sent before it. Mostly it's milliseconds; after so
/// long without anything the link is checked.
pub(crate) const SENT_BEFORE: Millis = 10 * SECOND;
/// A watch that stood so long was a good one, and what went wrong before it is forgotten.
pub(crate) const LASTED: Millis = MINUTE;
/// The longest pause before a watch is opened again.
pub(crate) const LONGEST_REST: Millis = MINUTE;
