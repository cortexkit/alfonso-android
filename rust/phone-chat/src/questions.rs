//! How the questions ended that rows name.
//!
//! The list of what waits for the person has the first word: a question in it is open, and nothing is read about it. Of any other one only
//! its own record says how it stands, and that is read when a row on the screen names it.
//!
//! - **How a question ended never changes,** so it's read once. Only a form can be opened again, by another round. Then the list has it
//!   again, and what was read before is forgotten.
//! - **While another Fonso has it, that can change,** and no list says so. The call that has asked it records that it's over, and then it's
//!   read again. Or it comes into the person's list, because that Fonso has passed it on.
//! - **That a question isn't there is said by one computer only.** A Fonso that moves takes its questions along, and a reading that is on its
//!   way then finds nothing at the old computer. So when the chat is at another one, it's read there once more.
//! - **A record that is open without either of the two** is only on its way from one list to another. It counts as a failure: both are read
//!   again after a pause.
//!
//! What was read belongs to all chats and stays until the app ends. It isn't stored: after a start only a few are on the screen.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, VecDeque};

use alfonso_chat::ask_calls::{Closing, Ended, Recipient, Standing};
use phone_question::{Outcome, OutcomeStands};
use phone_wire::ask_get;

use crate::asking::Calls;
use crate::events::{Address, ComputerId, Failure, Millis, Number, Service, Waiting};
use crate::names;
use crate::turn::{SECOND, Turn};

/// What couldn't be read is read again after so long.
const AGAIN_AFTER: Millis = 30 * SECOND;

/// So many are read at the same time, so that a page full of old questions takes no place from what the person does next.
const AT_ONCE: usize = 4;

/// So many are remembered. It's far more than any screen shows.
const MOST: usize = 500;

/// A record that is being read.
#[derive(Debug)]
struct Reading {
    question: String,
    computer: ComputerId,
}

#[derive(Debug, Default)]
pub(crate) struct Questions {
    /// Whether each waits for the person. One that isn't in here has never been looked for in the list.
    waits: HashMap<String, bool>,
    /// The computers whose list of what waits is there. Without the list, every question would look as if it had ended.
    lists: BTreeSet<ComputerId>,
    /// What the records say, each with the computer that was asked: how a question ended, or which other Fonso has it.
    read: HashMap<String, (Standing, ComputerId)>,
    /// The names in `read`, the oldest first.
    in_order: VecDeque<String>,
    /// Those that another Fonso had, and whose call has said since that they are over. The rows say it while they are made, and nothing can
    /// be changed then.
    over: RefCell<BTreeSet<String>>,
    /// Those that mustn't be read before a moment, each with the computer that was asked.
    again: HashMap<String, (ComputerId, Millis)>,
    asking: Calls<Reading>,
}

impl Questions {
    /// How it stands, as far as anybody has said it. `None` if nobody has looked for it in the list yet.
    pub fn standing(&self, question: &str) -> Option<Standing> {
        match self.waits.get(question)? {
            true => Some(Standing::Open),
            false => {
                let read = self.read.get(question);
                Some(read.map_or(Standing::Checking, |(standing, _)| standing.clone()))
            }
        }
    }

    /// The call that has asked it says that it's over.
    pub fn is_over(&self, question: &str) {
        if matches!(self.read.get(question), Some((Standing::With(_), _))) {
            self.over.borrow_mut().insert(question.to_owned());
        }
    }

    /// Takes in what waits for the person, and says which questions stand otherwise now.
    pub fn wait(&mut self, waiting: Waiting, turn: &mut Turn) -> Vec<String> {
        self.lists = waiting.lists;
        let mut others = Vec::new();
        for (question, waits) in waiting.questions {
            let before = self.standing(&question);
            if waits {
                self.forget(&question);
                self.asking
                    .give_up_those(|reading| reading.question == question, turn);
            }
            self.waits.insert(question.clone(), waits);
            if self.standing(&question) != before {
                others.push(question);
            }
        }
        others
    }

    fn forget(&mut self, question: &str) {
        if self.read.remove(question).is_some() {
            self.in_order.retain(|its| its != question);
        }
        self.over.get_mut().remove(question);
        self.again.remove(question);
    }

    /// Whether its record has to be read at this computer, now that a row on the screen names it.
    fn is_due(&self, question: &str, computer: ComputerId) -> bool {
        let is_unknown = match self.read.get(question) {
            None => true,
            Some((Standing::With(_), _)) => self.over.borrow().contains(question),
            Some((Standing::Ended(Ended::Pruned), asked)) => *asked != computer,
            Some(_) => false,
        };
        is_unknown
            && self.waits.get(question) == Some(&false)
            && !self.again.contains_key(question)
            && !self.asking.has(|reading| reading.question == question)
    }

    /// Whether a page of this computer can have something read just now.
    pub fn can_read(&self, computer: ComputerId) -> bool {
        self.lists.contains(&computer) && self.asking.count() < AT_ONCE
    }

