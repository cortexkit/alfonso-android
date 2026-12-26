//! What every rule needs while one event is handled: the time, new numbers, and the list of actions.

use phone_merge::Millis;
use phone_views::Now;

use crate::events::{Action, ReadingId, TapId};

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

    /// Whether this moment of the steady clock has come. If it hasn't, the machine wants to be woken then.
    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now.steady {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    /// Whether this moment of the time of day has come. If the clock is set meanwhile, the next event sees it.
    pub fn has_come_by_day(&mut self, at: Millis) -> bool {
        let left = at.saturating_sub(self.now.real);
        self.has_come(self.after(left))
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

    pub fn tap_number(&mut self) -> TapId {
        TapId(self.number())
    }

    pub fn reading_number(&mut self) -> ReadingId {
        ReadingId(self.number())
    }

    /// A number that was never used before. Taps and readings count together, so a mix-up shows.
    fn number(&mut self) -> u64 {
        self.last_number += 1;
        self.last_number
    }
}
