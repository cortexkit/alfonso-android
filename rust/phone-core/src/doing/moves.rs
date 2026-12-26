//! Taps whose Fonso moves to another computer while they are on their way.
//!
//! `phone_changes` decides what follows from a move. What it can't know is where a Fonso runs: the lists of all computers say
//! that. **What the lists say by then can be from before the move,** so all of them are asked anew, and only what was asked
//! for after the refusal counts as an answer.

use std::collections::BTreeSet;

use phone_changes::{CommandId as TapNumber, ComputerId, Event, Progress};
use phone_views::{ComputerKey, FonsoId, Millis, Now, Runs};

use super::taps::{Owner, Taps};
use super::{Do, Doing};
use crate::kotlin::CommandId;

/// A computer that doesn't say where its Fonsos are holds a tap up no longer than this.
const PATIENCE: Millis = 8_000;

/// The Fonso of a tap.
#[derive(Debug)]
pub(super) struct Follows {
    fonso: Option<FonsoId>,
    /// The tap waits for a move of it.
    is_moving: bool,
    /// Since when the tap waits for the word where it runs.
    asks: Option<Millis>,
    /// What was said last.
    told: Option<phone_changes::Runs>,
}

impl Follows {
    pub fn new(fonso: Option<FonsoId>) -> Self {
        Self {
            fonso,
            is_moving: false,
            asks: None,
            told: None,
        }
    }
}

impl Taps {
    /// The Fonsos of whose place somebody has to hear.
    pub fn movers(&self) -> BTreeSet<FonsoId> {
        let waits = |follows: &&Follows| follows.is_moving || follows.asks.is_some();
        let follows = self.open.values().map(|tap| &tap.follows).filter(waits);
        follows.filter_map(|its| its.fonso.clone()).collect()
    }

    /// When the patience with the lists is over.
    pub fn places_wake_at(&self) -> Option<Millis> {
        let asks = self.open.values().filter_map(|tap| tap.follows.asks);
        asks.min().map(|since| since.saturating_add(PATIENCE))
    }
}

impl Doing {
    /// A tap needs to know where its Fonso runs now.
    pub(super) fn asks_where(&mut self, id: CommandId, now: Now) {
        let Some(tap) = self.taps.open.get_mut(&id) else {
            return;
        };
        if tap.follows.fonso.is_none() {
            // Nobody has asked the question whom the lists know.
            let unknown = phone_changes::Runs::Unknown;
            return self.tell_changes(Event::Runs(TapNumber(id), unknown), None, now);
        }
        tap.follows.asks = Some(now.steady);
        self.act(Do::PlacesAreOld);
    }

    /// Something else is to be said of a tap that is on its way.
    pub(super) fn has_progress(&mut self, id: CommandId, progress: Progress, now: Now) {
        let Some(tap) = self.taps.open.get_mut(&id) else {
            return;
        };
        tap.follows.is_moving = progress.is_moving;
        if tap.owner == Owner::Run {
            return self.act(Do::RunIsInDoubt(id, progress.is_in_doubt));
        }
        if let Owner::Question(question, number) = tap.owner.clone() {
            let progress = phone_question::Progress {
                is_moving: progress.is_moving,
                brings_photos: progress.brings_photos,
                can_be_taken_back: progress.can_be_taken_back,
            };
            self.question_tap_progresses(&question, number, progress, now);
        }
    }

    /// The person takes back what they have sent from the page of a question.
    pub(super) fn takes_back(&mut self, owner: &Owner, now: Now) {
        let its = self.taps.open.iter().find(|(_, tap)| tap.owner == *owner);
        if let Some(id) = its.map(|(id, _)| *id) {
            self.tell_changes(Event::TakeBack(TapNumber(id)), None, now);
        }
    }

    /// The lists may say something new about the places of the Fonsos, or the patience with them is over.
    pub(super) fn movers_were_seen(&mut self, now: Now) {
        let open: Vec<CommandId> = self.taps.open.keys().copied().collect();
        for id in open {
            if let Some(runs) = self.runs_for(id, now) {
                self.tell_changes(Event::Runs(TapNumber(id), runs), None, now);
            }
        }
    }

    /// What there is to say to this tap about the place of its Fonso.
    fn runs_for(&mut self, id: CommandId, now: Now) -> Option<phone_changes::Runs> {
        let tap = self.taps.open.get(&id)?;
        let (asks, computer) = (tap.follows.asks, tap.computer);
        let fonso = tap.follows.fonso.as_ref()?;
        let runs = self.seen.movers.iter().find(|(its, _)| its == fonso);
        let runs = runs.map_or(Runs::Unknown, |(_, runs)| runs.clone());
        let named = match &runs {
            Runs::On { computer, moves } => match self.number_of(computer) {
                Some(number) => phone_changes::Runs::On {
                    computer: ComputerId(number),
                    moves: *moves,
                },
                None => phone_changes::Runs::Unknown,
            },
            Runs::Moving => phone_changes::Runs::Moving,
            Runs::NotPaired => phone_changes::Runs::NotPaired,
            Runs::Unknown => phone_changes::Runs::Unknown,
        };
        let says = match asks {
            Some(since) => {
                let places = &self.seen.places_from;
                let is_new = |(_, from): &(ComputerKey, Option<Millis>)| {
                    from.is_some_and(|from| from >= since)
                };
                let all_have_answered = !places.is_empty() && places.iter().all(is_new);
                if !all_have_answered && now.steady < since.saturating_add(PATIENCE) {
                    return None;
                }
                // That it's still on the computer which has refused, only that one can say.
                let here = self.key_of(computer);
                let counts = match &runs {
                    Runs::On { computer, .. } if Some(computer) == here.as_ref() => {
                        (places.iter()).any(|place| place.0 == *computer && is_new(place))
                    }
                    _ => places.iter().any(is_new),
                };
                match counts {
                    true => named,
                    false => phone_changes::Runs::Unknown,
                }
            }
            None if !tap.follows.is_moving || tap.follows.told == Some(named) => return None,
            None => named,
        };
        let tap = self.taps.open.get_mut(&id)?;
        tap.follows.asks = None;
        tap.follows.told = Some(says);
        Some(says)
    }
}
