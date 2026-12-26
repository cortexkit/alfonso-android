//! What each computer has last said about what may be done there without asking.
//!
//! What stands in it is made and read by `phone-permissions`, which leaves out whatever may hold a mail address. An unpaired
//! computer takes its entry with it, like everything else in this file.

use phone_merge::ComputerKey;
use rusqlite::params;

use super::Cache;
use crate::error::Error;
use crate::sent::lock;

impl Cache {
    /// Writes these lists, each in the place of the last one of its computer.
    pub fn keep_permissions(&self, lists: &[(ComputerKey, Vec<u8>)]) -> Result<(), Error> {
        self.change(|transaction| {
            let mut put =
                transaction.prepare("REPLACE INTO permissions (computer, list) VALUES (?1, ?2)")?;
            for (computer, list) in lists {
                put.execute(params![computer.as_str(), list])?;
            }
            Ok(())
        })
    }

    /// Reads the lists of all computers. There are none when there is no file.
    pub fn permissions(&self) -> Result<Vec<(ComputerKey, Vec<u8>)>, Error> {
        match &*lock(&self.file) {
            Some(file) => file.read(|connection| {
                let mut statement = connection.prepare("SELECT computer, list FROM permissions")?;
                let lists = statement
                    .query_map([], |row| Ok((row.get::<_, String>(0)?.into(), row.get(1)?)))?;
                Ok(lists.collect::<Result<_, _>>()?)
            }),
            None => Ok(Vec::new()),
        }
    }
}
