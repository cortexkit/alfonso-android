//! Every span that the crate waits, in milliseconds, and how much of a version is shown.

use phone_merge::Millis;

const SECOND: Millis = 1_000;
const MINUTE: Millis = 60 * SECOND;

/// What was typed is written so long after the first letter that isn't written yet.
pub(crate) const WRITE_AFTER: Millis = 500;

/// A write that has failed is tried again after this.
pub(crate) const WRITE_AGAIN: Millis = 5 * SECOND;

/// A set that hasn't been taken after this isn't "sending" any more, but waits for its computer.
pub(crate) const SENDING: Millis = 3 * SECOND;

/// The pause before a set goes once more, or a reading that has failed. It doubles each time, up to [`LONGEST_PAUSE`].
pub(crate) const FIRST_PAUSE: Millis = 5 * SECOND;

/// See [`FIRST_PAUSE`].
pub(crate) const LONGEST_PAUSE: Millis = 5 * MINUTE;

/// How often the computer is asked for changes while the page is shown.
pub(crate) const WATCH: Millis = 15 * SECOND;

/// "No notes on this document yet" is believed for so long. A first set makes a new review, and if the Fonso or another
/// device has begun one meanwhile, there would be two.
pub(crate) const NONE_YET: Millis = 15 * SECOND;

/// An answer that nobody brings counts as lost after this. The client library ends every call long before.
pub(crate) const ANSWER: Millis = 5 * MINUTE;

/// So many pages of a list are read for a review before the check gives up.
pub(crate) const PAGES: u32 = 100;

/// The pause after so many tries that have failed.
pub(crate) fn pause(tries: u32) -> Millis {
    let doubled = FIRST_PAUSE << tries.saturating_sub(1).min(10);
    doubled.min(LONGEST_PAUSE)
}

/// A version with more lines isn't shown line by line, and not compared.
pub(crate) const LINES: usize = 20_000;

/// So many unchanged lines stay on each side of a change.
pub(crate) const AROUND_A_CHANGE: usize = 3;

/// A screen gets at most so many rows of a version at a time,
pub(crate) const WINDOW_ROWS: usize = 200;

/// and at most so many bytes of text.
pub(crate) const WINDOW_BYTES: usize = 64 * 1024;

/// A longer line is cut, as in every text that the app shows.
pub(crate) const LINE: usize = 2_000;

/// A longer version isn't loaded. The app doesn't open longer texts either.
pub(crate) const VERSION_BYTES: u64 = 8 * 1024 * 1024;
