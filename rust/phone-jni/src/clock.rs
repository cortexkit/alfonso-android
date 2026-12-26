//! The clocks of the phone.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use phone_core::{Alarm, Clock, Moment, Time};

/// The clocks of the system. On Android the first is `elapsedRealtime`, the second `uptimeMillis`, and `Core.kt` counts
/// with the same ones.
pub(crate) struct PhoneClock;

/// Goes on while the phone sleeps.
#[cfg(any(target_os = "android", target_os = "linux"))]
const STEADY: libc::clockid_t = libc::CLOCK_BOOTTIME;
#[cfg(target_vendor = "apple")]
const STEADY: libc::clockid_t = libc::CLOCK_MONOTONIC;

/// Stands still while the phone sleeps. It's the clock that also ends a wait for a certain time.
#[cfg(any(target_os = "android", target_os = "linux"))]
const AWAKE: libc::clockid_t = libc::CLOCK_MONOTONIC;
#[cfg(target_vendor = "apple")]
const AWAKE: libc::clockid_t = libc::CLOCK_UPTIME_RAW;

fn read(clock: libc::clockid_t) -> i64 {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: the system writes one `timespec` to the place that it's given, and keeps nothing of it.
    #[allow(unsafe_code)]
    let failed = unsafe { libc::clock_gettime(clock, &raw mut time) };
    assert_eq!(failed, 0, "every phone has this clock");
    // On 32-bit phones both numbers are smaller than here.
    #[allow(clippy::useless_conversion)]
    let (seconds, nanoseconds) = (i64::from(time.tv_sec), i64::from(time.tv_nsec));
    seconds * 1_000 + nanoseconds / 1_000_000
}

impl Clock for PhoneClock {
    fn now(&self) -> Time {
        let real = (SystemTime::now().duration_since(UNIX_EPOCH)).unwrap_or_default();
        Time {
            steady: read(STEADY),
            awake: read(AWAKE),
            real: i64::try_from(real.as_millis()).unwrap_or(i64::MAX),
        }
    }

    fn sleep(&self, until: Moment, _: &Arc<Alarm>) -> Option<Duration> {
        Some(time_until(until))
    }
}

fn time_until(moment: Moment) -> Duration {
    let span = match moment {
        Moment::Steady(at) => at.saturating_sub(read(STEADY)),
        Moment::Awake(at) => at.saturating_sub(read(AWAKE)),
    };
    match u64::try_from(span) {
        Ok(0) | Err(_) => Duration::ZERO,
        // Both readings are rounded down, so without one more the thread could be up a moment too early, and sleep again.
        Ok(span) => Duration::from_millis(span + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_clocks_run_and_a_thread_sleeps_until_its_moment() {
        let before = PhoneClock.now();
        assert!(before.steady > 0 && before.awake > 0 && before.real > 1_700_000_000_000);
        let until = before.awake + 20;
        std::thread::sleep(Duration::from_millis(21));
        assert!(read(AWAKE) >= until);
        assert!(read(STEADY) >= before.steady + 20);
        // What is over needs no sleep.
        for over in [Moment::Awake(until), Moment::Steady(i64::MIN)] {
            assert_eq!(time_until(over), Duration::ZERO);
        }
        let a_minute = Moment::Awake(read(AWAKE) + 60_000);
        assert!(time_until(a_minute) > Duration::from_secs(59));
    }
}
