//! What the Fonsos' pictures are drawn from. A computer sends it once, and each new mood or size is drawn from it again.
//!
//! How many are kept, and which ones go, is decided by whoever draws. Here they only have an order: that of their last use.

use rusqlite::{Connection, OptionalExtension as _, params};

use super::Cache;
use crate::error::Error;
use crate::sent::lock;

/// A genome in `cache.db`, without its bytes. See [`Opened::genomes`](crate::Opened::genomes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptGenome {
    /// What it's known by.
    pub fingerprint: String,
    /// The Fonso's color, once it was worked out: red, green and blue.
    pub color: Option<[u8; 3]>,
}

/// A number that is higher than all before. The time of day would do for the order, too, but it can be set back.
const NEXT_USE: &str = "(SELECT coalesce(max(used), 0) + 1 FROM genomes)";

impl Cache {
    /// Writes a genome, without a color. It counts as the one used last.
    pub fn keep_genome(&self, fingerprint: &str, genome: &[u8]) -> Result<(), Error> {
        let query = format!(
            "REPLACE INTO genomes (fingerprint, color, used, genome)
             VALUES (?1, NULL, {NEXT_USE}, ?2)"
        );
        self.change(|transaction| {
            transaction.execute(&query, params![fingerprint, genome])?;
            Ok(())
        })
    }

    /// Writes a color beside its genome. Nothing happens if that isn't there.
    pub fn keep_color(&self, fingerprint: &str, color: [u8; 3]) -> Result<(), Error> {
        let [red, green, blue] = color;
        let color = u32::from_be_bytes([0, red, green, blue]);
        self.change(|transaction| {
            transaction.execute(
                "UPDATE genomes SET color = ?2 WHERE fingerprint = ?1",
                params![fingerprint, color],
            )?;
            Ok(())
        })
    }

    /// Deletes a genome with its color.
    pub fn delete_genome(&self, fingerprint: &str) -> Result<(), Error> {
        self.change(|transaction| {
            transaction.execute("DELETE FROM genomes WHERE fingerprint = ?1", [fingerprint])?;
            Ok(())
        })
    }

    /// Reads a genome. `None` if it isn't there.
    pub fn genome(&self, fingerprint: &str) -> Result<Option<Vec<u8>>, Error> {
        match &*lock(&self.file) {
            Some(file) => file.read(|connection| {
                let mut query =
                    connection.prepare("SELECT genome FROM genomes WHERE fingerprint = ?1")?;
                let genome = query.query_row([fingerprint], |row| row.get(0));
                Ok(genome.optional()?)
            }),
            None => Ok(None),
        }
    }

    /// Notes that a genome was used just now, so that it goes after those that were used before.
    pub fn genome_was_used(&self, fingerprint: &str) -> Result<(), Error> {
        let query = format!("UPDATE genomes SET used = {NEXT_USE} WHERE fingerprint = ?1");
        self.change(|transaction| {
            transaction.execute(&query, [fingerprint])?;
            Ok(())
        })
    }
}

/// All of them without their bytes, the longest unused first.
pub(super) fn read(connection: &Connection) -> Result<Vec<KeptGenome>, Error> {
    let mut query = connection.prepare("SELECT fingerprint, color FROM genomes ORDER BY used")?;
    let mut rows = query.query([])?;
    let mut genomes = Vec::new();
    while let Some(row) = rows.next()? {
        let color: Option<u32> = row.get(1)?;
        genomes.push(KeptGenome {
            fingerprint: row.get(0)?,
            color: color.map(|color| {
                let [_, red, green, blue] = color.to_be_bytes();
                [red, green, blue]
            }),
        });
    }
    Ok(genomes)
}
