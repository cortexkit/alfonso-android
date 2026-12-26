//! Every span and every limit of this crate.

use phone_merge::Millis;

const SECOND: Millis = 1_000;
const DAY: Millis = 24 * 60 * 60 * SECOND;

/// So many Fonsos stand in one call at most. A genome is 33 KB on the way, and a session carries one answer after the
/// other, so a larger one would hold up everything else on a slow connection.
pub(crate) const IN_A_CALL: usize = 4;

/// After this time the answer to a call isn't needed any more.
pub(crate) const CALL: Millis = 30 * SECOND;

/// The end of a call is always reported. This only keeps one computer from being left alone for ever if the caller loses
/// a report.
pub(crate) const REPORT: Millis = 10 * SECOND;

/// The pauses after the first and the second failure. After the third one, only a new session helps.
pub(crate) const PAUSES: [Millis; 2] = [5 * SECOND, 30 * SECOND];

/// The library draws nothing larger, in pixels along an edge.
pub(crate) const EDGE: u32 = 2_048;

/// The longest genome that is taken, in bytes. Those of today have 16 KB.
pub(crate) const GENOME: usize = 64 * 1024;

/// So many genomes are kept.
pub(crate) const GENOMES: usize = 256;

/// A file that nobody needs lives so long.
pub(crate) const FILE_LIFE: Millis = 14 * DAY;

/// All files together have at most so many bytes when the app leaves the front.
pub(crate) const FILES: u64 = 24 * 1024 * 1024;

/// A file that vanishes is made again so many times before the app returns to the front. A storage that can't hold it, or
/// a phone that empties the folder again and again, would otherwise have it drawn for ever.
pub(crate) const MADE_AGAIN: u32 = 3;
