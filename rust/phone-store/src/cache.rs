//! `cache.db`: what the computers said last. All of it can be read again from them.

mod cards;
mod chats;
mod documents;
mod features;
mod genomes;
mod permissions;
mod reviews;
mod sizes;

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use cortexkit_store::Migration;
use phone_merge::{SavedHolder, SavedMemory, SavedQuestionsRead, SavedRoom};
use phone_views::{BoardSeen, Input, KeptBoard, KeptRoom, Part};
use rusqlite::{Connection, Transaction, params};

use crate::error::{Error, NotOpened};
use crate::file::{Commit, File, Folder, Shape};
use crate::sent::lock;
use crate::sort::{CacheAction, ForCache};

pub use cards::{CardBytes, KeptCardView, KeptCards};
pub use chats::KeptChat;
pub use genomes::KeptGenome;
pub use reviews::KeptReview;
pub use sizes::{CachePart, CacheSizes};

pub(crate) const CACHE: Shape = Shape {
    file: "cache.db",
    versions_of: "cache",
    migrations: &[Migration {
        version: 1,
        statements: include_str!("cache-1.sql"),
    }],
    commit: Commit::WithSystem,
    // All of it is read at the start anyway, and what turns out to be damaged later is thrown away then.
    every_row: None,
};

/// `cache.db`, or the place where it will be.
///
/// The app doesn't depend on it: when it can't be opened or the storage is full, there is none for a while, and the next
/// [`write`](Self::write) begins a new one.
///
/// A write counts when the system has it. It survives the end of the app, and after an empty battery the last ones may be
/// missing. It may be shared between threads; one call waits for the other.
pub struct Cache {
    folder: Arc<Folder>,
    app: String,
    file: Mutex<Option<File>>,
}

/// What became of `cache.db` when the store was opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheStart {
    /// It was there and is used.
    Kept,
    /// There was none.
    First,
    /// The caller has asked for a new one.
    Asked,
    /// It was made by another version of the app.
    OtherVersion,
    /// It couldn't be read any more, or not all of it.
    Damaged,
}

/// What the file held.
#[derive(Default)]
pub(crate) struct Kept {
    pub memory: SavedMemory,
    pub parts: Vec<Input>,
    pub genomes: Vec<KeptGenome>,
    pub chats: Vec<KeptChat>,
    pub cards: KeptCards,
}

impl Cache {
    pub(crate) fn new(folder: Arc<Folder>, app: &str) -> Self {
        Self {
            folder,
            app: app.into(),
            file: Mutex::default(),
        }
    }

    /// Reads all of the file, and throws it away if that isn't possible.
    pub(crate) fn open(&self, fresh: bool) -> (CacheStart, Kept) {
        let mut held = lock(&self.file);
        let there = self.folder.file(CACHE.file).exists();
        let start = match self.read_old(fresh, there) {
            Ok((file, kept)) => {
                *held = Some(file);
                return (CacheStart::Kept, kept);
            }
            Err(start) => start,
        };
        // Without a new one there is none for now. That's no reason to keep the person out.
        *held = self.begin().ok();
        (start, Kept::default())
    }

    fn read_old(&self, fresh: bool, there: bool) -> Result<(File, Kept), CacheStart> {
        if fresh {
            return Err(CacheStart::Asked);
        }
        if !there {
            return Err(CacheStart::First);
        }
        let file = (self.folder.open(&CACHE)).map_err(|error| match error {
            NotOpened::Error(Error::NewerApp) => CacheStart::OtherVersion,
            _ => CacheStart::Damaged,
        })?;
        match file.made_by() {
            Ok(app) if app == self.app => {}
            Ok(_) => return Err(CacheStart::OtherVersion),
            Err(_) => return Err(CacheStart::Damaged),
        }
        let kept = file.read(read).map_err(|_| CacheStart::Damaged)?;
        Ok((file, kept))
    }

    /// Begins a new file. An old one must be closed.
    fn begin(&self) -> Result<File, Error> {
        let file = self.folder.begin(&CACHE, &self.app)?;
        // So that the room of what is deleted later can be given back in small steps, see `give_back`. SQLite takes this setting only when it
        // writes the whole file anew, and now there is nearly nothing in it.
        file.on_writer(|connection| {
            Ok(connection.execute_batch("PRAGMA auto_vacuum = INCREMENTAL; VACUUM;")?)
        })?;
        Ok(file)
    }

    /// Writes all of it in one transaction. A damaged file is replaced by a new one on the way.
    ///
    /// After an error the caller may write the same again later, or drop it: then the next start shows something older.
    /// Never call it from the thread that draws or the one that decides.
    pub fn write(&self, changes: &ForCache) -> Result<(), Error> {
        if changes.is_empty() {
            return Ok(());
        }
        self.change(|transaction| {
            for change in &changes.0 {
                write(transaction, change)?;
            }
            Ok(())
        })
    }

