//! The computers that the bell never lists as silent. It's a choice of the person for one pairing and lives as long as that.

use phone_merge::ComputerKey;
use rusqlite::{Connection, Transaction, params};

use crate::error::Error;
use crate::sent::Sent;

impl Sent {
    /// Whether the bell lists this computer when it doesn't answer. At the beginning it does. A choice for a computer that isn't paired
    /// isn't kept: the person may have removed it a moment ago, and paired anew it begins as every other one.
    pub fn keep_alerts_of(&self, computer: &ComputerKey, on: bool) -> Result<(), Error> {
        self.write(|transaction| {
            let query = match on {
                true => "DELETE FROM quiet_computers WHERE computer = ?1",
                false => {
                    "INSERT OR IGNORE INTO quiet_computers (computer)
                     SELECT key FROM computers WHERE key = ?1"
                }
            };
            transaction.execute(query, params![computer.as_str()])?;
            Ok(())
        })
    }
}

/// Those for which the person doesn't want to hear of it.
pub(crate) fn read(connection: &Connection) -> Result<Vec<ComputerKey>, Error> {
    let mut statement =
        connection.prepare("SELECT computer FROM quiet_computers ORDER BY computer")?;
    let quiet = statement.query_map([], |row| row.get::<_, String>(0))?;
    Ok(quiet
        .map(|key| key.map(Into::into))
        .collect::<Result<_, _>>()?)
}

/// The pairing with this computer is over.
pub(crate) fn forget(transaction: &Transaction, computer: &str) -> Result<(), Error> {
    let query = "DELETE FROM quiet_computers WHERE computer = ?1";
    transaction.execute(query, [computer])?;
    Ok(())
}
