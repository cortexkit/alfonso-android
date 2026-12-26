//! The one move that the page follows, and what its card says.
//!
//! **The word of the computer that the Fonso leaves counts.** It knows how the move ends, because it clears its own copy last. The other one
//! is asked for a single thing: whether it's stuck with what it has got, because the old one doesn't hear of that. But who has the
//! Fonso isn't in its record: from `published` on, the other computer can take it at any moment, and only the place of the Fonso says
//! whether it has.

use std::sync::Arc;

use phone_views::{ComputerKey, Millis};

use crate::page::{CardState, Mark, Service, Step, StepIs, StepNote, Stop, Stuck};
use crate::read::{Far, Record, StuckAs};

/// Where the Fonso is, by the computers that say it now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// On the computer that it leaves.
    Old,
    /// On the one that it goes to.
    New,
    /// On another one. So this move is history.
    Third,
    /// Nobody can say it.
    Unknown,
}

/// The line on which a move is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    /// The one with this number runs, and all before it are done.
    Runs(usize),
    /// So many are done. Which one runs, nobody can say now.
    Behind(usize),
    /// The app doesn't know the step.
    Unknown,
}

const LINES: [StepIs; 5] = [
    StepIs::Gathers,
    StepIs::Seals,
    StepIs::Waits,
    StepIs::HandsOver,
    StepIs::Clears,
];

/// The last line on which a move can be stopped.
const WAITS: usize = 2;
const HANDS_OVER: usize = 3;

/// What is known at this moment beside the record.
#[derive(Clone, Debug)]
pub(crate) struct Around {
    pub place: Place,
    /// The record is what the computer says now.
    pub is_now: bool,
    /// The other computer isn't connected.
    pub is_peer_away: bool,
    /// The other computer says now that it couldn't take the Fonso over, and which service it was.
    pub fork: Option<Option<Service>>,
    /// Whether the phone is paired with the other computer, if that can be said.
    pub is_paired: Option<bool>,
}

#[derive(Debug)]
pub(crate) struct Follow {
    /// The computer that the Fonso leaves.
    pub computer: ComputerKey,
    pub cut: Arc<str>,
    pub to: Option<Arc<str>>,
    pub to_name: Option<Arc<str>>,
    /// The last step that the computer has named. `None` until it has named one.
    far: Option<Far>,
    pub record: Option<Record>,
    /// The session in which it was heard of last, and whether that is still what the computer says.
    pub session: Option<u64>,
    pub is_new: bool,
    /// When the question was asked whose answer is the record.
    read_at: Millis,
    /// The person has seen it running since they opened the page. Otherwise its end is no news.
    pub was_seen: bool,
    /// The computer has said that it can't be stopped any more.
    pub is_too_late: bool,
    /// The old computer hands the Fonso over, or has said so once.
    hands_over: bool,
    /// The session in which the other computer has said last that it's stuck, and the service.
    pub fork: Option<(u64, Option<Service>)>,
}

impl Follow {
    /// One that was heard of before, and that nothing is known of now.
    pub fn again(computer: ComputerKey, cut: Arc<str>) -> Self {
        Self {
            computer,
            cut,
            to: None,
            to_name: None,
            far: None,
            record: None,
            session: None,
            is_new: false,
            read_at: Millis::MIN,
            was_seen: false,
            is_too_late: false,
            hands_over: false,
            fork: None,
        }
    }

    /// One that has just begun, by the answer to its start.
    pub fn begun(
        computer: ComputerKey,
        session: Option<u64>,
        cut: Arc<str>,
        to: Option<Arc<str>>,
        far: Far,
    ) -> Self {
        Self {
            to,
            far: Some(far),
            session,
            is_new: session.is_some(),
            was_seen: true,
            ..Self::again(computer, cut)
        }
    }

    pub fn is_over(&self) -> bool {
        self.far.is_some_and(Far::is_over)
    }

    /// The computer says how it stands. What was asked for before the last word is older than that, and an end is never taken back.
    pub fn takes(&mut self, record: Record, session: Option<u64>, asked_at: Millis) {
        if self.is_over() || asked_at < self.read_at {
            return;
        }
        self.to = record.peer.clone().or(self.to.take());
        self.to_name = record.peer_name.clone().or(self.to_name.take());
        self.far = Some(record.far);
        self.was_seen |= !record.far.is_over();
        (self.session, self.is_new) = (session, session.is_some());
        self.read_at = asked_at;
        self.record = Some(record);
    }

    /// Remembers that the Fonso is being handed over. From then on the other computer can be stuck with it.
    pub fn looks_at(&mut self, around: &Around) {
        self.hands_over |= self.line(around) == Line::Runs(HANDS_OVER);
    }

    /// Whether the other computer is asked. Once the old one clears its copy, or the move has ended, there's nothing to ask any more.
    pub fn asks_the_other(&self) -> bool {
        self.hands_over && self.far == Some(Far::Published)
    }

