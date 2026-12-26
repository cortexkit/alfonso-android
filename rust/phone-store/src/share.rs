//! What another app has shared with this one, from the first copied file until it's sent, and to whom the person has last
//! written, which decides who stands first in the list for the next share.
//!
//! A share has a number that whoever shows the window makes. Android can end the app at any moment and brings the window back
//! with this number, so everything is found by it. **A number is sent once:** when the app has ended after the write and
//! before the person has seen anything of it, they press "Send" again, and the line says that it's done.

use phone_merge::Millis;
use rusqlite::{Transaction, params};

use crate::error::Error;
use crate::files::{STAGED, SentFile, add_line, forget_share, has_line};
use crate::outbox::Written;
use crate::sent::Sent;
use crate::words::Field;

const DAY: Millis = 24 * 60 * 60 * 1_000;

/// What was shared and not sent stays for so long.
const UNSENT: Millis = DAY;

/// That a share was sent is remembered for so long. Its window can come back from the list of open apps days later.
const SENT: Millis = 7 * DAY;

/// So many are remembered to whom the person has last written.
const REMEMBERED: i64 = 50;

/// A share as its line describes it. Its files are among those of [`Sent::files`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptShare {
    /// Its number.
    pub number: String,
    /// When its first file came or, once it's sent, when that was.
    pub at: Millis,
    /// To whom it went, as [`OutboxChange::IsShared`](crate::OutboxChange::IsShared) has said it. `None` while it isn't sent.
    pub sent: Option<String>,
}

impl Sent {
    /// Adds a file to a share, behind those that are there. Its bytes have to be in the folder already.
    ///
    /// A file whose line is there already stays where it is: the same command can come twice. A share that was sent takes
    /// nothing more, and then the bytes belong to nobody.
    pub fn stage(&self, share: &str, file: &SentFile, at: Millis) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute(
                "INSERT OR IGNORE INTO shares (number, at, sent) VALUES (?1, ?2, NULL)",
                params![share, at],
            )?;
            let query = "SELECT sent IS NOT NULL FROM shares WHERE number = ?1";
            if transaction.query_row(query, [share], |row| row.get(0))?
                || has_line(transaction, &file.id)?
            {
                return Ok(());
            }
            add_line(transaction, STAGED, share, file)
        })
    }

    /// Throws a share away that wasn't sent. One that was sent stays.
    pub fn unstage(&self, share: &str) -> Result<(), Error> {
        self.write_and_free(|transaction| {
            // One that was sent has no files.
            let freed = forget_share(transaction, share)?;
            let query = "DELETE FROM shares WHERE number = ?1 AND sent IS NULL";
            transaction.execute(query, [share])?;
            Ok(freed)
        })
    }

    /// The files of a share that wasn't sent, in their order.
    pub fn staged(&self, share: &str) -> Result<Vec<SentFile>, Error> {
        self.files_of(STAGED, share)
    }

    /// All shares, the oldest first.
    pub fn shares(&self) -> Result<Vec<KeptShare>, Error> {
        self.file.read(|connection| {
            let query = "SELECT number, at, sent FROM shares ORDER BY at, number";
            let mut statement = connection.prepare(query)?;
            let shares = statement.query_map([], |row| {
                Ok(KeptShare {
                    number: row.get(0)?,
                    at: row.get(1)?,
                    sent: row.get(2)?,
                })
            })?;
            Ok(shares.collect::<Result<_, _>>()?)
        })
    }

    /// Forgets what was shared more than a day ago and never sent, and what was sent more than a week ago. Ask it at a start.
    ///
    /// One whose moment is as far ahead goes, too: somebody has set the clock back since.
    pub fn forget_old_shares(&self, now: Millis) -> Result<(), Error> {
        let is_old = |share: &KeptShare| {
            let stays = if share.sent.is_some() { SENT } else { UNSENT };
            now.abs_diff(share.at) > stays.unsigned_abs()
        };
        let mut old = self.shares()?;
        old.retain(is_old);
        if old.is_empty() {
            // Nearly every start has none, and a write costs a cheap phone up to 50 ms.
            return Ok(());
        }
        self.write_and_free(|transaction| {
            let mut freed = Vec::new();
            for share in &old {
                freed.extend(forget_share(transaction, &share.number)?);
                let query = "DELETE FROM shares WHERE number = ?1";
                transaction.execute(query, [&share.number])?;
            }
            Ok(freed)
        })
    }

    /// To whom the person has last written, the last one first, and at most 50 of them.
    pub fn written_to(&self) -> Result<Vec<Field>, Error> {
        self.file.read(|connection| {
            let query = "SELECT kind, id FROM written_to ORDER BY at DESC";
            let mut statement = connection.prepare(query)?;
            let mut rows = statement.query([])?;
            let mut fields = Vec::new();
            while let Some(row) = rows.next()? {
                let field = Field::from_columns(&row.get::<_, String>(0)?, row.get(1)?);
                fields.push(field.ok_or(Error::Damaged)?);
            }
            Ok(fields)
        })
    }
}

/// The person writes to somebody now. Whoever wasn't written to for longest goes when there are too many.
pub(crate) fn note_written(transaction: &Transaction, written: Written<'_>) -> Result<(), Error> {
    let (kind, id) = written.to.columns();
    // Always later than the last one, also when several are written to at the same moment or somebody has set the clock back.
    // Otherwise a day with a wrong clock would keep its Fonsos in front for good.
    transaction.execute(
        "REPLACE INTO written_to (kind, id, at)
         VALUES (?1, ?2, MAX(?3, (SELECT COALESCE(MAX(at) + 1, ?3) FROM written_to)))",
        params![kind, id, written.at],
    )?;
    transaction.execute(
        "DELETE FROM written_to WHERE (kind, id) NOT IN
         (SELECT kind, id FROM written_to ORDER BY at DESC LIMIT ?1)",
        [REMEMBERED],
    )?;
    Ok(())
}

/// Notes that a share was sent, and gives the names of its files.
pub(crate) fn is_sent(
    transaction: &Transaction,
    share: &str,
    sent: &str,
    at: Millis,
) -> Result<Vec<String>, Error> {
    let noted = transaction.execute(
        "INSERT INTO shares (number, at, sent) VALUES (?1, ?2, ?3)
         ON CONFLICT (number) DO UPDATE SET at = excluded.at, sent = excluded.sent
         WHERE sent IS NULL",
        params![share, at, sent],
    )?;
    if noted != 1 {
        return Err(Error::System("this share was sent before".into()));
    }
    forget_share(transaction, share)
}
