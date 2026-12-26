//! What every rule needs while one event is handled: the time, new numbers, and the list of actions.

use crate::events::{Action, ChangeId, LookId, Millis, Now};
use crate::resets::HoldEnd;
use crate::vault::Granted;

/// One call of the machine.
#[derive(Debug)]
pub(crate) struct Turn {
    pub now: Now,
    pub wake: Option<Millis>,
    pub actions: Vec<Action>,
    /// What vaults have granted just now. The computers that show the cards have to hear it, and those can be others.
    pub granted: Vec<Granted>,
    /// The holds for a saved reset that have ended just now. What they leave open concerns all computers.
    pub holds: Vec<HoldEnd>,
    /// Nothing else has happened, so nothing is known to wait in the caller's queue.
    pub is_tick: bool,
    last_number: u64,
}

impl Turn {
    pub fn new(now: Now) -> Self {
        Self {
            now,
            wake: None,
            actions: Vec::new(),
            granted: Vec::new(),
            holds: Vec::new(),
            is_tick: false,
            last_number: 0,
        }
    }

    /// Whether this moment has come. If it hasn't, the machine wants to be woken then.
    ///
    /// Every rule with a wait asks here. So nothing can wait without a moment at which it ends.
    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now.steady {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    /// Whether something that is waited for hasn't come in time.
    ///
    /// Android can stop the app for a minute, and then the answer and the return of the person are in the caller's queue
    /// together. So only a [`Tick`](crate::Event::Tick), which comes last, ends the wait. Otherwise a tap that was done
    /// long ago would end as one that may have arrived.
    pub fn is_overdue(&mut self, until: Millis) -> bool {
        if !self.has_come(until) {
            return false;
        }
        if !self.is_tick {
            // It's over, and the next tick says so.
            self.wake = Some(self.wake.map_or(until, |wake| wake.min(until)));
        }
        self.is_tick
    }

    /// The moment after this span.
    pub fn after(&self, span: Millis) -> Millis {
        self.now.steady.saturating_add(span)
    }

    pub fn act(&mut self, action: Action) {
        self.actions.push(action);
    }

    pub fn change_number(&mut self) -> ChangeId {
        ChangeId(self.number())
    }

    pub fn look_number(&mut self) -> LookId {
        LookId(self.number())
    }

    /// A number that was never used before. Changes and looks count together, so a mix-up shows.
    fn number(&mut self) -> u64 {
        self.last_number += 1;
        self.last_number
    }
}
