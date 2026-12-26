//! Which Fonsos the rows of a page name, counted by rows.
//!
//! Each of them is drawn with its creature, so whoever shows the page has to know them all. A row that comes, goes or changes says who is in it,
//! and nobody has to look through the others.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::Key;

/// Where in a row somebody is named. The two change at different moments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum NamedIn {
    /// As the one who wrote it, or got it.
    Letters,
    /// In the card that the maker of a tool has drawn.
    Card,
}

#[derive(Debug, Default)]
pub(crate) struct Fonsos {
    rows: HashMap<(Key, NamedIn), BTreeSet<String>>,
    /// In how many of these each one is.
    counts: BTreeMap<String, usize>,
    is_new: bool,
}

impl Fonsos {
    /// These are named in this place of the row from now on, by their ids.
    pub fn are_in(&mut self, row: &Key, place: NamedIn, fonsos: BTreeSet<String>) {
        let at = (row.clone(), place);
        let before = self.rows.get(&at);
        if before.map_or(fonsos.is_empty(), |before| *before == fonsos) {
            return;
        }
        for fonso in &fonsos {
            let count = self.counts.entry(fonso.clone()).or_default();
            *count += 1;
            self.is_new |= *count == 1;
        }
        let before = match fonsos.is_empty() {
            true => self.rows.remove(&at),
            false => self.rows.insert(at, fonsos),
        };
        for fonso in before.into_iter().flatten() {
            if let Some(count) = self.counts.get_mut(&fonso) {
                *count -= 1;
                if *count == 0 {
                    self.counts.remove(&fonso);
                    self.is_new = true;
                }
            }
        }
    }

    pub fn all(&self) -> BTreeSet<String> {
        self.counts.keys().cloned().collect()
    }

    pub fn take_news(&mut self) -> bool {
        std::mem::take(&mut self.is_new)
    }
}
