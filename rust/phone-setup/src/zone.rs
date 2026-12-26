//! When the phone's clock shows eight in the morning next.
//!
//! A day isn't always 24 hours long: in two nights of the year the clocks change. Which nights these are, only the phone knows, so
//! it says the next changes, and nothing here needs a table of all the world's time zones.

use phone_merge::Millis;

use crate::limits::HOUR;

const DAY: Millis = 24 * HOUR;
const MORNING: Millis = 8 * HOUR;

/// The phone's time zone from now on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Zone {
    /// By how much its clock is ahead of Unix time now. West of Greenwich it's negative.
    pub offset: Millis,
    /// The next changes of that, in their order. Those of the next two days are enough, because nobody asks further ahead. Empty if
    /// none is known.
    pub changes: Vec<ZoneChange>,
}

/// A moment at which the clocks of a time zone change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoneChange {
    /// The moment, in Unix milliseconds.
    pub at: Millis,
    /// By how much the clock is ahead of Unix time from then on.
    pub offset: Millis,
}

impl Zone {
    /// The next moment after `now` at which the clock shows 08:00. If it jumps over that, the moment of the jump.
    pub(crate) fn next_morning(&self, now: Millis) -> Millis {
        let mut from = now;
        let mut offset = self.offset;
        for change in &self.changes {
            if change.at <= now {
                offset = change.offset;
                continue;
            }
            let morning = morning_after(from, offset);
            // At the moment of the change the clock shows the new time already.
            if morning < change.at {
                return morning;
            }
            if morning < change.at + (change.offset - offset) {
                return change.at;
            }
            // One millisecond before, because the clock may show 08:00 just then.
            from = change.at - 1;
            offset = change.offset;
        }
        morning_after(from, offset)
    }
}

/// The next moment after `from` that is 08:00 for a clock that is always so far ahead.
fn morning_after(from: Millis, offset: Millis) -> Millis {
    let since_morning = (from + offset - MORNING).rem_euclid(DAY);
    from + DAY - since_morning
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: Millis = HOUR / 60;
    /// 25 October 2026, 01:00 in Greenwich, when the clocks of Berlin go back from 03:00 to 02:00.
    const BACK: Millis = 1_792_890_000_000;
    /// 28 March 2027, 01:00 in Greenwich, when they go forward from 02:00 to 03:00.
    const FORWARD: Millis = 1_806_195_600_000;

    fn zone(offset: Millis, at: Millis, then: Millis) -> Zone {
        Zone {
            offset: offset * HOUR,
            changes: vec![ZoneChange {
                at,
                offset: then * HOUR,
            }],
        }
    }

    #[test]
    fn the_two_nights_when_the_clocks_change() {
        // From ten in the evening it's ten hours until eight. In the one night it's eleven, and in the other nine.
        let autumn = zone(2, BACK, 1);
        let evening = BACK - 5 * HOUR;
        assert_eq!(autumn.next_morning(evening), evening + 11 * HOUR);
        assert_eq!(
            autumn.next_morning(evening - DAY),
            evening - DAY + 10 * HOUR
        );
        assert_eq!(autumn.next_morning(BACK + 2 * HOUR), BACK + 6 * HOUR);

        let spring = zone(1, FORWARD, 2);
        let evening = FORWARD - 4 * HOUR;
        assert_eq!(spring.next_morning(evening), evening + 9 * HOUR);
        assert_eq!(
            spring.next_morning(evening - DAY),
            evening - DAY + 10 * HOUR
        );
        assert_eq!(spring.next_morning(FORWARD), FORWARD + 5 * HOUR);
    }

    #[test]
    fn at_eight_the_next_morning_is_tomorrow() {
        let zone = Zone {
            offset: -5 * HOUR,
            changes: Vec::new(),
        };
        let eight = 20_000 * DAY + 13 * HOUR;
        assert_eq!(zone.next_morning(eight - 1), eight);
        assert_eq!(zone.next_morning(eight), eight + DAY);
        assert_eq!(zone.next_morning(eight + MINUTE), eight + DAY);
    }

    #[test]
    fn a_clock_that_jumps_over_eight_or_onto_it() {
        // At half past seven it jumps to half past eight.
        let at = 20_000 * DAY + 7 * HOUR + 30 * MINUTE;
        assert_eq!(zone(0, at, 1).next_morning(at - HOUR), at);
        // At seven it jumps to eight.
        let at = 20_000 * DAY + 7 * HOUR;
        assert_eq!(zone(0, at, 1).next_morning(at - HOUR), at);
        assert_eq!(zone(0, at, 1).next_morning(at), at + DAY);
        // At half past eight it goes back to half past seven, so eight comes twice, and the first time counts.
        let at = 20_000 * DAY + 8 * HOUR + 30 * MINUTE;
        assert_eq!(
            zone(1, at - HOUR, 0).next_morning(at - 2 * HOUR),
            at - HOUR - 30 * MINUTE
        );
    }
}
