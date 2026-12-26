//! Which pieces of code in the rows still need their colors, and the colors that are known.
//!
//! Colors belong to the words of a piece and to its language, not to a place in a row. So they are there at once when the stored reply
//! takes the place of the live one, when a row is made anew or gets another key, and an answer that comes after a text has changed finds
//! nothing to color.
//!
//! Whoever makes the words of a row asks here for each piece that has ended. A row whose piece nobody knows is remembered, and only when
//! it's near the screen somebody works the colors out.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::hash::{DefaultHasher, Hash, Hasher};

use phone_words::Styled;

use super::Key;

/// So many pieces are remembered that no row has any more. A row that is moved is taken out for a moment.
const IDLE: usize = 32;

/// Stands for a language and a text. Two pieces with the same one are told apart by their words.
type Mark = u64;

fn mark(language: &str, text: &str) -> Mark {
    let mut hasher = DefaultHasher::new();
    (language, text).hash(&mut hasher);
    hasher.finish()
}

#[derive(Clone, Debug)]
struct Known {
    language: String,
    text: String,
    inks: Vec<Styled>,
}

#[derive(Debug, Default)]
pub(crate) struct Colors {
    known: HashMap<Mark, Known>,
    /// The rows that have asked for a piece, whether or not it's known.
    asked: RefCell<HashMap<Mark, BTreeSet<Key>>>,
    /// Known pieces that no row has, the one that was given up first in front.
    idle: VecDeque<Mark>,
    /// Rows that may have a piece without colors.
    wanting: RefCell<BTreeSet<Key>>,
    /// The rows that are near the screen, those that are on it first.
    near: Vec<Key>,
    /// There may be another piece to work on.
    is_due: Cell<bool>,
}

impl Colors {
    #[cfg(feature = "counts")]
    pub fn like(other: &Self) -> Self {
        Self {
            known: other.known.clone(),
            ..Self::default()
        }
    }

    /// The colors of this piece for a row that has it.
    pub fn of(&self, row: &Key, language: &str, text: &str) -> Option<Vec<Styled>> {
        // Without a word nobody knows the language.
        if language.is_empty() || text.is_empty() {
            return None;
        }
        let mark = mark(language, text);
        let mut asked = self.asked.borrow_mut();
        let rows = asked.entry(mark).or_default();
        if !rows.contains(row) {
            rows.insert(row.clone());
        }
        let known = self.known.get(&mark);
        if let Some(known) = known.filter(|its| its.language == language && its.text == text) {
            return Some(known.inks.clone());
        }
        self.wanting.borrow_mut().insert(row.clone());
        self.is_due.set(true);
        None
    }

    /// These rows are near, the most important one first.
    pub fn near(&mut self, rows: Vec<Key>) {
        self.near = rows;
        self.is_due.set(true);
    }

    /// The screen has one row in the place of another.
    pub fn goes_on_as(&mut self, was: &Key, row: &Key) {
        let mut rows = self.near.iter_mut();
        if let Some(near) = rows.find(|near| *near == was) {
            near.clone_from(row);
            self.is_due.set(true);
        }
    }

    /// The rows in which to look for the next piece. Empty as long as nothing has changed since there was none.
    pub fn candidates(&self) -> Vec<Key> {
        if !self.is_due.replace(false) {
            return Vec::new();
        }
        let wanting = self.wanting.borrow();
        let near = self.near.iter().filter(|key| wanting.contains(*key));
        near.cloned().collect()
    }

    pub fn is_known(&self, language: &str, text: &str) -> bool {
        let known = self.known.get(&mark(language, text));
        known.is_some_and(|its| its.language == language && its.text == text)
    }

    /// Nothing in this row waits for colors.
    pub fn has_all(&mut self, row: &Key) {
        self.wanting.get_mut().remove(row);
    }

    /// Takes the colors of a piece, and gives the rows that may have it.
    pub fn are(&mut self, language: String, text: String, inks: Vec<Styled>) -> Vec<Key> {
        let mark = mark(&language, &text);
        let known = Known {
            language,
            text,
            inks,
        };
        self.is_due.set(true);
        self.known.insert(mark, known);
        let rows = self.asked.get_mut().get(&mark);
        let rows: Vec<Key> = rows.into_iter().flatten().cloned().collect();
        if rows.is_empty() {
            self.rests(mark);
        }
        rows
    }

    /// The row isn't there any more.
    pub fn forget(&mut self, row: &Key) {
        self.wanting.get_mut().remove(row);
        let mut left = Vec::new();
        self.asked.get_mut().retain(|mark, rows| {
            if rows.remove(row) && rows.is_empty() {
                left.push(*mark);
            }
            !rows.is_empty()
        });
        for mark in left {
            if self.known.contains_key(&mark) {
                self.rests(mark);
            }
        }
    }

    fn rests(&mut self, mark: Mark) {
        self.idle.retain(|its| *its != mark);
        self.idle.push_back(mark);
        while self.idle.len() > IDLE
            && let Some(first) = self.idle.pop_front()
        {
            // Some row may have it again by now.
            if !self.asked.get_mut().contains_key(&first) {
                self.known.remove(&first);
            }
        }
    }
}
