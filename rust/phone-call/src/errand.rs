//! Something that a computer is asked until there's an answer: one try at a time, and pauses between them.

use crate::events::{Action, AskId, ComputerId, How, Millis, Request};
use crate::limits::REPORT;
use crate::turn::Turn;

#[derive(Debug, Default)]
pub(crate) struct Errand {
    out: Option<Out>,
    /// The next try doesn't go before this moment.
    not_before: Option<Millis>,
}

#[derive(Clone, Copy, Debug)]
struct Out {
    ask: AskId,
    sent: Millis,
    /// After this moment it counts as lost, whatever is reported.
    until: Millis,
}

impl Errand {
    /// Whether the next try may go.
    pub fn is_due(&self, turn: &mut Turn) -> bool {
        self.out.is_none() && self.not_before.is_none_or(|at| turn.has_come(at))
    }

    pub fn is_out(&self) -> bool {
        self.out.is_some()
    }

    pub fn send(
        &mut self,
        computer: ComputerId,
        request: Request,
        how: How,
        time: Millis,
        turn: &mut Turn,
    ) {
        let ask = turn.ask_number();
        let until = turn.after(time + REPORT);
        self.not_before = None;
        self.out = Some(Out {
            ask,
            sent: turn.now.steady,
            until,
        });
        // If nothing else happens until then, somebody has to look.
        turn.has_come(until);
        turn.act(Action::Ask {
            ask,
            computer,
            request,
            how,
            time,
        });
    }

    /// The try with this number is over. Says when it left, or `None` if it isn't the one that is out.
    pub fn ended(&mut self, ask: AskId) -> Option<Millis> {
        let out = self.out.take_if(|out| out.ask == ask)?;
        Some(out.sent)
    }

    /// The try that is out and whose end nobody has reported, once it's too late for it.
    pub fn is_lost(&mut self, turn: &mut Turn) -> Option<AskId> {
        let out = self.out?;
        turn.is_overdue(out.until).then_some(out.ask)
    }

    /// Nobody waits for the try that is out any more. Returns its number.
    pub fn give_up(&mut self) -> Option<AskId> {
        self.out.take().map(|out| out.ask)
    }

    /// The next try goes at this moment.
    pub fn rests_until(&mut self, at: Millis) {
        self.not_before = Some(at);
    }

    /// There's a new session, so a pause that was made because of the old one is over.
    pub fn needs_no_pause(&mut self) {
        self.not_before = None;
    }
}
