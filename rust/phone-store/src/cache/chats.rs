//! The chats that were open, one line for each. What a line holds is made and read by whoever shows chats.

use phone_views::ComputerKey;
use rusqlite::{Connection, OptionalExtension as _, params};

use super::Cache;
use crate::error::Error;
use crate::sent::lock;

/// All chats together take no more than this. One of them has at most about half a megabyte.
const MOST: usize = 200 * 1_000 * 1_000;

/// Whose chat is kept, and where it was then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptChat {
    /// The Fonso or the worker whose chat it is. There is one line for each: a chat that has gone on in another session has
    /// nothing to do with the old one any more.
    pub page: String,
    /// The program that the session ran in.
    pub harness: String,
    /// The session.
    pub session: String,
    /// The computer that has said it. `None` when that wasn't known.
    pub computer: Option<ComputerKey>,
}

/// A number that is higher than all before. The time of day would do for the order, too, but it can be set back.
const NEXT_USE: &str = "(SELECT coalesce(max(used), 0) + 1 FROM chats)";

/// The bytes of a chat, and the computer that has said them.
type Said = (Option<ComputerKey>, Vec<u8>);

impl Cache {
    /// Keeps a chat. It counts as the one used last, and those that weren't used for the longest go when there are too many.
    pub fn keep_chat(&self, chat: &KeptChat, bytes: &[u8]) -> Result<(), Error> {
        self.keep_chat_within(chat, bytes, MOST)
    }

    /// The same with another limit. For tests.
    #[doc(hidden)]
    pub fn keep_chat_within(
        &self,
        chat: &KeptChat,
        bytes: &[u8],
        most: usize,
    ) -> Result<(), Error> {
        let keep = format!(
            "REPLACE INTO chats (page, harness, session, computer, used, size, chat)
             VALUES (?1, ?2, ?3, ?4, {NEXT_USE}, ?5, ?6)"
        );
        // Each line with the size of all that were used after it and its own.
        let tidy = "DELETE FROM chats WHERE page <> ?1 AND page IN
            (SELECT page FROM (SELECT page, sum(size) OVER (ORDER BY used DESC) AS all_newer FROM chats)
             WHERE all_newer > ?2)";
        let size = i64::try_from(bytes.len()).unwrap_or(i64::MAX);
        let most = i64::try_from(most).unwrap_or(i64::MAX);
        let computer = chat.computer.as_ref().map(|computer| computer.as_str());
        let of = &chat.page;
        self.change(|transaction| {
            transaction.execute(
                &keep,
                params![of, chat.harness, chat.session, computer, size, bytes],
            )?;
            transaction.execute(tidy, params![of, most])?;
            Ok(())
        })
    }

    /// Reads the chat of this page, if it's the one with this session. With it, the computer that has said it.
    pub fn chat(&self, page: &str, harness: &str, session: &str) -> Result<Option<Said>, Error> {
        match &*lock(&self.file) {
            Some(file) => file.read(|connection| {
                let mut query = connection.prepare(
                    "SELECT computer, chat FROM chats
                     WHERE page = ?1 AND harness = ?2 AND session = ?3",
                )?;
                let chat = query.query_row([page, harness, session], |row| {
                    let computer: Option<String> = row.get(0)?;
                    Ok((computer.map(Into::into), row.get(1)?))
                });
                Ok(chat.optional()?)
            }),
            None => Ok(None),
        }
    }

    /// Notes that a chat was opened just now, so that it goes after those that were used before.
    pub fn chat_was_used(&self, page: &str) -> Result<(), Error> {
        let query = format!("UPDATE chats SET used = {NEXT_USE} WHERE page = ?1");
        self.change(|transaction| {
            transaction.execute(&query, [page])?;
            Ok(())
        })
    }

    /// Deletes the chat of this page, if it's the one with this session.
    pub fn forget_chat(&self, page: &str, harness: &str, session: &str) -> Result<(), Error> {
        self.change(|transaction| {
            transaction.execute(
                "DELETE FROM chats WHERE page = ?1 AND harness = ?2 AND session = ?3",
                [page, harness, session],
            )?;
            Ok(())
        })
    }
}

/// All of them without their bytes, the longest unused first.
pub(super) fn read(connection: &Connection) -> Result<Vec<KeptChat>, Error> {
    let mut query =
        connection.prepare("SELECT page, harness, session, computer FROM chats ORDER BY used")?;
    let chats = query.query_map([], |row| {
        let computer: Option<String> = row.get(3)?;
        Ok(KeptChat {
            page: row.get(0)?,
            harness: row.get(1)?,
            session: row.get(2)?,
            computer: computer.map(Into::into),
        })
    })?;
    Ok(chats.collect::<Result<_, _>>()?)
}
