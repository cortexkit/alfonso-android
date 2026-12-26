//! Finds the question: which computer is asked, when again, and when it's certain that none has it.
//!
//! **Nobody is asked while the app is in the back.** The search stands still then, and the return begins it anew. In front the
//! pauses grow as long as nothing new is known, and any news makes them short again.

use std::collections::BTreeMap;

use phone_merge::{ComputerKey, Millis};
use phone_views::Reach;

use crate::{
    events::{Action, Around, ReadingId},
    limits::{READ_AGAIN, READING, pause},
    turn::Turn,
};

/// The search for one answer.
#[derive(Debug, Default)]
pub(crate) struct Look {
    wanted: Option<Wanted>,
    reading: Option<Reading>,
    /// What each computer has said since the search began.
    said: BTreeMap<ComputerKey, Said>,
    /// The computer that has said no last.
    last_no: Option<ComputerKey>,
    /// How many readings in a row have brought nothing at each computer, and under `None` how often all of them have said no
    /// and had to be asked once more.
    in_vain: BTreeMap<Option<ComputerKey>, u32>,
}

#[derive(Debug)]
struct Wanted {
    first: Option<ComputerKey>,
    /// The others are asked only when the first one says that it doesn't have the question. A copy that another computer
    /// has kept says nothing about an answer that went to this one.
    only_after_no: bool,
    /// One try is enough: the watch behind the list tells of every change anyway.
    once: bool,
    not_before: Option<Millis>,
    /// All have said no, although the question has to be somewhere. They are asked once more at this moment.
    pause: Option<Millis>,
    /// All have said no once. Those that weren't the last one to say it are asked again: while the last one was asked, the
    /// question can have moved from that one to them.
    is_second_round: bool,
}

#[derive(Debug)]
struct Reading {
    number: ReadingId,
    computer: ComputerKey,
    until: Millis,
    /// How often a row had come or the record had changed when the reading began.
    changes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Said {
    /// There is no such question.
    No,
    /// Nothing. It's asked again at this moment, if it's there.
    Nothing { again: Millis },
}

/// How to look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum How {
    /// At the first computer, once.
    Once,
    /// At the first computer until it answers, and at the others if it says no.
    UntilCertain,
    /// At all of them, the first one first.
    Everywhere,
}

/// Where the search stands.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Found {
    /// It goes on.
    NotYet,
    /// None of the computers has it.
    Nowhere,
    /// Somebody doesn't answer: this computer, if there is only one to name.
    Silent(Option<ComputerKey>),
}

/// An answer that counts.
pub(crate) struct Counts {
    pub computer: ComputerKey,
    pub changes: u64,
}

impl Look {
    /// Begins a new search. What an older reading says doesn't count any more, because it may have been answered before
    /// the reason for this one.
    pub fn begin(&mut self, how: How, first: Option<ComputerKey>, not_before: Option<Millis>) {
        self.reading = None;
        self.said.clear();
        self.wanted = Some(Wanted {
            first,
            only_after_no: how != How::Everywhere,
            once: how == How::Once,
            not_before,
            pause: None,
            is_second_round: false,
        });
        self.last_no = None;
    }

    /// All have said no, and it can't be so. They are asked once more after a pause.
    pub fn begin_again(&mut self, first: Option<ComputerKey>, turn: &mut Turn) {
        let at = self.next_try(None, turn);
        self.begin(How::UntilCertain, first, None);
        if let Some(wanted) = &mut self.wanted {
            wanted.pause = Some(at);
        }
        // Now it hasn't come, but the machine has to be woken for it.
        turn.has_come(at);
    }

    /// Another reading of this computer, or of all of them, was in vain. Gives the moment of the next one.
    fn next_try(&mut self, computer: Option<ComputerKey>, turn: &Turn) -> Millis {
        let readings = self.in_vain.entry(computer).or_default();
        *readings = readings.saturating_add(1);
        turn.after(pause(*readings))
    }

    /// Something new is known, or the person does something. Whatever waits comes soon, and the pauses begin anew.
    pub fn has_news(&mut self, turn: &Turn) {
        self.in_vain.clear();
        let soon = turn.after(READ_AGAIN);
        for said in self.said.values_mut() {
            if let Said::Nothing { again } = said {
                *again = soon.min(*again);
            }
        }
        if let Some(pause) = self
            .wanted
            .as_mut()
            .and_then(|wanted| wanted.pause.as_mut())
        {
            *pause = soon.min(*pause);
        }
    }

    /// The app is in front again. What was said before counts no more: it can be from yesterday. `keeps_waiting` leaves the moment
    /// before which nobody may be asked as it is.
    pub fn returns(&mut self, keeps_waiting: bool, turn: &Turn) {
        self.in_vain.clear();
        self.said.clear();
        self.last_no = None;
        // Its answer was lost while the app stood still.
        self.reading
            .take_if(|reading| reading.until <= turn.now.steady);
        if let Some(wanted) = &mut self.wanted {
            wanted.pause = None;
            wanted.is_second_round = false;
            if !keeps_waiting {
                wanted.not_before = None;
            }
        }
    }

