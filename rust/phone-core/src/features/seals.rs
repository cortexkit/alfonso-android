//! What a feature needs beside its signature to bring something to a vault: that the vault knows this phone's keys, and the key with which
//! the phone seals.

use std::collections::BTreeMap;

use phone_feature::{ComputerId, Event, Facts, Number, Session};

use super::places::For;
use super::{Does, Features};

/// Somebody waits until the vault of a computer has heard the phone's keys once more.
struct Registering {
    feature: usize,
    number: Number,
    computer: ComputerId,
    session: Session,
}

/// Who waits for what.
#[derive(Default)]
pub(super) struct Seals {
    registering: Vec<Registering>,
    /// The key was ordered with these numbers, each by a feature with its own.
    keys: BTreeMap<u64, (usize, Number)>,
}

impl Seals {
    /// What was asked for in a session that is over has ended with it.
    pub fn sessions_are(&mut self, facts: &Facts) -> Vec<For> {
        let is_over = |its: &mut Registering| {
            let now = facts.computer(its.computer);
            now.and_then(|now| now.session) != Some(its.session)
        };
        let over = self.registering.extract_if(.., is_over);
        over.map(|its| (its.feature, Event::Registered(its.number, Err(None))))
            .collect()
    }

    pub fn registered(
        &mut self,
        computer: ComputerId,
        end: &Result<(), Option<String>>,
    ) -> Vec<For> {
        let its = self
            .registering
            .extract_if(.., |its| its.computer == computer);
        its.map(|its| (its.feature, Event::Registered(its.number, end.clone())))
            .collect()
    }

    pub fn takes_a_key(&mut self, number: u64) -> Option<(usize, Number)> {
        self.keys.remove(&number)
    }

    /// This feature gets no key any more, or for `None`, nobody does.
    pub fn gives_no_key(&mut self, feature: Option<usize>) -> Vec<For> {
        let is_its = |_: &u64, its: &mut (usize, Number)| feature.is_none_or(|at| at == its.0);
        let its = self.keys.extract_if(.., is_its);
        its.map(|(_, (at, number))| (at, Event::DepositKey(number, None)))
            .collect()
    }

    /// The vault hears the keys all the same, and the key that is read goes to nobody.
    pub fn forgets(&mut self, feature: usize, number: Number) {
        self.registering
            .retain(|its| (its.feature, its.number) != (feature, number));
        self.keys.retain(|_, its| *its != (feature, number));
    }
}

impl Features {
    pub(super) fn wants_a_registration(
        &mut self,
        feature: usize,
        number: Number,
        computer: ComputerId,
    ) {
        let session = self.facts.computer(computer).and_then(|its| its.session);
        let Some(session) = session.filter(|_| !self.is_held) else {
            let end = Event::Registered(number, Err(None));
            return self.events.push_back((feature, end));
        };
        let waiting = &mut self.seals.registering;
        let is_under_way = waiting.iter().any(|its| its.computer == computer);
        waiting.push(Registering {
            feature,
            number,
            computer,
            session,
        });
        if !is_under_way {
            self.does.push(Does::Register(computer));
        }
    }

    pub(super) fn wants_the_deposit_key(&mut self, feature: usize, number: Number) {
        let may = self.all[feature].its.seals;
        if !may {
            self.is_wrong(feature, "it mustn't seal anything");
        }
        if !may || self.is_held || !self.lies_on_top(feature) {
            let end = Event::DepositKey(number, None);
            return self.events.push_back((feature, end));
        }
        let its = self.next();
        self.seals.keys.insert(its, (feature, number));
        self.does.push(Does::DepositKey(its));
    }
}
