//! Who is meant by a mention in a row, and in which project the Fonso works.
//!
//! Whoever makes the words of a row asks here for each name that stands behind an `@`. The rows are remembered with the names that they
//! have asked for, so that a name that becomes known makes only these anew.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use phone_words::{Around, Named, Styled};

use super::Key;
use super::colors::Colors;
use super::whole::Called;
use crate::events::Repository;

#[derive(Debug, Default)]
pub(crate) struct Names {
    /// The Fonsos by what they are called, in small letters. `None` for a name that is nobody's.
    known: Arc<HashMap<String, Option<String>>>,
    repository: Option<Repository>,
    asked: RefCell<HashMap<String, BTreeSet<Key>>>,
    /// Names that nobody has said anything about, and that have to be asked for.
    missing: RefCell<BTreeSet<String>>,
    /// Those that were asked for already. A row that is made again doesn't ask again.
    wanted: RefCell<BTreeSet<String>>,
    /// Somebody else may be named now than when that was last asked.
    is_new: Cell<bool>,
    /// What else a row has to ask for: the colors of its code.
    pub colors: Colors,
}

/// The names for one row.
pub(crate) struct ForRow<'a> {
    names: &'a Names,
    row: &'a Key,
    /// The colors of its code are wanted, too.
    has_colors: bool,
}

impl Names {
    /// The same knowledge for another list. For the tests.
    #[cfg(feature = "counts")]
    pub fn like(other: &Self) -> Self {
        Self {
            known: other.known.clone(),
            repository: other.repository.clone(),
            colors: Colors::like(&other.colors),
            ..Self::default()
        }
    }

    /// Takes who is called like this, and gives the rows that have asked for it, if it's news.
    pub fn is_called(&mut self, name: &str, fonso: Option<String>) -> Vec<Key> {
        let name = name.to_lowercase();
        let rows = self.asked.get_mut().get(&name);
        let rows = rows.map(|rows| rows.iter().cloned().collect());
        self.is_new.set(true);
        if self.known.get(&name) == Some(&fonso) {
            return Vec::new();
        }
        let before = Arc::make_mut(&mut self.known).insert(name, fonso.clone());
        match before.flatten() == fonso {
            true => Vec::new(),
            false => rows.unwrap_or_default(),
        }
    }

    /// Says whether it's another one.
    pub fn works_on(&mut self, repository: Option<Repository>) -> bool {
        let is_new = self.repository != repository;
        self.repository = repository;
        is_new
    }

    /// What is known now, for a copy that goes its own way.
    pub fn called(&self) -> Called {
        let known = self.known.iter();
        let names =
            known.filter_map(|(name, fonso)| Some((name.clone(), Named::Fonso(fonso.clone()?))));
        Called {
            names: names.collect(),
            repository: self.repository.clone(),
            links_ids: false,
        }
    }

    /// What a tool page can resolve without asking for more names.
    pub fn word_context(&self) -> phone_display::WordContext {
        let repository = self
            .repository
            .as_ref()
            .map(|its| (its.host.clone(), its.owner.clone(), its.name.clone()));
        phone_display::WordContext {
            names: self.known.clone(),
            repository,
        }
    }

    /// For everything in a row but the words of its Fonso: letters, answers, what a call has given.
    pub fn for_row<'a>(&'a self, row: &'a Key) -> ForRow<'a> {
        ForRow {
            names: self,
            row,
            has_colors: false,
        }
    }

    /// For the words that the Fonso of this chat has written in a row.
    pub fn for_words<'a>(&'a self, row: &'a Key) -> ForRow<'a> {
        ForRow {
            has_colors: true,
            ..self.for_row(row)
        }
    }

    /// The row isn't there any more.
    pub fn forget(&mut self, row: &Key) {
        self.colors.forget(row);
        self.asked.get_mut().retain(|_, rows| {
            if rows.remove(row) {
                self.is_new.set(true);
            }
            !rows.is_empty()
        });
    }

    /// The words of this row are made anew, and it asks for the names in them once more. A name that has gone from it is asked for no more.
    pub fn asks_anew(&self, row: &Key) {
        for rows in self.asked.borrow_mut().values_mut() {
            if rows.remove(row) {
                self.is_new.set(true);
            }
        }
    }

    /// The Fonsos that are mentioned in the rows. That's told by the names that rows have asked for, so it costs nothing to look
    /// through the words.
    pub fn fonsos(&self) -> BTreeSet<String> {
        let asked = self.asked.borrow();
        let named = asked.iter().filter(|(_, rows)| !rows.is_empty());
        let named = named.filter_map(|(name, _)| self.known.get(name)?.clone());
        named.collect()
    }

    pub fn take_news(&self) -> bool {
        self.is_new.take()
    }

    pub fn is_missing_one(&self) -> bool {
        !self.missing.borrow().is_empty()
    }

    pub fn take_missing(&self) -> BTreeSet<String> {
        self.missing.take()
    }
}

impl Around for ForRow<'_> {
    fn who(&self, name: &str) -> Option<Named> {
        let name = name.to_lowercase();
        let mut asked = self.names.asked.borrow_mut();
        let rows = asked.entry(name.clone()).or_default();
        if !rows.contains(self.row) {
            rows.insert(self.row.clone());
            self.names.is_new.set(true);
        }
        let Some(known) = self.names.known.get(&name) else {
            if self.names.wanted.borrow_mut().insert(name.clone()) {
                self.names.missing.borrow_mut().insert(name);
            }
            return None;
        };
        known.clone().map(Named::Fonso)
    }

    fn repository(&self) -> Option<(&str, &str, &str)> {
        let its = self.names.repository.as_ref()?;
        Some((&its.host, &its.owner, &its.name))
    }

    /// In a chat an id among the words is only words, as in the other apps.
    fn links_ids(&self) -> bool {
        false
    }

    fn inks(&self, language: &str, code: &str) -> Option<Vec<Styled>> {
        let colors = self.has_colors.then_some(&self.names.colors)?;
        colors.of(self.row, language, code)
    }
}
