//! The list of approvals, and the notices of `consent.watch_pending` that keep it up to date.
//!
//! # The rules of the service
//!
//! A notice is one of three:
//!
//! - `reread`: the whole list has to be read with `consent.list_pending`. A watch opened without a cursor begins with
//!   it, and it can come at any time later. The watch goes on, or ends right after it.
//! - `changed`: one approval as it is now, whole. An approval that was answered, ran out or was taken back comes like
//!   this too, and then no longer waits.
//! - `removed`: the id of an approval that is gone.
//!
//! The last two carry a `cursor` with a version. It always goes up and may skip numbers, for example for an approval
//! that this app isn't shown, so a gap means nothing. The service never leaves out a change without a word: it sends
//! it, sends `reread`, or ends the watch. So unlike the lists of questions and rooms, this one doesn't look for lost
//! notices.
//!
//! An answer doesn't say how it stands to the notices. One that was asked for after a `reread` is at least as new as
//! that, and later notices are applied on top of it. A notice that was under way at that moment can show an older
//! state for an instant. The last notice about an approval always has its latest state.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::{
    answer::{Conditional, Fields, Json, Unexpected, Unreadable, body, filled, object},
    approvals::{ApprovalPage, ApprovalRow, ApprovalState, read_approval},
    shown::{Entry, ListChanges, ReadMark, Row, Shown},
};

impl Row for ApprovalRow {
    fn key(&self) -> &str {
        &self.id
    }

    fn json(&self) -> &Json {
        &self.raw
    }
}

open_words! {
    /// What a notice of `consent.watch_pending` does.
    ApprovalNoticeKind {
        /// The list has to be read anew.
        Reread => "reread",
        /// It brings one approval as it is now.
        Changed => "changed",
        /// It names an approval that is gone.
        Removed => "removed",
    }
}

/// One notice of `consent.watch_pending`. [`ApprovalList::apply`] takes it over.
#[derive(Clone, Debug)]
pub struct ApprovalNotice {
    kind: ApprovalNoticeKind,
    content: Content,
}

#[derive(Clone, Debug)]
enum Content {
    Reread,
    Change(Json, String, Fate),
    /// It names no approval.
    Nameless(Json, Unreadable),
    Unknown,
}

/// How an approval stands after a notice.
#[derive(Clone, Debug)]
enum Fate {
    Waits(Entry<ApprovalRow>),
    /// With its round, if the notice says it.
    Gone(Option<u64>),
}

impl Fate {
    fn of(entry: Entry<ApprovalRow>) -> Self {
        match entry {
            Ok(row) if row.state != ApprovalState::Pending => Self::Gone(Some(row.round)),
            // What can't be read may still say that it no longer waits.
            Err(row)
                if Fields::of(&row.raw)
                    .text("state")
                    .is_some_and(|state| state != ApprovalState::Pending.as_str()) =>
            {
                Self::Gone(None)
            }
            entry => Self::Waits(entry),
        }
    }

    fn round(&self) -> Option<u64> {
        match self {
            Self::Waits(Ok(row)) => Some(row.round),
            Self::Waits(Err(_)) => None,
            Self::Gone(round) => *round,
        }
    }
}

impl ApprovalNotice {
    /// What the notice does.
    pub fn kind(&self) -> &ApprovalNoticeKind {
        &self.kind
    }
}

/// Reads a notice of `consent.watch_pending`.
///
/// If it can't be read, tell the list with [`ApprovalList::notice_lost`].
pub fn read_approval_notice(bytes: &[u8]) -> Result<ApprovalNotice, Unexpected> {
    #[derive(Deserialize)]
    struct Kind {
        #[serde(rename = "type")]
        kind: ApprovalNoticeKind,
    }
    #[derive(Deserialize)]
    struct Changed<'a> {
        #[serde(borrow)]
        cursor: &'a RawValue,
        #[serde(borrow)]
        card: &'a RawValue,
    }
    #[derive(Deserialize)]
    struct Removed<'a> {
        #[serde(borrow)]
        cursor: &'a RawValue,
        elicitation_id: String,
    }
    let raw = body(bytes)?;
    let Kind { kind } = object(raw).map_err(Unexpected::new)?;
    let content = match &kind {
        ApprovalNoticeKind::Reread => Content::Reread,
        ApprovalNoticeKind::Changed => {
            let Changed { cursor, card } = object(raw).map_err(Unexpected::new)?;
            let cursor = Json::copy(cursor);
            match read_approval(card) {
                Ok(row) => Content::Change(cursor, row.id.clone(), Fate::of(Ok(row))),
                Err(row) => match row.id.clone() {
                    Some(id) => Content::Change(cursor, id, Fate::of(Err(row))),
                    None => Content::Nameless(cursor, row),
                },
            }
        }
        ApprovalNoticeKind::Removed => {
            let removed: Removed<'_> = object(raw).map_err(Unexpected::new)?;
            let id = filled(removed.elicitation_id)
                .ok_or_else(|| Unexpected::new("elicitation_id is empty"))?;
            Content::Change(Json::copy(removed.cursor), id, Fate::Gone(None))
        }
        ApprovalNoticeKind::Other(_) => Content::Unknown,
    };
    Ok(ApprovalNotice { kind, content })
}

