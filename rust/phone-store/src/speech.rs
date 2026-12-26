//! Recordings of the person, the word lists that help to understand them, and where the words of a recording stand.

use std::fmt;

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_voice::{RecordingId, Spoken};
use rusqlite::{OptionalExtension as _, params};

use crate::error::Error;
use crate::sent::Sent;
use crate::words::{Draft, Field, change_draft, draft_in};

/// One change of what is kept of recordings and word lists.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SpeechChange<'a> {
    /// What is known of a recording, in the place of what was there.
    Recording {
        /// The recording.
        id: &'a str,
        /// In the caller's form. `None` when nothing is kept of it any more.
        record: Option<&'a [u8]>,
    },
    /// The word list of a Fonso on a computer, in the place of what was there.
    Words {
        /// The computer.
        computer: &'a str,
        /// The Fonso.
        fonso: &'a str,
        /// In the caller's form. `None` when it isn't needed any more.
        record: Option<&'a [u8]>,
    },
}

/// Without what somebody has said.
impl fmt::Debug for SpeechChange<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let size = |record: &Option<&[u8]>| record.map(<[u8]>::len);
        match self {
            Self::Recording { id, record } => write!(f, "Recording({id}, {:?})", size(record)),
            Self::Words { fonso, record, .. } => write!(f, "Words({fonso}, {:?})", size(record)),
        }
    }
}

/// Everything about recordings that the storage has. It's read once, when the app starts.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct KeptSpeech {
    /// What is kept of each recording.
    pub recordings: Vec<(RecordingId, Vec<u8>)>,
    /// What is kept of each word list.
    pub lists: Vec<(ComputerKey, FonsoId, Vec<u8>)>,
    /// The recordings whose words stand in a draft or in a half-written answer. Those in notes stand in the record of the notes.
    pub in_fields: Vec<RecordingId>,
    /// The messages with words of recordings.
    pub in_messages: Vec<(String, Vec<RecordingId>)>,
}

/// Without what somebody has said.
impl fmt::Debug for KeptSpeech {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let recordings = self.recordings.iter().map(|(id, _)| id);
        write!(f, "KeptSpeech({:?}, ", recordings.collect::<Vec<_>>())?;
        write!(f, "in fields: {:?}, ", self.in_fields)?;
        write!(f, "in messages: {:?})", self.in_messages)
    }
}

/// The words of a recording for the draft in a field.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ToSay<'a> {
    /// The recording.
    pub recording: &'a RecordingId,
    /// The words.
    pub words: &'a str,
    /// The computer where the Fonso or the room is, if there is no draft yet.
    pub computer: &'a ComputerKey,
    /// The time of day.
    pub at: Millis,
}

impl Sent {
    /// Makes all these changes in one transaction, or none of them.
    pub fn write_speech(&self, changes: &[SpeechChange<'_>]) -> Result<(), Error> {
        self.write(|transaction| {
            for change in changes {
                match *change {
                    SpeechChange::Recording { id, record } => match record {
                        Some(record) => transaction.execute(
                            "REPLACE INTO recordings (id, record) VALUES (?1, ?2)",
                            params![id, record],
                        )?,
                        None => {
                            transaction.execute("DELETE FROM recordings WHERE id = ?1", [id])?
                        }
                    },
                    SpeechChange::Words {
                        computer,
                        fonso,
                        record,
                    } => match record {
                        Some(record) => transaction.execute(
                            "REPLACE INTO word_lists (computer, fonso, record) VALUES (?1, ?2, ?3)",
                            params![computer, fonso, record],
                        )?,
                        None => transaction.execute(
                            "DELETE FROM word_lists WHERE computer = ?1 AND fonso = ?2",
                            [computer, fonso],
                        )?,
                    },
                };
            }
            Ok(())
        })
    }

    /// Puts the words of a recording into the draft of a field, where the cursor is, and gives back the draft as it is now. It has a
    /// new [edition](Draft::edition), and the cursor stands behind the words.
    ///
    /// If words of this recording stand there already, nothing changes. So it can be tried again after any end.
    pub fn say_into_draft(&self, field: &Field, say: ToSay<'_>) -> Result<Draft, Error> {
        self.write(|transaction| {
            let there = draft_in(transaction, field)?;
            let (kind, id) = field.columns();
            // Whoever has written the draft last has said where the Fonso or the room is.
            let query = "SELECT computer FROM drafts WHERE kind = ?1 AND id = ?2";
            let on = transaction.query_row(query, [kind, id], |row| row.get::<_, String>(0));
            let on = on
                .optional()?
                .map_or_else(|| say.computer.clone(), ComputerKey::from);
            let mut draft = there.unwrap_or_default();
            let cursor = draft.cursor.map_or(usize::MAX, |its| its as usize);
            let place = (draft.spoken).insert(say.recording, say.words, &draft.text, cursor);
            let Some(place) = place else {
                return Ok(draft);
            };
            draft.text = place.put_into(&draft.text);
            draft.at = say.at;
            draft.cursor = u32::try_from(place.cursor).ok();
            draft.edition = change_draft(transaction, field, &on, &draft)?;
            Ok(draft)
        })
    }

    /// Everything about recordings. Nothing of it is sealed, so it can be read before the keys are open.
    pub fn speech(&self) -> Result<KeptSpeech, Error> {
        self.file.read(|connection| {
            let mut kept = KeptSpeech::default();
            let mut statement = connection.prepare("SELECT id, record FROM recordings")?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                let id = RecordingId::new(row.get::<_, String>(0)?);
                kept.recordings.push((id, row.get(1)?));
            }
            let query = "SELECT computer, fonso, record FROM word_lists";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                let (computer, fonso): (String, String) = (row.get(0)?, row.get(1)?);
                kept.lists
                    .push((computer.into(), fonso.into(), row.get(2)?));
            }
            let query = "SELECT text, spoken FROM drafts WHERE spoken IS NOT NULL";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                let (text, spoken): (String, String) = (row.get(0)?, row.get(1)?);
                kept.in_fields.extend(read(&spoken)?.recordings(&text));
            }
            let query = "SELECT recordings FROM answers WHERE recordings IS NOT NULL";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                let ids: Vec<RecordingId> = from_json(&row.get::<_, String>(0)?)?;
                kept.in_fields.extend(ids);
            }
            let query = "SELECT id, spoken FROM outbox WHERE spoken IS NOT NULL";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                let ids = read(&row.get::<_, String>(1)?)?.all();
                kept.in_messages.push((row.get(0)?, ids));
            }
            Ok(kept)
        })
    }
}

/// How it's written in a row. Null when nothing is spoken.
pub(crate) fn written(spoken: &Spoken) -> Option<String> {
    let is_there = !spoken.is_empty();
    is_there.then(|| serde_json::to_string(spoken).expect("names and numbers can be written"))
}

pub(crate) fn read(written: &str) -> Result<Spoken, Error> {
    from_json(written)
}

/// Nobody but this crate has written it, so what can't be read is damaged.
fn from_json<T: serde::de::DeserializeOwned>(written: &str) -> Result<T, Error> {
    serde_json::from_str(written).map_err(|_| Error::Damaged)
}
