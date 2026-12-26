//! Counts what is done, for the tests: a count says the same on every computer, and a time doesn't.

use std::cell::Cell;

/// How much was done since the object was made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// How many cards of automations were made.
    pub cards: u64,
    /// How many automations a search looked at.
    pub searched: u64,
    /// How many cards were looked through for the words to be set in bold.
    pub marked: u64,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Counter(Cell<Work>);

impl Counter {
    pub(crate) fn count(&self, what: impl FnOnce(&mut Work)) {
        let mut work = self.0.get();
        what(&mut work);
        self.0.set(work);
    }

    pub(crate) fn total(&self) -> Work {
        self.0.get()
    }
}
