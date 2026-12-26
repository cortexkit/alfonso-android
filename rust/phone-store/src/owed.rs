//! Small things that a computer only has to hear some time, such as a notice that was read.

use phone_merge::{ComputerKey, Millis};
use rusqlite::{Transaction, params};

use crate::error::Error;
use crate::sent::{Sent, Waiting, lock};

/// Something that a computer is owed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwedThing {
    /// The computer.
    pub computer: ComputerKey,
    /// What it's about. Each computer has at most one line with this key.
    pub key: String,
    /// What is owed, in the caller's own form.
    pub content: String,
    /// When the person did it, in Unix milliseconds.
    pub since: Millis,
}

impl Sent {
    /// Notes something that is owed, in the place of an older line with the same key.
    ///
    /// **It isn't on the storage yet when this returns.** It goes along with the next write that comes anyway, and the
    /// caller calls [`write_waiting`](Self::write_waiting) after a second at the latest. An app that ends before that has
    /// forgotten only that a notice was read.
    pub fn owe(&self, owed: OwedThing) {
        lock(&self.waiting).push(Waiting::Owed(owed));
    }

    /// Notes that this isn't owed any more. It's written when [`owe`](Self::owe) would be.
    pub fn is_not_owed(&self, computer: &ComputerKey, key: &str) {
        lock(&self.waiting).push(Waiting::NotOwed(computer.clone(), key.into()));
    }

    /// Everything that is owed, the oldest first. To be asked at the start: what still waits for a write isn't in it.
    pub fn owed(&self) -> Result<Vec<OwedThing>, Error> {
        self.file.read(|connection| {
            let query = "SELECT computer, key, content, since FROM owed ORDER BY since, rowid";
            let mut statement = connection.prepare(query)?;
            let owed = statement.query_map([], |row| {
                Ok(OwedThing {
                    computer: row.get::<_, String>(0)?.into(),
                    key: row.get(1)?,
                    content: row.get(2)?,
                    since: row.get(3)?,
                })
            })?;
            Ok(owed.collect::<Result<_, _>>()?)
        })
    }
}

pub(crate) fn write(transaction: &Transaction, owed: &OwedThing) -> Result<(), Error> {
    transaction.execute(
        "REPLACE INTO owed (computer, key, content, since) VALUES (?1, ?2, ?3, ?4)",
        params![owed.computer.as_str(), owed.key, owed.content, owed.since],
    )?;
    Ok(())
}

pub(crate) fn delete(
    transaction: &Transaction,
    computer: &ComputerKey,
    key: &str,
) -> Result<(), Error> {
    let query = "DELETE FROM owed WHERE computer = ?1 AND key = ?2";
    transaction.execute(query, [computer.as_str(), key])?;
    Ok(())
}

/// Deletes everything that these computers are owed.
pub(crate) fn forget(transaction: &Transaction, computers: &[ComputerKey]) -> Result<(), Error> {
    for computer in computers {
        transaction.execute("DELETE FROM owed WHERE computer = ?1", [computer.as_str()])?;
    }
    Ok(())
}