    /// Reads those that are missing of these, which are on the screen, the first ones first.
    pub fn read<'a>(
        &mut self,
        on_screen: impl IntoIterator<Item = &'a str>,
        at: &Address,
        turn: &mut Turn,
    ) {
        let Some((computer, _)) = turn.session(Some(at)) else {
            return;
        };
        for question in on_screen {
            if !self.can_read(computer) {
                return;
            }
            if self.is_due(question, computer) {
                let reading = Reading {
                    question: question.to_owned(),
                    computer,
                };
                let what = (Service::Prefrontal, names::QUESTION);
                (self.asking).ask(reading, Some(at), what, ask_get(question), None, turn);
            }
        }
    }

    /// Takes the answer to a reading, and says which question stands otherwise now. `None` when it was no reading of this module.
    pub fn answer(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        turn: &mut Turn,
    ) -> Option<Vec<String>> {
        let reading = self.asking.answered(number, turn)?;
        let outcome = result
            .as_ref()
            .ok()
            .and_then(|body| Outcome::read(body, &reading.question).ok());
        let stands = outcome
            .and_then(|outcome| outcome.map_or(Some(Standing::Ended(Ended::Pruned)), stands));
        Some(self.hears(reading, stands, turn.now.display))
    }

    /// The same when the answer has taken too long.
    pub fn too_slow(&mut self, number: Number, turn: &mut Turn) -> Option<Vec<String>> {
        let reading = self.asking.too_slow(number, turn)?;
        Some(self.hears(reading, None, turn.now.display))
    }

    /// `stands` is `None` for a reading that has failed, and for a record that says neither of an end nor of another Fonso.
    fn hears(&mut self, reading: Reading, stands: Option<Standing>, now: Millis) -> Vec<String> {
        let Reading { question, computer } = reading;
        let is_with_a_fonso = matches!(stands, Some(Standing::With(_)));
        // Its call has said that it's over, and the record doesn't have the answer yet.
        let is_early = is_with_a_fonso && self.over.get_mut().contains(&question);
        if stands.is_none() || is_early {
            (self.again).insert(question.clone(), (computer, now + AGAIN_AFTER));
        }
        let Some(stands) = stands else {
            return Vec::new();
        };
        if !is_with_a_fonso {
            self.over.get_mut().remove(&question);
        }
        let before = self.read.insert(question.clone(), (stands, computer));
        if before.is_none() {
            self.in_order.push_back(question.clone());
        }
        while self.in_order.len() > MOST {
            if let Some(oldest) = self.in_order.pop_front() {
                self.read.remove(&oldest);
                self.over.get_mut().remove(&oldest);
            }
        }
        let now = self.read.get(&question);
        let is_other = before.as_ref().map(|its| &its.0) != now.map(|its| &its.0);
        is_other.then_some(question).into_iter().collect()
    }

    /// The last session with this computer is over, or there's a new one. Whatever has failed there can go well now.
    pub fn session(&mut self, computer: ComputerId) {
        self.asking.session_is_over(computer);
        self.again.retain(|_, (its, _)| *its != computer);
    }

    /// Nobody looks at a page any more.
    pub fn rest(&mut self, turn: &mut Turn) {
        self.asking.give_up(turn);
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let again = self.again.values().map(|(_, at)| *at);
        again.chain(self.asking.wake_at()).min()
    }

    pub fn tick(&mut self, turn: &mut Turn) {
        self.asking.tick(turn);
        let now = turn.now.display;
        self.again.retain(|_, (_, at)| *at > now);
    }
}

/// What a record says of a question that isn't in the person's list. `None` when it still waits for the person.
fn stands(outcome: Outcome) -> Option<Standing> {
    let recipient = outcome.recipient.map(|its| Recipient {
        agent: its.fonso.map(|fonso| fonso.as_str().to_owned()),
        name: its.name,
    });
    let closing = match outcome.stands {
        OutcomeStands::Open => return recipient.map(Standing::With),
        OutcomeStands::Answered { at, is_delivered } => Closing::Answered {
            at,
            delivered: is_delivered,
        },
        OutcomeStands::Dismissed { at, note } => Closing::Dismissed { at, note },
        OutcomeStands::Canceled { at, why } => Closing::Cancelled { at, cause: why },
        OutcomeStands::WentAhead { at, with } => Closing::Proceeded { at, with },
    };
    Some(Standing::Ended(Ended::Closed {
        closing,
        answer: outcome.answer,
        options: outcome.options,
        form: outcome.is_form,
        recipient,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oldest_is_forgotten_when_there_are_too_many() {
        let mut questions = Questions::default();
        let name = |nth: usize| format!("ask_{nth}");
        for nth in 0..=MOST {
            questions.waits.insert(name(nth), false);
            let reading = Reading {
                question: name(nth),
                computer: ComputerId(1),
            };
            let others = questions.hears(reading, Some(Standing::Ended(Ended::Pruned)), 0);
            assert_eq!(others, [name(nth)]);
        }
        assert_eq!(questions.read.len(), MOST);
        let is_due = |nth| questions.is_due(&name(nth), ComputerId(1));
        assert!(is_due(0) && !is_due(1) && !is_due(MOST));
    }
}
