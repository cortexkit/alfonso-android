//! Every span and number of this crate.

/// A moment on the clock that only runs forward, or a span, in milliseconds.
pub type Millis = i64;

/// The most characters of a title, counted as the computers do: Unicode scalar values, without the blanks around it.
pub(crate) const TITLE: usize = 120;

/// After a tap has ended, the room itself has so long to say what the tap has changed. Then the page shows what the room says, whatever
/// the tap has hoped for.
pub(crate) const ROOM_SAYS: Millis = 10_000;

/// A repair copies the room anew, and its computer shows the fault until that is finished. Nobody says it when a copy has failed. So after
/// this time the room is read once more, and when it still has its fault, the person can have it repaired again. If the copy goes on all
/// the same, the computer refuses that and says so.
pub(crate) const COPIES: Millis = 2 * 60_000;

/// A guard: a computer that names a longer wait than this is broken, and the button isn't pale for ever.
pub(crate) const LONGEST_WAIT: Millis = 10 * 60_000;
