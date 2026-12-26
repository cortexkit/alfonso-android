//! One page: its rows as they are now, the rows as the screen has them, and what leads from the one to the other.
//!
//! Only the last state counts. However many inputs come before the screen takes something, there is one batch, and it
//! leads straight to the page as it is.

use std::collections::{HashMap, HashSet};

use phone_merge::{Change, Keyed, changes_counting_work};

use crate::{
    bell::BellFacts, bell::NeedsRow, details::DetailsNews, filter::FilterNews, fonso::FonsoNews,
    home::HomeFacts, home::HomeRow, input::ViewId, room::RoomNews, rooms::RoomsNews,
};

/// What is new on a page.
#[derive(Clone, Debug, PartialEq)]
pub struct Batch {
    /// The page.
    pub view: ViewId,
    /// Rises with each batch of the page. A command names the revision that the person saw; see
    /// [`Views::is_current`](crate::Views::is_current).
    pub revision: u64,
    /// The news.
    pub content: Content,
}

/// The rows of a page, and the few facts beside them. The facts always come whole.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// For [`ViewId::Home`].
    Home(ListChange<HomeRow>, HomeFacts),
    /// For [`ViewId::NeedsYou`].
    NeedsYou(ListChange<NeedsRow>, BellFacts),
    /// For [`ViewId::Filter`].
    Filter(FilterNews),
    /// For [`ViewId::Fonso`].
    Fonso(Box<FonsoNews>),
    /// For [`ViewId::Details`].
    Details(Box<DetailsNews>),
    /// For [`ViewId::Rooms`].
    Rooms(RoomsNews),
    /// For [`ViewId::Room`].
    Room(Box<RoomNews>),
}

/// How the rows of a page have changed.
#[derive(Clone, Debug, PartialEq)]
pub enum ListChange<R: Keyed> {
    /// All rows. They take the place of whatever the screen has.
    Fresh(Vec<R>),
    /// The steps from the last batch to this one, to be done in their order. None if only the facts have changed.
    Changes(Vec<Change<R>>),
}

/// A row that a person can tap.
pub(crate) trait Row: Keyed + Clone + PartialEq {
    /// The row without what no tap depends on. This is the only place that leaves anything out: a field that is added to a
    /// row refuses a tap when it has changed, unless somebody says here that it mustn't.
    ///
    /// A face is left out. It arrives up to a second after its row, whenever the phone has drawn it, and a yes to what the
    /// person has just read must not be refused for that.
    fn for_a_tap(&self) -> Self;
}

/// Whether a tap on the one row means the same as one on the other.
fn mean_the_same<R: Row>(one: &R, other: &R) -> bool {
    one == other || one.for_a_tap() == other.for_a_tap()
}

pub(crate) struct Page<R: Keyed, F> {
    now: Vec<R>,
    facts: F,
    /// The page as the screen has it.
    taken: Vec<R>,
    facts_taken: Option<F>,
    /// Leads from `taken` to `now`.
    steps: Vec<Change<R>>,
    /// The screen has nothing it could go on from.
    fresh: bool,
    revision: u64,
    /// For each row that the screen has, the revision in which it became what it is for a tap.
    changed_in: HashMap<R::Key, u64>,
    compared: u64,
}

impl<R: Row, F: Clone + PartialEq> Page<R, F> {
    pub(crate) fn facts(&self) -> &F {
        &self.facts
    }

    pub(crate) fn new(facts: F) -> Self {
        Self {
            now: Vec::new(),
            facts,
            taken: Vec::new(),
            facts_taken: None,
            steps: Vec::new(),
            fresh: true,
            revision: 0,
            changed_in: HashMap::new(),
            compared: 0,
        }
    }

    /// Sets the page as it is now.
    pub(crate) fn set(&mut self, rows: Vec<R>, facts: F) {
        self.set_rows(rows);
        self.facts = facts;
    }

    pub(crate) fn set_facts(&mut self, facts: F) {
        self.facts = facts;
    }

    pub(crate) fn change_facts(&mut self, change: impl FnOnce(&mut F)) {
        change(&mut self.facts);
    }

    pub(crate) fn set_rows(&mut self, rows: Vec<R>) {
        let (steps, compared) = changes_counting_work(&self.taken, &rows);
        self.compared += compared;
        self.steps = steps;
        self.now = rows;
    }

    pub(crate) fn rows(&self) -> &[R] {
        &self.now
    }

    pub(crate) fn has_news(&self) -> bool {
        self.fresh || !self.steps.is_empty() || self.facts_taken.as_ref() != Some(&self.facts)
    }

    pub(crate) fn take(&mut self) -> Option<(u64, ListChange<R>, F)> {
        if !self.has_news() {
            return None;
        }
        let (change, facts) = self.take_as(self.revision + 1);
        Some((self.revision, change, facts))
    }

    /// The same for a page of several lists, whose revision is counted outside. It has to be higher than the last one.
    pub(crate) fn take_as(&mut self, revision: u64) -> (ListChange<R>, F) {
        self.revision = revision;
        self.note_what_changed();
        let steps = std::mem::take(&mut self.steps);
        self.taken.clone_from(&self.now);
        self.facts_taken = Some(self.facts.clone());
        let change = if std::mem::take(&mut self.fresh) {
            ListChange::Fresh(self.now.clone())
        } else {
            ListChange::Changes(steps)
        };
        (change, self.facts.clone())
    }

    /// Makes the next batch carry all rows.
    pub(crate) fn start_over(&mut self) {
        self.fresh = true;
    }

    /// Whether the row is still what the screen showed at `revision`.
    pub(crate) fn is_current(&self, key: &R::Key, revision: u64) -> bool {
        let find = |rows: &[R]| rows.iter().position(|row| row.key() == key);
        let (Some(now), Some(taken)) = (find(&self.now), find(&self.taken)) else {
            return false;
        };
        revision <= self.revision
            && self.changed_in.get(key).is_some_and(|last| *last <= revision)
            // It may have changed since, and the screen doesn't know yet.
            && mean_the_same(&self.now[now], &self.taken[taken])
    }

    /// How many times the content of a row was compared so far.
    pub(crate) fn compared(&self) -> u64 {
        self.compared
    }

    /// Notes for each row in the steps that it's another one for a tap from this revision on. A row that has only moved is
    /// still the same: a tap on it means what the person saw.
    fn note_what_changed(&mut self) {
        let mut taken_out = HashSet::new();
        let mut replaced = HashSet::new();
        for step in &self.steps {
            match step {
                Change::Remove(key) => {
                    taken_out.insert(key);
                }
                Change::Replace(row) => {
                    replaced.insert(row.key());
                }
                Change::Put { .. } => {}
            }
        }
        let before: HashMap<&R::Key, &R> = (self.taken.iter())
            .filter(|row| taken_out.contains(row.key()) || replaced.contains(row.key()))
            .map(|row| (row.key(), row))
            .collect();
        for step in &self.steps {
            if let Change::Put { row, .. } | Change::Replace(row) = step {
                taken_out.remove(row.key());
                let is_the_same =
                    (before.get(row.key())).is_some_and(|before| mean_the_same(*before, row));
                if !is_the_same {
                    self.changed_in.insert(row.key().clone(), self.revision);
                }
            }
        }
        for key in taken_out {
            self.changed_in.remove(key);
        }
    }
}
