//! The phone's keys for alerts. A computer seals an alert with the public one, and only this phone can open it.
//!
//! The account's list has one such key for each phone, and it's put there when the phone joins. The library makes a new one for
//! each attempt, and it isn't always known whether an attempt has reached the service. **So a key goes only when it's certain that
//! nobody can have sealed anything with it.** A key too many costs a line. A key too few costs alerts that nobody can open.
//!
//! The library lets go of all but the last two. But a computer goes on sealing with the key that the phone has told it, for as long
//! as they don't meet. So an earlier key stays here until `alerts.db` says that nobody needs it any more, see
//! [`AlertStore::phone_keys_over`](crate::AlertStore::phone_keys_over).

use cortexkit_fed_client::StoreError;
use cortexkit_fed_client::enrollment::PushSealProvider;
use fed_core::identity::{PublicKey, PushSealKeypair};
use rusqlite::{Connection, OptionalExtension as _, params, params_from_iter};
use serde::Deserialize;
use zeroize::Zeroizing;

use super::{LibraryStore, computers, failed, refused};
use crate::alerts::PhoneKey;
use crate::error::Error;
use crate::seal::Place;

pub(super) fn place(public: &str) -> Place<'_> {
    Place {
        table: "alert_keys",
        column: "secret",
        row: public,
    }
}

/// The private half in the library's own form. Whatever opens an alert wants the bytes.
#[derive(Deserialize)]
struct Secret<'a> {
    // Borrowed, so that there's no copy of it that nobody wipes.
    private_key_hex: &'a str,
}

impl Secret<'_> {
    fn bytes(secret: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        let digits = serde_json::from_slice::<Secret<'_>>(secret)
            .ok()?
            .private_key_hex;
        let byte = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
        // Its whole length at once, so that no copy is left behind by growing.
        let mut bytes = Zeroizing::new(Vec::with_capacity(32));
        for at in (0..digits.len()).step_by(2) {
            bytes.push(byte(at)?);
        }
        (bytes.len() == 32).then_some(bytes)
    }
}

/// The keys that an alert may be sealed for: the one in the account's list, and those before it as long as it isn't certain that
/// nobody uses them any more. The newest comes first. In which order the others were made only `alerts.db` knows.
const GOOD: &str =
    "FROM alert_keys WHERE standing IN ('active', 'before') ORDER BY standing, public";

