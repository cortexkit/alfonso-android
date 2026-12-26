//! Every span of time in this crate. "Rule" and "guard" mean the same as in `phone-join`.

use phone_join::Millis;

pub(crate) const SECOND: Millis = 1_000;
const MINUTE: Millis = 60 * SECOND;

/// **Rule, given by the service.** The proof is good for five minutes. Half a minute of it is left for the way there and for the one
/// repeat.
pub(crate) const PROOF: Millis = 5 * MINUTE - 30 * SECOND;

/// **Rule, given by the service.** The token of the sign-in is good for a quarter of an hour.
pub(crate) const TOKEN: Millis = 14 * MINUTE;

/// **Rule.** A request whose answer was lost goes out once more after this time.
pub(crate) const AGAIN: Millis = 2 * SECOND;

/// **Guard.** A call without an end counts as lost. The driver gives it up after 30 seconds.
pub(crate) const CALL: Millis = 60 * SECOND;
