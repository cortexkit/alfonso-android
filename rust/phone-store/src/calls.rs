//! The ends of calls that computers still have to hear of.

use phone_merge::{ComputerKey, Millis};
use rusqlite::{Transaction, params};

use crate::error::Error;
use crate::sent::Sent;

/// The end of a call, from before the computer is asked for it until it has taken the end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptCallEnd {
    /// The id of the call.
    pub call: String,
    /// The computer that has to hear of it.
    pub computer: ComputerKey,
    /// In the caller's own form. Nothing that was said on the call may be in it.
    pub content: String,
    /// When the line was first written, by the time of day.
    pub since: Millis,
}

impl Sent {
    /// Keeps the end of a call, in the place of an earlier line of the same one. **The computer may be asked for the call only when this
    /// has returned.**
    pub fn keep_call_end(&self, end: &KeptCallEnd) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute(
                "REPLACE INTO call_ends (call, computer, content, since) VALUES (?1, ?2, ?3, ?4)",
                params![end.call, end.computer.as_str(), end.content, end.since],
            )?;
            Ok(())
        })
    }

    /// The computer has taken the end of this call, or never will.
    pub fn forget_call_end(&self, call: &str) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute("DELETE FROM call_ends WHERE call = ?1", [call])?;
            Ok(())
        })
    }

    /// Every end that is still owed, the oldest first.
    pub fn call_ends(&self) -> Result<Vec<KeptCallEnd>, Error> {
        self.file.read(|connection| {
            let query =
                "SELECT call, computer, content, since FROM call_ends ORDER BY since, rowid";
            let mut statement = connection.prepare(query)?;
            let ends = statement.query_map([], |row| {
                Ok(KeptCallEnd {
                    call: row.get(0)?,
                    computer: row.get::<_, String>(1)?.into(),
                    content: row.get(2)?,
                    since: row.get(3)?,
                })
            })?;
            Ok(ends.collect::<Result<_, _>>()?)
        })
    }
}

/// Nobody can tell these computers anything any more.
pub(crate) fn forget(transaction: &Transaction, computers: &[ComputerKey]) -> Result<(), Error> {
    for computer in computers {
        transaction.execute(
            "DELETE FROM call_ends WHERE computer = ?1",
            [computer.as_str()],
        )?;
    }
    Ok(())
}
