//! The lists of questions and of rooms, and the notices of their watches, which keep to the same rules.
//!
//! # The rules of the service
//!
//! A watch begins with a `resync`. It carries no rows, so the whole list has to be read with its own call. After that
//! each `changes` carries
//!
//! - `changed`: the rows that are new or different, whole, each with its `version`;
//! - `ids`: every row of the list as it is now. A row that isn't named there has left. A question that was answered
//!   comes once more in `changed` and isn't in `ids`, so `changed` alone doesn't mean that a row belongs to the list;
//! - `cursor`: from where to open the watch again.
//!
//! Rooms also carry `removed`. It says nothing that `ids` doesn't, so it isn't read.
//!
//! A `resync` can also come in the middle of a watch, for example when the changes are too big for a notice.
//!
//! # Finding out that a notice was lost
//!
//! A notice doesn't name the one before it, and the numbers may skip, so a gap in them means nothing. Three things
//! do show it: the notice comes from another run of the service, it is older than the last one, or its `ids` name a
//! row that is neither held nor in the notice. What can't be seen is a lost notice that only changed rows already
//! held.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Debug,
};

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::{
    answer::{Fields, Json, Listed, Unexpected, Unreadable, body, filled, object},
    shown::{Entry, ListChanges, ReadMark, Row, Shown},
};

/// Where a service was in its own count when it looked at something. Two numbers are comparable only if they come from
/// the same run of the service, its `incarnation`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Point {
    incarnation: String,
    seq: u64,
}

/// A row whose list is kept up to date by a watch with the rules of this module.
pub trait Watched: Row {
    /// Whether the service counts each time it looks at the list, and says so in every row it lists and in every
    /// notice (`asOf`).
    ///
    /// Then every notice has a higher number than the one before, and an answer can be compared with a notice.
    /// Otherwise the versions of rows count in the cursor of the watch, two notices in a row can have the same number,
    /// and an answer has none.
    const STAMPED: bool;

    /// The whole answer of the call that reads the list.
    type Answer;

    /// What an answer and each notice carry as a whole beside the rows.
    type Beside: Clone + Debug + Default + PartialEq;

    /// Reads one row.
    fn read(raw: &RawValue) -> Result<Self, Unreadable>;

    /// Reads what stands beside the rows in a notice of changes.
    fn beside(notice: &RawValue) -> Result<Self::Beside, String>;

    /// The rows of an answer, and what stands beside them.
    fn parts(answer: Self::Answer) -> (Listed<Self>, Self::Beside);
}

open_words! {
    /// What a notice of the questions or the rooms does.
    NoticeKind {
        /// The list has to be read anew. The notice carries no rows.
        Resync => "resync",
        /// It changes single rows.
        Changes => "changes",
    }
}

/// One notice of the watch of the questions or the rooms. [`WatchedList::apply`] takes it over.
#[derive(Clone, Debug)]
pub struct WatchNotice<T: Watched> {
    kind: NoticeKind,
    content: Content<T>,
}

#[derive(Clone, Debug)]
enum Content<T: Watched> {
    Resync(Position),
    Changes(Position, Batch<T>),
    Unknown,
}

/// Where a notice stands in its watch.
#[derive(Clone, Debug)]
struct Position {
    at: Point,
    cursor: Json,
}

/// The changes of one notice, or of several in a row.
#[derive(Clone, Debug)]
struct Batch<T: Watched> {
    changed: Changed<T>,
    /// Every row of the list after them.
    ids: BTreeSet<String>,
    nameless: Vec<Unreadable>,
    /// What is wrong with the first entry that has no row or no version. With such a one it can't be said what the
    /// notice changes.
    broken: Option<String>,
    beside: T::Beside,
}

/// Rows by id, each with its version.
type Changed<T> = BTreeMap<String, (u64, Entry<T>)>;

fn insert<T>(to: &mut Changed<T>, id: String, version: u64, entry: Entry<T>) {
    if to.get(&id).is_none_or(|(held, _)| *held <= version) {
        to.insert(id, (version, entry));
    }
}

impl<T: Watched> Batch<T> {
    fn read_entry(&mut self, raw: &RawValue) {
        #[derive(Deserialize)]
        struct Wire<'a> {
            #[serde(borrow)]
            row: &'a RawValue,
            version: u64,
        }
        let Wire { row, version } = match object(raw) {
            Ok(entry) => entry,
            Err(reason) => {
                (self.broken).get_or_insert_with(|| format!("changed: {reason}"));
                return;
            }
        };
        match T::read(row) {
            Ok(row) => insert(&mut self.changed, row.key().to_owned(), version, Ok(row)),
            Err(row) => match row.id.clone() {
                Some(id) => insert(&mut self.changed, id, version, Err(row)),
                None => self.nameless.push(row),
            },
        }
    }

    /// Adds the changes of the next notice.
    fn join(&mut self, next: Self) {
        for (id, (version, entry)) in next.changed {
            insert(&mut self.changed, id, version, entry);
        }
        self.changed.retain(|id, _| next.ids.contains(id));
        self.ids = next.ids;
        self.beside = next.beside;
    }
}

