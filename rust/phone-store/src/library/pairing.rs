//! Pairings that aren't finished.

use std::num::NonZeroU64;
use std::time::SystemTime;

use cortexkit_fed_client::StoreError;
use cortexkit_fed_client::remote_pairing::{
    PairingClaim, PairingReceipt, PairingRecord, PairingStart, RemotePairingStore,
};
use fed_core::cpair::MachineId;
use fed_core::identity::PublicKey;
use fed_core::remote_pair::{Attempt, Binding, Class, ConfirmerName, Window};
use rusqlite::{Connection, OptionalExtension as _, Transaction};
use serde::{Deserialize, Serialize};

use super::{LibraryStore, REMOVED, computers, failed, refused, registry};
use crate::error::Error;

impl LibraryStore {
    /// Whether a pairing code was used already. The same as [`Sent::is_code_used`](crate::Sent::is_code_used), for whoever only
    /// has this part of the store.
    pub fn is_code_used(&self, digest: &[u8; 32]) -> Result<bool, Error> {
        self.sent.is_code_used(digest)
    }

    /// The receipts of all pairings in which the person has said that the codes are the same and whose answer never came. Those that
    /// nobody can ask about any more are left out, and so are those of computers that were paired since.
    ///
    /// **An error says nothing about them.** Whoever takes it for "none" lets a pairing be forgotten that may have worked.
    pub fn unanswered_pairings(&self) -> Result<Vec<PairingReceipt>, Error> {
        self.sent.file.read(|connection| {
            let mut unanswered = Vec::new();
            for receipt in receipts(connection)? {
                let is_paired = computers::is_paired(connection, receipt.start.target)?;
                if receipt.is_unexpired() && !is_paired {
                    unanswered.push(receipt);
                }
            }
            Ok(unanswered)
        })
    }
}

impl RemotePairingStore for LibraryStore {
    fn begin_pairing(&self, start: PairingStart) -> Result<(), StoreError> {
        let begun = self
            .sent
            .write(|transaction| write_record(transaction, &PairingRecord::Pending(start)));
        begun.map_err(failed)
    }

    fn begin_batch_pairing(&self, start: PairingStart) -> Result<bool, StoreError> {
        let begun = self.sent.write(|transaction| {
            if registry::is_removed(transaction, start.target)? {
                return Ok(None);
            }
            if computers::is_paired(transaction, start.target)?
                || matches!(
                    record(transaction, start.target)?,
                    Some(PairingRecord::Matched(_))
                )
            {
                return Ok(Some(false));
            }
            write_record(transaction, &PairingRecord::Pending(start))?;
            Ok(Some(true))
        });
        begun.map_err(failed)?.ok_or_else(|| refused(REMOVED))
    }

    fn pairing_record(&self, target: PublicKey) -> Result<Option<PairingRecord>, StoreError> {
        (self.sent.file)
            .read(|connection| record(connection, target))
            .map_err(failed)
    }

    fn replace_pairing(
        &self,
        expected: &PairingRecord,
        next: Option<PairingRecord>,
    ) -> Result<bool, StoreError> {
        let target = expected.start().target;
        if (next.as_ref()).is_some_and(|next| next.start().target != target) {
            return Err(refused("the new record is for another computer"));
        }
        let replaced = self.sent.write(|transaction| {
            if record(transaction, target)?.as_ref() != Some(expected) {
                return Ok(Some(false));
            }
            let Some(next) = &next else {
                delete_record(transaction, target)?;
                return Ok(Some(true));
            };
            if registry::is_removed(transaction, target)? {
                return Ok(None);
            }
            write_record(transaction, next)?;
            Ok(Some(true))
        });
        replaced.map_err(failed)?.ok_or_else(|| refused(REMOVED))
    }

    fn commit_pairing_grant(&self, expected: &PairingReceipt) -> Result<bool, StoreError> {
        self.commit_pairing_grant_with_machine_id(expected, None)
    }

    fn commit_pairing_grant_with_machine_id(
        &self,
        expected: &PairingReceipt,
        machine_id: Option<&MachineId>,
    ) -> Result<bool, StoreError> {
        let target = expected.start.target;
        let at = self.now();
        let granted = self.sent.write(|transaction| {
            if record(transaction, target)? != Some(PairingRecord::Matched(*expected))
                || !expected.is_unexpired()
                || registry::is_removed(transaction, target)?
            {
                return Ok(false);
            }
            computers::pair(transaction, target, machine_id, at)?;
            delete_record(transaction, target)?;
            Ok(true)
        });
        granted.map_err(failed)
    }
}

fn record(connection: &Connection, computer: PublicKey) -> Result<Option<PairingRecord>, Error> {
    let query = "SELECT record FROM pairings WHERE computer = ?1";
    let record: Option<String> = connection
        .query_row(query, [computer.to_hex()], |row| row.get(0))
        .optional()?;
    record.map(|record| read(computer, &record)).transpose()
}

