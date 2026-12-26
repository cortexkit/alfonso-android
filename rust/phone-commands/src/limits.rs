//! Every span of time in this crate.
//!
//! - **A rule for the person** decides how the app feels. It may be changed for that.
//! - **A guard** only ends the wait for something that never comes. In a world that works it's never reached.

use crate::events::Millis;

pub(crate) const SECOND: Millis = 1_000;
pub(crate) const MINUTE: Millis = 60 * SECOND;

/// **Rule.** A preview is asked for when no value has changed for so long.
pub(crate) const QUIET: Millis = 400;

/// **Rule.** A run with an older preview than this reads it once more first. The chat may have gone on meanwhile, and the facts with it.
pub(crate) const FRESH: Millis = MINUTE;

/// **Rule.** A run that needs an approval on its computer says so when it has had no answer for so long. An answer that comes at once
/// would make the words flicker.
pub(crate) const APPROVAL_SHOWS: Millis = 2 * SECOND;

/// **Rule.** The end of a run that nobody was there to see is kept for so long.
pub(crate) const END_IS_KEPT: Millis = 10 * MINUTE;

/// **Guard.** A reading counts as lost after this time.
pub(crate) const READING: Millis = 30 * SECOND;

/// **Guard.** What became of a run from before the start is known after this time, or nobody finds out.
pub(crate) const LOOKING: Millis = 330 * SECOND;