    /// Does `change` in one transaction, in a new file if there is none or if the old one is damaged.
    fn change(&self, change: impl Fn(&Transaction) -> Result<(), Error>) -> Result<(), Error> {
        let mut held = lock(&self.file);
        let mut write = || {
            let file = match &*held {
                Some(file) => file,
                None => held.insert(self.begin()?),
            };
            file.write(|transaction| change(transaction))
                .inspect_err(|error| {
                    if *error == Error::Damaged {
                        *held = None;
                    }
                })
        };
        match write() {
            Err(Error::Damaged) => write(),
            done => done,
        }
    }

    /// Brings the file into its short form. Call it when the app has left the front and everything is written, because a
    /// long log makes the next start slow.
    pub fn shorten(&self) -> Result<(), Error> {
        lock(&self.file).as_ref().map_or(Ok(()), File::shorten)
    }

    /// Throws everything away: what the computers of an account have said is nobody's business once the phone doesn't belong to
    /// it any more. The next write begins a new file.
    pub fn clear(&self) -> Result<(), Error> {
        self.give_up().map(drop)
    }

    /// Deletes the file, because `sent.db` needs its room. Says whether there was one.
    pub(crate) fn give_up(&self) -> Result<bool, Error> {
        let mut held = lock(&self.file);
        *held = None;
        self.folder.delete(CACHE.file)
    }

    /// One of SQLite's settings as the open file has it. For tests: a wrong one shows nowhere else.
    #[doc(hidden)]
    pub fn sqlite_setting(&self, name: &str) -> Result<String, Error> {
        match &*lock(&self.file) {
            Some(file) => file.setting(name),
            None => Err(Error::System("there is no cache.db".into())),
        }
    }
}

impl fmt::Debug for Cache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cache").finish_non_exhaustive()
    }
}

fn part_name(part: Part) -> &'static str {
    match part {
        Part::Names => "names",
        Part::Places => "places",
        Part::Fleet => "fleet",
        Part::Questions => "questions",
        Part::Approvals => "approvals",
        Part::Rooms => "rooms",
    }
}

fn write(transaction: &Transaction, change: &CacheAction) -> Result<(), Error> {
    match change {
        CacheAction::Part(computer, part, body) => {
            transaction.execute(
                "INSERT INTO parts (computer, part, body) VALUES (?1, ?2, ?3)
                 ON CONFLICT DO UPDATE SET body = excluded.body",
                params![computer.as_str(), part_name(*part), body],
            )?;
        }
        CacheAction::LastAnswer(computer, at) => {
            transaction.execute(
                "REPLACE INTO computers (computer, last_answer) VALUES (?1, ?2)",
                params![computer.as_str(), at],
            )?;
        }
        CacheAction::Forget(computer) => {
            for table in [
                "parts",
                "computers",
                "memory",
                "boards",
                "rooms",
                "permissions",
                "reviews",
                "chats",
                "kept_for_features",
            ] {
                let query = format!("DELETE FROM {table} WHERE computer = ?1");
                transaction.execute(&query, [computer.as_str()])?;
            }
        }
        CacheAction::Memory(memory) => write_memory(transaction, memory)?,
        CacheAction::Board(kept) => {
            let KeptBoard {
                computer,
                fonso,
                version,
                body,
                seen,
            } = kept;
            transaction.execute(
                "REPLACE INTO boards (fonso, computer, version, body, seen_at, listed_at, used)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    fonso.as_str(),
                    computer.as_str(),
                    version,
                    body,
                    seen.at,
                    seen.row,
                    seen.used
                ],
            )?;
        }
        // The computer is named, so that what is known about one board can't be written to another one's.
        CacheAction::BoardSeen(computer, fonso, seen) => {
            transaction.execute(
                "UPDATE boards SET seen_at = ?3, listed_at = ?4, used = ?5
                 WHERE fonso = ?1 AND computer = ?2",
                params![
                    fonso.as_str(),
                    computer.as_str(),
                    seen.at,
                    seen.row,
                    seen.used
                ],
            )?;
        }
        CacheAction::ForgetBoard(fonso) => {
            transaction.execute("DELETE FROM boards WHERE fonso = ?1", [fonso.as_str()])?;
        }
        CacheAction::Room(kept) => {
            transaction.execute(
                "REPLACE INTO rooms (room, computer, body, used) VALUES (?1, ?2, ?3, ?4)",
                params![
                    kept.room.as_str(),
                    kept.computer.as_str(),
                    &*kept.body,
                    kept.used
                ],
            )?;
        }
        CacheAction::RoomUsed(room, used) => {
            transaction.execute(
                "UPDATE rooms SET used = ?2 WHERE room = ?1",
                params![room.as_str(), used],
            )?;
        }
        CacheAction::ForgetRoom(room) => {
            transaction.execute("DELETE FROM rooms WHERE room = ?1", [room.as_str()])?;
        }
    }
    Ok(())
}