/// All receipts. A record that can't be read is left out: nobody here can judge it,
/// and the next pairing with that computer replaces it.
pub(super) fn receipts(connection: &Connection) -> Result<Vec<PairingReceipt>, Error> {
    let mut statement = connection.prepare("SELECT computer, record FROM pairings")?;
    let mut rows = statement.query([])?;
    let mut receipts = Vec::new();
    while let Some(row) = rows.next()? {
        let (computer, record): (String, String) = (row.get(0)?, row.get(1)?);
        let record = computers::saved_key(&computer).and_then(|computer| read(computer, &record));
        if let Ok(PairingRecord::Matched(receipt)) = record {
            receipts.push(receipt);
        }
    }
    Ok(receipts)
}

fn write_record(transaction: &Transaction, record: &PairingRecord) -> Result<(), Error> {
    let saved = serde_json::to_string(&Saved::from(record))
        .map_err(|_| Error::System("a pairing can't be written".into()))?;
    transaction.execute(
        "REPLACE INTO pairings (computer, record) VALUES (?1, ?2)",
        [record.start().target.to_hex(), saved],
    )?;
    Ok(())
}

pub(super) fn delete_record(transaction: &Transaction, computer: PublicKey) -> Result<(), Error> {
    let query = "DELETE FROM pairings WHERE computer = ?1";
    transaction.execute(query, [computer.to_hex()])?;
    Ok(())
}

/// A record as it is written. The library compares whole records, so each field comes back exactly as it was, the moment
/// of a match with all its digits.
#[derive(Serialize, Deserialize)]
struct Saved {
    id: [u8; 32],
    class: SavedClass,
    step: Step,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Step {
    Pending,
    Claimed(Claim),
    Consumed(Claim),
    Matched {
        window: SavedWindow,
        transcript_hash: [u8; 32],
        at: SystemTime,
    },
}

#[derive(Serialize, Deserialize)]
struct Claim {
    window: SavedWindow,
    class: SavedClass,
    confirmer_key: [u8; 32],
    confirmer_name: String,
    handshake_hash: [u8; 32],
}

#[derive(Serialize, Deserialize)]
struct SavedWindow {
    id: [u8; 16],
    generation: NonZeroU64,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SavedClass {
    Phone,
    App,
}

impl From<&PairingRecord> for Saved {
    fn from(record: &PairingRecord) -> Self {
        let start = record.start();
        Self {
            id: start.id,
            class: start.class.into(),
            step: match record {
                PairingRecord::Pending(_) => Step::Pending,
                PairingRecord::Claimed(claim) => Step::Claimed(claim.into()),
                PairingRecord::Consumed(claim) => Step::Consumed(claim.into()),
                PairingRecord::Matched(receipt) => Step::Matched {
                    window: receipt.attempt.window.into(),
                    transcript_hash: receipt.attempt.transcript_hash,
                    at: receipt.matched_at,
                },
            },
        }
    }
}

impl From<&PairingClaim> for Claim {
    fn from(claim: &PairingClaim) -> Self {
        Self {
            window: claim.binding.window.into(),
            class: claim.binding.class.into(),
            confirmer_key: claim.binding.confirmer_key,
            confirmer_name: claim.binding.confirmer_name.as_str().into(),
            handshake_hash: claim.handshake_hash,
        }
    }
}

impl From<Window> for SavedWindow {
    fn from(window: Window) -> Self {
        Self {
            id: window.id,
            generation: window.generation,
        }
    }
}

impl From<SavedWindow> for Window {
    fn from(window: SavedWindow) -> Self {
        Self {
            id: window.id,
            generation: window.generation,
        }
    }
}

impl From<Class> for SavedClass {
    fn from(class: Class) -> Self {
        match class {
            Class::Phone => Self::Phone,
            Class::App => Self::App,
        }
    }
}

impl From<SavedClass> for Class {
    fn from(class: SavedClass) -> Self {
        match class {
            SavedClass::Phone => Self::Phone,
            SavedClass::App => Self::App,
        }
    }
}

fn read(computer: PublicKey, record: &str) -> Result<PairingRecord, Error> {
    let saved: Saved = serde_json::from_str(record).map_err(|_| Error::Damaged)?;
    let start = PairingStart {
        id: saved.id,
        target: computer,
        class: saved.class.into(),
    };
    let claim = |claim: Claim| {
        Ok::<_, Error>(PairingClaim {
            start,
            binding: Binding {
                window: claim.window.into(),
                class: claim.class.into(),
                confirmer_key: claim.confirmer_key,
                confirmer_name: ConfirmerName::new(claim.confirmer_name)
                    .map_err(|_| Error::Damaged)?,
            },
            handshake_hash: claim.handshake_hash,
        })
    };
    Ok(match saved.step {
        Step::Pending => PairingRecord::Pending(start),
        Step::Claimed(saved) => PairingRecord::Claimed(claim(saved)?),
        Step::Consumed(saved) => PairingRecord::Consumed(claim(saved)?),
        Step::Matched {
            window,
            transcript_hash,
            at,
        } => PairingRecord::Matched(PairingReceipt {
            start,
            attempt: Attempt {
                window: window.into(),
                transcript_hash,
            },
            matched_at: at,
        }),
    })
}
