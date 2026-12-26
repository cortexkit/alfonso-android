//! Numbers that are never the same again, for the taps of a page and for each opening of one.

use phone_views::Now;

/// Makes numbers from the phone's seed and the moment at which the core began. They aren't secret. They only have to
/// differ from those that Kotlin gives its commands and from those of an earlier core, whose lines are still there.
pub(crate) struct Ids(u64);

impl Ids {
    pub fn new(seed: u64, now: Now) -> Self {
        let begun = now.real.cast_unsigned().rotate_left(20) ^ now.steady.cast_unsigned();
        Self(mixed(seed) ^ mixed(begun))
    }

    /// SplitMix64: each step gives another number, and none comes again before all have come.
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mixed(self.0)
    }
}

fn mixed(mut number: u64) -> u64 {
    number = (number ^ (number >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    number = (number ^ (number >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    number ^ (number >> 31)
}
