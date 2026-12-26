//! Every span of time in this crate, but for the wait of new buttons, which is the cards' own.
//!
//! - **A rule for the person** decides how the sheet feels.
//! - **A guard** only ends the wait for something that never answers.

use phone_approval::Millis;

pub(crate) const SECOND: Millis = 1_000;

/// **Rule.** Nothing is open for longer than this after it has first come, whatever any clock says.
pub(crate) const LONGEST: Millis = 300 * SECOND;

/// **Rule.** So long after its end the computer's last word about a request, and about the answer to it, is still waited for.
pub(crate) const LAST_WORD: Millis = 10 * SECOND;

/// **Rule.** What the person has closed stays closed for so long after it has first come. The phone's own idea of the end isn't
/// taken: with a wrong clock it would be too early, and the sheet would come once more.
pub(crate) const CLOSED: Millis = LONGEST + LAST_WORD;

/// **Rule.** An answer that may be lost is sent again after this time.
pub(crate) const AGAIN: Millis = 3 * SECOND;

/// **Rule.** An answer that is out for so long gets a button that leads out of the sheet. Before that, the button would only flash.
pub(crate) const SLOW: Millis = 3 * SECOND;

/// **Rule.** After so long, an open watch has sent what is open there, if it doesn't say so itself.
pub(crate) const SETTLED: Millis = 2 * SECOND;

/// **Rule.** A tapped alert waits so long for a watch before the computer is asked about it.
pub(crate) const NO_WATCH: Millis = 10 * SECOND;

/// **Rule.** The watch waits no longer than this for the approval key: requests can be declined without one.
pub(crate) const KEY: Millis = 20 * SECOND;

/// **Guard.** An answer or a question without an end counts as lost.
pub(crate) const NO_END: Millis = 10 * SECOND;
