//! One list of a computer, put together from the pages in which it comes.

use std::sync::Arc;

use phone_link::Patience;
use phone_merge::Millis;

use crate::events::Number;

/// A row of such a list.
pub(crate) trait Row {
    /// What the computer calls it.
    fn id(&self) -> &str;

    /// Whether it's the row for the thing with this id. A computer shows several copies of one file as one row, so a row can be
    /// there for more than its own id.
    fn is_for(&self, id: &str) -> bool {
        self.id() == id
    }
}

/// A question that is out.
#[derive(Clone, Debug)]
pub(crate) struct Asked {
    pub number: Number,
    /// `None` for the first page.
    pub cursor: Option<Arc<str>>,
    pub at: Millis,
}

/// The rows, and how the list is read. At most one question for the first page is out, and one for an older page.
#[derive(Clone, Debug)]
pub(crate) struct List<T> {
    pub rows: Vec<T>,
    /// What the rows below the last one are asked for with.
    pub cursor: Option<Arc<str>>,
    /// The next first page is all there is, because the computer doesn't know the cursor any more.
    begins_anew: bool,
    /// The first page has been here.
    pub is_known: bool,
    /// The last reading has failed.
    pub has_failed: bool,
    pub first: Option<Asked>,
    pub older: Option<Asked>,
    pub patience: Patience,
}

impl<T> Default for List<T> {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            cursor: None,
            begins_anew: false,
            is_known: false,
            has_failed: false,
            first: None,
            older: None,
            patience: Patience::default(),
        }
    }
}

impl<T: Row> List<T> {
    /// This question goes out. Gives back the one whose place it takes.
    pub fn asks(&mut self, asked: Asked) -> Option<Number> {
        let place = match asked.cursor {
            None => &mut self.first,
            Some(_) => &mut self.older,
        };
        place.replace(asked).map(|before| before.number)
    }

    /// Takes the first page, which takes the place of the one before.
    ///
    /// When its last row is here already, everything below that row goes on from there without a hole, and stays. Otherwise something
    /// between the two could be missing without anybody seeing it. Then the page stands alone, and the older ones are read again when
    /// the person wants them.
    pub fn takes_the_first(&mut self, rows: Vec<T>, next: Option<Arc<str>>) {
        let last = rows.last().filter(|_| next.is_some() && !self.begins_anew);
        let joint = last.and_then(|last| self.rows.iter().position(|row| row.id() == last.id()));
        let below = joint.map(|joint| self.rows.split_off(joint + 1));
        self.rows = rows;
        match below {
            Some(below) if !below.is_empty() => self.takes_below(below),
            _ => self.cursor = next,
        }
        (self.begins_anew, self.is_known, self.has_failed) = (false, true, false);
    }

    /// Takes the page that was asked for with this cursor. If the list goes on somewhere else by now, it's of no use.
    pub fn takes_an_older(&mut self, cursor: &str, rows: Vec<T>, next: Option<Arc<str>>) {
        self.has_failed = false;
        if self.cursor.as_deref() == Some(cursor) {
            self.takes_below(rows);
            // The same cursor again would never come to an end.
            self.cursor = next.filter(|next| **next != *cursor);
        }
    }

    /// What is here is newer: when a file has got a new copy, its row has moved up, and the old one still stands further down.
    fn takes_below(&mut self, rows: Vec<T>) {
        for row in rows {
            if !self.rows.iter().any(|here| here.is_for(row.id())) {
                self.rows.push(row);
            }
        }
    }

    /// The computer doesn't know the cursor any more. What is here stays until the first page has come.
    pub fn begins_anew(&mut self) {
        self.cursor = None;
        self.begins_anew = true;
    }

    /// Something has come of the first question, whatever it was.
    pub fn has_an_end(&self) -> bool {
        self.is_known || self.has_failed
    }
}
