//! What the person has signed in the list of their permissions, from before its first byte leaves until a computer has said what
//! it makes of it.

use std::fmt;

use phone_merge::ComputerKey;
use rusqlite::{Transaction, params};
use zeroize::Zeroizing;

use crate::error::Error;
use crate::seal::Place;
use crate::sent::Sent;

/// Signed records that are kept.
#[derive(Clone, PartialEq, Eq)]
pub struct SignedRecords {
    /// The computer that gets them.
    pub computer: ComputerKey,
    /// It names the line. A computer has at most one with this key.
    pub key: String,
    /// The records with their signature, in the caller's own form. `None` when the seal is broken: then these bytes are lost.
    pub content: Option<Zeroizing<Vec<u8>>>,
}

/// Without the content.
impl fmt::Debug for SignedRecords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = match self.content {
            Some(_) => "",
            None => ", the seal is broken",
        };
        write!(f, "SignedRecords({}{state})", self.computer.as_str())
    }
}

impl Sent {
    /// Keeps signed records, sealed, in the place of a line with the same key. **Not one byte of them may leave before this has
    /// returned.** The key must be [open](crate::KeyState::Open).
    pub fn keep_signed_records(
        &self,
        computer: &ComputerKey,
        key: &str,
        content: &[u8],
    ) -> Result<(), Error> {
        let row = row(computer, key);
        let sealed = self.with_key(|open| open.seal(&place(&row), content))?;
        self.write(|transaction| {
            transaction.execute(
                "REPLACE INTO signed_records (computer, key, content) VALUES (?1, ?2, ?3)",
                params![computer.as_str(), key, sealed],
            )?;
            Ok(())
        })
    }

    /// Everything that is kept, the oldest first. To be asked at each start, once the key is [open](crate::KeyState::Open).
    pub fn signed_records(&self) -> Result<Vec<SignedRecords>, Error> {
        self.with_key(|open| {
            let lines = self.file.read(|connection| {
                let query = "SELECT computer, key, content FROM signed_records ORDER BY rowid";
                let mut statement = connection.prepare(query)?;
                let lines = statement.query_map([], |line| {
                    let computer: ComputerKey = line.get::<_, String>(0)?.into();
                    Ok((
                        computer,
                        line.get::<_, String>(1)?,
                        line.get::<_, Vec<u8>>(2)?,
                    ))
                })?;
                Ok(lines.collect::<Result<Vec<_>, _>>()?)
            })?;
            let read = |(computer, key, sealed): (ComputerKey, String, Vec<u8>)| SignedRecords {
                content: open.open(&place(&row(&computer, &key)), &sealed).ok(),
                computer,
                key,
            };
            Ok(lines.into_iter().map(read).collect())
        })
    }

    /// Deletes a line. It needs no key.
    pub fn delete_signed_records(&self, computer: &ComputerKey, key: &str) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute(
                "DELETE FROM signed_records WHERE computer = ?1 AND key = ?2",
                [computer.as_str(), key],
            )?;
            Ok(())
        })
    }
}

/// Deletes the lines of these computers.
pub(crate) fn forget(transaction: &Transaction, computers: &[ComputerKey]) -> Result<(), Error> {
    for computer in computers {
        transaction.execute(
            "DELETE FROM signed_records WHERE computer = ?1",
            [computer.as_str()],
        )?;
    }
    Ok(())
}

/// Only the key can have a blank in it.
fn row(computer: &ComputerKey, key: &str) -> String {
    format!("{} {key}", computer.as_str())
}

fn place(row: &str) -> Place<'_> {
    Place {
        table: "signed_records",
        column: "content",
        row,
    }
}
