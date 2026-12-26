//! What Google's voice asks: it's passed on to the computer, and the answer goes back.
//!
//! **Each question gets exactly one answer within 15 seconds,** whatever is broken. Without one the voice begins to invent things.
//! The computer runs each id once and gives its first answer again, so a question whose answer was lost can go once more.
//!
//! One tool needs more than that. With `check_replies` the voice fetches what the Fonso has answered, and the computer counts it as
//! given out as soon as it has run the question. If that result is lost for all 15 seconds, the next check, under its own id, would
//! bring nothing, and nobody would ever say the answer. So the old question goes on here, and the next check gets its result.

use std::collections::{BTreeSet, VecDeque};
use std::fmt;

use serde_json::value::RawValue;

use super::lines::{Lines, Place};
use super::outbox::Outbox;
use super::reports::Reports;
use super::said::Asked;
use crate::errand::Errand;
use crate::events::{Answer, AskId, ComputerId, How, Millis, Outcome};
use crate::limits::{KEPT_AGAIN, LARGEST_ARGUMENTS, QUESTION, SOON, UNREACHED};
use crate::turn::Turn;
use crate::wire::{self, ToolAnswer};

// What the phone itself tells the voice. It's for the voice, which puts it into its own words, and not for the person. Both apps say
// the same.
const UNREACHABLE: &str = "The computer can't be reached right now.";
const PART_LOST: &str =
    "Not passed on: part of what the person said was lost. Ask them to say it again.";
const NOT_CONFIRMED: &str = "Delivery not confirmed.";
const LOOKUP_TIMED_OUT: &str = "Lookup timed out. Offer to look into it properly instead.";
const LOOKUP_FAILED: &str = "The lookup failed.";
/// With "not available" the voice would stop asking, and the person would never hear the answer.
const LOOK_AGAIN: &str = "Couldn't look for an answer just now. Check again in a moment.";
const NOT_AVAILABLE: &str = "That tool isn't available.";

/// Passes on what the person has said.
const HAND_OFF: &str = "hand_off";
/// Fetches what the Fonso has answered since the last time.
const CHECK_REPLIES: &str = "check_replies";

/// Why the phone itself gives the answer.
#[derive(Clone, Copy)]
enum Without {
    /// Nothing has come in time.
    Time,
    /// The computer has refused it, its answer can't be read, or the question can't be passed on.
    Success,
}

fn own_answer(name: &str, without: Without) -> &'static str {
    match (name, without) {
        ("ask", Without::Time) => LOOKUP_TIMED_OUT,
        ("ask", Without::Success) => LOOKUP_FAILED,
        (HAND_OFF, _) => NOT_CONFIRMED,
        (CHECK_REPLIES, _) => LOOK_AGAIN,
        _ => NOT_AVAILABLE,
    }
}

/// A question that isn't settled yet.
struct Question {
    id: String,
    name: String,
    arguments: Box<RawValue>,
    /// Where it stands among the lines, for what is to be passed on.
    place: Place,
    came: Millis,
    errand: Errand,
    /// The computer may have got it.
    may_have_left: bool,
    /// The voice has its answer. A question can go on here all the same, because the computer may still be about to run it.
    is_answered: bool,
    /// The voice was told to check again, and this one still goes to the computer until its result is there.
    is_kept: bool,
}

impl Question {
    fn until(&self) -> Millis {
        self.came.saturating_add(QUESTION)
    }

    fn passes_on(&self) -> bool {
        self.name == HAND_OFF
    }

    fn answer(&mut self, text: &str, is_error: bool, outbox: &mut Outbox) {
        if !std::mem::replace(&mut self.is_answered, true) {
            outbox.answers(&self.id, &self.name, text, is_error);
        }
    }
}

#[derive(Default)]
pub(super) struct Tools {
    /// Every id that has come in this call.
    known: BTreeSet<String>,
    open: Vec<Question>,
    /// What came for the kept ones. Each goes to one check that hasn't left yet.
    kept_results: VecDeque<String>,
    /// Since when there's no session with the computer.
    alone_since: Option<Millis>,
}

/// Without what is asked.
impl fmt::Debug for Tools {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Tools({} of {})", self.open.len(), self.known.len())
    }
}

impl Tools {
    /// Google's voice asks something. The same id again is the same question, whatever it says this time.
    pub fn take(&mut self, asked: Asked, came: Millis, place: Place, outbox: &mut Outbox) {
        let Asked {
            id,
            name,
            arguments,
        } = asked;
        if !self.known.insert(id.clone()) {
            return;
        }
        let Some(arguments) = arguments.filter(|it| it.get().len() <= LARGEST_ARGUMENTS) else {
            return outbox.answers(&id, &name, own_answer(&name, Without::Success), true);
        };
        self.open.push(Question {
            id,
            name,
            arguments,
            place,
            came,
            errand: Errand::default(),
            may_have_left: false,
            is_answered: false,
            is_kept: false,
        });
    }

