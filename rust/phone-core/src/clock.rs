//! The time, which always comes from outside.
//!
//! There are three clocks, because a phone sleeps. Spans that a person or a computer waits for go on meanwhile. The life
//! of this program doesn't: a loop that slept for an hour with the phone hasn't hung for an hour.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use phone_views::{Millis, Now};

mod lasting;
pub(crate) use lasting::AgeClock;

/// One moment on the phone's clocks, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    /// A clock that only runs forward, also while the phone sleeps. On Android `CLOCK_BOOTTIME`.
    pub steady: Millis,
    /// A clock that only runs forward and stands still while the phone sleeps. On Android `uptimeMillis`, so that Kotlin
    /// can compare its own reading with [`Next::loop_ran`](crate::Next::loop_ran).
    pub awake: Millis,
    /// The time of day in Unix milliseconds. It can jump.
    pub real: Millis,
    /// An epoch-shaped clock for the age of locally kept work, never for dates shown on a page.
    pub lasting: Millis,
}

impl Time {
    pub(crate) fn lasting_offset(self) -> Millis {
        self.lasting.saturating_sub(self.steady)
    }

    /// The physical clock readings, before the core anchors the age clock in storage.
    pub fn unanchored(steady: Millis, awake: Millis, real: Millis) -> Self {
        Self {
            steady,
            awake,
            real,
            lasting: real,
        }
    }

    pub(crate) fn now(self) -> Now {
        Now {
            steady: self.steady,
            real: self.real,
        }
    }
}

/// A moment on one of the two clocks that only run forward.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// On [`Time::steady`]. A sleeping phone wakes no thread, so what is due meanwhile is found when it's up again. The
    /// sleep is therefore the span from now to this moment, counted by [`Time::awake`].
    Steady(Millis),
    /// On [`Time::awake`].
    Awake(Millis),
}

/// The clocks of the phone, or those of a test.
pub trait Clock: Send + Sync {
    /// The time now.
    fn now(&self) -> Time;

    /// Called by a thread that is about to sleep until this moment at the latest. Returns how long it may sleep, which is
    /// nothing when the moment is over.
    ///
    /// A clock of a test whose time only moves when the test says so returns `None`, and rings the alarm once when the
    /// moment has come, and never before. A clock that woke everybody each time it moved would hide a thread that waits
    /// for the wrong moment.
    fn sleep(&self, until: Moment, alarm: &Arc<Alarm>) -> Option<Duration>;

    /// The thread is up again, whatever has woken it, so the alarm mustn't ring any more.
    fn is_up(&self, alarm: &Arc<Alarm>) {
        let _ = alarm;
    }
}

/// Wakes one sleeping thread. For a [`Clock`] whose time a test moves.
pub struct Alarm(Box<dyn Fn() + Send + Sync>);

impl Alarm {
    pub(crate) fn new(ring: impl Fn() + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self(Box::new(ring)))
    }

    /// Wakes the thread.
    pub fn ring(&self) {
        (self.0)();
    }
}

impl fmt::Debug for Alarm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Alarm")
    }
}