impl<T: Watched> WatchNotice<T> {
    /// What the notice does.
    pub fn kind(&self) -> &NoticeKind {
        &self.kind
    }

    /// Why [`WatchedList::apply`] will take this notice for a lost one, although it could be read: something in it
    /// doesn't say what it changes, so none of it can be used. The words are of the same kind as those of
    /// [`Unexpected`], and never quote the notice.
    ///
    /// A row in it that can't be read is no such reason. It stands in the list as unreadable.
    pub fn unusable(&self) -> Option<&str> {
        match &self.content {
            Content::Changes(_, batch) => batch.broken.as_deref(),
            Content::Resync(_) | Content::Unknown => None,
        }
    }

    pub(crate) fn read(bytes: &[u8]) -> Result<Self, Unexpected> {
        #[derive(Deserialize)]
        struct Kind {
            kind: NoticeKind,
        }
        #[derive(Deserialize)]
        struct Place<'a> {
            #[serde(borrow, rename = "asOf")]
            as_of: Option<&'a RawValue>,
            #[serde(borrow)]
            cursor: &'a RawValue,
        }
        #[derive(Deserialize)]
        struct Changes<'a> {
            #[serde(borrow)]
            changed: Vec<&'a RawValue>,
            ids: Vec<String>,
        }
        let raw = body(bytes)?;
        let Kind { kind } = object(raw).map_err(Unexpected::new)?;
        if let NoticeKind::Other(_) = kind {
            let content = Content::Unknown;
            return Ok(Self { kind, content });
        }
        let place: Place<'_> = object(raw).map_err(Unexpected::new)?;
        let at = if T::STAMPED {
            let as_of = place
                .as_of
                .ok_or_else(|| Unexpected::new("missing field `asOf`"))?;
            object(as_of).map_err(|reason| Unexpected::new(format!("asOf: {reason}")))?
        } else {
            object(place.cursor).map_err(|reason| Unexpected::new(format!("cursor: {reason}")))?
        };
        let position = Position {
            at,
            cursor: Json::copy(place.cursor),
        };
        if kind == NoticeKind::Resync {
            let content = Content::Resync(position);
            return Ok(Self { kind, content });
        }
        let changes: Changes<'_> = object(raw).map_err(Unexpected::new)?;
        let mut batch = Batch {
            changed: Changed::new(),
            ids: changes.ids.into_iter().filter_map(filled).collect(),
            nameless: Vec::new(),
            broken: None,
            beside: T::beside(raw).map_err(Unexpected::new)?,
        };
        for entry in changes.changed {
            batch.read_entry(entry);
        }
        let content = Content::Changes(position, batch);
        Ok(Self { kind, content })
    }
}

/// The rows held, with the version of each. A row of an answer that gives no versions has version zero.
#[derive(Clone, Debug)]
struct Held<T> {
    shown: Shown<T>,
    versions: BTreeMap<String, u64>,
}

impl<T> Default for Held<T> {
    fn default() -> Self {
        Self {
            shown: Shown::default(),
            versions: BTreeMap::new(),
        }
    }
}

impl<T: Watched> Held<T> {
    fn version(&self, id: &str) -> u64 {
        self.versions.get(id).copied().unwrap_or(0)
    }

    /// Whether the list as a notice knows it has a row that is neither held nor in the notice.
    fn lacks(&self, batch: &Batch<T>) -> bool {
        batch
            .ids
            .iter()
            .any(|id| !self.shown.holds(id) && !batch.changed.contains_key(id))
    }

    /// Puts the changes in and drops the rows that left. Returns the ids of the rows that are different now.
    fn merge(&mut self, seq: u64, batch: Batch<T>) -> Vec<String> {
        let mut ids = Vec::new();
        for (id, (version, entry)) in batch.changed {
            if !batch.ids.contains(&id) || self.version(&id) > version {
                continue;
            }
            self.versions.insert(id.clone(), version);
            if self.shown.put(id.clone(), entry) {
                ids.push(id);
            }
        }
        let left: Vec<String> = self
            .shown
            .ids()
            .filter(|id| !batch.ids.contains(*id) && self.version(id) <= seq)
            .cloned()
            .collect();
        for id in left {
            self.shown.remove(&id);
            self.versions.remove(&id);
            ids.push(id);
        }
        ids
    }
}

