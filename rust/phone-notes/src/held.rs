//! One review as the phone holds and keeps it: its last state, how far it was followed, and what the person has seen.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_merge::Millis;
use serde::{Deserialize, Serialize};

use crate::events::Record;
use crate::review::{Author, Note, Review};
use crate::saver::Saver;

/// The number of the form in which it's kept.
const FORM: u32 = 1;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Kept {
    /// How far the review was followed. The state is at least as new as it says.
    pub cursor: Option<String>,
    /// What the person has seen, by the note's id.
    pub seen: BTreeMap<Arc<str>, Seen>,
    /// The notes that this phone has written, by the id that it gave them.
    pub own: BTreeMap<Arc<str>, Own>,
}

/// What the person has seen of a note.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Seen {
    #[serde(default)]
    answers: BTreeSet<Arc<str>>,
    #[serde(default)]
    marked_at: Option<Millis>,
}

/// Where a note of this phone stood in the version it was sent with. Only there it stands at its own place, also when
/// the same words stand elsewhere, too.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Own {
    pub version: Arc<str>,
    pub start: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct Held {
    pub review: Review,
    pub kept: Kept,
    pub saver: Saver,
    /// When this state came. What was asked before it may be older.
    pub came: u64,
}

#[derive(Serialize)]
struct Writes<'a> {
    form: u32,
    review: &'a Review,
    cursor: &'a Option<String>,
    seen: &'a BTreeMap<Arc<str>, Seen>,
    own: &'a BTreeMap<Arc<str>, Own>,
}

#[derive(Deserialize)]
struct Reads {
    form: u32,
    review: Review,
    #[serde(default)]
    cursor: Option<String>,
    #[serde(default)]
    seen: BTreeMap<Arc<str>, Seen>,
    #[serde(default)]
    own: BTreeMap<Arc<str>, Own>,
}

impl Held {
    pub fn new(review: Review) -> Self {
        Self {
            review,
            kept: Kept {
                cursor: None,
                seen: BTreeMap::new(),
                own: BTreeMap::new(),
            },
            saver: Saver::default(),
            came: 0,
        }
    }

    /// Reads what was kept. What can't be read is of no use, and the computer has it all.
    pub fn read(record: &Record) -> Option<Self> {
        let reads: Reads = serde_json::from_slice(record.bytes()).ok()?;
        if reads.form != FORM {
            return None;
        }
        Some(Self {
            kept: Kept {
                cursor: reads.cursor,
                seen: reads.seen,
                own: reads.own,
            },
            ..Self::new(reads.review)
        })
    }

    pub fn record(&self) -> Option<Record> {
        let writes = Writes {
            form: FORM,
            review: &self.review,
            cursor: &self.kept.cursor,
            seen: &self.kept.seen,
            own: &self.kept.own,
        };
        serde_json::to_vec(&writes).ok().map(Record)
    }

    /// The person has this note before them. It says whether anything in it was new.
    pub fn is_seen(&mut self, note: &str) -> bool {
        let Some(note) = self.review.note(note) else {
            return false;
        };
        let now = Seen {
            answers: note.replies.iter().map(|reply| reply.id.clone()).collect(),
            marked_at: note.state_at_ms,
        };
        let id = note.id.clone();
        if self.kept.seen.get(&id) == Some(&now) {
            return false;
        }
        self.kept.seen.insert(id, now);
        true
    }

    /// Whether the Fonso has written the note itself and nobody has seen it.
    pub fn is_new(&self, note: &Note) -> bool {
        matches!(note.author, Author::Fonso(_)) && !self.kept.seen.contains_key(&note.id)
    }

    pub fn is_new_answer(&self, note: &Note, answer: &str, author: &Author) -> bool {
        let seen = self.kept.seen.get(&note.id);
        matches!(author, Author::Fonso(_)) && seen.is_none_or(|seen| !seen.answers.contains(answer))
    }

    pub fn is_new_mark(&self, note: &Note) -> bool {
        let seen = self.kept.seen.get(&note.id);
        matches!(note.state_by, Some(Author::Fonso(_)))
            && seen.is_none_or(|seen| seen.marked_at != note.state_at_ms)
    }
}