    pub fn end(&mut self) {
        self.wanted = None;
        self.reading = None;
        self.said.clear();
    }

    pub fn is_wanted(&self) -> bool {
        self.wanted.is_some()
    }

    /// Whether the search goes on until something is certain.
    pub fn is_until_certain(&self) -> bool {
        self.wanted.as_ref().is_some_and(|wanted| !wanted.once)
    }

    /// Asks again at once whoever hasn't answered.
    pub fn hurry(&mut self) {
        self.said.retain(|_, said| *said == Said::No);
        if let Some(wanted) = &mut self.wanted {
            wanted.not_before = None;
            wanted.pause = None;
        }
    }

    /// Whatever this computer has said doesn't count any more.
    pub fn forgets(&mut self, computer: &ComputerKey) {
        self.said.remove(computer);
    }

    /// This computer is there again.
    pub fn is_back(&mut self, computer: &ComputerKey) {
        if self
            .said
            .get(computer)
            .is_some_and(|said| *said != Said::No)
        {
            self.said.remove(computer);
        }
        if let Some(wanted) = &mut self.wanted
            && wanted.first.as_ref() == Some(computer)
        {
            wanted.not_before = None;
            wanted.pause = None;
        }
    }

    /// Whether this is the reading that the search waits for.
    pub fn takes(&mut self, number: ReadingId) -> Option<Counts> {
        let reading = self.reading.take_if(|reading| reading.number == number)?;
        Some(Counts {
            computer: reading.computer,
            changes: reading.changes,
        })
    }

    pub fn said_no(&mut self, computer: ComputerKey) {
        self.last_no = Some(computer.clone());
        self.said.insert(computer, Said::No);
    }

    pub fn said_nothing(&mut self, computer: ComputerKey, turn: &Turn) {
        if self.wanted.as_ref().is_some_and(|wanted| wanted.once) {
            return self.end();
        }
        let again = self.next_try(Some(computer.clone()), turn);
        self.said.insert(computer, Said::Nothing { again });
    }

    /// Does the next step.
    pub fn step(&mut self, around: &Around, changes: u64, turn: &mut Turn) -> Found {
        if let Some(reading) = &self.reading {
            if !turn.is_overdue(reading.until) {
                return Found::NotYet;
            }
            let computer = reading.computer.clone();
            self.reading = None;
            self.said_nothing(computer, turn);
        }
        let Some(wanted) = &self.wanted else {
            return Found::NotYet;
        };
        for at in [wanted.not_before, wanted.pause].into_iter().flatten() {
            if !turn.has_come(at) {
                return Found::NotYet;
            }
        }
        let is_first = |key: &ComputerKey| wanted.first.as_ref() == Some(key);
        let computers = around.computers.iter();
        let (first, others): (Vec<_>, Vec<_>) = computers.partition(|one| is_first(&one.key));
        let mut silent = Vec::new();
        let mut asks = None;
        for computer in first.into_iter().chain(others) {
            match self.said.get(&computer.key) {
                Some(Said::No) => continue,
                Some(Said::Nothing { again }) => {
                    if computer.reach == Reach::Answering && turn.has_come(*again) {
                        asks = Some(computer.key.clone());
                        break;
                    }
                    silent.push(&computer.key);
                }
                None => match computer.reach {
                    Reach::Answering => {
                        asks = Some(computer.key.clone());
                        break;
                    }
                    // In a few seconds it's one of the others.
                    Reach::Connecting { .. } => return Found::NotYet,
                    Reach::Silent { .. }
                    | Reach::Refused { .. }
                    | Reach::NotPaired { .. }
                    | Reach::TooOld { .. }
                    | Reach::Updating => {
                        silent.push(&computer.key);
                    }
                },
            }
            if wanted.only_after_no && is_first(&computer.key) {
                break;
            }
        }
        if let Some(computer) = asks {
            self.said.remove(&computer);
            let number = turn.reading_number();
            turn.act(Action::Read {
                reading: number,
                computer: computer.clone(),
            });
            let until = turn.after(READING);
            // Now it isn't overdue, but the machine has to be woken for it.
            turn.has_come(until);
            self.reading = Some(Reading {
                number,
                computer,
                until,
                changes,
            });
            return Found::NotYet;
        }
        if silent.is_empty() {
            let last = self.last_no.clone();
            let is_last = |key: &ComputerKey| last.as_ref() == Some(key);
            let has_others = (around.computers.iter()).any(|computer| !is_last(&computer.key));
            if let Some(wanted) = &mut self.wanted
                && has_others
                && !std::mem::replace(&mut wanted.is_second_round, true)
            {
                self.said.retain(|key, _| is_last(key));
                return self.step(around, changes, turn);
            }
            return Found::Nowhere;
        }
        if wanted.once {
            self.end();
            return Found::NotYet;
        }
        let first = silent.iter().find(|key| is_first(key));
        let only = silent.first().filter(|_| silent.len() == 1);
        Found::Silent(first.or(only).map(|key| (*key).clone()))
    }
}
