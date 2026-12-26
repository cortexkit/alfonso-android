//! What is known of each file in the folder of documents: where it came from and when it was opened last. And which pages of the
//! web among them may run fully.
//!
//! What stands in a note is made and read by `phone-documents`. The files themselves lie in Android's cache folder. Whatever
//! has no note is deleted there at the next start, so losing this file costs no more than loading them again.

use rusqlite::{OptionalExtension as _, params};

use super::Cache;
use crate::error::Error;
use crate::sent::lock;

impl Cache {
    /// Writes the note of this file in the place of the last one.
    pub fn keep_document_note(&self, file: &str, note: &[u8]) -> Result<(), Error> {
        self.change(|transaction| {
            transaction.execute(
                "REPLACE INTO documents (file, note) VALUES (?1, ?2)",
                params![file, note],
            )?;
            Ok(())
        })
    }

    /// Deletes the notes of these files. One that has none is no failure.
    pub fn delete_document_notes(&self, files: &[impl AsRef<str>]) -> Result<(), Error> {
        self.change(|transaction| {
            let mut delete = transaction.prepare("DELETE FROM documents WHERE file = ?1")?;
            for file in files {
                delete.execute([file.as_ref()])?;
            }
            Ok(())
        })
    }

    /// Deletes the notes of all files.
    pub fn delete_all_document_notes(&self) -> Result<(), Error> {
        self.change(|transaction| {
            transaction.execute("DELETE FROM documents", [])?;
            Ok(())
        })
    }

    /// Reads all notes, each with the name of its file. There are none when there is no `cache.db`.
    pub fn document_notes(&self) -> Result<Vec<(String, Vec<u8>)>, Error> {
        match &*lock(&self.file) {
            Some(file) => file.read(|connection| {
                let mut statement = connection.prepare("SELECT file, note FROM documents")?;
                let notes = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
                Ok(notes.collect::<Result<_, _>>()?)
            }),
            None => Ok(Vec::new()),
        }
    }

    /// Writes which pages may run fully, in the place of what was there.
    pub fn keep_run_fully(&self, list: &[u8]) -> Result<(), Error> {
        self.change(|transaction| {
            transaction.execute(
                "REPLACE INTO run_fully (only_one, list) VALUES (1, ?1)",
                params![list],
            )?;
            Ok(())
        })
    }

    /// Reads it again. It's empty when nobody has ever written it, and when there is no `cache.db`.
    pub fn run_fully(&self) -> Result<Vec<u8>, Error> {
        match &*lock(&self.file) {
            Some(file) => file.read(|connection| {
                let mut statement = connection.prepare("SELECT list FROM run_fully")?;
                let list = statement.query_row([], |row| row.get(0)).optional()?;
                Ok(list.unwrap_or_default())
            }),
            None => Ok(Vec::new()),
        }
    }
}
