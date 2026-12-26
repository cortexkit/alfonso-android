//! The names on the page of a question in which a Fonso proposes to hire another one, or to retire one.
//!
//! The question itself has only ids. Whom they belong to the phone knows from its lists, and the page hears it at once. The name of a
//! place that none of its Fonsos works in, that of a model, and what somebody is in charge of have to be asked for. **That's done only
//! for what is missing, and only while the page is open and the app in front:** once for each opening, and once more in each new session,
//! when the person comes back to the app, and when they want it.
//!
//! Until all of it is there or can't be had, the page says that it's still reading, and nobody can say yes.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_changes::Answer;
use phone_hiring::{
    Inventory, Lacks, Listed, Names, Proposal, Words, read_inventory, read_model_names,
    read_purpose,
};
use phone_question::Event;
use phone_views::{Asker, ComputerKey, FonsoId, KnownFonso, Millis, Now, QuestionId};

use super::facts::NamesFor;
use super::{Do, Doing};
use crate::calls::Call;
use crate::driver::{LookNumber, Order};
use crate::pages::PageNumber;

/// How long a computer may take. Without its answer the page goes on with what it has.
const NAMES: Millis = 10_000;

#[derive(Default)]
pub(super) struct Naming {
    /// The opening of a page that all of this is for.
    page: Option<PageNumber>,
    asked: Vec<Asked>,
    /// The places of the computer that has the question.
    inventory: Option<Inventory>,
    models: BTreeMap<Arc<str>, Arc<str>>,
    /// What a computer has said about these. One without a purpose isn't asked about again.
    purposes: BTreeMap<FonsoId, Option<Words>>,
    /// What the page has heard last.
    told: Option<Names>,
    /// Something has happened that can bring other names, or that makes room for a question.
    pub may_differ: bool,
}

/// Something that the page lacks, and whom that's asked of.
struct Asked {
    what: Lacks,
    computer: ComputerKey,
    stands: Stands,
}

#[derive(Clone, Copy, PartialEq)]
enum Stands {
    /// It has to be asked for as soon as there's a session.
    Due,
    Out(LookNumber),
    /// The computer has answered. If it's missing all the same, the computer doesn't know it either.
    Said,
    /// A refusal, no answer, or one that nobody can read.
    InVain,
}

impl Asked {
    /// Whether another try could bring it. A place can have got its name in the meantime.
    fn is_worth_a_try(&self) -> bool {
        match self.stands {
            Stands::InVain => true,
            Stands::Said => matches!(self.what, Lacks::Place(_)),
            Stands::Due | Stands::Out(_) => false,
        }
    }
}

fn listed(its: &KnownFonso) -> Listed<'_> {
    Listed {
        asker: Asker {
            fonso: its.fonso.clone(),
            name: its.name.clone(),
            face: its.face.clone(),
        },
        project_id: its.project_id.as_deref(),
        project: its.project.as_ref(),
        leads: its.leads,
        row: its.row.as_deref(),
    }
}

impl Doing {
    /// The page that is shown, if it's one of a proposal.
    fn open_proposal(&self) -> Option<(QuestionId, PageNumber, &Proposal)> {
        let (id, question) = self.questions.open_machine()?;
        Some((id.clone(), self.questions.number()?, question.proposal()?))
    }

    /// What the page of a proposal wants to know of the lists.
    pub(super) fn wants_names(&self) -> Option<NamesFor> {
        let (id, _, proposal) = self.open_proposal()?;
        Some(NamesFor {
            computer: self.computer_with(&id),
            retired: proposal.retires().cloned(),
        })
    }

    /// Tells the open proposal the names as they are now, and asks for those that are missing. To be called whenever something has
    /// happened. If nothing of it matters here, it does nothing.
    pub fn names_go_on(&mut self, now: Now) {
        if !std::mem::take(&mut self.naming.may_differ) {
            return;
        }
        let open = self.open_proposal();
        let Some((id, page, proposal)) = open.map(|(id, page, its)| (id, page, its.clone())) else {
            return self.names_are_not_needed();
        };
        if self.naming.page != Some(page) {
            self.names_are_not_needed();
            self.naming.page = Some(page);
        }
        let Some(seen) = &self.seen.names else {
            // The lists are looked at in the same turn.
            return;
        };

        let naming = &self.naming;
        let fonsos = seen.fonsos.iter();
        let mut names = Names::gather(fonsos.map(listed), &naming.inventory, &naming.models);
        let retired = proposal.retires();
        let retired = retired.and_then(|id| seen.fonsos.iter().find(|its| its.fonso == *id));
        let its = retired.map(listed);
        if let Some(its) = &its {
            let purpose = naming.purposes.get(&its.asker.fonso);
            names.looks_at(its, purpose.cloned().flatten());
            if let Some(asker) = names.fonsos.get_mut(&its.asker.fonso) {
                asker.face = seen.face.clone();
            }
        }
        let holder = self.computer_with(&id);
        // Like its own page: the computer that it's on knows it best.
        let home = retired.and_then(|its| its.on.clone());
        let home = home.filter(|key| self.has_a_session(key));
        let lacks = proposal.lacks(&names, its.as_ref());
        let has_nobody_to_ask = holder.is_none() && !lacks.is_empty();
        let wanted = lacks.into_iter().filter_map(|what| {
            let home = home.clone().filter(|_| matches!(what, Lacks::Purpose(_)));
            Some((what, home.or_else(|| holder.clone())?))
        });
        let wanted: Vec<_> = wanted.collect();
        let waits_for_the_lists = !seen.are_read && proposal.lacks_a_fonso(&names);

        self.asks_for_names(wanted);
        let mut asked = self.naming.asked.iter();
        names.is_reading = waits_for_the_lists
            || has_nobody_to_ask
            || asked.any(|its| matches!(its.stands, Stands::Due | Stands::Out(_)));
        let names = proposal.its_names(names);
        if self.naming.told.as_ref() != Some(&names) {
            self.naming.told = Some(names.clone());
            self.tell_question(&id, Event::Names(Arc::new(names)), now);
            // The page has only heard what was found out here.
            self.naming.may_differ = false;
        }
    }

