//! "Not there" from a computer that may not run the Fonso any more.
//!
//! A review moves along with its Fonso, and afterwards the old computer has no trace of it. What it says then sounds as if
//! the review had been deleted. So whoever says that something isn't there, although this phone knew it, is only believed
//! when it runs the Fonso, and that has to be asked after its word. If the Fonso is somewhere else, the same is asked or
//! sent there. Nothing goes out meanwhile.
//!
//! **That the Fonso runs there now isn't enough,** because it can have left and come back since the computer was asked. Each move
//! counts one up. So "not there" is believed when the number is still the one that was known before that request left. When no
//! number was known by then, the same is asked or sent once more, and now one is known.

use phone_merge::{FonsoId, Millis};
use phone_wire::OnAMove;

use crate::events::{
    Action, CallId, Document, PlaceId, Refusal, ReviewId, RunsOn, SetNumber, Standing,
};
use crate::limits::ANSWER;
use crate::machine::Notes;

/// What is believed only after the place of the Fonso is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Doubt {
    /// This set was refused.
    Set(SetNumber, Refusal),
    /// This review isn't there. `false` if the computer has only said that the Fonso isn't there any more.
    Review(ReviewId, bool),
    /// The document has no review, or the list wasn't given out. `false` as above.
    List(bool),
}

/// The question where the Fonso is.
#[derive(Debug, Default)]
pub(crate) struct Whereabouts {
    asked: Option<(PlaceId, Millis)>,
    /// Each with the call that was refused.
    doubts: Vec<(CallId, Doubt)>,
    /// Where the Fonso ran when it was said last.
    known: SameSince<RunsOn>,
}

/// Tells whether something has been as it is now since before a request.
///
/// That's the rule for every "not there" of a computer: what moves along with a Fonso can have come to it only after it was
/// asked. So its word counts when the Fonso was at the same place, with the same number of moves, both before the request and after
/// the answer. The requests are counted, and the one who counts them asks for the place.
#[derive(Clone, Debug)]
pub struct SameSince<T>(Option<(T, u64)>);

impl<T> Default for SameSince<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T: PartialEq> SameSince<T> {
    /// It is like this now, and the last request that has gone out had the number `so_far`. Every request with a **higher** number
    /// than the result has gone out while it was like this already.
    pub fn since(&mut self, now: T, so_far: u64) -> u64 {
        match &self.0 {
            Some((known, since)) if *known == now => *since,
            _ => {
                self.0 = Some((now, so_far));
                so_far
            }
        }
    }
}

/// How far a word of a computer can be believed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Belief {
    /// The Fonso has run there since before the request.
    Sure,
    /// It runs there now, and it could have been away meanwhile.
    AskAgain,
    /// Nobody knows where it runs.
    Unknown,
}

impl Whereabouts {
    pub fn is_asked(&self) -> bool {
        self.asked.is_some()
    }

    /// The Fonso is on another computer, so everything is asked and sent once more there.
    pub fn has_moved(&mut self) {
        self.asked = None;
        self.doubts.clear();
    }
}

impl Refusal {
    /// The Fonso has left this computer.
    pub(crate) fn is_released(&self) -> bool {
        OnAMove::of(&self.code) == Some(OnAMove::Released)
    }

    /// The Fonso is moving away from this computer, and nothing is taken for a few seconds.
    pub(crate) fn is_frozen(&self) -> bool {
        OnAMove::of(&self.code) == Some(OnAMove::Frozen)
    }

    /// It may be true only here, because everything has moved to another computer.
    pub(crate) fn may_have_moved(&self) -> bool {
        self.is_released() || OnAMove::of(&self.code) == Some(OnAMove::NotHere)
    }
}

impl Notes {
    /// Asks where the Fonso is, before this is believed. The question has to begin after the doubt, so an earlier one that
    /// has no answer yet is of no use.
    pub(crate) fn doubts(&mut self, call: CallId, doubt: Doubt) {
        let number = self.turn.place_number();
        self.whereabouts.asked = Some((number, self.turn.after(ANSWER)));
        self.whereabouts.doubts.push((call, doubt));
        let fonso = self.fonso();
        self.turn.act(Action::AskPlace { number, fonso });
    }

    /// The Fonso that gets the notes, as far as it's known here. For an attachment only its review says it.
    pub fn fonso(&self) -> Option<FonsoId> {
        if let Document::File { fonso, .. } = &self.document {
            return Some(fonso.clone());
        }
        let current = self.current().and_then(|review| self.held.get(review));
        let agent = current.map(|held| &*held.review.agent_id);
        (agent.filter(|agent| !agent.is_empty())).map(FonsoId::from)
    }

    /// Whether the place didn't come in time.
    pub(crate) fn place_is_overdue(&mut self) -> bool {
        let Some((number, until)) = self.whereabouts.asked else {
            return false;
        };
        self.turn.is_overdue(until) && {
            self.place_is_known(number, None);
            true
        }
    }

    /// The Fonso runs there, or nobody could say it.
    pub(crate) fn place_is_known(&mut self, number: PlaceId, place: Option<RunsOn>) {
        if (self
            .whereabouts
            .asked
            .take_if(|(asked, _)| *asked == number))
        .is_none()
        {
            return;
        }
        let doubts = std::mem::take(&mut self.whereabouts.doubts);
        let so_far = self.turn.numbers_so_far();
        let known = &mut self.whereabouts.known;
        let since = place.clone().map(|place| known.since(place, so_far));
        let is_here = |place: &RunsOn| self.computer.as_ref() == Some(&place.computer);
        if let Some(place) = place.filter(|place| !is_here(place)) {
            // How that computer stands, the caller says.
            self.computer_is(place.computer, Standing::Away);
            return self.tries_now();
        }
        for (call, doubt) in doubts {
            let belief = match since {
                Some(since) if call.0 > since => Belief::Sure,
                Some(_) => Belief::AskAgain,
                None => Belief::Unknown,
            };
            self.is_settled(doubt, belief);
        }
    }

    /// What was refused is over, or it's tried once more: at once, or after a pause.
    fn is_settled(&mut self, doubt: Doubt, belief: Belief) {
        let (is_sure, asks_again) = (belief == Belief::Sure, belief == Belief::AskAgain);
        match doubt {
            Doubt::Set(number, refusal) => {
                let Some(at) = self
                    .written
                    .sets
                    .iter()
                    .position(|set| set.number == number)
                else {
                    return;
                };
                let set = &mut self.written.sets[at];
                let is_final = !refusal.is_released() && !refusal.passes(set.run.is_in_doubt);
                if is_sure && is_final {
                    let set = self.written.sets.remove(at);
                    return self.is_refused(set, &refusal);
                }
                if asks_again && is_final {
                    set.run.not_before = self.turn.now;
                } else {
                    set.run.waits(&self.turn);
                }
            }
            Doubt::Review(_, true) if asks_again => self.look.at_once(&self.turn),
            Doubt::Review(review, is_gone) => {
                self.look.fails(&self.turn);
                if is_sure && is_gone {
                    self.review_is_gone(&review);
                }
            }
            // The next look at the list comes at once by itself.
            Doubt::List(true) if asks_again => {}
            Doubt::List(true) if is_sure => self.has_no_review(),
            Doubt::List(_) => self.look.check_fails(&self.turn),
        }
    }
}