impl LibraryStore {
    /// The public halves of the phone's keys for alerts that are good now, in small hex digits. It needs no key.
    pub fn alert_key_names(&self) -> Result<Vec<String>, Error> {
        self.sent.file.read(|connection| {
            let mut statement = connection.prepare(&format!("SELECT public {GOOD}"))?;
            let rows = statement.query_map([], |row| row.get(0))?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// The same keys with their private halves, in the same order, for the copy in `alerts.db`.
    pub fn alert_keys(&self) -> Result<Vec<PhoneKey>, Error> {
        self.sent.with_key(|key| {
            let sealed = self.sent.file.read(|connection: &Connection| {
                let mut statement = connection.prepare(&format!("SELECT public, secret {GOOD}"))?;
                let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
                Ok(rows.collect::<Result<Vec<(String, Vec<u8>)>, _>>()?)
            })?;
            (sealed.into_iter())
                .map(|(public, sealed)| {
                    let secret = Secret::bytes(&key.open(&place(&public), &sealed)?);
                    let secret = secret.ok_or(Error::SealBroken)?;
                    Ok(PhoneKey { public, secret })
                })
                .collect()
        })
    }

    /// Deletes earlier keys that nobody needs any more. The one in the account's list stays in any case.
    pub fn forget_alert_keys(&self, public: &[String]) -> Result<(), Error> {
        self.sent.write(|transaction| {
            for public in public {
                let query = "DELETE FROM alert_keys WHERE public = ?1 AND standing = 'before'";
                transaction.execute(query, [public])?;
            }
            Ok(())
        })
    }

    /// Deletes the staged keys except for those with one of these names.
    fn prune_staged(&self, stay: &[&str]) -> Result<(), StoreError> {
        let marks = vec!["?"; stay.len()].join(", ");
        let query =
            format!("DELETE FROM alert_keys WHERE standing = 'staged' AND public NOT IN ({marks})");
        let pruned = self.sent.write(|transaction| {
            transaction.execute(&query, params_from_iter(stay))?;
            Ok(())
        });
        pruned.map_err(failed)
    }
}

impl PushSealProvider for LibraryStore {
    fn stage(&self) -> Result<PublicKey, StoreError> {
        let pair = PushSealKeypair::generate();
        let public = pair.public();
        let name = public.to_hex();
        let staged = self.sent.with_key(|key| {
            let sealed = key.seal(&place(&name), &pair.secret_bytes())?;
            self.sent.write(|transaction| {
                transaction.execute(
                    "INSERT INTO alert_keys (public, secret, standing) VALUES (?1, ?2, 'staged')",
                    params![name, sealed],
                )?;
                Ok(())
            })
        });
        staged.map(|()| public).map_err(failed)
    }

    /// Finds an active one, too. When the app has ended just after [`activate`](Self::activate), the library does all its steps
    /// again and begins by looking for the key here.
    fn find_staged(&self, public_hex: &str) -> Result<Option<PublicKey>, StoreError> {
        let found = self.sent.with_key(|key| {
            let sealed: Option<Vec<u8>> = self.sent.file.read(|connection| {
                let query = "SELECT secret FROM alert_keys WHERE public = ?1";
                Ok(connection
                    .query_row(query, [public_hex], |row| row.get(0))
                    .optional()?)
            })?;
            // Made from the secret one, so that no key is put into the account's list that opens nothing.
            let public = |secret: Zeroizing<Vec<u8>>| {
                PushSealKeypair::from_secret_bytes(&secret).map(|pair| pair.public())
            };
            sealed
                .map(|sealed| {
                    let secret = key.open(&place(public_hex), &sealed)?;
                    public(secret).map_err(|_| Error::SealBroken)
                })
                .transpose()
        });
        found.map_err(failed)
    }

    fn active(&self) -> Result<Option<PublicKey>, StoreError> {
        let active = self.sent.file.read(|connection| {
            let query = "SELECT public FROM alert_keys WHERE standing = 'active'";
            let public: Option<String> = connection
                .query_row(query, [], |row| row.get(0))
                .optional()?;
            public.as_deref().map(computers::saved_key).transpose()
        });
        active.map_err(failed)
    }

    /// Nothing to do: [`activate`](Self::activate) lets the earlier one stay, in the same step in which the new one takes its
    /// place.
    fn demote_active(&self) -> Result<(), StoreError> {
        Ok(())
    }

    fn activate(&self, public_hex: &str) -> Result<(), StoreError> {
        let activated = self.sent.write(|transaction| {
            let query = "SELECT standing FROM alert_keys WHERE public = ?1";
            let standing: Option<String> = transaction
                .query_row(query, [public_hex], |row| row.get(0))
                .optional()?;
            match standing.as_deref() {
                None => return Ok(false),
                Some("active") => return Ok(true),
                Some(_) => {}
            }
            transaction.execute(
                "UPDATE alert_keys SET standing = 'before' WHERE standing = 'active'",
                [],
            )?;
            transaction.execute(
                "UPDATE alert_keys SET standing = 'active' WHERE public = ?1",
                [public_hex],
            )?;
            Ok(true)
        });
        match activated.map_err(failed)? {
            true => Ok(()),
            false => Err(refused("this key for alerts isn't there")),
        }
    }

    fn discard_staged(&self, public_hex: &str) -> Result<(), StoreError> {
        let discarded = self.sent.write(|transaction| {
            let query = "DELETE FROM alert_keys WHERE public = ?1 AND standing = 'staged'";
            transaction.execute(query, [public_hex])?;
            Ok(())
        });
        discarded.map_err(failed)
    }

    fn prune_abandoned(&self, uncertain: &[String]) -> Result<(), StoreError> {
        let stay: Vec<&str> = uncertain.iter().map(String::as_str).collect();
        self.prune_staged(&stay)
    }

    /// Keeps every earlier key, although the library would let all but the previous one go.
    fn prune(
        &self,
        public_hex: &str,
        previous_hex: Option<&str>,
        uncertain: &[String],
    ) -> Result<(), StoreError> {
        let mut stay: Vec<&str> = uncertain.iter().map(String::as_str).collect();
        stay.push(public_hex);
        stay.extend(previous_hex);
        self.prune_staged(&stay)
    }
}