    /// Takes over what is missing now, and asks for what is new in it.
    fn asks_for_names(&mut self, wanted: Vec<(Lacks, ComputerKey)>) {
        let mut before = std::mem::take(&mut self.naming.asked);
        let mut asked = Vec::new();
        for (what, computer) in wanted {
            let is_it = |its: &Asked| its.what == what && its.computer == computer;
            asked.push(match before.iter().position(is_it) {
                Some(place) => before.swap_remove(place),
                None => Asked {
                    what,
                    computer,
                    stands: Stands::Due,
                },
            });
        }
        for old in before {
            self.forgets_a_name(old.stands);
        }
        for its in &mut asked {
            if its.stands == Stands::Due
                && !self.questions.in_back
                && self.has_a_session(&its.computer)
            {
                let ask = its.what.ask();
                let call = Call {
                    service: ask.service,
                    operation: ask.operation,
                    params: ask.params,
                };
                its.stands = Stands::Out(self.look_for_a_name(its.computer.clone(), call, NAMES));
            }
        }
        self.naming.asked = asked;
    }

    fn has_a_session(&self, key: &ComputerKey) -> bool {
        let number = self.number_of(key);
        number.is_some_and(|number| self.here.contains(&number))
    }

    fn forgets_a_name(&mut self, stands: Stands) {
        if let Stands::Out(look) = stands {
            self.forget_look_of_a_name(look);
            self.act(Do::Order(Order::ForgetLook(look)));
        }
    }

    /// The page is closed, or it's another one.
    pub(super) fn names_are_not_needed(&mut self) {
        for its in std::mem::take(&mut self.naming).asked {
            self.forgets_a_name(its.stands);
        }
    }

    /// The answer to such a question, or that there is none.
    pub(super) fn name_was_read(&mut self, look: LookNumber, answer: Option<Answer>) {
        let naming = &mut self.naming;
        let its = (naming.asked.iter_mut()).find(|its| its.stands == Stands::Out(look));
        let Some(its) = its else {
            return;
        };
        let body = match &answer {
            Some(Answer::Body(body)) => Some(&body[..]),
            Some(Answer::Refused { .. }) | None => None,
        };
        let has_said_it = body.and_then(|body| {
            match &its.what {
                Lacks::Place(_) => naming.inventory = Some(read_inventory(body)?),
                Lacks::Model(_) => {
                    let named = read_model_names(body)?.into_iter();
                    naming.models.extend(named.map(|(id, its)| (id, its.name)));
                }
                Lacks::Purpose(fonso) => {
                    let purpose = read_purpose(body)?;
                    naming.purposes.insert(fonso.clone(), purpose);
                }
            }
            Some(())
        });
        its.stands = match has_said_it {
            Some(()) => Stands::Said,
            None => Stands::InVain,
        };
        naming.may_differ = true;
    }

    /// The person has come back or wants another try.
    pub(super) fn names_are_tried_again(&mut self) {
        for its in &mut self.naming.asked {
            if its.is_worth_a_try() {
                its.stands = Stands::Due;
            }
        }
        self.naming.may_differ = true;
    }

    /// There's a new session with this computer. What was asked in the old one gets no answer any more.
    pub(super) fn names_have_a_new_session(&mut self, key: &ComputerKey) {
        let mut over = Vec::new();
        for its in &mut self.naming.asked {
            let is_out = matches!(its.stands, Stands::Out(_));
            if its.computer == *key && (is_out || its.is_worth_a_try()) {
                over.push(std::mem::replace(&mut its.stands, Stands::Due));
            }
        }
        for stands in over {
            self.forgets_a_name(stands);
        }
        self.naming.may_differ = true;
    }
}
