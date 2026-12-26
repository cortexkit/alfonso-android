//! Every span and every number that is a rule of this crate.

use phone_merge::Millis;

pub(crate) const HOUR: Millis = 60 * 60 * 1_000;

/// So long a page has rested in front before anything is read for it. Whoever only passes by costs nothing.
pub(crate) const REST: Millis = 300;

/// Two readings of the same thing are at least so far apart when nobody has asked for the second one. The row of a Fonso that
/// works changes every few seconds.
pub(crate) const APART: Millis = 10_000;

/// A move is read so often when its computer has no watch for it.
pub(crate) const POLL: Millis = 5_000;

/// A model list that its program hasn't said yet is asked again so often while its sheet is open and in front.
pub(crate) const MODELS_PENDING: Millis = 10_000;

/// An answer isn't waited for longer than this.
pub(crate) const READING: Millis = 20_000;

/// After a computer has taken a change of "Do not disturb" or "Sleep", its list may say the old thing for so long.
pub(crate) const LIST_FOLLOWS: Millis = 10_000;

/// The purposes of so many other Fonsos are read.
pub(crate) const PURPOSES: usize = 10;

/// So many Fonsos stay in memory.
pub(crate) const HELD: usize = 3;
