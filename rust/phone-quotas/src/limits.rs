//! Every span of time, and how much is taken from outside.
//!
//! - **A rule for the person** decides how the page feels. It may be changed for that.
//! - **A guard** only ends the wait for something that never comes, or keeps a broken computer from filling the phone's memory.

use phone_merge::Millis;

const SECOND: Millis = 1_000;
const MINUTE: Millis = 60 * SECOND;

/// **Rule.** After a notice a computer is read again, but so long after the last reading at the earliest. Usage Limits sends one about
/// every minute for each account.
pub(crate) const NOTICE_GAP: Millis = 15 * SECOND;

/// **Rule.** Without a watch, and after a reading that has failed, a computer is read again after this time.
pub(crate) const WITHOUT_WATCH: Millis = 60 * SECOND;

/// **Rule.** A watch that has ended sooner than this was no good one. The next one waits for as long as a reading without a watch.
pub(crate) const GOOD_WATCH: Millis = 60 * SECOND;

/// **Rule.** A reading gets so long. Usage Limits answers from its memory.
pub(crate) const READING: Millis = 30 * SECOND;

/// **Guard.** A reading counts as failed when its end isn't reported so long after its time was over.
pub(crate) const REPORT: Millis = 10 * SECOND;

/// **Rule.** A computer that has been away for less than this isn't mentioned. A short drop never shows.
pub(crate) const SHORT_DROP: Millis = 6 * SECOND;

/// **Rule.** If the newest numbers of an account come with a trouble, sound ones that are at most so much older count instead.
pub(crate) const STILL_GOOD: Millis = 15 * MINUTE;

/// **Rule.** A reset that was decided so long before the hold was an earlier one. The clocks of phone and computer may differ by this.
pub(crate) const CLOCKS_DIFFER: Millis = 2 * MINUTE;

/// **Rule.** So long after a reset the computer refuses another one.
pub(crate) const BETWEEN_RESETS: Millis = 30 * MINUTE;

/// **Guard.** A whole answer in bytes.
pub(crate) const ANSWER: usize = 4 * 1024 * 1024;

/// **Guard.** The accounts in one answer.
pub(crate) const ACCOUNTS: usize = 1_000;

/// **Guard.** The provider's own words about a refusal, in characters.
pub(crate) const SAID: usize = 300;

/// **Guard.** The computer's sentences about an account that it can't read, in characters. They also say what helps, so they get more.
pub(crate) const EXPLAINED: usize = 2_000;

/// **Guard.** What a person calls a stored key, in characters.
pub(crate) const LABEL: usize = 60;
