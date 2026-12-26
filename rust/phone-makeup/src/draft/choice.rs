//! The choice of what an ability may read, while the person makes it.

use std::{collections::BTreeSet, sync::Arc};

use crate::facts::{Choices, Picks, Section};

/// The choice of one ability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choosing {
    pub choices: Arc<Choices>,
    /// What is chosen now, by section. A section without an entry was never touched.
    picks: Picks,
}

/// What has to be chosen before it can be saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missing {
    /// At least so many.
    pub least: usize,
    /// What a single thing is called, for example "calendar".
    pub noun: Arc<str>,
}

impl Choosing {
    /// Begins with these picks. `is_new` says that the person is just turning the ability on, and then a section without a pick
    /// begins with what the computer proposes.
    pub fn new(choices: Arc<Choices>, saved: &Picks, is_new: bool) -> Self {
        let mut picks = Picks::new();
        let is_new = is_new && choices.picks.is_none();
        for section in &choices.sections {
            // At an ability that is on already, a pick that is gone needs a new choice and not a proposal.
            let proposed = (is_new && !section.default.is_empty()).then_some(&section.default);
            let Some(wanted) = saved.get(&section.key).or(proposed) else {
                continue;
            };
            let mut seen = BTreeSet::new();
            let is_there = |id: &&Arc<str>| {
                section.choices.iter().any(|choice| choice.id == **id) && seen.insert((*id).clone())
            };
            let found: Vec<Arc<str>> = wanted.iter().filter(is_there).cloned().collect();
            // What was meant by picks that exclude each other, or by too many, isn't guessed.
            let is_wrong = found.len() > section.max
                || found.len() > 1 && found.iter().any(|id| section.exclusive.contains(id));
            let found = if is_wrong { Vec::new() } else { found };
            picks.insert(section.key.clone(), found);
        }
        Self { choices, picks }
    }

    pub fn picked(&self, section: &str) -> &[Arc<str>] {
        self.picks.get(section).map_or(&[], Vec::as_slice)
    }

    /// The first thing that is missing.
    pub fn missing(&self) -> Option<Missing> {
        let sections = &self.choices.sections;
        let lacks = |section: &&Section| self.picked(&section.key).len() < section.min;
        if let Some(section) = sections.iter().find(lacks) {
            return Some(Missing {
                least: section.min,
                noun: section.noun.clone(),
            });
        }
        let first = sections.first()?;
        self.picks.values().all(Vec::is_empty).then(|| Missing {
            least: 1,
            noun: first.noun.clone(),
        })
    }

    /// The person has tapped on something in a list. Says whether that has changed anything.
    pub fn pick(&mut self, id: &str, key: &str) -> bool {
        let Some(section) = self.choices.sections.iter().find(|it| *it.key == *key) else {
            return false;
        };
        let Some(choice) = section.choices.iter().find(|choice| *choice.id == *id) else {
            return false;
        };
        if section.max == 0 {
            return false;
        }
        let before = self.picked(key).to_vec();
        let mut now = before.clone();
        if now.contains(&choice.id) {
            now.retain(|one| *one != choice.id);
        } else if section.max == 1 || section.exclusive.contains(&choice.id) {
            now = vec![choice.id.clone()];
        } else {
            now.retain(|one| !section.exclusive.contains(one));
            if now.len() < section.max {
                now.push(choice.id.clone());
            }
        }
        let is_other = now != before;
        self.picks.insert(section.key.clone(), now);
        is_other
    }

    /// What goes to the computer: without empty sections.
    pub fn picks(&self) -> Picks {
        let mut picks = self.picks.clone();
        picks.retain(|_, picks| !picks.is_empty());
        picks
    }

    /// Whether both choose the same, in whatever order.
    pub fn is_same(one: &Picks, other: &Picks) -> bool {
        let sets = |picks: &Picks| -> Vec<(Arc<str>, BTreeSet<Arc<str>>)> {
            let filled = picks.iter().filter(|(_, picks)| !picks.is_empty());
            filled
                .map(|(key, picks)| (key.clone(), picks.iter().cloned().collect()))
                .collect()
        };
        sets(one) == sets(other)
    }
}
