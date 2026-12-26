//! The notes on a document with their answers, as a computer said them last, so that the document shows them at once and
//! without a network.

use phone_merge::ComputerKey;
use rusqlite::params;

use super::Cache;
use crate::error::Error;
use crate::sent::lock;

/// So many reviews are kept. The ones that were written longest ago go first.
const KEPT: u32 = 100;

/// The last state of one review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptReview {
    /// Its id.
    pub review: String,
    /// The document, by the name that `phone-notes` has for it.
    pub document: String,
    /// The computer that has said it.
    pub computer: ComputerKey,
    /// The state, in the form of `phone-notes`.
    pub record: Vec<u8>,
}

impl Cache {
    /// Keeps a review in the place of its older state.
    pub fn keep_review(&self, kept: &KeptReview) -> Result<(), Error> {
        self.change(|transaction| {
            transaction.execute(
                "REPLACE INTO reviews (review, document, computer, used, record)
                 VALUES (?1, ?2, ?3, (SELECT coalesce(max(used), 0) + 1 FROM reviews), ?4)",
                params![
                    kept.review,
                    kept.document,
                    kept.computer.as_str(),
                    kept.record
                ],
            )?;
            transaction.execute(
                "DELETE FROM reviews WHERE used NOT IN
                 (SELECT used FROM reviews ORDER BY used DESC LIMIT ?1)",
                [KEPT],
            )?;
            Ok(())
        })
    }

    /// Deletes a review of a document.
    pub fn delete_review(&self, document: &str, review: &str) -> Result<(), Error> {
        self.change(|transaction| {
            transaction.execute(
                "DELETE FROM reviews WHERE document = ?1 AND review = ?2",
                [document, review],
            )?;
            Ok(())
        })
    }

    /// All reviews of a document, the oldest first.
    pub fn reviews_of(&self, document: &str) -> Result<Vec<KeptReview>, Error> {
        self.find_reviews("document = ?1 ORDER BY used", document)
    }

    /// The review with this id, whatever document it's on.
    pub fn review(&self, review: &str) -> Result<Option<KeptReview>, Error> {
        let mut found = self.find_reviews("review = ?1 ORDER BY used DESC LIMIT 1", review)?;
        Ok(found.pop())
    }

    fn find_reviews(&self, which: &str, value: &str) -> Result<Vec<KeptReview>, Error> {
        let Some(file) = &*lock(&self.file) else {
            return Ok(Vec::new());
        };
        file.read(|connection| {
            let query =
                format!("SELECT review, document, computer, record FROM reviews WHERE {which}");
            let mut statement = connection.prepare(&query)?;
            let rows = statement.query_map([value], |row| {
                Ok(KeptReview {
                    review: row.get(0)?,
                    document: row.get(1)?,
                    computer: row.get::<_, String>(2)?.into(),
                    record: row.get(3)?,
                })
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }
}
