//! What `sent.db` is known by: its name, its epoch, how many numbers it has given out, and its wrapped key.

use std::ops::Range;

use rusqlite::{Connection, OptionalExtension as _, Transaction, params};

use crate::error::{Error, while_checking};
use crate::seal::fill_with_random;

/// How many numbers are written down as given out at once. A number costs a write only every so often this way. The rest
/// of a block is lost when the app ends, which does no harm.
const BLOCK: i64 = 1024;

/// What a computer knows this phone's records by.
///
/// Each `sent.db` has names of its own. A computer that sees new ones knows that the old records are gone, and doesn't
/// take a number for one that it has seen before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    /// The name under which this file gives out its numbers.
    pub name: String,
    /// The epoch of its records.
    pub epoch: String,
}

/// Which row of numbers is meant. Each begins with 1 and only goes up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counter {
    /// The numbers of changes that are sent to a computer.
    Changes,
    /// The numbers of the lists that say what this phone offers.
    Catalogs,
}

/// The one line of the table `identity`.
#[derive(Clone)]
pub(crate) struct Line {
    pub identity: Identity,
    /// The highest number that may have been given out, for each [`Counter`].
    pub reserved: [i64; 2],
    /// The key as Android has wrapped it, and a value sealed with it that shows whether an unwrapped key is the right
    /// one.
    pub key: Option<WrappedKey>,
}

#[derive(Clone)]
pub(crate) struct WrappedKey {
    pub wrapped: Vec<u8>,
    pub proof: Vec<u8>,
}

impl Line {
    fn new() -> Result<Self, Error> {
        Ok(Self {
            identity: Identity {
                name: random_uuid()?,
                epoch: random_name()?,
            },
            reserved: [0; 2],
            key: None,
        })
    }

    /// Reads the line. `None` in a new file.
    pub fn read(connection: &Connection) -> Result<Option<Self>, Error> {
        let line = connection
            .query_row(
                "SELECT name, epoch, changes_reserved, catalogs_reserved, wrapped_key, key_proof, again FROM identity",
                [],
                |row| {
                    let wrapped: Option<Vec<u8>> = row.get(4)?;
                    let proof: Option<Vec<u8>> = row.get(5)?;
                    let line = Self {
                        identity: Identity {
                            name: row.get(0)?,
                            epoch: row.get(1)?,
                        },
                        reserved: [row.get(2)?, row.get(3)?],
                        key: wrapped
                            .zip(proof)
                            .map(|(wrapped, proof)| WrappedKey { wrapped, proof }),
                    };
                    Ok((line, row.get::<_, String>(6)?))
                },
            )
            .optional()
            .map_err(while_checking)?;
        match line {
            Some((line, again)) if line.again() != again => Err(Error::Damaged),
            line => Ok(line.map(|(line, _)| line)),
        }
    }

    /// The line of a file that has none yet.
    pub fn create(transaction: &Transaction) -> Result<Self, Error> {
        let line = Self::new()?;
        line.write(transaction)?;
        Ok(line)
    }

    pub fn write(&self, transaction: &Transaction) -> Result<(), Error> {
        transaction.execute(
            "REPLACE INTO identity
             (id, name, epoch, changes_reserved, catalogs_reserved, wrapped_key, key_proof, again)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                self.identity.name,
                self.identity.epoch,
                self.reserved[0],
                self.reserved[1],
                self.key.as_ref().map(|key| &key.wrapped),
                self.key.as_ref().map(|key| &key.proof),
                self.again(),
            ],
        )?;
        Ok(())
    }

    /// Everything in the line once more, in one text that stands beside it.
    ///
    /// SQLite finds a damaged page but not a changed byte in a value. Elsewhere that costs a letter. Here a number could
    /// be given out twice, or Android would refuse the wrapped key forever and nobody could say why.
    fn again(&self) -> String {
        let (wrapped, proof) = match &self.key {
            Some(key) => (hex(&key.wrapped), hex(&key.proof)),
            None => Default::default(),
        };
        let Identity { name, epoch } = &self.identity;
        let [changes, catalogs] = self.reserved;
        format!("{name} {epoch} {changes} {catalogs} {wrapped} {proof}")
    }
}

/// The numbers that are written down as given out and that nobody has got yet.
#[derive(Default)]
pub(crate) struct Numbers([Range<i64>; 2]);

impl Numbers {
    /// The next number that needs no write.
    pub fn next(&mut self, counter: Counter) -> Option<u64> {
        self.0[counter as usize].next().map(i64::cast_unsigned)
    }

    /// The highest number that may have been given out. An earlier process can have used all that are written down.
    pub fn last(&self, line: &Line, counter: Counter) -> i64 {
        let left = &self.0[counter as usize];
        if left.is_empty() {
            line.reserved[counter as usize]
        } else {
            left.start - 1
        }
    }

    /// The line as it has to be on the disk before the next block may be used.
    pub fn line_for_more(line: &Line, counter: Counter) -> Line {
        let mut line = line.clone();
        line.reserved[counter as usize] += BLOCK;
        line
    }

    /// Takes the block that was written with [`line_for_more`](Self::line_for_more).
    pub fn take_block(&mut self, line: &Line, counter: Counter) {
        let end = line.reserved[counter as usize];
        self.0[counter as usize] = end - BLOCK + 1..end + 1;
    }
}

/// The client library sends the name to the computers as this phone's incarnation, and a computer takes only a UUID there.
fn random_uuid() -> Result<String, Error> {
    let mut bytes = [0; 16];
    fill_with_random(&mut bytes)?;
    // The marks of a UUID that is nothing but random.
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let parts = [0..4, 4..6, 6..8, 8..10, 10..16];
    Ok(parts.map(|part| hex(&bytes[part])).join("-"))
}

fn random_name() -> Result<String, Error> {
    let mut bytes = [0; 16];
    fill_with_random(&mut bytes)?;
    Ok(hex(&bytes))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