/// The approvals that wait on one computer, kept up to date with the notices of its watch.
///
/// Open the watch, and give every notice to [`apply`](Self::apply). After each notice and each answer look at
/// [`must_be_read`](Self::must_be_read): if it says so, call [`begin_read`](Self::begin_read) and ask the computer for
/// the list. Give each page to [`take_page`](Self::take_page), and ask for the next one as long as
/// [`next_page`](Self::next_page) names one. Go on applying notices meanwhile. When the watch ends, open it again with
/// [`cursor`](Self::cursor).
///
/// The rows held stay as they are until the last page is there.
#[derive(Clone, Debug)]
pub struct ApprovalList {
    shown: Shown<ApprovalRow>,
    read: bool,
    stale: bool,
    revision: Option<String>,
    cursor: Option<Json>,
    reads: u64,
    reading: Option<Reading>,
}

/// A whole list that has been asked for.
#[derive(Clone, Debug)]
struct Reading {
    mark: ReadMark,
    /// The list held is that of a known revision, so "unchanged" is a possible answer.
    conditional: bool,
    pages: Option<Pages>,
    /// What notices have said since, by the approval's id. The answer can be older than they are.
    since: BTreeMap<String, Fate>,
    /// The list has to be read anew since, and the answer can be from before that.
    spoiled: bool,
}

impl Reading {
    fn may_be_unchanged(&self) -> bool {
        self.conditional && self.pages.is_none()
    }
}

/// The pages that have come so far.
#[derive(Clone, Debug)]
struct Pages {
    shown: Shown<ApprovalRow>,
    nameless: Vec<Unreadable>,
    revision: Option<String>,
    next: Option<Json>,
}

impl Default for ApprovalList {
    fn default() -> Self {
        Self {
            shown: Shown::default(),
            read: false,
            stale: true,
            revision: None,
            cursor: None,
            reads: 0,
            reading: None,
        }
    }
}

impl ApprovalList {
    /// The rows by id.
    pub fn rows(&self) -> &BTreeMap<String, ApprovalRow> {
        &self.shown.rows
    }

    /// The approvals of the list that can't be read, by id.
    pub fn unreadable(&self) -> &BTreeMap<String, Unreadable> {
        &self.shown.unreadable
    }

    /// Whether a whole list has arrived. Until then an empty list means that nothing is known.
    pub fn is_read(&self) -> bool {
        self.read
    }

    /// Whether the whole list has to be asked for now, from its first page. `false` while an answer that will do is on
    /// its way.
    pub fn must_be_read(&self) -> bool {
        self.stale && self.reading.as_ref().is_none_or(|reading| reading.spoiled)
    }

    /// Asks for the next page, sent back as it is, while a list of several pages is being read. `None` if no further
    /// page is needed.
    pub fn next_page(&self) -> Option<&Json> {
        let reading = self.reading.as_ref().filter(|reading| !reading.spoiled)?;
        reading.pages.as_ref()?.next.as_ref()
    }

    /// The cursor to open the watch with again, sent back as it is, for the changes since the last notice. `None` if
    /// no notice had one yet.
    ///
    /// It doesn't say that the list is complete. If the list has to be read, it still has to be after the watch was
    /// opened again.
    pub fn cursor(&self) -> Option<&Json> {
        self.cursor.as_ref()
    }

    /// Names the list held, for a call of `consent.list_pending` that answers only if anything has changed since.
    ///
    /// `None` once a notice has changed the list: what is held is then no longer the answer that the revision names.
    pub fn revision(&self) -> Option<&str> {
        self.revision.as_deref()
    }

    /// To be called just before the first page is asked for. The mark belongs to that page and all that follow it.
    /// Pages of an earlier reading aren't taken any more.
    ///
    /// The call may name the [`revision`](Self::revision) that the list has now, and no other.
    pub fn begin_read(&mut self) -> ReadMark {
        let mark = ReadMark::next(&mut self.reads);
        self.reading = Some(Reading {
            mark,
            conditional: self.revision.is_some(),
            pages: None,
            since: BTreeMap::new(),
            spoiled: false,
        });
        mark
    }

    /// To be called when no answer will come to the reading that `read` belongs to, or to one of its pages.
    pub fn read_failed(&mut self, read: ReadMark) {
        self.reading.take_if(|reading| reading.mark == read);
    }

    /// To be called when a notice is known to be lost, for example because it couldn't be read at all.
    pub fn notice_lost(&mut self) {
        self.stale = true;
        if let Some(reading) = &mut self.reading {
            reading.spoiled = true;
        }
    }

