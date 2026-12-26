//! Which numbers of a room are known. The numbers are the computer's, and every event has one of its own.

/// Numbers of which it is known what they are: each has an event, or is known to have none.
///
/// Kept as spans that don't touch, in their order, both ends included. Number 0 doesn't exist, so a first span that begins
/// at 1 has the room's beginning.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Spans(Vec<(u64, u64)>);

impl Spans {
    /// Everything after `after` up to and with `through` is known now.
    pub(crate) fn add(&mut self, after: u64, through: u64) {
        if through <= after {
            return;
        }
        let (mut low, mut high) = (after + 1, through);
        self.0.retain(|(from, to)| {
            // Two that touch become one, too.
            let is_apart = *from > high + 1 || *to + 1 < low;
            if !is_apart {
                (low, high) = (low.min(*from), high.max(*to));
            }
            is_apart
        });
        let at = self.0.partition_point(|(from, _)| *from < low);
        self.0.insert(at, (low, high));
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The highest number that is known.
    pub(crate) fn newest(&self) -> Option<u64> {
        self.0.last().map(|(_, to)| *to)
    }

    /// The span that has the number.
    pub(crate) fn around(&self, number: u64) -> Option<(u64, u64)> {
        let at = self.0.partition_point(|(_, to)| *to < number);
        self.0.get(at).copied().filter(|(from, _)| *from <= number)
    }

    /// The span with the highest numbers.
    pub(crate) fn last(&self) -> Option<(u64, u64)> {
        self.0.last().copied()
    }

    /// Up to where everything after `number` is known, which is `number` itself if the next one isn't.
    pub(crate) fn known_from(&self, number: u64) -> u64 {
        self.around(number + 1).map_or(number, |(_, to)| to)
    }

    /// Whether everything from `one` to `other` is known, both included.
    pub(crate) fn join(&self, one: u64, other: u64) -> bool {
        self.around(one).is_some_and(|(_, to)| other <= to)
    }

    pub(crate) fn begins_at_the_beginning(&self) -> bool {
        self.0.first().is_some_and(|(from, _)| *from == 1)
    }

    /// What is unknown below each span: the last known number before it, or 0, and the first number of the span.
    pub(crate) fn gaps(&self) -> impl Iterator<Item = (u64, u64)> {
        let before = std::iter::once(0).chain(self.0.iter().map(|(_, to)| *to));
        (before.zip(&self.0))
            .filter(|(below, (from, _))| below + 1 < *from)
            .map(|(below, (from, _))| (below, *from))
    }

    /// The gap that has the number. What lies above everything known is none.
    pub(crate) fn gap_around(&self, number: u64) -> Option<(u64, u64)> {
        self.gaps()
            .find(|(below, above)| *below < number && number < *above)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_that_touch_become_one() {
        let mut spans = Spans::default();
        spans.add(10, 20);
        spans.add(30, 40);
        spans.add(7, 7);
        assert_eq!(spans.0, [(11, 20), (31, 40)]);
        assert_eq!(spans.gaps().collect::<Vec<_>>(), [(0, 11), (20, 31)]);
        assert_eq!(spans.known_from(15), 20);
        assert_eq!(spans.known_from(10), 20);
        assert_eq!(spans.known_from(20), 20);
        assert_eq!(spans.gap_around(25), Some((20, 31)));
        assert_eq!(spans.gap_around(41), None);
        assert!(spans.join(11, 20) && !spans.join(20, 31));
        spans.add(20, 30);
        assert_eq!(spans.0, [(11, 40)]);
        spans.add(0, 12);
        assert!(spans.begins_at_the_beginning());
        assert_eq!(spans.gaps().count(), 0);
        spans.add(100, 110);
        spans.add(0, 200);
        assert_eq!(spans.0, [(1, 200)]);
    }
}
