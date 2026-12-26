//! What the phone keeps for saying yes or no: the registration of its approval key, its second key, which asks nobody, and which notices
//! of the account it has seen. All of it belongs to the account and goes with it, when [`Sent::start_over`](crate::Sent::start_over) begins a
//! new file.

use std::fmt;

use cortexkit_fed_client::approvals::PhoneRegistration;
use phone_merge::Millis;
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};
use serde::{Deserialize, Serialize};

use super::LibraryStore;
use crate::error::Error;
use crate::seal::{OpenKey, Place};

const APPROVAL_KEY: Place<'static> = Place {
    table: "approval_key",
    column: "content",
    row: "1",
};

const TAP_KEY: Place<'static> = Place {
    table: "tap_key",
    column: "content",
    row: "1",
};

/// The phone's second key for approvals, as the first one has introduced it. Nothing of it changes any more, and **each computer gets the
/// same four things byte for byte:** the statement, both signatures and the certificates.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TapKey {
    /// Its public half: the 65 raw bytes that start with `04`.
    pub public: Vec<u8>,
    /// Its certificates in Android's order, its own first.
    pub chain: Vec<Vec<u8>>,
    /// What both keys have signed.
    pub statement: Vec<u8>,
    /// The signature of the first key, in DER.
    pub signature: Vec<u8>,
    /// That of this key itself, in DER.
    pub own_signature: Vec<u8>,
}

/// Without the signature.
impl fmt::Debug for TapKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TapKey(..)")
    }
}

/// So long the phone remembers a notice. The account repeats one only until it has the receipt, so an older one doesn't come
/// again. If it does, the lists are read once more than needed.
const NOTICES_ARE_KEPT: Millis = 30 * 24 * 60 * 60 * 1_000;

/// A notice of the account that this phone has seen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeenNotice {
    /// Its id.
    pub notice_id: String,
    /// The highest version that has come of it.
    pub version: u64,
    /// What it's about, in the word of the client library: `approval`, `removal` or `merge`.
    pub kind: String,
    /// When that version came, in Unix milliseconds.
    pub at: Millis,
}

/// What is sealed of a [`SeenNotice`]. Its time stands beside it, so that an old one can go while the key isn't there.
#[derive(Serialize, Deserialize)]
struct Content {
    notice_id: String,
    version: u64,
    kind: String,
}

fn place(number: &str) -> Place<'_> {
    Place {
        table: "seen_notices",
        column: "content",
        row: number,
    }
}

/// Each line's number, time and content. A line that the right key doesn't open is damaged for good, and is left out. It does no
/// harm: when the account sends that notice again, the phone takes it for a new one and asks once more what waits, which it
/// didn't have to.
fn read_notices(
    connection: &Connection,
    key: &OpenKey,
) -> Result<Vec<(i64, Millis, Content)>, Error> {
    let mut statement =
        connection.prepare("SELECT number, at, content FROM seen_notices ORDER BY number")?;
    let mut rows = statement.query([])?;
    let mut notices = Vec::new();
    while let Some(row) = rows.next()? {
        let (number, at, sealed): (i64, Millis, Vec<u8>) = (row.get(0)?, row.get(1)?, row.get(2)?);
        if let Ok(bytes) = key.open(&place(&number.to_string()), &sealed)
            && let Ok(content) = serde_json::from_slice(&bytes)
        {
            notices.push((number, at, content));
        }
    }
    Ok(notices)
}

fn sealed(key: &OpenKey, place: &Place<'_>, value: &impl Serialize) -> Result<Vec<u8>, Error> {
    let bytes =
        serde_json::to_vec(value).map_err(|_| Error::System("it can't be written".into()))?;
    key.seal(place, &bytes)
}

impl LibraryStore {
    /// Keeps the registration of this phone's approval key, in place of an earlier one.
    pub fn keep_approval_key(&self, registration: &PhoneRegistration) -> Result<(), Error> {
        let sealed = (self.sent).with_key(|key| sealed(key, &APPROVAL_KEY, registration))?;
        self.sent.write(|transaction| {
            transaction.execute(
                "REPLACE INTO approval_key (id, content) VALUES (1, ?1)",
                [&sealed],
            )?;
            Ok(())
        })
    }

    /// The registration of this phone's approval key. `None` when it was never set up.
    ///
    /// One that the right key doesn't open is damaged for good, and counts as none: the account answers a second registration of
    /// the same key with the same result, so the person only has to set it up once more. As long as the key isn't there it's
    /// [`Error::Locked`].
    pub fn approval_key(&self) -> Result<Option<PhoneRegistration>, Error> {
        self.sent.with_key(|key| {
            let sealed: Option<Vec<u8>> = self.sent.file.read(|connection| {
                let query = "SELECT content FROM approval_key";
                Ok(connection
                    .query_row(query, [], |row| row.get(0))
                    .optional()?)
            })?;
            let bytes = sealed.and_then(|sealed| key.open(&APPROVAL_KEY, &sealed).ok());
            Ok(bytes.and_then(|bytes| serde_json::from_slice(&bytes).ok()))
        })
    }

