//! Every span of time in this crate, but for the wait of new buttons, which is the approvals' own.
//!
//! - **A rule** decides what the phone does or keeps.
//! - **A guard** only ends the wait for something that never answers.

use phone_approval::Millis;

pub(crate) const SECOND: Millis = 1_000;
pub(crate) const MINUTE: Millis = 60 * SECOND;

/// **Rule.** A request can be answered for so long after the vault has made it. Its statement says the same.
pub(crate) const LASTS: Millis = 10 * MINUTE;

/// **Rule.** For so long after the end of its statement a request is still sent again: the vault keeps its answer that long.
pub(crate) const AFTERWARDS: Millis = 10 * MINUTE;

/// **Rule.** Android's check for the signature closes after this time. The vault refuses a request whose time is two minutes
/// from its own clock, and it still has to get there.
pub(crate) const SIGNING: Millis = 100 * SECOND;

/// **Rule.** So long after each vain sending the same bytes go again. After the last one it's the person's turn. The iPhone
/// waits the same.
pub(crate) const PAUSES: [Millis; 4] = [SECOND, 2 * SECOND, 4 * SECOND, 8 * SECOND];

/// **Rule.** A file that nobody has saved stays on the phone for so long.
pub(crate) const UNSAVED: Millis = 24 * 60 * MINUTE;

/// **Rule.** The words are dropped after so long in the back.
pub(crate) const IN_THE_BACK: Millis = 30 * SECOND;

/// **Rule.** A sending has to begin within this time. Otherwise it ends as not sent.
pub(crate) const SEND: Millis = 20 * SECOND;

/// **Guard.** A sending without an end counts as lost.
pub(crate) const NO_END: Millis = 50 * SECOND;

/// **Guard.** A registration without an end counts as done, and the request says whether it was.
pub(crate) const REGISTERING: Millis = 30 * SECOND;

/// **Guard.** Something that the storage doesn't say about counts as not written.
pub(crate) const STORING: Millis = MINUTE;

/// **Rule.** What couldn't be written is written again after this time.
pub(crate) const STORE_AGAIN: Millis = 5 * SECOND;
