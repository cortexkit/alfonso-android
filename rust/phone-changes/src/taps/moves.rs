//! A tap whose Fonso moves to another computer in the middle of it.
//!
//! What a person taps is about a Fonso, and the computer is only the place where that one lives just now. While it moves, its old
//! computer refuses every change, for seconds and sometimes for a minute. Afterwards that computer has forgotten what went
//! along. So the same request goes again: to the old computer after a pause, or to the one where the Fonso runs now. Its number
//! and its line on the storage stay the same, and no refusal of this kind has saved anything.
//!
//! **"Not found" is no end by itself,** because a computer says the same about a question that waits on the next one. It's the
//! last word only from a computer that ran the Fonso before it said it and still does.

use phone_wire::OnAMove;

use super::{Next, OpenTap, Step};
use crate::ends::{End, Refused, Why};
use crate::events::{ComputerId, Millis, Runs};
use crate::limits::{FIRST_MOVING_PAUSE, LOOK, MOVING_PAUSE, WHILE_MOVING};
use crate::turn::Turn;

/// What is known of a move, from the first refusal on that can come from one.
#[derive(Debug)]
pub(super) struct Journey {
    /// What the last refusal said.
    word: OnAMove,
    refused: Refused,
    /// The Fonso is on its way, as far as it's known. It isn't while the only word is a "not found".
    pub is_moving: bool,
    /// The first pause is shorter than the others.
    has_paused: bool,
    /// Where the lists had the Fonso when they were told last.
    lists: Option<Runs>,
    /// The computer on which the lists had it before the last request went there, and how often it had moved by then.
    ran_on: Option<(ComputerId, Option<Millis>)>,
}

/// A step that waits for the word where the Fonso runs.
#[derive(Debug, PartialEq)]
pub(super) struct Asks {
    /// What it does there.
    pub then: Next,
    pub is_asked: bool,
}

impl OpenTap {
    /// A computer has refused, or a look has found nothing, and that can come from a move. `then` is what it was about to
    /// do.
    pub(super) fn meets_a_move(
        &mut self,
        word: OnAMove,
        refused: Refused,
        then: Next,
        turn: &Turn,
    ) {
        self.word = refused.code().map(Into::into);
        let journey = self.journey.get_or_insert_with(|| Journey {
            word,
            refused: refused.clone(),
            is_moving: false,
            has_paused: false,
            lists: None,
            ran_on: None,
        });
        journey.word = word;
        journey.refused = refused;
        if word == OnAMove::NotHere {
            // Most things that aren't there are gone, and then the lists say it soon.
            self.until = self.until.max(turn.after(LOOK));
            return self.asks_where(then);
        }
        journey.is_moving = true;
        self.waits_for_a_move();
        if word == OnAMove::Frozen {
            self.pauses_for_a_move(then, turn);
        } else {
            self.asks_where(then);
        }
    }

    fn asks_where(&mut self, then: Next) {
        self.step = Step::AsksWhere(Asks {
            then,
            is_asked: false,
        });
    }

    fn pauses_for_a_move(&mut self, then: Next, turn: &Turn) {
        let has_paused = |journey: &mut Journey| std::mem::replace(&mut journey.has_paused, true);
        let pause = match self.journey.as_mut().is_some_and(has_paused) {
            true => MOVING_PAUSE,
            false => FIRST_MOVING_PAUSE,
        };
        self.pauses(pause, then, turn);
    }

    fn waits_for_a_move(&mut self) {
        let until = self.counts_from.saturating_add(WHILE_MOVING);
        self.until = self.until.max(until);
    }

    /// The lists say where the Fonso runs, as an answer or because they have changed.
    pub fn hears_where(&mut self, runs: Runs, turn: &Turn) {
        if self.end().is_some() {
            return;
        }
        let Some(journey) = &mut self.journey else {
            return;
        };
        let was_on_its_way = journey.lists.replace(runs) == Some(Runs::Moving);
        match self.step {
            Step::AsksWhere(Asks {
                then,
                is_asked: true,
            }) => self.goes_after_it(runs, then, turn),
            // The old computer lets nobody change anything. The lists can know before the end of the pause that this is over.
            Step::Pause(_, then @ (Next::Send | Next::Look)) if journey.word == OnAMove::Frozen => {
                match runs {
                    Runs::On { computer, moves } if computer != self.computer => {
                        self.goes_to(computer, moves, then);
                    }
                    // The move was given up, and this computer takes it at once.
                    Runs::On { .. } if was_on_its_way => {
                        journey.is_moving = false;
                        self.step = then.step();
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn goes_after_it(&mut self, runs: Runs, then: Next, turn: &Turn) {
        let Some(journey) = &mut self.journey else {
            return;
        };
        match runs {
            Runs::On { computer, moves } if computer != self.computer => {
                self.goes_to(computer, moves, then);
            }
            Runs::On { computer, moves } => {
                let before = journey.ran_on.replace((computer, moves));
                if journey.word != OnAMove::NotHere {
                    // It says that the Fonso has left, and the lists don't know it yet.
                    return self.pauses_for_a_move(then, turn);
                }
                journey.is_moving = false;
                if before == Some((computer, moves)) {
                    self.is_nowhere();
                } else {
                    // It can have come back since that computer was asked. Then the thing is there again.
                    self.step = then.step();
                }
            }
            Runs::Moving => {
                journey.is_moving = true;
                self.waits_for_a_move();
                self.asks_again_where(then, turn);
            }
            Runs::NotPaired => self.has_moved_away(),
            Runs::Unknown => self.asks_again_where(then, turn),
        }
    }

    fn asks_again_where(&mut self, then: Next, turn: &Turn) {
        let then = match then {
            Next::Send | Next::AskToSend => Next::AskToSend,
            Next::Look | Next::AskToLook => Next::AskToLook,
        };
        self.pauses_for_a_move(then, turn);
    }

    /// The Fonso's own computer doesn't have the thing.
    fn is_nowhere(&mut self) {
        match &self.journey {
            Some(journey) if !self.doubt => {
                self.step = Step::Over(End::Refused(journey.refused.clone()));
            }
            // An earlier send may have done it before the thing was deleted.
            _ => self.give_up(),
        }
    }

    fn has_moved_away(&mut self) {
        match self.doubt {
            true => self.give_up(),
            false => self.step = Step::Over(End::Refused(Why::MovedAway.into())),
        }
    }

    /// The Fonso runs on this other computer. [`Changes`](crate::Changes) puts the tap among those of that one.
    fn goes_to(&mut self, computer: ComputerId, moves: Option<Millis>, then: Next) {
        self.computer = computer;
        self.waits_for_a_move();
        if let Some(journey) = &mut self.journey {
            journey.is_moving = false;
            journey.ran_on = Some((computer, moves));
        }
        // What was tried on the other computer says nothing about this one.
        self.once_more = false;
        self.vain = 0;
        self.step = then.step();
    }

    /// It waits for a session with a computer that may never come back: somebody who moves a Fonso often switches the old one
    /// off afterwards. If the lists have it elsewhere, it goes there. Says whether it does.
    pub(super) fn needs_no_session_here(&mut self) -> bool {
        let then = match self.step {
            Step::Ready => Next::Send,
            Step::ReadyToLook => Next::Look,
            _ => return false,
        };
        match self.journey.as_ref().and_then(|journey| journey.lists) {
            Some(Runs::On { computer, moves }) if computer != self.computer => {
                self.goes_to(computer, moves, then);
                true
            }
            Some(Runs::NotPaired) => {
                self.has_moved_away();
                true
            }
            _ => false,
        }
    }
}
