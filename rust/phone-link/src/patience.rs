//! How long a computer may take for an answer.

use crate::events::Millis;
use crate::turn::SECOND;

/// So long may a computer take for an answer at first. One that comes within this time is a quick one.
const FIRST: Millis = 20 * SECOND;

/// The next request after one that was too slow gets twice as long, and so on up to this. With the same time for each, a
/// computer that always needs a little longer would be asked again and again, and never heard.
const LONGEST: Millis = 160 * SECOND;

/// How long a computer may take for the next answer of one kind.
///
/// Each kind has its own, because the services of a computer differ. It's named when something is asked for, and whoever
/// sends the request measures it: only there it is known whether a long answer is arriving just then.
///
/// ```
/// use phone_link::Patience;
///
/// let mut patience = Patience::default();
/// assert_eq!(patience.millis(), 20_000);
/// patience.was_too_short();
/// assert_eq!(patience.millis(), 40_000);
/// // The answer took 30 seconds. The next one will need as long, so the patience stays.
/// patience.learn(1_000, 31_000);
/// assert_eq!(patience.millis(), 40_000);
/// // A quick one ends it.
/// patience.learn(50_000, 52_000);
/// assert_eq!(patience.millis(), 20_000);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patience(Millis);

impl Default for Patience {
    fn default() -> Self {
        Self(FIRST)
    }
}

impl Patience {
    /// The time for the next request. One that is under way keeps what it was given.
    pub fn millis(self) -> Millis {
        self.0
    }

    /// A request got no answer in its time.
    pub fn was_too_short(&mut self) {
        self.0 = self.0.saturating_mul(2).min(LONGEST);
    }

    /// An answer or a refusal has come at `now` to what was asked at `asked`. Only a quick one ends the patience.
    pub fn learn(&mut self, asked: Millis, now: Millis) {
        if Self::is_quick(asked, now) {
            *self = Self::default();
        }
    }

    /// Whether an answer that comes at `now` to what was asked at `asked` is a quick one.
    pub fn is_quick(asked: Millis, now: Millis) -> bool {
        now.saturating_sub(asked) <= FIRST
    }
}