/// A list of questions or rooms as one computer has it, kept up to date with the notices of its watch.
///
/// Open the watch, and give every notice to [`apply`](Self::apply). After each notice and each answer look at
/// [`must_be_read`](Self::must_be_read): if it says so, call [`begin_read`](Self::begin_read), ask the computer for
/// the whole list, and give the answer to [`replace`](Self::replace). Go on applying notices meanwhile. When the
/// watch ends, open it again with [`cursor`](Self::cursor).
///
/// Until a new answer is there, the rows held stay as they are. So a list on a screen never empties, and never shows
/// only a part, while it is read.
#[derive(Clone, Debug)]
pub struct WatchedList<T: Watched> {
    held: Held<T>,
    beside: T::Beside,
    read: bool,
    /// Notices can't bring what is held up to date any more.
    stale: bool,
    /// The last whole answer had rows without an id.
    has_nameless: bool,
    /// When the service looked at the list for the last whole answer, if the answer says so.
    answered_at: Option<Point>,
    /// The last notice.
    last: Option<Position>,
    reads: u64,
    reading: Option<Reading<T>>,
}

/// A whole list that has been asked for.
#[derive(Clone, Debug)]
struct Reading<T: Watched> {
    mark: ReadMark,
    /// What notices have changed since, and the point of the last of them. The answer can be older than they are.
    since: Option<(Point, Batch<T>)>,
    /// A notice was lost since, and the answer can be from before it.
    spoiled: bool,
}

impl<T: Watched> Default for WatchedList<T> {
    fn default() -> Self {
        Self {
            held: Held::default(),
            beside: T::Beside::default(),
            read: false,
            stale: true,
            has_nameless: false,
            answered_at: None,
            last: None,
            reads: 0,
            reading: None,
        }
    }
}

impl<T: Watched> WatchedList<T> {
    /// A list from an answer that nobody can say the age of. It counts as read, and it has to be read anew.
    pub(crate) fn kept(answer: T::Answer) -> Self {
        let (listed, beside) = T::parts(answer);
        let mut list = Self {
            beside,
            read: true,
            ..Self::default()
        };
        list.has_nameless = !list.held.shown.fill(listed).is_empty();
        list
    }

    /// The rows by id.
    pub fn rows(&self) -> &BTreeMap<String, T> {
        &self.held.shown.rows
    }

    /// The rows of the list that can't be read, by id.
    pub fn unreadable(&self) -> &BTreeMap<String, Unreadable> {
        &self.held.shown.unreadable
    }

    /// What the last answer or notice carried beside the rows.
    pub(crate) fn beside(&self) -> &T::Beside {
        &self.beside
    }

    /// Whether a whole list has arrived. Until then an empty list means that nothing is known.
    pub fn is_read(&self) -> bool {
        self.read
    }

    /// Whether the whole list has to be asked for now: it was never read, its watch began anew, or a notice was lost.
    /// `false` while an answer that will do is on its way.
    pub fn must_be_read(&self) -> bool {
        self.stale && self.reading.as_ref().is_none_or(|reading| reading.spoiled)
    }

    /// The cursor to open the watch with again, sent back as it is, for the changes since the last notice. `None` if
    /// there was no notice yet.
    ///
    /// It doesn't say that the list is complete. If the list has to be read, it still has to be after the watch was
    /// opened again.
    pub fn cursor(&self) -> Option<&Json> {
        self.last.as_ref().map(|last| &last.cursor)
    }

    /// To be called just before the whole list is asked for. The mark belongs to that one call. The answer to an
    /// earlier call isn't taken any more.
    pub fn begin_read(&mut self) -> ReadMark {
        let mark = ReadMark::next(&mut self.reads);
        self.reading = Some(Reading {
            mark,
            since: None,
            spoiled: false,
        });
        mark
    }

    /// To be called when no answer will come to the call that `read` belongs to.
    pub fn read_failed(&mut self, read: ReadMark) {
        self.reading.take_if(|reading| reading.mark == read);
    }

    /// To be called when a notice is known to be lost, for example because it couldn't be read at all.
    pub fn notice_lost(&mut self) {
        self.stale = true;
        self.answered_at = None;
        if let Some(reading) = &mut self.reading {
            reading.spoiled = true;
        }
    }

    /// Takes a whole answer in place of the rows held, together with what notices have changed since it was asked for.
    ///
    /// Only the answer to the last call begun is taken. Another one changes nothing.
    pub fn replace(&mut self, read: ReadMark, answer: T::Answer) -> ListChanges {
        let Some(reading) = self.reading.take_if(|reading| reading.mark == read) else {
            return ListChanges::default();
        };
        let (listed, mut beside) = T::parts(answer);
        let (answered_at, versions) = stamps(&listed);
        let mut held = Held {
            shown: Shown::default(),
            versions,
        };
        let nameless = held.shown.fill(listed);
        self.has_nameless = !nameless.is_empty();
        self.stale = reading.spoiled;
        if let Some((at, since)) = reading.since
            && !covers(answered_at.as_ref(), &at)
        {
            if held.lacks(&since) && !self.has_nameless {
                self.stale = true;
            } else {
                beside = since.beside.clone();
                held.merge(at.seq, since);
            }
        }
        let changes = ListChanges {
            ids: self.held.shown.difference(&held.shown),
            pending: self.beside != beside,
            replaced: true,
            nameless,
        };
        self.held = held;
        self.beside = beside;
        self.answered_at = answered_at;
        self.read = true;
        changes
    }

