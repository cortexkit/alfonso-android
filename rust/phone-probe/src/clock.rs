//! The time, as the core wants it. The program never sleeps with a phone, so two of the three clocks are one.

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use phone_core::{Alarm, Clock, Millis, Moment, Time};

/// The clocks of this computer.
pub struct ComputerClock(Instant);

impl ComputerClock {
    pub fn new() -> Self {
        Self(Instant::now())
    }
}

fn millis(span: Duration) -> Millis {
    Millis::try_from(span.as_millis()).unwrap_or(Millis::MAX)
}

/// The time of day in Unix milliseconds.
pub fn real() -> Millis {
    millis(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default(),
    )
}

impl Clock for ComputerClock {
    fn now(&self) -> Time {
        let since = millis(self.0.elapsed());
        Time {
            steady: since,
            awake: since,
            real: real(),
        }
    }

    fn sleep(&self, until: Moment, _: &Arc<Alarm>) -> Option<Duration> {
        let (Moment::Steady(until) | Moment::Awake(until)) = until;
        let left = until.saturating_sub(self.now().steady);
        Some(Duration::from_millis(left.max(0).unsigned_abs()))
    }
}
