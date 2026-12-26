//! A hire that the person has pressed for, from before its first byte leaves until nobody needs its key any more.

use std::fmt;

use phone_merge::ComputerKey;
use rusqlite::{Transaction, params};
use zeroize::Zeroizing;

use crate::error::Error;
use crate::seal::Place;
use crate::sent::Sent;

/// The line of a hire.
#[derive(Clone, PartialEq, Eq)]
pub struct KeptHire {
    /// Its key, by which the computer recognizes it. There's one line for each.
    pub key: String,
    /// The computer that hires.
    pub computer: ComputerKey,
    /// What has to go out unchanged, in the caller's own form. `None` when the seal is broken: then these bytes are lost.
    pub content: Option<Zeroizing<Vec<u8>>>,
}

/// Without the content, which holds the person's own words.
impl fmt::Debug for KeptHire {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = match self.content {
            Some(_) => "",
            None => ", the seal is broken",
        };
        write!(f, "KeptHire({} at {}{state})", self.key, self.computer)
    }
}

impl Sent {
    /// Keeps the line of a hire, sealed, in the place of one with the same key. **Not one byte of the hire may leave before this has
    /// returned.** The key must be [open](crate::KeyState::Open).
    ///
    /// The line of `instead_of` goes in the same write. Otherwise a start in between would send both, and two Fonsos were hired.
    pub fn keep_hire(
        &self,
        key: &str,
        computer: &ComputerKey,
        content: &[u8],
        instead_of: Option<&str>,
    ) -> Result<(), Error> {
        let sealed = self.with_key(|open| open.seal(&place(&row(computer, key)), content))?;
        self.write(|transaction| {
            transaction.execute(
                "DELETE FROM hires WHERE key = ?1 OR key = ?2",
                params![key, instead_of],
            )?;
            transaction.execute(
                "INSERT INTO hires (key, computer, content) VALUES (?1, ?2, ?3)",
                params![key, computer.as_str(), sealed],
            )?;
            Ok(())
        })
    }

    /// Everything that is kept, the oldest first. To be asked at each start, once the key is [open](crate::KeyState::Open).
    pub fn hires(&self) -> Result<Vec<KeptHire>, Error> {
        self.with_key(|open| {
            let lines = self.file.read(|connection| {
                let query = "SELECT key, computer, content FROM hires ORDER BY rowid";
                let mut statement = connection.prepare(query)?;
                let lines = statement.query_map([], |line| {
                    let computer: ComputerKey = line.get::<_, String>(1)?.into();
                    Ok((line.get(0)?, computer, line.get::<_, Vec<u8>>(2)?))
                })?;
                Ok(lines.collect::<Result<Vec<_>, _>>()?)
            })?;
            let kept = |(key, computer, sealed): (String, ComputerKey, Vec<u8>)| KeptHire {
                content: open.open(&place(&row(&computer, &key)), &sealed).ok(),
                key,
                computer,
            };
            Ok(lines.into_iter().map(kept).collect())
        })
    }

    /// Deletes the line of the hire with this key. It needs no key of the store.
    pub fn delete_hire(&self, key: &str) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute("DELETE FROM hires WHERE key = ?1", [key])?;
            Ok(())
        })
    }
}

/// Deletes the lines of these computers. Nobody can ask them any more.
pub(crate) fn forget(transaction: &Transaction, computers: &[ComputerKey]) -> Result<(), Error> {
    for computer in computers {
        let query = "DELETE FROM hires WHERE computer = ?1";
        transaction.execute(query, [computer.as_str()])?;
    }
    Ok(())
}

/// The computer stands before the key, because only the key can have a blank in it.
fn row(computer: &ComputerKey, key: &str) -> String {
    format!("{} {key}", computer.as_str())
}

fn place(row: &str) -> Place<'_> {
    Place {
        table: "hires",
        column: "content",
        row,
    }
}