    /// Gives the answers that are due without the computer, and forgets what is settled.
    pub fn look(&mut self, is_here: bool, lines: &mut Lines, outbox: &mut Outbox, turn: &mut Turn) {
        if is_here {
            self.alone_since = None;
        } else {
            self.alone_since.get_or_insert(turn.now.steady);
        }
        for question in &mut self.open {
            if let Some(ask) = question.errand.is_lost(turn) {
                question.errand.ended(ask);
                question.may_have_left = true;
            }
            if question.is_answered {
                continue;
            }
            let has_left = question.may_have_left || question.errand.is_out();
            // One that has left gets its own answer: the computer gives that out only once, too.
            if question.name == CHECK_REPLIES
                && !has_left
                && let Some(text) = self.kept_results.pop_front()
            {
                question.answer(&text, false, outbox);
                continue;
            }
            if question.passes_on() && !has_left && lines.takes_loss_before(question.place) {
                question.answer(PART_LOST, true, outbox);
                continue;
            }
            if turn.is_overdue(question.until()) {
                let text = own_answer(&question.name, Without::Time);
                question.answer(text, true, outbox);
                question.is_kept = question.name == CHECK_REPLIES && has_left;
                continue;
            }
            if let Some(since) = self.alone_since.filter(|_| !has_left)
                && turn.is_overdue(since.max(question.came) + UNREACHED)
            {
                question.answer(UNREACHABLE, true, outbox);
            }
        }
        self.open.retain(|question| {
            !question.is_answered || question.is_kept || question.errand.is_out()
        });
    }

    /// Where the first thing stands that is to be passed on and isn't settled. What the person began to say behind it belongs to
    /// the next one, so it isn't reported before.
    pub fn passes_on_at(&self) -> Option<Place> {
        let mut open = self.open.iter();
        open.find(|question| question.passes_on())
            .map(|question| question.place)
    }

    /// Sends what can go.
    pub fn go_on(
        &mut self,
        call: &str,
        computer: ComputerId,
        is_here: bool,
        lines: &Lines,
        reports: &mut Reports,
        turn: &mut Turn,
    ) {
        let first = self.passes_on_at();
        for question in &mut self.open {
            let left = match question.is_kept {
                true => QUESTION,
                false if question.is_answered => continue,
                false => question.until().saturating_sub(turn.now.steady),
            };
            if left <= 0 {
                continue;
            }
            if question.passes_on() && !question.may_have_left && !question.errand.is_out() {
                // One after another, and each only when the computer has everything that was begun before it: it passes on what
                // stands in the reports.
                let is_ready = first == Some(question.place)
                    && !lines.goes_on_before(question.place)
                    && reports.has_all_before(question.place);
                if !is_ready {
                    continue;
                }
            }
            if question.errand.is_due(turn) && is_here {
                // Always the real one. A computer that sees the question only after the 15 seconds gives nothing out for it.
                let elapsed = turn.now.steady - question.came;
                let request = wire::tool_call(
                    call,
                    &question.id,
                    &question.name,
                    &question.arguments,
                    elapsed,
                );
                question
                    .errand
                    .send(computer, request, How::Change, left, turn);
            }
        }
    }

    /// Takes the end of a send. `false` if it isn't one of these.
    pub fn ended(
        &mut self,
        ask: AskId,
        outcome: &Outcome,
        outbox: &mut Outbox,
        turn: &Turn,
    ) -> bool {
        let is_it = |question: &mut Question| question.errand.ended(ask).is_some();
        let Some(at) = self.open.iter_mut().position(is_it) else {
            return false;
        };
        let question = &mut self.open[at];
        match outcome {
            Outcome::Ran(answer) => {
                let read = match answer {
                    Answer::Body(bytes) => wire::read_tool_answer(bytes),
                    Answer::Refused { .. } => None,
                };
                if std::mem::take(&mut question.is_kept) {
                    let text = read.filter(|read| !read.is_error).map(|read| read.text);
                    self.kept_results.extend(text);
                    return true;
                }
                let ToolAnswer { text, is_error } = read.unwrap_or_else(|| ToolAnswer {
                    text: own_answer(&question.name, Without::Success).to_owned(),
                    is_error: true,
                });
                question.answer(&text, is_error, outbox);
                return true;
            }
            // One that was never there has taken nothing from the next check.
            Outcome::DidNotRun => question.is_kept &= question.may_have_left,
            // The same question again brings the same answer.
            Outcome::Unknown | Outcome::LeftOut => question.may_have_left = true,
        }
        let pause = if question.is_kept { KEPT_AGAIN } else { SOON };
        question.errand.rests_until(turn.after(pause));
        true
    }

    /// There's a new session.
    pub fn try_again(&mut self) {
        for question in &mut self.open {
            question.errand.needs_no_pause();
        }
    }

    /// The call is over, and nobody waits for an answer any more.
    pub fn close(&mut self) {
        self.open.clear();
        self.kept_results.clear();
    }
}
