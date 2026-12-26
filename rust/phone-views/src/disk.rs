//! When something is written to the disk.

use phone_merge::Millis;

/// The least time between two writes of the same thing. A Fonso at work changes its row every few seconds, and slow
/// storage has better things to do. What is lost when the app is ended in between is read again from the computer.
const BETWEEN_WRITES: Millis = 30_000;

/// Whether one thing has to be written, and when.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Pace {
    open: bool,
    written_at: Option<Millis>,
}

impl Pace {
    /// It's another one than on the disk now.
    pub(crate) fn touch(&mut self) {
        self.open = true;
    }

    /// When it has to be written, on the clock that only runs forward. `None` if the disk has it.
    pub(crate) fn due_at(&self) -> Option<Millis> {
        let at = (self.written_at).map_or(Millis::MIN, |at| at.saturating_add(BETWEEN_WRITES));
        self.open.then_some(at)
    }

    /// Whether to write it now. If so, it counts as written.
    pub(crate) fn write(&mut self, steady: Millis, at_once: bool) -> bool {
        let now = self.due_at().is_some_and(|due| at_once || due <= steady);
        if now {
            *self = Self {
                open: false,
                written_at: Some(steady),
            };
        }
        now
    }
}
