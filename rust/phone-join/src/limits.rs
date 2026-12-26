//! Every span of time in this crate.
//!
//! There are two kinds, and they mustn't be mixed up:
//!
//! - **A rule for the person** decides how the app feels or what the services allow. It may be changed for that.
//! - **A guard** only ends the wait for something that never answers. In a world that works it's never reached. Making it
//!   shorter doesn't make anything faster. It only breaks what is slow.

use crate::events::Millis;

pub(crate) const SECOND: Millis = 1_000;
pub(crate) const MINUTE: Millis = 60 * SECOND;

/// **Rule.** After a mail was sent, another one can be asked for after this time. A mail needs a moment to arrive, and the
/// service sends only five to one address in a quarter of an hour.
pub(crate) const NEXT_MAIL: Millis = MINUTE;

/// **Rule.** The service counts its limits for so long. It counts as the wait when the service doesn't say one.
pub(crate) const LIMIT: Millis = 15 * MINUTE;

/// **Rule.** A code whose answer was lost is checked once more after this time, without asking the person.
pub(crate) const CHECK_AGAIN: Millis = 2 * SECOND;

/// **Rule.** The waits before the second and the third try to join.
pub(crate) const JOIN_AGAIN: [Millis; 2] = [SECOND, 3 * SECOND];

/// **Rule.** No try to join begins by itself later than this after the first. Then the person decides.
pub(crate) const JOIN_TRIES: Millis = 10 * SECOND;

/// **Rule, given by the service.** The context of a sign-in lives for so long after it. Without it the account may refuse
/// this phone, so a sign-in with a context isn't used for longer.
pub(crate) const CONTEXT_LIFE: Millis = 5 * MINUTE;

/// **Rule, given by the service.** The token lives a quarter of an hour. A minute of it is left for the way there.
pub(crate) const TOKEN_LIFE: Millis = 14 * MINUTE;

/// **Rule.** So long a pairing waits for the first list of the account's devices, which may still be on its way when the
/// phone has just joined.
pub(crate) const FIRST_LIST: Millis = 10 * SECOND;

/// **Rule.** So long the page says that it connects to the computer that was just paired. Then it goes on, and the result
/// of the proof is told later.
pub(crate) const FIRST_SESSION: Millis = 20 * SECOND;

/// **Rule.** With a larger difference than this between the phone's clock and the service's, the clock is the likely
/// reason when a new code counts as expired.
pub(crate) const CLOCK_IS_WRONG: Millis = 2 * MINUTE;

/// **Rule.** After this time a start doesn't mention any more that a sign-in or a pairing wasn't finished, or that the person had
/// stopped waiting for the approval.
pub(crate) const UNFINISHED: Millis = 10 * MINUTE;

/// The life of a sign-in when the service doesn't say it. It's what the service gives today.
pub(crate) const SIGN_IN_LIFE: Millis = 10 * MINUTE;

/// **Guard.** A sign-in doesn't stay open longer than this, whatever the service says.
pub(crate) const LONGEST_SIGN_IN: Millis = 60 * MINUTE;

/// **Guard.** A request to the account service without an answer counts as failed.
pub(crate) const REQUEST: Millis = 30 * SECOND;

/// **Guard.** A call of the library that joins, asks again or withdraws counts as failed. One call can be several
/// requests, each with a limit of its own.
pub(crate) const LIBRARY: Millis = 60 * SECOND;

/// **Guard.** The library may not be asked again faster than this, whatever wait it gives.
pub(crate) const LEAST_WAIT: Millis = SECOND;

/// **Guard.** The longest wait that is taken from an answer.
pub(crate) const LONGEST_WAIT: Millis = 24 * 60 * MINUTE;

/// **Guard.** Reading a code needs no connection.
pub(crate) const LOOKING: Millis = 10 * SECOND;

/// **Guard.** The library tries at most four addresses of a code, each for 12 seconds with its handshake, and beside them the relay,
/// which has 30.
pub(crate) const CONNECTING: Millis = 120 * SECOND;

/// **Guard.** The library itself goes on without a proof after 15 seconds.
pub(crate) const GETTING_READY: Millis = 20 * SECOND;

/// **Guard.** The library itself waits 130 seconds for the computer.
pub(crate) const WORDS: Millis = 140 * SECOND;

/// **Guard.** After the person's yes only a file has to be written.
pub(crate) const SAVING: Millis = 30 * SECOND;

/// **Guard.** The library itself gives up comparing a code after 120 seconds, the longest that a computer keeps it open.
pub(crate) const COMPARING: Millis = 140 * SECOND;

/// **Guard.** To ask a computer what has become of a pairing, the library tries each of its addresses once, 12 seconds at most for each,
/// and then the relay.
pub(crate) const LOOKING_AGAIN: Millis = 150 * SECOND;

/// **Rule, given by the protocol.** An offer that nobody has accepted ends 120 seconds after the yes on the computer that makes it.
pub(crate) const OFFER: Millis = 120 * SECOND;

/// **Guard.** After the yes to an offer the library has 10 seconds to say it, 120 for the pairings, and waits 30 for the last word.
pub(crate) const OFFER_RUNS: Millis = 180 * SECOND;
