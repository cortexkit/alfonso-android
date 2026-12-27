use std::sync::{Arc, OnceLock};
use std::time::Duration;

use phone_views::Millis;

use super::{Alarm, Clock, Moment, Time};

const TEN_MINUTES: Millis = 10 * 60 * 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Anchor {
    starts: i32,
    offset: Millis,
    last: Millis,
}

impl Anchor {
    fn read(text: &str) -> Option<Self> {
        let mut words = text.split(' ');
        if words.next()? != "1" {
            return None;
        }
        let starts = words.next()?.parse().ok()?;
        let offset = words.next()?.parse().ok()?;
        let last = words.next()?.parse().ok()?;
        (words.next().is_none() && starts >= 0 && last >= offset).then_some(Self {
            starts,
            offset,
            last,
        })
    }

    fn text(self) -> String {
        format!("1 {} {} {}", self.starts, self.offset, self.last)
    }

    fn start(starts: i32, now: Time, old: Option<Self>) -> Self {
        if let Some(old) = old
            && starts > 0
            && old.starts == starts
        {
            return old;
        }
        let last = old.map_or(now.real, |old| {
            now.real.max(old.last.saturating_add(now.steady))
        });
        Self {
            starts,
            offset: last.saturating_sub(now.steady),
            last,
        }
    }

    fn at(self, steady: Millis) -> Millis {
        steady.saturating_add(self.offset)
    }
}

/// The storage thread anchors the clock before it hands over any aged work. Other threads only read the offset.
pub(crate) struct AgeClock {
    physical: Arc<dyn Clock>,
    starts: i32,
    anchor: OnceLock<Anchor>,
}

impl AgeClock {
    pub fn new(physical: Arc<dyn Clock>, starts: i32) -> Self {
        Self {
            physical,
            starts: starts.max(0),
            anchor: OnceLock::new(),
        }
    }

    /// Returns the last recorded reading if it belongs to this boot and the clock on this core agrees with it.
    pub fn open(&self, kept: Option<&str>) -> Option<Millis> {
        let old = kept.and_then(Anchor::read);
        let anchor = self
            .anchor
            .get_or_init(|| Anchor::start(self.starts, self.physical.now(), old));
        old.filter(|old| {
            self.starts > 0 && old.starts == self.starts && old.offset == anchor.offset
        })
        .map(|old| old.last)
    }

    /// A step in a database write can afford to remember the clock, but not on every write.
    pub fn to_keep(&self, kept: Option<Millis>) -> Option<(Millis, String)> {
        let mut anchor = *self.anchor.get()?;
        let now = anchor.at(self.physical.now().steady);
        if kept.is_some_and(|last| now.saturating_sub(last) < TEN_MINUTES) {
            return None;
        }
        anchor.last = now;
        Some((now, anchor.text()))
    }
}

impl Clock for AgeClock {
    fn now(&self) -> Time {
        let mut time = self.physical.now();
        time.lasting = self
            .anchor
            .get()
            .map_or(time.real, |anchor| anchor.at(time.steady));
        time
    }

    fn sleep(&self, until: Moment, alarm: &Arc<Alarm>) -> Option<Duration> {
        self.physical.sleep(until, alarm)
    }

    fn is_up(&self, alarm: &Arc<Alarm>) {
        self.physical.is_up(alarm);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATE: Millis = 1_800_000_000_000;
    const DAY: Millis = 24 * 60 * 60 * 1_000;

    fn time(steady: Millis, real: Millis) -> Time {
        Time::unanchored(steady, steady, real)
    }

    #[test]
    fn the_first_reading_matches_the_date() {
        let initial = Anchor::start(1, time(3_000, DATE), None);
        assert_eq!(initial.at(3_000), DATE);
        assert_eq!(Anchor::read(&initial.text()), Some(initial));
        for bad in ["1", "2 1 0 0", "1 1 not-a-clock 0", "1 1 20 19"] {
            assert_eq!(Anchor::read(bad), None);
        }
    }

    #[test]
    fn corrections_in_either_direction_do_not_move_lasting() {
        struct Phone(std::sync::Mutex<Time>);
        impl Clock for Phone {
            fn now(&self) -> Time {
                *self.0.lock().unwrap()
            }
            fn sleep(&self, _: Moment, _: &Arc<Alarm>) -> Option<Duration> {
                None
            }
        }
        let phone = Arc::new(Phone(std::sync::Mutex::new(time(3_000, DATE))));
        let clock = AgeClock::new(phone.clone(), 1);
        assert_eq!(clock.open(None), None);
        assert_eq!(clock.to_keep(None).unwrap().0, DATE);
        *phone.0.lock().unwrap() = time(4_000, DATE + 2 * DAY);
        assert_eq!(clock.now().real, DATE + 2 * DAY);
        assert_eq!(clock.now().lasting, DATE + 1_000);
        assert!(clock.to_keep(Some(DATE)).is_none());
        *phone.0.lock().unwrap() = time(3_000 + TEN_MINUTES, DATE - 2 * DAY);
        assert_eq!(clock.now().real, DATE - 2 * DAY);
        assert_eq!(clock.now().lasting, DATE + TEN_MINUTES);
        assert_eq!(clock.to_keep(Some(DATE)).unwrap().0, DATE + TEN_MINUTES);
    }

    #[test]
    fn a_reboot_with_a_right_date_counts_time_spent_off() {
        let old = Anchor::start(1, time(3_000, DATE), None);
        let restarted = Anchor::start(2, time(200, DATE + DAY), Some(old));
        assert_eq!(restarted.at(200), DATE + DAY);
    }

    #[test]
    fn a_reboot_in_1970_counts_at_least_the_uptime() {
        let old = Anchor::start(1, time(3_000, DATE), None);
        let restarted = Anchor::start(2, time(200, 200), Some(old));
        assert_eq!(restarted.at(200), DATE + 200);
    }

    #[test]
    fn an_unknown_boot_count_does_not_reuse_the_offset() {
        let old = Anchor::start(0, time(3_000, DATE), None);
        let next = Anchor::start(0, time(4_000, DATE + DAY), Some(old));
        assert_eq!(next.at(4_000), DATE + DAY);
    }

    #[test]
    fn reopening_in_the_same_boot_reuses_the_offset() {
        let old = Anchor::start(1, time(3_000, DATE), None);
        let next = Anchor::start(1, time(4_000, DATE + DAY), Anchor::read(&old.text()));
        assert_eq!(next.at(4_000), DATE + 1_000);
    }
}
