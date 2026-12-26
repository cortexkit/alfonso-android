//! What a row of the page is made from: a row of the shared rules, and for a message of the person that the outbox has, what
//! the outbox says of it.

use std::collections::BTreeMap;
use std::sync::Arc;

use alfonso_chat::list::shared::Kind;
use alfonso_chat::list::thing;
use alfonso_chat::rows::items::{Item, SendingKind};
use alfonso_chat::rows::steps::{Row as SharedRow, What};

use super::{Key, Own, Stays};

/// A message of the person as the outbox has it, with the key of its row. The entry that the message becomes in the chat has the
/// same key, so the row stays from the tap to the end.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OwnRow {
    pub key: Key,
    pub written: crate::events::Millis,
    pub says: Own,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Line {
    Shared(SharedRow),
    /// The Fonso has the message. Its words and files stay as the person has sent them.
    Sent(SharedRow, Arc<OwnRow>),
    /// It waits, and another device has sent it.
    Waits(SharedRow, Delete),
    /// It hasn't reached the Fonso, whether or not the chat has an entry for it already. The outbox says how it stands, and what
    /// the person can do about it.
    Own(SharedRow, Arc<OwnRow>),
}

/// How it stands with "Delete" for a message of another device that waits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Delete {
    pub is_offered: bool,
    pub is_under_way: bool,
    pub stays: Option<Stays>,
}

/// The same for all messages of a chat that other devices have sent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Deletes {
    /// The chat gives back what waits in it.
    pub is_offered: bool,
    /// What the person has deleted and what's still there, by the keys of the rows. `None` is under way.
    pub wanted: BTreeMap<Key, Option<Stays>>,
}

impl Deletes {
    fn of(&self, key: &Key) -> Delete {
        let wanted = self.wanted.get(key).copied();
        Delete {
            is_offered: self.is_offered && wanted != Some(None),
            is_under_way: wanted == Some(None),
            stays: wanted.flatten(),
        }
    }
}

impl Line {
    /// `own` is what the outbox has of the message, or had when it arrived.
    pub fn new(row: SharedRow, own: Option<&Arc<OwnRow>>, deletes: &Deletes) -> Self {
        let What::Item(item) = &row.what else {
            return Self::Shared(row);
        };
        let Item::User(user) = &**item else {
            return Self::Shared(row);
        };
        let Some(own) = own else {
            let sending = user.sending.as_ref().map(|sending| sending.kind);
            return match sending {
                Some(SendingKind::Floating | SendingKind::TemporaryRefusal) => {
                    let delete = deletes.of(&row.key);
                    Self::Waits(row, delete)
                }
                _ => Self::Shared(row),
            };
        };
        if user.sending.is_some() {
            Self::Own(row, own.clone())
        } else if is_as_sent(&user.text, &own.says.text) {
            Self::Sent(row, own.clone())
        } else {
            // A history that was written anew can say something else under the same name.
            Self::Shared(row)
        }
    }

    pub fn row(&self) -> &SharedRow {
        match self {
            Self::Shared(row) | Self::Sent(row, _) | Self::Own(row, _) | Self::Waits(row, _) => row,
        }
    }

    pub fn key(&self) -> &Key {
        &self.row().key
    }

    pub fn is_now(&self) -> bool {
        matches!(self.row().what, What::Now(_))
    }

    /// The rows after everything that somebody has said.
    pub fn is_tail(&self) -> bool {
        matches!(self.row().what, What::Now(_) | What::End)
    }
}

/// What the outbox puts before the path of a file that lies in the project. Each such file has a line of its own under the words.
const FILE_IN_THE_PROJECT: &str = "Uploaded file: ";

/// Whether a stored text still is the one that the person has sent. Only the lines for files may have been added to it.
///
/// That the sent words stand somewhere in it isn't enough: "yes" stands in "yesterday" as well, and no words at all, as with a photo
/// alone, stand in every text.
fn is_as_sent(stored: &str, sent: &str) -> bool {
    stored
        .trim()
        .strip_prefix(sent.trim())
        .is_some_and(|added| {
            let mut lines = added.split('\n');
            // What goes on in the last line of the words belongs to them.
            let ends_there = sent.trim().is_empty() || lines.next() == Some("");
            ends_there && lines.all(|line| line.is_empty() || line.starts_with(FILE_IN_THE_PROJECT))
        })
}

/// The entry that the row with this key is about, whatever kind it is.
pub(crate) fn entry_in(key: &str) -> &str {
    key.rsplit_once(':').map_or(key, |(entry, _)| entry)
}

/// The entry that the row with this key is about, when it's one of this kind.
pub(crate) fn entry_of(key: &str, kind: Kind) -> Option<&str> {
    let (entry, _) = key.rsplit_once(':')?;
    (thing::key(entry, kind) == key).then_some(entry)
}