    /// Whether "unchanged" can be the answer to the reading that `read` belongs to. If it can't, because the call named
    /// no revision or a page has come already, such an answer says nothing about the list.
    pub fn may_be_unchanged(&self, read: ReadMark) -> bool {
        (self.reading.as_ref())
            .is_some_and(|reading| reading.mark == read && reading.may_be_unchanged())
    }

    /// Takes one page of an answer. After the last one the whole answer takes the place of the rows held, together
    /// with what notices have said since it was asked for.
    ///
    /// The pages of one reading have to name the same revision. If they don't, the list has changed between them, and
    /// [`must_be_read`](Self::must_be_read) asks for the first page again. Only the pages of the last reading begun are
    /// taken. Another one changes nothing.
    pub fn take_page(&mut self, read: ReadMark, answer: Conditional<ApprovalPage>) -> ListChanges {
        let Some(mut reading) = self.reading.take_if(|reading| reading.mark == read) else {
            return ListChanges::default();
        };
        let page = match answer {
            Conditional::Full(page) => page,
            Conditional::Unchanged => {
                if reading.may_be_unchanged() {
                    self.stale = reading.spoiled;
                    let mut ids = Vec::new();
                    settle_all(&mut self.shown, reading.since, &mut ids);
                    return ListChanges {
                        ids,
                        ..ListChanges::default()
                    };
                }
                // Nobody asked whether anything has changed, so this says nothing about the list.
                self.stale = true;
                return ListChanges::default();
            }
        };
        let mut pages = reading.pages.take().unwrap_or_else(|| Pages {
            shown: Shown::default(),
            nameless: Vec::new(),
            revision: page.revision.clone(),
            next: None,
        });
        if pages.revision != page.revision {
            self.stale = true;
            return ListChanges::default();
        }
        pages.nameless.extend(pages.shown.fill(page.approvals));
        pages.next = page.continuation;
        if pages.next.is_some() {
            reading.pages = Some(pages);
            self.reading = Some(reading);
            return ListChanges::default();
        }
        self.revision = pages.revision.filter(|_| reading.since.is_empty());
        settle_all(&mut pages.shown, reading.since, &mut Vec::new());
        let before = std::mem::replace(&mut self.shown, pages.shown);
        self.stale = reading.spoiled;
        self.read = true;
        ListChanges {
            ids: before.difference(&self.shown),
            pending: false,
            replaced: true,
            nameless: pages.nameless,
        }
    }

    /// Takes a notice of the watch. One of an unknown kind is passed over.
    pub fn apply(&mut self, notice: ApprovalNotice) -> ListChanges {
        let mut changes = ListChanges::default();
        let (cursor, change) = match notice.content {
            Content::Unknown => return changes,
            Content::Reread => {
                self.notice_lost();
                return changes;
            }
            Content::Change(cursor, id, fate) => (cursor, Ok((id, fate))),
            Content::Nameless(cursor, row) => (cursor, Err(row)),
        };
        if self.is_late(&cursor) {
            return changes;
        }
        self.cursor = Some(cursor);
        self.revision = None;
        let (id, fate) = match change {
            Ok(change) => change,
            // It may be about an approval that is held, and nobody can say which.
            Err(row) => {
                self.notice_lost();
                changes.nameless.push(row);
                return changes;
            }
        };
        if let Some(reading) = &mut self.reading {
            reading.since.insert(id.clone(), fate.clone());
        }
        // Before the first whole answer there is no list that could change.
        if self.read && settle(&mut self.shown, &id, fate) {
            changes.ids.push(id);
        }
        changes
    }

    /// Whether the notice is no newer than the last one. The list then has what it says, or something newer.
    fn is_late(&self, cursor: &RawValue) -> bool {
        #[derive(Deserialize)]
        struct Position {
            instance: String,
            version: u64,
        }
        // The cursor is only sent back. One of another form is no reason to refuse a notice.
        let read = |raw: &RawValue| object::<Position>(raw).ok();
        match (self.cursor.as_deref().and_then(read), read(cursor)) {
            (Some(last), Some(this)) => {
                last.instance == this.instance && this.version <= last.version
            }
            _ => false,
        }
    }
}

fn settle_all(
    shown: &mut Shown<ApprovalRow>,
    since: BTreeMap<String, Fate>,
    ids: &mut Vec<String>,
) {
    for (id, fate) in since {
        if settle(shown, &id, fate) {
            ids.push(id);
        }
    }
}

/// Makes an approval stand as a notice says. Returns whether that changed anything.
///
/// A notice about an earlier round is passed over: the approval has been asked for again since.
fn settle(shown: &mut Shown<ApprovalRow>, id: &str, fate: Fate) -> bool {
    if let (Some(held), Some(round)) = (shown.rows.get(id), fate.round())
        && round < held.round
    {
        return false;
    }
    match fate {
        Fate::Waits(entry) => shown.put(id.to_owned(), entry),
        Fate::Gone(_) => shown.remove(id),
    }
}
