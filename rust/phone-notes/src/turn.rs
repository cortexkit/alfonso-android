//! What every rule needs while one event is handled: the time, new numbers, and the list of actions.

use phone_merge::Millis;

use crate::events::{Action, CallId, PlaceId, WriteId};

/// One call of the machine.
#[derive(Debug)]
pub(crate) struct Turn {
    /// The steady clock.
    pub now: Millis,
    pub wake: Option<Millis>,
    pub actions: Vec<Action>,
    /// Nothing else has happened, so nothing is known to wait in the caller's queue.
    pub is_tick: bool,
    /// It goes up with each event. By it one knows what was asked before something else had come.
    pub beat: u64,
    last_number: u64,
}

impl Turn {
    pub fn new(now: Millis) -> Self {
        Self {
            now,
            wake: None,
            actions: Vec::new(),
            is_tick: false,
            beat: 0,
            last_number: 0,
        }
    }

    /// Whether this moment of the steady clock has come. If it hasn't, the machine wants to be woken then.
    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    /// Whether an answer hasn't come in time.
    ///
    /// Android can stop the app for a minute, and then the answer is in the caller's queue together with everything
    /// else. So only a [`Tick`](crate::Event::Tick), which comes last, ends the wait for an answer.
    pub fn is_overdue(&mut self, until: Millis) -> bool {
        if !self.has_come(until) {
            return false;
        }
        if !self.is_tick {
            self.wake = Some(self.wake.map_or(until, |wake| wake.min(until)));
        }
        self.is_tick
    }

    /// The moment after this span.
    pub fn after(&self, span: Millis) -> Millis {
        self.now.saturating_add(span)
    }

    pub fn act(&mut self, action: Action) {
        self.actions.push(action);
    }

    pub fn call_number(&mut self) -> CallId {
        CallId(self.number())
    }

    pub fn write_number(&mut self) -> WriteId {
        WriteId(self.number())
    }

    pub fn place_number(&mut self) -> PlaceId {
        PlaceId(self.number())
    }

    /// Every call with a higher number than this leaves after now.
    pub fn numbers_so_far(&self) -> u64 {
        self.last_number
    }

    /// A number that was never used before. Calls and writes count together, so a mix-up shows.
    fn number(&mut self) -> u64 {
        self.last_number += 1;
        self.last_number
    }
}
