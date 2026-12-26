//! How much room the parts of `cache.db` take, deleting one, and giving the room back to the phone.
//!
//! All of them lie in one file, so the size of the file says nothing about any of them. What counts is what their rows hold. SQLite says the
//! length of a value without reading it.

use rusqlite::Connection;

use super::Cache;
use crate::error::Error;
use crate::sent::lock;

/// A part that the person can have deleted. Everything in it can be read again from the computers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CachePart {
    /// The chats, and the cards that the makers of the tools have drawn for the calls in them.
    Chats,
    /// The rooms and the boards.
    RoomsAndBoards,
    /// What the Fonsos' pictures are drawn from.
    Genomes,
}

impl CachePart {
    /// Its tables, each with the column that holds nearly all of a row.
    fn tables(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Chats => &[
                ("chats", "chat"),
                ("card_views", "body"),
                ("card_templates", "template"),
            ],
            Self::RoomsAndBoards => &[("rooms", "body"), ("boards", "body")],
            Self::Genomes => &[("genomes", "genome")],
        }
    }

    fn bytes(self, connection: &Connection) -> Result<u64, Error> {
        let mut all = 0_u64;
        for (table, column) in self.tables() {
            let query = format!("SELECT coalesce(sum(length({column})), 0) FROM {table}");
            let bytes: i64 = connection.query_row(&query, [], |row| row.get(0))?;
            all = all.saturating_add(u64::try_from(bytes).unwrap_or_default());
        }
        Ok(all)
    }
}

/// How many bytes each part holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheSizes {
    /// See [`CachePart::Chats`].
    pub chats: u64,
    /// See [`CachePart::RoomsAndBoards`].
    pub rooms_and_boards: u64,
    /// See [`CachePart::Genomes`].
    pub genomes: u64,
}

impl Cache {
    /// Counts all parts. Without a file they are empty.
    pub fn sizes(&self) -> Result<CacheSizes, Error> {
        match &*lock(&self.file) {
            Some(file) => file.read(|connection| {
                Ok(CacheSizes {
                    chats: CachePart::Chats.bytes(connection)?,
                    rooms_and_boards: CachePart::RoomsAndBoards.bytes(connection)?,
                    genomes: CachePart::Genomes.bytes(connection)?,
                })
            }),
            None => Ok(CacheSizes::default()),
        }
    }

    /// Deletes these parts in one step. [`give_back`](Self::give_back) then gives their room to the phone.
    ///
    /// Deleting needs a little room itself. On a phone that has none left the whole file goes instead: nothing in it is only here, and
    /// making room is what the person has asked for.
    pub fn delete_parts(&self, parts: &[CachePart]) -> Result<(), Error> {
        if parts.is_empty() || lock(&self.file).is_none() {
            return Ok(());
        }
        let deleted = self.change(|transaction| {
            for (table, _) in parts.iter().flat_map(|part| part.tables()) {
                transaction.execute(&format!("DELETE FROM {table}"), [])?;
            }
            Ok(())
        });
        match deleted {
            Err(Error::Full) => self.clear(),
            deleted => deleted,
        }
    }

    /// Gives at most so many empty pages back to the phone, and says whether there are more. A page has 4 KB. Deleting alone only makes
    /// empty pages, which the file keeps for what is written next.
    ///
    /// It goes in small steps because one call waits for the other: giving back 200 MB at once would keep whoever opens a chat waiting for
    /// seconds. When the app ends in between, the rest is given back the next time.
    pub fn give_back(&self, pages: u32) -> Result<bool, Error> {
        /// SQLite can cut the end of the file off without writing all of it anew.
        const IN_STEPS: i64 = 2;
        let held = lock(&self.file);
        let Some(file) = &*held else {
            return Ok(false);
        };
        let has_more = file.on_writer(|connection| {
            let number = |name: &str| connection.pragma_query_value(None, name, |row| row.get(0));
            let before: i64 = number("freelist_count")?;
            if before == 0 || number("auto_vacuum")? != IN_STEPS {
                return Ok(false);
            }
            // It gives back one page with each row.
            let mut statement =
                connection.prepare(&format!("PRAGMA incremental_vacuum({pages})"))?;
            let mut rows = statement.query([])?;
            while rows.next()?.is_some() {}
            let after: i64 = number("freelist_count")?;
            // Should nothing come of it, another try wouldn't help.
            Ok(after > 0 && after < before)
        })?;
        if !has_more {
            // Until SQLite's log is taken over into the file, the file is as large as before.
            file.shorten()?;
        }
        Ok(has_more)
    }
}
