//! What was settled from this phone, and what a computer's list may still say about it.
//!
//! A list that was asked for before an answer can arrive after it, and it brings back what the person has just answered.
//! So the caller names what was settled from here, and every page leaves it out. A page of its own, or another crate that
//! reads a computer's list by itself, asks [`Settled`] too, with the [`hides_question`](Settled::hides_question) and
//! [`hides_approval`](Settled::hides_approval) of a row.

use std::collections::BTreeMap;

use phone_merge::{ApprovalKey, Known, Merged, QuestionId};

use crate::facts::Facts;

/// The questions and approvals that were settled from this phone, each with the version that was settled.
///
/// **It hides by version, and never by the id alone:** a Fonso that adds a round to its form opens the same question once
/// more, with a higher revision, and that has to show at once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settled {
    /// The questions. This revision and all older ones are settled. The id is the same on every computer, and so is what
    /// was settled.
    pub questions: BTreeMap<QuestionId, i64>,
    /// The approvals, with the same for their rounds.
    pub approvals: BTreeMap<ApprovalKey, i64>,
}

impl Settled {
    /// Whether this version of the question was settled from here.
    pub fn hides_question(&self, id: &QuestionId, revision: i64) -> bool {
        (self.questions.get(id)).is_some_and(|settled| revision <= *settled)
    }

    /// Whether this filing of the approval was settled from here. One without a readable round isn't hidden: nobody knows
    /// what it is.
    pub fn hides_approval(&self, key: &ApprovalKey, round: Option<i64>) -> bool {
        let settled = self.approvals.get(key);
        settled.is_some_and(|settled| round.is_some_and(|round| round <= *settled))
    }

    /// Takes the hidden rows out of the list that all pages are made of, and out of what it counts.
    pub(crate) fn take_out(&self, merged: &mut Merged<Facts>, known: &Known<Facts>) {
        let mut hidden = Vec::new();
        merged.questions.retain(|row| {
            // Of one that can't be read nobody knows the revision.
            let hides = row.readable && self.hides_question(&row.question, row.revision);
            if hides && row.counts {
                hidden.push((row.fonso.clone(), row.stops));
            }
            !hides
        });
        merged.approvals.retain(|row| {
            let hides = self.hides_approval(&row.key, row.round);
            if hides && row.counts {
                hidden.push((row.fonso.clone(), row.stops));
            }
            !hides
        });
        for (fonso, stops) in hidden {
            let row = (merged.fonsos.iter_mut()).find(|row| Some(&row.fonso) == fonso.as_ref());
            if let Some(row) = row {
                row.badge.waiting = row.badge.waiting.saturating_sub(1);
                row.badge.stopping = row.badge.stopping.saturating_sub(u32::from(stops));
            }
        }
        let is_read = |computer: &phone_merge::Computer<Facts>| {
            computer.silent_since.is_none()
                && computer.questions.is_some()
                && computer.approvals.is_some()
        };
        merged.bell.nothing_waits = merged.questions.is_empty()
            && merged.approvals.is_empty()
            && !known.computers.is_empty()
            && known.computers.iter().all(is_read);
    }
}
