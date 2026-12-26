//! Whether something is on the storage, and when it's written next.

use phone_merge::Millis;

use crate::events::WriteId;
use crate::limits::{WRITE_AFTER, WRITE_AGAIN};
use crate::turn::Turn;

/// One write at a time, always of the newest state.
#[derive(Clone, Debug, Default)]
pub(crate) struct Saver {
    /// It goes up with each change.
    state: u64,
    /// The newest state that is on the storage.
    stored: u64,
    out: Option<(WriteId, u64)>,
    due: Option<Millis>,
    has_failed: bool,
}

impl Saver {
    /// Something has changed that is written soon. It says the number of the new state.
    pub fn changes(&mut self, turn: &Turn) -> u64 {
        self.is_due(turn.after(WRITE_AFTER))
    }

    /// Something has changed that is written at once.
    pub fn changes_now(&mut self, turn: &Turn) -> u64 {
        self.is_due(turn.now)
    }

    fn is_due(&mut self, at: Millis) -> u64 {
        self.state += 1;
        self.due = Some(self.due.map_or(at, |due| due.min(at)));
        self.state
    }

    /// Whatever isn't written is written at once.
    pub fn hurries(&mut self, turn: &Turn) {
        if !self.is_kept() {
            self.is_due_now(turn);
        }
    }

    fn is_due_now(&mut self, turn: &Turn) {
        self.due = Some(turn.now);
    }

    pub fn is_kept(&self) -> bool {
        self.stored == self.state
    }

    pub fn has(&self, state: u64) -> bool {
        self.stored >= state
    }

    pub fn has_failed(&self) -> bool {
        self.has_failed
    }

    /// The number of a write that begins now, if there has to be one.
    pub fn begins(&mut self, turn: &mut Turn) -> Option<WriteId> {
        let due = self.due?;
        if self.out.is_some() || !turn.has_come(due) {
            return None;
        }
        self.due = None;
        let number = turn.write_number();
        self.out = Some((number, self.state));
        Some(number)
    }

    /// Whether this was its write.
    pub fn is_stored(&mut self, number: WriteId) -> bool {
        let Some((_, state)) = self.out.take_if(|(out, _)| *out == number) else {
            return false;
        };
        self.stored = state;
        self.has_failed = false;
        true
    }

    /// Whether this was its write.
    pub fn is_not_stored(&mut self, number: WriteId, turn: &Turn) -> bool {
        if self.out.take_if(|(out, _)| *out == number).is_none() {
            return false;
        }
        self.has_failed = true;
        let again = turn.after(WRITE_AGAIN);
        self.due = Some(self.due.map_or(again, |due| due.max(again)));
        true
    }

    pub fn is_out(&self) -> bool {
        self.out.is_some()
    }
}
