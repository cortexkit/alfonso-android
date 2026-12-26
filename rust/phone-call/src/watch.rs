//! The watch at the computer: what it does for the call, and when it has ended it.
//!
//! The call goes on without it. Sound and pictures never go through the computer.

use crate::events::{Action, ComputerId, Millis, WatchId};
use crate::limits::{UNKNOWN_CALL_AGAIN, WATCH_PAUSES};
use crate::turn::Turn;
use crate::wire;

#[derive(Debug, Default)]
pub(crate) struct Watch {
    open: Option<WatchId>,
    not_before: Option<Millis>,
    /// How many have ended in a row without a word.
    vain: usize,
    /// The computer has said that it doesn't know the call, and nothing else since.
    is_unknown: bool,
}

impl Watch {
    pub fn go_on(&mut self, call: &str, computer: ComputerId, is_here: bool, turn: &mut Turn) {
        if self.open.is_some() || !is_here || self.not_before.is_some_and(|at| !turn.has_come(at)) {
            return;
        }
        let watch = turn.watch_number();
        self.open = Some(watch);
        self.not_before = None;
        turn.act(Action::OpenWatch {
            watch,
            computer,
            request: wire::watch(call),
        });
    }

    pub fn is(&self, watch: WatchId) -> bool {
        self.open == Some(watch)
    }

    /// It has said something that can be read, so it works.
    pub fn works(&mut self) {
        self.vain = 0;
        self.is_unknown = false;
    }

    /// It has ended. Says whether the computer really doesn't know the call.
    #[must_use]
    pub fn ended(&mut self, code: Option<&str>, turn: &Turn) -> bool {
        self.open = None;
        if code == Some("unknown_call") {
            self.not_before = Some(turn.after(UNKNOWN_CALL_AGAIN));
            return std::mem::replace(&mut self.is_unknown, true);
        }
        let pause = WATCH_PAUSES[self.vain.min(WATCH_PAUSES.len() - 1)];
        self.vain += 1;
        self.not_before = Some(turn.after(pause));
        false
    }

    /// The session is gone, and the watch with it.
    pub fn session_down(&mut self) {
        self.open = None;
    }

    /// There's a new session. A computer that didn't know the call gets its time all the same.
    pub fn session_up(&mut self) {
        self.open = None;
        self.vain = 0;
        if !self.is_unknown {
            self.not_before = None;
        }
    }

    pub fn close(&mut self, turn: &mut Turn) {
        if let Some(watch) = self.open.take() {
            turn.act(Action::CloseWatch(watch));
        }
    }
}
