//! What the features keep only to save a moment. See `crate::features`.

use rusqlite::{OptionalExtension as _, params};

use super::Cache;
use crate::error::Error;
use crate::features::KeptOfFeature;
use crate::sent::lock;

/// A number that is higher than all before. The time of day can be set back.
const NEXT_USE: &str = "(SELECT coalesce(max(used), 0) + 1 FROM kept_for_features)";

impl Cache {
    /// Keeps something for a feature. All that it keeps here takes no more than `most` bytes together: what wasn't kept or read
    /// for the longest goes first. A value that is larger than that alone takes the place of the last one with nothing.
    pub fn keep_for_a_feature(&self, kept: &KeptOfFeature, most: usize) -> Result<(), Error> {
        let keep = format!(
            "REPLACE INTO kept_for_features (feature, key, computer, used, size, value)
             VALUES (?1, ?2, ?3, {NEXT_USE}, ?4, ?5)"
        );
        // Each line with the size of all of this feature that were used after it and its own.
        let tidy = "DELETE FROM kept_for_features WHERE feature = ?1 AND key IN
            (SELECT key FROM (SELECT key, sum(size) OVER (ORDER BY used DESC) AS all_newer
                              FROM kept_for_features WHERE feature = ?1)
             WHERE all_newer > ?2)";
        let size = i64::try_from(kept.value.len()).unwrap_or(i64::MAX);
        let most = i64::try_from(most).unwrap_or(i64::MAX);
        let computer = kept.computer.as_ref().map(|computer| computer.as_str());
        if size > most {
            return self.drop_for_a_feature(&kept.feature, &kept.key);
        }
        self.change(|transaction| {
            transaction.execute(
                &keep,
                params![kept.feature, kept.key, computer, size, kept.value],
            )?;
            transaction.execute(tidy, params![kept.feature, most])?;
            Ok(())
        })
    }

    /// Deletes what a feature has kept under this key.
    pub fn drop_for_a_feature(&self, feature: &str, key: &str) -> Result<(), Error> {
        self.change(|transaction| {
            let query = "DELETE FROM kept_for_features WHERE feature = ?1 AND key = ?2";
            transaction.execute(query, [feature, key])?;
            Ok(())
        })
    }

    /// Reads what a feature has kept under this key, and notes that it was used.
    pub fn kept_for_a_feature(&self, feature: &str, key: &str) -> Result<Option<Vec<u8>>, Error> {
        let value: Option<Vec<u8>> = match &*lock(&self.file) {
            Some(file) => file.read(|connection| {
                let query = "SELECT value FROM kept_for_features WHERE feature = ?1 AND key = ?2";
                let value = connection.query_row(query, [feature, key], |row| row.get(0));
                Ok(value.optional()?)
            })?,
            None => None,
        };
        if value.is_some() {
            let query = format!(
                "UPDATE kept_for_features SET used = {NEXT_USE} WHERE feature = ?1 AND key = ?2"
            );
            // Without it the value only goes a little earlier than it had to.
            let _ = self.change(|transaction| {
                transaction.execute(&query, [feature, key])?;
                Ok(())
            });
        }
        Ok(value)
    }
}
