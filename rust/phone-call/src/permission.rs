//! The permission of the computer for one call: `head_reader.grant`, again and again, and `head_reader.end` when no call has
//! used it.

use crate::errand::Errand;
use crate::events::{Answer, AskId, CallNumber, ComputerId, How, Millis, Outcome};
use crate::limits::{
    PERMISSION, PERMISSION_AT_THE_COMPUTER, RENEW, RENEW_AGAIN, SEND, SOON, growing,
};
use crate::turn::Turn;
use crate::wire::{self, Refusal};

#[derive(Debug, Default)]
pub(crate) struct Permission {
    errand: Errand,
    /// It holds until this moment. `None` before the first one.
    until: Option<Millis>,
    /// When the last request left that the computer may have granted.
    last: Option<Millis>,
}

/// What changes the permission of one Fonso goes in turn.
fn lane(fonso: &str) -> How {
    How::ChangeInTurn(format!("call permission {fonso}"))
}

impl Permission {
    /// The end of the permission that there is, or a moment that is always over.
    pub fn until(&self) -> Millis {
        self.until.unwrap_or(Millis::MIN)
    }

    pub fn holds(&self, turn: &Turn) -> bool {
        turn.now.steady < self.until()
    }

    /// Whether there was one and it's over.
    pub fn is_over(&self, turn: &mut Turn) -> bool {
        self.until.is_some_and(|until| turn.is_overdue(until))
    }

    /// Asks for the first one, or for the next.
    pub fn go_on(
        &mut self,
        call: &str,
        fonso: &str,
        computer: ComputerId,
        is_here: bool,
        turn: &mut Turn,
    ) {
        // The computer renews none that is over there, so nothing is asked any more once this one is.
        let is_over = self.until.is_some() && !self.holds(turn);
        if is_over || !self.errand.is_due(turn) || !is_here {
            return;
        }
        self.errand
            .send(computer, wire::grant(call, fonso), lane(fonso), SEND, turn);
    }

    pub fn is_lost(&mut self, turn: &mut Turn) -> Option<AskId> {
        self.errand.is_lost(turn)
    }

    /// Takes the end of a request. `None` if it isn't one of these. A refusal comes back when it ends the call.
    pub fn ended(
        &mut self,
        ask: AskId,
        outcome: &Outcome,
        call: &str,
        fonso: &str,
        turn: &mut Turn,
    ) -> Option<Result<(), Refusal>> {
        // The computer counts from when it handles a request, and nobody here knows when that was. So the phone counts from
        // when the request left, and a slow answer makes the permission shorter and never longer.
        let sent = self.errand.ended(ask)?;
        let again = if self.until.is_some() {
            RENEW_AGAIN
        } else {
            SOON
        };
        match outcome {
            Outcome::Ran(Answer::Body(bytes)) if wire::is_granted(bytes, call, fonso) => {
                self.last = Some(sent);
                self.until = Some(sent.saturating_add(PERMISSION));
                self.errand.rests_until(sent.saturating_add(RENEW));
                return Some(Ok(()));
            }
            Outcome::Ran(Answer::Refused { code, detail }) => {
                let refusal = Refusal::read(code.clone(), detail.as_deref());
                if self.until.is_none() || !refusal.is_only_for_now() {
                    return Some(Err(refusal));
                }
            }
            // It may have granted it, or it says something that nobody understands.
            Outcome::Ran(Answer::Body(_)) | Outcome::Unknown | Outcome::LeftOut => {
                self.last = Some(sent);
            }
            Outcome::DidNotRun => {}
        }
        self.errand.rests_until(turn.after(again));
        Some(Ok(()))
    }

    /// There's a new session.
    pub fn try_again(&mut self) {
        // While one holds, the pause says when the next one is asked for. That has nothing to do with the session.
        if self.until.is_none() {
            self.errand.needs_no_pause();
        }
    }

    /// What has to be given back when no call has used it: whatever the computer has granted, and also what it may have granted
    /// without the phone knowing it.
    pub fn give_back(
        self,
        call: CallNumber,
        fonso: String,
        computer: ComputerId,
        turn: &Turn,
    ) -> Option<GiveBack> {
        // One that is still out may be handled at any time. The one that gives it back goes behind it.
        let last = if self.errand.is_out() {
            turn.now.steady
        } else {
            self.last?
        };
        Some(GiveBack {
            call,
            fonso,
            computer,
            until: last.saturating_add(PERMISSION_AT_THE_COMPUTER),
            vain: 0,
            errand: Errand::default(),
        })
    }
}

/// A permission that no call has used. It isn't written down, because it's over at the computer two minutes later by itself.
#[derive(Debug)]
pub(crate) struct GiveBack {
    call: CallNumber,
    fonso: String,
    pub computer: ComputerId,
    until: Millis,
    vain: u32,
    errand: Errand,
}

impl GiveBack {
    /// Sends it if it can go. Says whether it's still of use.
    pub fn go_on(&mut self, is_here: bool, turn: &mut Turn) -> bool {
        if let Some(ask) = self.errand.is_lost(turn) {
            self.ended(ask, &Outcome::Unknown, turn);
        }
        if self.errand.is_out() {
            return true;
        }
        if turn.has_come(self.until) {
            return false;
        }
        if is_here && self.errand.is_due(turn) {
            let request = wire::give_back(&self.call.id(), &self.fonso);
            self.errand
                .send(self.computer, request, lane(&self.fonso), SEND, turn);
        }
        true
    }

    /// Takes the end of a send. `None` if it isn't this one's, and otherwise whether it's still of use. Whatever the computer
    /// answers settles it: it has ended the permission, or it doesn't have it.
    pub fn ended(&mut self, ask: AskId, outcome: &Outcome, turn: &mut Turn) -> Option<bool> {
        self.errand.ended(ask)?;
        if let Outcome::Ran(_) | Outcome::LeftOut = outcome {
            return Some(false);
        }
        self.vain += 1;
        self.errand
            .rests_until(turn.after(growing(SOON, RENEW_AGAIN, self.vain)));
        Some(true)
    }

    pub fn try_again(&mut self) {
        self.errand.needs_no_pause();
    }
}