    /// Deletes the registration. It needs no key.
    pub fn forget_approval_key(&self) -> Result<(), Error> {
        self.sent.write(|transaction| {
            transaction.execute("DELETE FROM approval_key", [])?;
            Ok(())
        })
    }

    /// Says that Android may have a second key from now on. **Only after this has returned may Android be asked to make one.** What an
    /// earlier one has left is forgotten with it: Android replaces that key.
    pub fn may_have_a_tap_key(&self) -> Result<(), Error> {
        self.sent.write(|transaction| {
            transaction.execute("REPLACE INTO tap_key (id, content) VALUES (1, NULL)", [])?;
            Ok(())
        })
    }

    /// Keeps the second key with what the first one has signed for it.
    pub fn keep_tap_key(&self, key: &TapKey) -> Result<(), Error> {
        let sealed = (self.sent).with_key(|open| sealed(open, &TAP_KEY, key))?;
        self.sent.write(|transaction| {
            let query = "REPLACE INTO tap_key (id, content) VALUES (1, ?1)";
            transaction.execute(query, [&sealed])?;
            Ok(())
        })
    }

    /// The second key. `None` when Android was never asked for one, and `Some(None)` when it may have one that nobody has introduced.
    ///
    /// One that the right key doesn't open is damaged for good, and counts as not introduced: the next finger introduces another.
    pub fn tap_key(&self) -> Result<Option<Option<TapKey>>, Error> {
        self.sent.with_key(|open| {
            let line: Option<Option<Vec<u8>>> = self.sent.file.read(|connection| {
                let query = "SELECT content FROM tap_key";
                Ok(connection
                    .query_row(query, [], |row| row.get(0))
                    .optional()?)
            })?;
            Ok(line.map(|sealed| {
                let bytes = open.open(&TAP_KEY, &sealed?).ok()?;
                serde_json::from_slice(&bytes).ok()
            }))
        })
    }

    /// Whether Android may have a second key. It needs no key for the secrets, so it can also be asked when the person signs out without
    /// them.
    pub fn has_a_tap_key(&self) -> Result<bool, Error> {
        self.sent.file.read(|connection| {
            let query = "SELECT EXISTS (SELECT 1 FROM tap_key)";
            Ok(connection.query_row(query, [], |row| row.get(0))?)
        })
    }

    /// Android has no second key any more. It needs no key for the secrets.
    pub fn forget_tap_key(&self) -> Result<(), Error> {
        self.sent.write(|transaction| {
            transaction.execute("DELETE FROM tap_key", [])?;
            Ok(())
        })
    }

    /// Remembers that this version of a notice has come. **Only after this has returned may the account hear so.**
    ///
    /// The highest version counts. When it's there already, nothing is written.
    pub fn see_notice(&self, notice_id: &str, version: u64, kind: &str) -> Result<(), Error> {
        let content = Content {
            notice_id: notice_id.to_owned(),
            version,
            kind: kind.to_owned(),
        };
        let now = self.now();
        self.sent.with_key(|key| {
            self.sent.write(|transaction| {
                let known = read_notices(transaction, key)?
                    .into_iter()
                    .find(|(_, _, known)| known.notice_id == notice_id);
                let number = match known {
                    Some((_, _, known)) if known.version >= version => return Ok(()),
                    Some((number, ..)) => number,
                    None => transaction.query_row(
                        "SELECT coalesce(max(number), 0) + 1 FROM seen_notices",
                        [],
                        |row| row.get(0),
                    )?,
                };
                let sealed = sealed(key, &place(&number.to_string()), &content)?;
                transaction.execute(
                    "REPLACE INTO seen_notices (number, at, content) VALUES (?1, ?2, ?3)",
                    params![number, now, sealed],
                )?;
                Ok(())
            })
        })
    }

    /// The notices that this phone has seen in the last 30 days, each once.
    pub fn seen_notices(&self) -> Result<Vec<SeenNotice>, Error> {
        let since = self.now().saturating_sub(NOTICES_ARE_KEPT);
        let read = self.sent.with_key(|key| {
            let read = |connection: &Connection| read_notices(connection, key);
            self.sent.file.read(read)
        })?;
        let newer = read.into_iter().filter(|(_, at, _)| *at > since);
        let notices = newer.map(|(_, at, content)| SeenNotice {
            notice_id: content.notice_id,
            version: content.version,
            kind: content.kind,
            at,
        });
        Ok(notices.collect())
    }
}

/// Deletes notices that are too old. It needs no key.
pub(super) fn forget_old_notices(transaction: &Transaction, now: Millis) -> Result<(), Error> {
    // The clock was wrong when these came, or it is now. They count from now on, or they would stay for years.
    transaction.execute("UPDATE seen_notices SET at = ?1 WHERE at > ?1", [now])?;
    transaction.execute(
        "DELETE FROM seen_notices WHERE at <= ?1",
        [now.saturating_sub(NOTICES_ARE_KEPT)],
    )?;
    Ok(())
}
