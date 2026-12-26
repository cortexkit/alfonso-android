//! How often something is read, and how long something can still happen.

use phone_views::Millis;

/// A tap that hasn't left the phone after this time never does.
pub const LEAVES: Millis = 30_000;

/// The computer is done with a change this long after it has left: it has asked the person whether it's them, and has done it or not.
pub const LIVES: Millis = 300_000;

/// While a move runs, its state is read this often.
pub(crate) const POLL: Millis = 2_000;

/// The list of moves has up to 36 rows, so a start in doubt is looked for less often. When a computer says that the Fonso moves, it's read
/// at once.
pub(crate) const LOOK: Millis = 15_000;

/// The pause after a list of moves that couldn't be read.
pub(crate) const AGAIN: Millis = 5_000;

/// All starts and stops without an end take no more room than this, with the names under which they are kept.
pub const ROOM: usize = 8 * 1_024;
