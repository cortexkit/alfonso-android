//! Every span of time in this crate.
//!
//! - **A rule for the person** decides how the page feels, or keeps a finger from doing what nobody meant.
//! - **A guard** only ends the wait for something that never answers. In a world that works it's never reached.

use crate::events::Millis;

pub(crate) const SECOND: Millis = 1_000;

/// **Rule.** Nothing can be tapped for so long after it has appeared. Otherwise a card that changes under a finger is
/// answered by somebody who hasn't read it.
pub(crate) const NEW: Millis = 700;

/// **Rule.** Two readings of the lists begin at least so far apart, except after an answer and when the person asks.
pub(crate) const BETWEEN: Millis = 10 * SECOND;

/// **Rule.** So long after a card's own time the lists are read for what became of it. The service needs a moment.
pub(crate) const AFTER_ITS_TIME: Millis = SECOND;

/// **Guard.** A reading without an end counts as failed. The library's own limit is 60 seconds for each of the two lists.
pub(crate) const READING: Millis = 120 * SECOND;

/// **Guard.** A renewal of the account's token without an end counts as failed.
pub(crate) const RENEWING: Millis = 120 * SECOND;

/// **Guard.** An answer that was signed and has no end after this time may have counted, and nobody knows. The library sends
/// for 30 seconds at most, and reads a list for 60 afterwards.
pub(crate) const SENDING: Millis = 120 * SECOND;
