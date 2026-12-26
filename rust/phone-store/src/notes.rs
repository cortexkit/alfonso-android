//! What the person has written on documents and their computers haven't got yet.

use std::fmt;

use phone_merge::{ComputerKey, FonsoId};
use rusqlite::{OptionalExtension as _, params};

use crate::error::Error;
use crate::sent::Sent;

/// The unsent notes, answers and marks of one document.
#[derive(Clone, PartialEq, Eq)]
pub struct KeptNotes {
    /// The document, by the name that `phone-notes` has for it.
    pub document: String,
    /// The computer that would get them now. They go with it when it's unpaired.
    pub computer: ComputerKey,
    /// The Fonso that gets them. `None` if nobody has said it yet, as for something that hangs on a question.
    pub fonso: Option<FonsoId>,
    /// All of it, in the form of `phone-notes`.
    pub record: Vec<u8>,
}

/// Without the words.
impl fmt::Debug for KeptNotes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "KeptNotes({} bytes on {})",
            self.record.len(),
            self.computer
        )
    }
}

impl Sent {
    /// Keeps what is unsent of a document in the place of what was kept before, in one step.
    pub fn save_notes(&self, notes: &KeptNotes) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute(
                "REPLACE INTO notes (document, computer, fonso, record) VALUES (?1, ?2, ?3, ?4)",
                params![
                    notes.document,
                    notes.computer.as_str(),
                    notes.fonso.as_ref().map(FonsoId::as_str),
                    notes.record
                ],
            )?;
            Ok(())
        })
    }

    /// Nothing of a document is unsent any more.
    pub fn delete_notes(&self, document: &str) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute("DELETE FROM notes WHERE document = ?1", [document])?;
            Ok(())
        })
    }

    /// What is unsent of one document.
    pub fn notes_on(&self, document: &str) -> Result<Option<KeptNotes>, Error> {
        self.file.read(|connection| {
            let query = "SELECT document, computer, fonso, record FROM notes WHERE document = ?1";
            Ok(connection.query_row(query, [document], read).optional()?)
        })
    }

    /// What is unsent of all documents.
    pub fn notes(&self) -> Result<Vec<KeptNotes>, Error> {
        self.file.read(|connection| {
            let query = "SELECT document, computer, fonso, record FROM notes ORDER BY rowid";
            let mut statement = connection.prepare(query)?;
            let rows = statement.query_map([], read)?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }
}

fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<KeptNotes> {
    Ok(KeptNotes {
        document: row.get(0)?,
        computer: row.get::<_, String>(1)?.into(),
        fonso: row.get::<_, Option<String>>(2)?.map(Into::into),
        record: row.get(3)?,
    })
}
