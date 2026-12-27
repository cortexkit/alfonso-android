//! What every answer has in common: its envelope, its lists read row by row, and the rows left out.

use serde_json::value::RawValue;

pub(crate) use service_answers::Json;
pub use service_answers::Unexpected;
pub(crate) use service_answers::answer::{Fields, body, filled, object, plain, reason};

/// A row that was in an answer and can't be read.
///
/// It stands for something that may still wait for the person, so a screen should not act as if the list were
/// complete without it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    /// The row's id: of the question, approval, room or Fonso. `None` if the id itself can't be read.
    pub id: Option<String>,
    /// The Fonso the row belongs to, if that can still be read. Always `None` for a room.
    pub agent_id: Option<String>,
    /// What is wrong, for a log. It names fields and positions and never quotes the row.
    pub reason: String,
    /// The row as it came.
    pub raw: Json,
}

/// A list read row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed<T> {
    /// The rows that could be read, in the order of the answer.
    pub rows: Vec<T>,
    /// The rows that couldn't, in the order of the answer.
    pub unreadable: Vec<Unreadable>,
}

impl<T> Default for Listed<T> {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            unreadable: Vec::new(),
        }
    }
}

impl<T> Listed<T> {
    pub(crate) fn read(
        rows: Vec<&RawValue>,
        read: impl Fn(&RawValue) -> Result<T, Unreadable>,
    ) -> Self {
        let mut listed = Self {
            rows: Vec::with_capacity(rows.len()),
            unreadable: Vec::new(),
        };
        for row in rows {
            match read(row) {
                Ok(row) => listed.rows.push(row),
                Err(row) => listed.unreadable.push(row),
            }
        }
        listed
    }
}

/// The answer to a call that may name what the caller already holds.
///
/// An unchanged answer carries no list. It is its own case here so that nobody can take it for an empty one.
#[derive(Clone, Debug, PartialEq)]
pub enum Conditional<T> {
    /// What the caller holds is still right.
    Unchanged,
    /// The whole answer.
    Full(T),
}
