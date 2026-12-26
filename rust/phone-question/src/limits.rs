//! Every span that the crate waits, in milliseconds.

use phone_merge::Millis;

/// What is half written is kept this long after the last change.
pub(crate) const SAVE_AFTER: Millis = 500;

/// Somebody who types without a pause never lets [`SAVE_AFTER`] pass. So the first unsaved change waits no longer than
/// this.
pub(crate) const SAVE_AT_LATEST: Millis = 5_000;

/// The second tap counts only this long after the first. Two quick taps are one that slipped, and not a yes.
pub(crate) const SECOND_TAP: Millis = 500;

/// How long the answer to a reading may take.
pub(crate) const READING: Millis = 10_000;

/// A reading that failed at a computer that is there is tried again after this pause.
pub(crate) const READ_AGAIN: Millis = 5_000;

/// After so many of these pauses in a row, each next one is twice as long. What isn't there after half a minute mostly takes
/// longer, and a page can stay open for an hour.
const QUICK_READINGS: u32 = 6;

/// No pause is longer than this. Together with a [`READING`] that nobody answers it's a minute, and so long at most somebody
/// waits who wants to know what became of their answer.
const LONGEST_PAUSE: Millis = 50_000;

/// The pause after so many readings in a row that brought nothing.
pub(crate) fn pause(readings: u32) -> Millis {
    let doubled = readings.saturating_sub(QUICK_READINGS).min(10);
    (READ_AGAIN << doubled).min(LONGEST_PAUSE)
}

/// An open question that no list has is read again and again with this pause, because nobody would tell of a change. It's
/// also the pause before a tap in doubt is looked up: the change may still be on its way through the computer.
pub(crate) const UNWATCHED: Millis = 30_000;

/// How long a tap waits for a move of the Fonso before the page says so. Most moves are over by then.
pub(crate) const MOVES_IN_SILENCE: Millis = 3_000;

/// After a yes to a proposal, the computer needs a while to carry it out. The question is read again after these pauses, and the
/// last one is used from then on.
pub(crate) const UNTIL_IT_IS_DONE: [Millis; 4] = [5_000, 10_000, 20_000, 50_000];

/// A tap ends by itself long before this, also when it brings photos and waits for a move. It only keeps the page from waiting for ever if the caller loses an end.
pub(crate) const TAP: Millis = 20 * 60_000;

/// An answer waits so long for the notes that have to go before it.
pub(crate) const NOTES: Millis = 30_000;

/// The longest answers, in Unicode scalars, which is what the service counts.
pub(crate) const TEXT: usize = 200;
pub(crate) const LONG_TEXT: usize = 2_000;
/// The longest answer of one's own beside a choice.
pub(crate) const OWN: usize = 200;
/// The longest note of a question that is kept for later.
pub(crate) const NOTE: usize = 200;
