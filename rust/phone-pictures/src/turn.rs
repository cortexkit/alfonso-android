//! What every rule needs while one event is handled: the time, new numbers, and the list of actions.

use phone_merge::Millis;
use phone_views::Now;

use crate::events::{Action, LookId};

/// One call of the machine.
#[derive(Debug)]
pub(crate) struct Turn {
    pub now: Now,
    pub wake: Option<Millis>,
    pub actions: Vec<Action>,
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
            is_tick: false,
            last_number: 0,
        }
    }

    /// Whether this moment has come. If it hasn't, the machine wants to be woken then.
    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now.steady {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    /// Whether something that is waited for hasn't come in time.
    ///
    /// Android can stop the app for a minute, and then the answer is in the caller's queue together with everything
    /// else. So only a [`Tick`](crate::Event::Tick), which comes last, ends the wait for an answer.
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

    /// A number that was never used before.
    pub fn look_number(&mut self) -> LookId {
        self.last_number += 1;
        LookId(self.last_number)
    }
}
