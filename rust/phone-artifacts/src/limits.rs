//! Every number.

use phone_merge::Millis;

/// So many rows of each list are asked for at once.
pub(crate) const PAGE: u32 = 50;

/// The lists are read again so long after the last reading has ended.
pub(crate) const AGAIN: Millis = 30_000;

/// Of so many reviews it's kept what the person has seen of them.
pub(crate) const SEEN: usize = 500;

/// And they take no more bytes than this. The ids are of different lengths, and a usual one takes 80 bytes with all that belongs to it.
pub const ROOM: usize = 48 * 1_024;
