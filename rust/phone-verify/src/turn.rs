//! What every rule needs while one event is handled: the time, new numbers, and the list of actions.

use phone_approval::{Millis, Now};

use crate::events::Action;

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

    /// Whether this moment has come. If it hasn't, the machine wants to be woken then. Every rule with a wait asks here, so
    /// nothing can wait without a moment at which it ends.
    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now.steady {
            return true;
        }
        self.wake_at(at);
        false
    }

    /// Whether something that is waited for hasn't come in time.
    ///
    /// Android can stop the app for a minute, and then what was waited for stands in the queue. So only a
    /// [`Tick`](crate::Event::Tick), which comes last, ends such a wait.
    pub fn is_overdue(&mut self, until: Millis) -> bool {
        if !self.has_come(until) {
            return false;
        }
        if !self.is_tick {
            self.wake_at(until);
        }
        self.is_tick
    }

    fn wake_at(&mut self, at: Millis) {
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
    }

    /// The moment after this span.
    pub fn after(&self, span: Millis) -> Millis {
        self.now.steady.saturating_add(span)
    }

    pub fn act(&mut self, action: Action) {
        self.actions.push(action);
    }

    /// A number that was never used before. All sorts count together, so a mix-up shows.
    pub fn number(&mut self) -> u64 {
        self.last_number += 1;
        self.last_number
    }
}
