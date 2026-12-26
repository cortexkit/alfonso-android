//! The rows a list holds by id, readable or not, and what a change to them changed.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::value::RawValue;

use crate::answer::{Json, Listed, Unreadable};

/// A row that a list can hold.
pub trait Row: Clone {
    /// The id it is known by.
    fn key(&self) -> &str;

    /// The row as it came.
    fn json(&self) -> &Json;

    /// Whether two texts of a row say the same about it.
    fn same(one: &RawValue, other: &RawValue) -> bool {
        one.get() == other.get()
    }
}

/// What came for one id: its row, or a row that can't be read.
pub type Entry<T> = Result<T, Unreadable>;

/// Names one reading of a whole list, so that its answer isn't taken for that of another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadMark(u64);

impl ReadMark {
    /// A mark that no reading of this list had before. The list keeps the `count` of them.
    pub(crate) fn next(count: &mut u64) -> Self {
        *count += 1;
        Self(*count)
    }
}

/// What an answer or a notice changed in a list of questions, rooms or approvals.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListChanges {
    /// The rows that are new, different or gone, or can't be read any more, or can be again.
    pub ids: Vec<String>,
    /// The rooms still being made are others now, or stand differently. Always `false` for questions and approvals.
    pub pending: bool,
    /// The list was replaced as a whole, whether or not a row is different.
    pub replaced: bool,
    /// Rows of this answer or notice that name no id. The list can't hold them, so they are returned only here.
    pub nameless: Vec<Unreadable>,
}

/// The rows by id. An id is in at most one of the two maps.
#[derive(Clone, Debug)]
pub(crate) struct Shown<T> {
    pub(crate) rows: BTreeMap<String, T>,
    pub(crate) unreadable: BTreeMap<String, Unreadable>,
}

impl<T> Default for Shown<T> {
    fn default() -> Self {
        Self {
            rows: BTreeMap::new(),
            unreadable: BTreeMap::new(),
        }
    }
}

impl<T: Row> Shown<T> {
    /// Puts the rows of an answer in, and returns those without an id.
    pub(crate) fn fill(&mut self, listed: Listed<T>) -> Vec<Unreadable> {
        for row in listed.rows {
            self.put(row.key().to_owned(), Ok(row));
        }
        let mut nameless = Vec::new();
        for row in listed.unreadable {
            match row.id.clone() {
                Some(id) => {
                    self.put(id, Err(row));
                }
                None => nameless.push(row),
            }
        }
        nameless
    }

    pub(crate) fn holds(&self, id: &str) -> bool {
        self.rows.contains_key(id) || self.unreadable.contains_key(id)
    }

    /// Every id held, once.
    pub(crate) fn ids(&self) -> impl Iterator<Item = &String> {
        self.rows.keys().chain(self.unreadable.keys())
    }

    /// Holds `entry` for `id`. Returns whether that says something else than what was held.
    pub(crate) fn put(&mut self, id: String, entry: Entry<T>) -> bool {
        let same = match &entry {
            Ok(row) => is_same::<T>(self.rows.get(&id).map(Row::json), Some(row.json())),
            Err(row) => is_same::<T>(
                self.unreadable.get(&id).map(|held| &held.raw),
                Some(&row.raw),
            ),
        };
        match entry {
            Ok(row) => {
                self.unreadable.remove(&id);
                self.rows.insert(id, row);
            }
            Err(row) => {
                self.rows.remove(&id);
                self.unreadable.insert(id, row);
            }
        }
        !same
    }

    /// Returns whether the row was there.
    pub(crate) fn remove(&mut self, id: &str) -> bool {
        self.rows.remove(id).is_some() || self.unreadable.remove(id).is_some()
    }

    /// The ids whose row in `other` is another one, or is only in one of the two.
    pub(crate) fn difference(&self, other: &Self) -> Vec<String> {
        let ids: BTreeSet<&String> = self.ids().chain(other.ids()).collect();
        ids.into_iter()
            .filter(|id| {
                let id = id.as_str();
                !(is_same::<T>(
                    self.rows.get(id).map(Row::json),
                    other.rows.get(id).map(Row::json),
                ) && is_same::<T>(
                    self.unreadable.get(id).map(|row| &row.raw),
                    other.unreadable.get(id).map(|row| &row.raw),
                ))
            })
            .cloned()
            .collect()
    }
}

fn is_same<T: Row>(one: Option<&Json>, other: Option<&Json>) -> bool {
    match (one, other) {
        (None, None) => true,
        (Some(one), Some(other)) => T::same(one, other),
        _ => false,
    }
}
