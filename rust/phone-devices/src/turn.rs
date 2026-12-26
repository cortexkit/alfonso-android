//! What every rule needs while one event is handled: the time, new numbers, and the list of actions.

use crate::events::{Action, Millis, Now};

/// One call of the machine.
#[derive(Debug)]
pub(crate) struct Turn {
    pub now: Now,
    pub wake: Option<Millis>,
    pub actions: Vec<Action>,
    /// Which event this is. Two moments can have the same time, two events never have the same count.
    pub count: u64,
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
            count: 0,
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
        self.wake_at(at);
        false
    }

    /// The same for a time of day.
    ///
    /// Such a time comes from the account, and the phone's own clock may be wrong. So it only decides when something is looked
    /// at, never what is true.
    pub fn has_come_by_day(&mut self, at: Millis) -> bool {
        let left = at.saturating_sub(self.now.real);
        self.has_come(self.now.steady.saturating_add(left))
    }

    /// Whether something that is waited for hasn't come in time.
    ///
    /// Android can stop the app for a minute, and then the answer is in the queue together with the return of the person. So
    /// only a [`Tick`](crate::Event::Tick), which comes last, ends the wait for an answer.
    pub fn is_overdue(&mut self, until: Millis) -> bool {
        if !self.has_come(until) {
            return false;
        }
        if !self.is_tick {
            // It's over, and the next tick says so.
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

    /// A number that was never used before. Readings, calls and versions all count together, so two of them never have the same
    /// number, and a mix-up shows.
    pub fn number(&mut self) -> u64 {
        self.last_number += 1;
        self.last_number
    }
}
