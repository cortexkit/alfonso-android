//! Every span and every number that is a rule of this crate.

use phone_merge::Millis;

/// Two readings of the details are at least so far apart when only the Fonso's row is another one. That of a Fonso that works changes
/// every few seconds.
pub(crate) const APART: Millis = 10_000;

/// A list whose program hasn't said yet which models it has is read again so often while the person looks at it.
pub(crate) const PENDING: Millis = 10_000;

/// The pause before details that couldn't be read are asked for again. Each further one is twice as long, up to the longest.
pub(crate) const PAUSE: Millis = 5_000;
pub(crate) const LONGEST_PAUSE: Millis = 60_000;

/// So many Fonsos stay in memory with their last details.
pub(crate) const FONSOS: usize = 32;

/// So many lists of models.
pub(crate) const LISTS: usize = 8;