    /// Takes a notice of the watch.
    ///
    /// A notice that doesn't follow on what is held changes nothing, and [`must_be_read`](Self::must_be_read) says so
    /// from then on. A notice of an unknown kind is passed over.
    pub fn apply(&mut self, notice: WatchNotice<T>) -> ListChanges {
        let (position, mut batch) = match notice.content {
            Content::Unknown => return ListChanges::default(),
            Content::Resync(position) => {
                self.last = Some(position);
                self.notice_lost();
                return ListChanges::default();
            }
            Content::Changes(position, batch) => (position, batch),
        };
        let at = position.at.clone();
        let order = self.order(&at);
        // The cursor never goes back to an older notice.
        if order != Order::Late {
            self.last = Some(position);
        }
        if order != Order::Next || batch.broken.is_some() {
            self.notice_lost();
            return ListChanges::default();
        }
        if let Some(reading) = &mut self.reading
            && !reading.spoiled
        {
            match &mut reading.since {
                Some((point, since)) => {
                    since.join(batch.clone());
                    *point = at.clone();
                }
                none => *none = Some((at.clone(), batch.clone())),
            }
        }
        // Either the notice changes a list that isn't here yet, or the list here is newer than the notice.
        if self.stale || covers(self.answered_at.as_ref(), &at) {
            return ListChanges::default();
        }
        // A row without a readable id can be the one that lacks. Reading the list again wouldn't bring it.
        if self.held.lacks(&batch) && !self.has_nameless {
            self.notice_lost();
            return ListChanges::default();
        }
        let nameless = std::mem::take(&mut batch.nameless);
        let beside = std::mem::replace(&mut self.beside, batch.beside.clone());
        ListChanges {
            ids: self.held.merge(at.seq, batch),
            pending: beside != self.beside,
            replaced: false,
            nameless,
        }
    }

    /// How a notice stands to the one before it and to the list held.
    fn order(&self, at: &Point) -> Order {
        let Some(last) = &self.last else {
            return Order::Elsewhere;
        };
        if last.at.incarnation != at.incarnation
            || (self.answered_at.as_ref()).is_some_and(|list| list.incarnation != at.incarnation)
        {
            Order::Elsewhere
        } else if at.seq < last.at.seq || (T::STAMPED && at.seq == last.at.seq) {
            Order::Late
        } else {
            Order::Next
        }
    }
}

#[derive(PartialEq, Eq)]
enum Order {
    /// It comes after the last notice.
    Next,
    /// A newer notice came before it, so the changes in it were missing until now.
    Late,
    /// It belongs to another run of the service than the list or the last notice, or to a watch whose beginning is
    /// missing.
    Elsewhere,
}

/// Whether a list has everything that a notice says, because the service looked at it later. A list from another run
/// of the service was asked for after the notices, so it has it too.
fn covers(list: Option<&Point>, notice: &Point) -> bool {
    list.is_some_and(|list| list.incarnation != notice.incarnation || list.seq >= notice.seq)
}

/// When the service looked at the rows of an answer, and the version of each.
///
/// All rows of an answer were looked at in one go. If they don't agree on the run of the service, or one doesn't say
/// it, nothing is known. An empty answer doesn't say it either.
fn stamps<T: Watched>(listed: &Listed<T>) -> (Option<Point>, BTreeMap<String, u64>) {
    let nothing = (None, BTreeMap::new());
    if !T::STAMPED {
        return nothing;
    }
    let readable = listed.rows.iter().map(|row| (Some(row.key()), row.json()));
    let unreadable = (listed.unreadable.iter()).map(|row| (row.id.as_deref(), &row.raw));
    let mut earliest: Option<Point> = None;
    let mut versions = BTreeMap::new();
    for (id, raw) in readable.chain(unreadable) {
        let as_of = Fields::of(raw).one("asOf");
        let Some(at) = as_of.and_then(|raw| object::<Point>(raw).ok()) else {
            return nothing;
        };
        if let Some(id) = id {
            versions.insert(id.to_owned(), at.seq);
        }
        match &mut earliest {
            Some(held) if held.incarnation != at.incarnation => return nothing,
            Some(held) => held.seq = held.seq.min(at.seq),
            none => *none = Some(at),
        }
    }
    (earliest, versions)
}
