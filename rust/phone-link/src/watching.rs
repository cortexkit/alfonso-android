//! The watch of one thing: when it's opened, and how long it rests after it has ended.

use crate::events::{Millis, WatchId};
use crate::turn::{MINUTE, Turn};
use crate::words::WatchEnd;

/// A watch that stood this long was a good one. What went wrong before it is forgotten.
const LASTED: Millis = MINUTE;

/// The longest wait before a watch is opened again.
const LONGEST_REST: Millis = MINUTE;

/// So many notices that can't be read within [`GARBLED_WITHIN`] close the watch: reading the list again and again
/// costs more than the watch saves.
const GARBLED: usize = 3;
const GARBLED_WITHIN: Millis = MINUTE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// It isn't open, and is opened as soon as there is a session.
    Closed,
    /// It's open, or on its way. The library doesn't say when the computer has accepted it.
    Open { id: WatchId, since: Millis },
    /// It isn't open, and there is a reason to wait.
    Resting(Until),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Until {
    Time(Millis),
    NextSession,
    /// Until the next session, or until the computer offers other operations.
    Allowed,
    /// Until the next session, or until the caller knows from where to watch.
    Caller,
}

#[derive(Clone, Debug)]
pub(crate) struct Watching {
    pub state: State,
    /// How often in a row it had to rest.
    rests: u32,
    /// The last one didn't last.
    ended_early: bool,
    /// When the last notices came that couldn't be read.
    garbled: Vec<Millis>,
}

impl Watching {
    pub fn new() -> Self {
        Self {
            state: State::Closed,
            rests: 0,
            ended_early: false,
            garbled: Vec::new(),
        }
    }

    /// Something is different now, so whatever didn't work gets a new chance: a rest that only waits for time is over,
    /// and the next one is a short one. A rest with a reason that a new network doesn't change goes on.
    pub fn try_again(&mut self) {
        if let State::Resting(Until::Time(_)) = self.state {
            self.state = State::Closed;
        }
        self.rests = 0;
        self.ended_early = false;
    }

    /// The computer offers other operations now.
    pub fn allowed(&mut self) {
        if self.state == State::Resting(Until::Allowed) {
            self.state = State::Closed;
        }
    }

    /// It couldn't be opened, because the caller doesn't know from where.
    pub fn waits_for_the_caller(&mut self) {
        self.state = State::Resting(Until::Caller);
    }

    /// The next one goes on from another place. If it's open, somebody else closes it. A rest that has another reason goes on.
    pub fn begins_anew(&mut self) {
        if let State::Open { .. } | State::Resting(Until::Caller) = self.state {
            self.state = State::Closed;
        }
    }

    /// Whether it rests in a way in which the thing is read from time to time instead. Something that the computer
    /// doesn't offer isn't read either, because that would be refused, too.
    pub fn is_replaced_by_readings(&self) -> bool {
        matches!(
            self.state,
            State::Resting(Until::Time(_) | Until::NextSession)
        )
    }

    /// Ends a rest whose time has come. Says whether the watch is to be opened now.
    pub fn is_due(&mut self, turn: &mut Turn) -> bool {
        match self.state {
            State::Closed => true,
            State::Resting(Until::Time(at)) => turn.has_come(at),
            _ => false,
        }
    }

    /// Takes the end of the open watch. Says whether it had lasted.
    pub fn ended(&mut self, end: WatchEnd, turn: &mut Turn) -> bool {
        let State::Open { since, .. } = self.state else {
            return false;
        };
        let lasted = turn.now.saturating_sub(since) >= LASTED;
        if lasted {
            self.rests = 0;
        }
        // A computer that says "open it again" each time would otherwise be asked hundreds of times a minute.
        let twice_early = !lasted && self.ended_early;
        self.ended_early = !lasted;
        self.state = match end {
            WatchEnd::Restarted | WatchEnd::Moved if !twice_early => State::Closed,
            WatchEnd::TooLarge => State::Resting(Until::NextSession),
            WatchEnd::NotAllowed => State::Resting(Until::Allowed),
            _ => {
                self.rests = self.rests.saturating_add(1);
                let wait = turn.wait(self.rests, LONGEST_REST);
                State::Resting(Until::Time(turn.now.saturating_add(wait)))
            }
        };
        lasted
    }

    /// Counts a notice that can't be read. Says whether there were too many.
    pub fn is_garbled(&mut self, now: Millis) -> bool {
        self.garbled
            .retain(|at| now.saturating_sub(*at) < GARBLED_WITHIN);
        self.garbled.push(now);
        let too_many = self.garbled.len() >= GARBLED;
        if too_many {
            self.garbled.clear();
        }
        too_many
    }
}