const HOLDER: &str = "holder";
const QUESTIONS_READ: &str = "questions_read";
const ROOM: &str = "room";

type Entries = BTreeMap<(String, String, String), i64>;

/// Writes only the entries that differ. One Fonso that moves changes one line of a thousand.
fn write_memory(transaction: &Transaction, memory: &SavedMemory) -> Result<(), Error> {
    let entry = |kind: &str, about: &str, computer: &str, number| {
        (
            (kind.to_owned(), about.to_owned(), computer.to_owned()),
            number,
        )
    };
    let holders =
        (memory.holders.iter()).map(|it| entry(HOLDER, &it.fonso, &it.computer, it.epoch));
    let read =
        (memory.questions_read.iter()).map(|it| entry(QUESTIONS_READ, &it.fonso, "", it.epoch));
    let rooms = (memory.rooms.iter()).map(|it| entry(ROOM, &it.room, &it.computer, 0));
    let new: Entries = holders.chain(read).chain(rooms).collect();
    let old = read_entries(transaction)?;

    let mut delete = transaction
        .prepare("DELETE FROM memory WHERE kind = ?1 AND about = ?2 AND computer = ?3")?;
    for (kind, about, computer) in old.keys().filter(|key| !new.contains_key(*key)) {
        delete.execute([kind, about, computer])?;
    }
    let mut put = transaction
        .prepare("REPLACE INTO memory (kind, about, computer, number) VALUES (?1, ?2, ?3, ?4)")?;
    for (key, number) in new
        .iter()
        .filter(|(key, number)| old.get(*key) != Some(*number))
    {
        put.execute(params![key.0, key.1, key.2, number])?;
    }
    Ok(())
}

fn read_entries(connection: &Connection) -> Result<Entries, Error> {
    let mut statement = connection.prepare("SELECT kind, about, computer, number FROM memory")?;
    let entries = statement.query_map([], |row| {
        Ok(((row.get(0)?, row.get(1)?, row.get(2)?), row.get(3)?))
    })?;
    Ok(entries.collect::<Result<_, _>>()?)
}

fn read(connection: &Connection) -> Result<Kept, Error> {
    let mut kept = Kept::default();
    for ((kind, about, computer), number) in read_entries(connection)? {
        match kind.as_str() {
            HOLDER => kept.memory.holders.push(SavedHolder {
                fonso: about,
                computer,
                epoch: number,
            }),
            QUESTIONS_READ => kept.memory.questions_read.push(SavedQuestionsRead {
                fonso: about,
                epoch: number,
            }),
            ROOM => kept.memory.rooms.push(SavedRoom {
                room: about,
                computer,
            }),
            _ => return Err(Error::Damaged),
        }
    }
    // Without the moment of its last answer, a page couldn't say how old a part is. So it isn't shown then.
    let mut statement = connection.prepare(
        "SELECT computer, part, body, last_answer FROM parts JOIN computers USING (computer)
         ORDER BY parts.rowid",
    )?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let part: String = row.get(1)?;
        let part = Part::ALL
            .into_iter()
            .find(|known| part_name(*known) == part);
        kept.parts.push(Input::Restored {
            computer: row.get::<_, String>(0)?.into(),
            part: part.ok_or(Error::Damaged)?,
            body: row.get(2)?,
            last_answer: row.get(3)?,
        });
    }
    let mut statement = connection.prepare(
        "SELECT computer, fonso, version, body, seen_at, listed_at, used FROM boards ORDER BY used",
    )?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        kept.parts.push(Input::RestoredBoard(KeptBoard {
            computer: row.get::<_, String>(0)?.into(),
            fonso: row.get::<_, String>(1)?.into(),
            version: row.get(2)?,
            body: row.get(3)?,
            seen: BoardSeen {
                at: row.get(4)?,
                row: row.get(5)?,
                used: row.get(6)?,
            },
        }));
    }
    let mut statement =
        connection.prepare("SELECT room, computer, body, used FROM rooms ORDER BY used")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        kept.parts.push(Input::RestoredRoom(KeptRoom {
            room: row.get::<_, String>(0)?.into(),
            computer: row.get::<_, String>(1)?.into(),
            body: row.get::<_, Vec<u8>>(2)?.into(),
            used: row.get(3)?,
        }));
    }
    kept.genomes = genomes::read(connection)?;
    kept.chats = chats::read(connection)?;
    kept.cards = cards::read(connection)?;
    Ok(kept)
}
