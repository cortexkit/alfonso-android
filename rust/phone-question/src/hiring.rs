//! A question in which a Fonso proposes to hire another one, or to retire one. It's a question like every other one, and its answer goes
//! the same way. Only what it shows is made by `phone-hiring`, and it has a yes and a no in the place of fields.

use std::sync::Arc;

use phone_hiring::{Proposal, ProposalPage, Proposed, REPLY};

use crate::{answer::Answer, machine::Question, page::Notice, record::Record};

impl Question {
    /// The proposal, if the question is one and has been read. The names behind its ids are needed for its page.
    pub fn proposal(&self) -> Option<&Proposal> {
        self.record.as_ref()?.proposal()
    }

    pub(crate) fn proposes(&self, record: Option<&Record>) -> Option<Arc<ProposalPage>> {
        let page = record?.proposal()?.page(&self.names);
        Some(Arc::new(page))
    }

    pub(crate) fn reply_fits(&self) -> bool {
        self.half.reply.trim().chars().count() <= REPLY
    }

    /// The person has pressed "Hire", "Retire" or "Decline".
    pub(crate) fn says(&mut self, yes: bool, page: u64) {
        let Some(proposal) = self.page().proposal.clone() else {
            return;
        };
        if self.page_can(|can| can.send) {
            if page < self.proposal_since {
                // The person has read something else.
                self.notice = Some(Notice::Updated);
                return;
            }
            let is_offered = match (&proposal.proposed, yes) {
                (_, false) => proposal.can_decline && self.reply_fits(),
                (Proposed::Hire(hire), true) => hire.can_hire.is_ok(),
                (Proposed::Retire(retire), true) => retire.can_retire,
            };
            if is_offered {
                let reply = self.half.reply.trim();
                // A yes goes without one, and what is typed stays.
                let reply = (!yes && !reply.is_empty()).then(|| reply.to_owned());
                self.sends_this_answer(Answer::Proposal { yes, reply });
            }
        }
    }

    /// The yes is recorded, and what has come of it isn't.
    pub(crate) fn waits_for_what_comes_of_a_yes(&self) -> bool {
        self.proposal().is_some_and(Proposal::is_under_way)
    }
}