    fn line(&self, around: &Around) -> Line {
        let is_now = around.is_now;
        let (line, is_certain) = match self.far {
            Some(Far::Gathers) => (0, is_now),
            Some(Far::Sealed) => (1, is_now),
            Some(Far::Published) => match around.place {
                Place::Old => (WAITS, is_now),
                Place::New => (HANDS_OVER, is_now),
                Place::Third | Place::Unknown => (WAITS, false),
            },
            Some(Far::Clears) => (4, is_now),
            Some(Far::Arrived | Far::Stopped | Far::Elsewhere) | None => return Line::Unknown,
        };
        match is_certain {
            true => Line::Runs(line),
            false => Line::Behind(line),
        }
    }

    /// What stands below the steps. `is_underway` is a stop of this phone without an end, and `can_ask` says that the computer would take
    /// one.
    pub fn stop_row(&self, around: &Around, is_underway: bool, can_ask: bool) -> Stop {
        let (place, is_now) = (around.place, around.is_now);
        let Some(record) = self.record.as_ref().filter(|_| !self.is_over()) else {
            return Stop::Nothing;
        };
        if record.stuck.is_some() || around.fork.is_some() {
            return Stop::Nothing;
        }
        if is_underway || (record.is_stopping && is_now) {
            return Stop::Underway;
        }
        // Where the Fonso is decides about both, and so does a step that somebody understands.
        if !is_now || !matches!(place, Place::Old | Place::New) {
            return Stop::Nothing;
        }
        match self.line(around) {
            _ if place == Place::New || self.is_too_late => Stop::TooLate,
            Line::Runs(line) if line > WAITS => Stop::TooLate,
            Line::Runs(_) if can_ask => Stop::Offered,
            Line::Runs(_) | Line::Behind(_) | Line::Unknown => Stop::Nothing,
        }
    }

    /// `None` while there's nothing to show. `is_told` says that the lists name this move, too.
    pub fn state(&self, around: &Around, stop: Stop, is_told: bool) -> Option<CardState> {
        let record = self.record.as_ref();
        if self.is_over() {
            return self.end(record.filter(|_| self.was_seen)?, around);
        }
        let service = |record: &Record| record.hold.as_ref()?.service.clone();
        if let Some(record) = record.filter(|its| its.stuck == Some(StuckAs::Stop)) {
            return Some(CardState::StopIsStuck {
                service: service(record),
            });
        }
        if self.far.is_none() && !is_told {
            return None;
        }
        let stuck = record.and_then(|record| {
            Some(match (record.stuck?, service(record)) {
                (StuckAs::Fork, Some(service)) => Stuck::CouldntTakeOver(service),
                (StuckAs::BrokenWord, Some(service)) => Stuck::BrokeItsWord(service),
                _ => Stuck::WaitsForRepair,
            })
        });
        let fork = around.fork.clone();
        let fork = fork.map(|its| its.map_or(Stuck::WaitsForRepair, Stuck::CouldntTakeOver));
        Some(CardState::Moves {
            steps: match self.far {
                Some(_) => self.steps(around).into(),
                None => Arc::default(),
            },
            stuck: stuck.or(fork),
            stop,
        })
    }

    fn steps(&self, around: &Around) -> Vec<Step> {
        // The other computer has it and can't go on, wherever the lists say that it is.
        let line = match around.fork {
            Some(_) => Line::Runs(HANDS_OVER),
            None => self.line(around),
        };
        let steps = LINES.into_iter().enumerate().map(|(at, what)| {
            let (mark, note) = match line {
                Line::Runs(runs) if at == runs => self.present(at, around),
                Line::Runs(done) | Line::Behind(done) if at < done => (Mark::Done, None),
                _ => (Mark::None, None),
            };
            Step { what, mark, note }
        });
        steps.collect()
    }

    /// The line that runs.
    fn present(&self, at: usize, around: &Around) -> (Mark, Option<StepNote>) {
        let Some(record) = &self.record else {
            return (Mark::Runs, None);
        };
        if record.stuck.is_some() || around.fork.is_some() {
            return (Mark::Failed, None);
        }
        // Once somebody wants to stop it, nothing is waited for any more but that.
        if record.is_stopping {
            return (Mark::Runs, None);
        }
        let service = record.hold.as_ref().and_then(|its| its.service.clone());
        let note = match (&record.hold, service) {
            // A service that isn't ready is a reason of its own.
            (Some(hold), Some(service)) if hold.gets_ready => StepNote::GetsReady(service),
            (Some(_), Some(service)) => StepNote::WaitsFor(service),
            _ if at == WAITS && around.is_peer_away => StepNote::NotConnected,
            (Some(_), None) if at == WAITS => StepNote::CannotReachIt,
            (Some(_), None) => StepNote::Waits,
            (None, _) => return (Mark::Runs, None),
        };
        (Mark::Waits, Some(note))
    }

    /// The end, as long as nobody says that the Fonso is somewhere else by now.
    fn end(&self, record: &Record, around: &Around) -> Option<CardState> {
        match (record.far, around.place) {
            (Far::Arrived, Place::New | Place::Unknown) => Some(CardState::Moved {
                is_paired: around.is_paired,
                losses: record.losses.clone(),
                warnings: record.warnings.clone(),
            }),
            (Far::Stopped, Place::Old | Place::Unknown) => Some(CardState::Stopped {
                why: record.why.clone(),
                details: record.details.clone(),
            }),
            _ => None,
        }
    }
}
