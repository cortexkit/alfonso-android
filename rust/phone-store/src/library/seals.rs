//! Whether what is sealed can still be opened.
//!
//! The key is known to be the right one before anybody looks here: [`Sent::unlock`](crate::Sent::unlock) has proven it. So a value
//! that can't be opened was changed on the storage, or this app has made a mistake.

use rusqlite::{Connection, params};

use super::account::{ACCOUNT, DEVICE_KEY, SIGN_IN_BEGUN, enrollment};
use super::changes::DIGEST_KEY;
use super::{LibraryStore, alert_keys};
use crate::error::Error;
use crate::seal::{OpenKey, Place};
use crate::words;

/// How many of the sealed values of a file can be opened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seals {
    /// These can.
    pub whole: u32,
    /// These can't.
    pub broken: u32,
}

impl Seals {
    fn look(&mut self, key: &OpenKey, place: &Place<'_>, sealed: &[u8]) {
        match key.open(place, sealed) {
            Ok(_) => self.whole += 1,
            Err(_) => self.broken += 1,
        }
    }

    /// Looks at all rows of a table, each with its name and its sealed value.
    fn look_at_all(
        &mut self,
        connection: &Connection,
        key: &OpenKey,
        query: &str,
        place: impl Fn(&str) -> Place<'_>,
    ) -> Result<(), Error> {
        let mut statement = connection.prepare(query)?;
        let mut rows = statement.query(params![])?;
        while let Some(row) = rows.next()? {
            let (name, sealed): (String, Vec<u8>) = (row.get(0)?, row.get(1)?);
            self.look(key, &place(&name), &sealed);
        }
        Ok(())
    }
}

impl LibraryStore {
    /// Whether the account and the phone's own keys can be opened, if there are any. The key must be
    /// [open](crate::KeyState::Open).
    ///
    /// If not, this file is no beginning for anything any more, see
    /// [`Sent::put_aside_without_account`](crate::Sent::put_aside_without_account).
    pub fn account_opens(&self) -> Result<bool, Error> {
        let has_account = match self.read_account() {
            Err(Error::SealBroken) => return Ok(false),
            account => account?.is_some(),
        };
        match self.device_keys() {
            Err(Error::SealBroken) => Ok(false),
            // An account knows the phone by its own keys.
            keys => Ok(keys?.is_some() || !has_account),
        }
    }

    /// Looks at everything that is sealed. When the account can't be opened, this says whether it's alone in that. If all other
    /// values are whole, the storage is probably innocent, and the mistake is in this app.
    pub fn seals(&self) -> Result<Seals, Error> {
        self.sent.with_key(|key| {
            self.sent.file.read(|connection| {
                let mut seals = Seals::default();
                let mut look = |query: &str, place: &dyn Fn(&str) -> Place<'_>| {
                    seals.look_at_all(connection, key, query, place)
                };
                look("SELECT 'account', content FROM account", &|_| ACCOUNT)?;
                look("SELECT 'key', content FROM device_key", &|_| DEVICE_KEY)?;
                look("SELECT 'digests', content FROM digest_key", &|_| DIGEST_KEY)?;
                look("SELECT 'begun', content FROM sign_in_begun", &|_| {
                    SIGN_IN_BEGUN
                })?;
                look("SELECT name, content FROM enrollment", &|name| {
                    enrollment(name)
                })?;
                look("SELECT public, secret FROM alert_keys", &|name| {
                    alert_keys::place(name)
                })?;
                look("SELECT question, content FROM answers", &|name| {
                    words::place(name)
                })?;
                Ok(seals)
            })
        })
    }
}
