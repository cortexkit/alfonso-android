//! The list of rows of `fleet.status`, and the patches of `fleet.status_watch` that keep it up to date.
//!
//! The watch sends notices. A `resync` carries every row, and `changes` carry single Fonsos: one that is new with its
//! whole row, one that changed with only the members that changed (null means that the member is gone now), and one
//! that left with `removed: true`. A batch too big for one notice comes in parts that share a cursor, and only the
//! last one has `final: true`. A resync in parts begins with a notice of the kind `resync`, and its other parts are of
//! the kind `changes`.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    answer::{Conditional, Json, Unexpected, Unreadable, body, object, plain},
    fleet_row::{FleetRow, Members, RowGroup},
};

/// The members of each row by the Fonso's id.
type Held = BTreeMap<String, Members>;

/// The rows of an answer or a notice whose Fonso is known, and those whose isn't.
#[derive(Clone, Debug, Default)]
struct Entries {
    named: Vec<(String, Members)>,
    nameless: Vec<Unreadable>,
}

impl Entries {
    fn read(rows: Vec<&RawValue>) -> Self {
        let mut entries = Self::default();
        for raw in rows {
            let members: Result<Members, String> = object(raw);
            let id = members.as_ref().ok().and_then(|members| {
                let id: String = plain(members.get("agentId")?).ok()?;
                (!id.is_empty()).then_some(id)
            });
            match (id, members) {
                (Some(id), Ok(members)) => entries.named.push((id, members)),
                (_, members) => entries.nameless.push(Unreadable {
                    id: None,
                    agent_id: None,
                    reason: members
                        .err()
                        .unwrap_or_else(|| "agentId can't be read".to_owned()),
                    raw: Json::copy(raw),
                }),
            }
        }
        entries
    }
}

/// A whole answer of `fleet.status`. [`FleetList::replace`] takes it over, and `FleetList::from` makes a new list.
#[derive(Clone, Debug)]
pub struct FullFleet {
    /// Names this answer: `fleet.status` called with it says whether anything has changed since. `None` if the
    /// computer sent none.
    pub token: Option<String>,
    /// How many notices to the person are unread over all Fonsos. `None` if the computer doesn't count them.
    pub unread_notices: Option<u64>,
    entries: Entries,
}

/// Reads an answer of `fleet.status`.
pub fn read_fleet_status(bytes: &[u8]) -> Result<Conditional<FullFleet>, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        token: Option<String>,
        #[serde(default)]
        unchanged: bool,
        #[serde(rename = "unreadNoticeCount")]
        unread_notices: Option<u64>,
        #[serde(borrow)]
        agents: Option<Vec<&'a RawValue>>,
    }
    let wire: Wire<'_> = object(body(bytes)?).map_err(Unexpected::new)?;
    match wire.agents {
        Some(agents) => Ok(Conditional::Full(FullFleet {
            token: wire.token,
            unread_notices: wire.unread_notices,
            entries: Entries::read(agents),
        })),
        None if wire.unchanged => Ok(Conditional::Unchanged),
        None => Err(Unexpected::new("missing field `agents`")),
    }
}

open_words! {
    /// What a notice of `fleet.status_watch` does.
    FleetNoticeKind {
        /// It begins a list that replaces the one held.
        Resync => "resync",
        /// It changes single Fonsos.
        Changes => "changes",
    }
}

/// One notice of `fleet.status_watch`. [`FleetList::apply`] takes it over.
#[derive(Clone, Debug)]
pub struct FleetNotice {
    kind: FleetNoticeKind,
    cursor: String,
    last: bool,
    unread_notices: Option<u64>,
    entries: Entries,
}

impl FleetNotice {
    /// What the notice does.
    pub fn kind(&self) -> &FleetNoticeKind {
        &self.kind
    }

    /// Whether it is the last part of its batch.
    pub fn is_last(&self) -> bool {
        self.last
    }
}

/// Reads a notice of `fleet.status_watch`.
pub fn read_fleet_notice(bytes: &[u8]) -> Result<FleetNotice, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        kind: FleetNoticeKind,
        cursor: String,
        #[serde(rename = "final")]
        last: bool,
        #[serde(rename = "unreadNoticeCount")]
        unread_notices: Option<u64>,
        #[serde(borrow)]
        agents: Vec<&'a RawValue>,
    }
    let wire: Wire<'_> = object(body(bytes)?).map_err(Unexpected::new)?;
    Ok(FleetNotice {
        kind: wire.kind,
        cursor: wire.cursor,
        last: wire.last,
        unread_notices: wire.unread_notices,
        entries: Entries::read(wire.agents),
    })
}

/// What an answer or a notice changed in a [`FleetList`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FleetChanges {
    /// The Fonsos whose row is new, different or gone, or can't be read any more, or can be again.
    pub agents: Vec<String>,
    /// [`FleetList::unread_notices`] is another number now.
    pub unread_notices: bool,
    /// The list was replaced as a whole, whether or not a row is different.
    pub replaced: bool,
    /// Rows of this answer or notice that name no Fonso. The list can't hold them, so they are returned only here.
    pub nameless: Vec<Unreadable>,
}

/// The rows of all Fonsos as one computer sees them, kept up to date with the notices of its watch.
#[derive(Clone, Debug, Default)]
pub struct FleetList {
    rows: BTreeMap<String, Arc<FleetRow>>,
    unreadable: BTreeMap<String, Unreadable>,
    unread_notices: Option<u64>,
    read: bool,
    cursor: Option<String>,
    held: Held,
    resync: Option<Resync>,
}

/// A resync whose last part hasn't come yet.
#[derive(Clone, Debug)]
struct Resync {
    cursor: String,
    held: Held,
}

impl From<FullFleet> for FleetList {
    fn from(full: FullFleet) -> Self {
        let mut list = Self::default();
        list.replace(full);
        list
    }
}

impl FleetList {
    /// The rows by the Fonso's id. Whoever keeps one shares it.
    pub fn rows(&self) -> &BTreeMap<String, Arc<FleetRow>> {
        &self.rows
    }

    /// The Fonsos of the list whose row can't be read, by id.
    pub fn unreadable(&self) -> &BTreeMap<String, Unreadable> {
        &self.unreadable
    }

    /// How many notices to the person are unread over all Fonsos, as last said. `None` if the computer doesn't count
    /// them.
    pub fn unread_notices(&self) -> Option<u64> {
        self.unread_notices
    }

    /// Whether a whole list has arrived. Until then an empty list means that nothing is known.
    pub fn is_read(&self) -> bool {
        self.read
    }

    /// The cursor to open the watch with again, for the changes since the last whole batch. `None` if the watch has
    /// to begin with a resync.
    pub fn cursor(&self) -> Option<&str> {
        self.cursor.as_deref()
    }

    /// The whole list as an answer of `fleet.status`, to be kept while the app isn't running.
    ///
    /// [`read_fleet_status`] reads it, and `FleetList::from` makes the same rows of it again. It has no cursor and no
    /// token, because it isn't an answer that the computer knows of: a watch has to begin with a resync after it. A part
    /// that couldn't be read is written with its last value and is still named as such.
    pub fn to_body(&self) -> Vec<u8> {
        #[derive(Serialize)]
        struct Wire<'a> {
            #[serde(rename = "unreadNoticeCount")]
            unread_notices: Option<u64>,
            agents: Vec<&'a Members>,
        }
        let wire = Wire {
            unread_notices: self.unread_notices,
            agents: self.held.values().collect(),
        };
        // Members that were JSON when they came can always be written. An empty body is refused when it's read.
        serde_json::to_vec(&wire).unwrap_or_default()
    }

    /// Takes a whole answer of `fleet.status` in place of the rows held.
    ///
    /// The answer has no cursor of the watch, so a watch opened after it begins with a resync. Notices of a watch that
    /// was open before must not be applied any more: they are changes to another list.
    pub fn replace(&mut self, full: FullFleet) -> FleetChanges {
        let mut changes = self.count(full.unread_notices);
        let mut held = Held::new();
        merge(&mut held, full.entries.named, Some(&self.held));
        self.resync = None;
        self.cursor = None;
        changes.nameless = full.entries.nameless;
        self.take(held, &mut changes);
        changes
    }

    /// Takes a notice of the watch.
    ///
    /// The parts of a resync are gathered beside the list, which stays as it is until the last part has come. A
    /// notice of an unknown kind changes no row.
    pub fn apply(&mut self, notice: FleetNotice) -> FleetChanges {
        let mut changes = self.count(notice.unread_notices);
        changes.nameless = notice.entries.nameless;
        if notice.last {
            self.cursor = Some(notice.cursor.clone());
        }
        match notice.kind {
            // The parts of one batch share a cursor, so another cursor means that the resync begun before was given
            // up.
            FleetNoticeKind::Resync
                if self
                    .resync
                    .as_ref()
                    .is_none_or(|resync| resync.cursor != notice.cursor) =>
            {
                self.resync = Some(Resync {
                    cursor: notice.cursor,
                    held: Held::new(),
                });
            }
            FleetNoticeKind::Resync | FleetNoticeKind::Changes => {}
            FleetNoticeKind::Other(_) => return changes,
        }
        if let Some(mut resync) = self.resync.take() {
            merge(&mut resync.held, notice.entries.named, Some(&self.held));
            if notice.last {
                self.take(resync.held, &mut changes);
            } else {
                self.resync = Some(resync);
            }
        } else {
            for id in merge(&mut self.held, notice.entries.named, None) {
                self.read_again(id, &mut changes);
            }
        }
        changes
    }

    /// Drops a resync of which only some parts have come. To be called when the watch opens again, because the new
    /// watch doesn't continue it.
    pub fn watch_opened(&mut self) {
        self.resync = None;
    }

    fn count(&mut self, unread: Option<u64>) -> FleetChanges {
        let changed = unread.is_some() && unread != self.unread_notices;
        if changed {
            self.unread_notices = unread;
        }
        FleetChanges {
            unread_notices: changed,
            ..FleetChanges::default()
        }
    }

    /// Makes `held` the list.
    fn take(&mut self, held: Held, changes: &mut FleetChanges) {
        let before = std::mem::replace(&mut self.held, held);
        let mut ids: Vec<String> = self.held.keys().cloned().collect();
        ids.extend(before.into_keys().filter(|id| !self.held.contains_key(id)));
        for id in ids {
            self.read_again(id, changes);
        }
        self.read = true;
        changes.replaced = true;
    }

    /// Reads the row of one Fonso out of the members held.
    fn read_again(&mut self, id: String, changes: &mut FleetChanges) {
        let (row, unreadable) = match self.held.get(&id).map(|held| (held, FleetRow::of(held))) {
            None => (None, None),
            Some((_, Ok(row))) => (Some(Arc::new(row)), None),
            Some((held, Err(reason))) => (None, Some(unreadable(&id, held, reason))),
        };
        if self.rows.get(&id) == row.as_ref() && self.unreadable.get(&id) == unreadable.as_ref() {
            return;
        }
        put(&mut self.rows, &id, row);
        put(&mut self.unreadable, &id, unreadable);
        changes.agents.push(id);
    }
}

fn put<T>(to: &mut BTreeMap<String, T>, id: &str, item: Option<T>) {
    match item {
        Some(item) => to.insert(id.to_owned(), item),
        None => to.remove(id),
    };
}

/// The row as the patches have left it. It is written anew, since no single notice holds it.
fn unreadable(id: &str, held: &Members, reason: String) -> Unreadable {
    // Members that were JSON when they came can always be written. If not, the row must still not vanish.
    let raw = serde_json::value::to_raw_value(held).unwrap_or_else(|_| RawValue::NULL.to_owned());
    Unreadable {
        id: Some(id.to_owned()),
        agent_id: Some(id.to_owned()),
        reason,
        raw: raw.into(),
    }
}

/// Puts `entries` into `rows` and returns the Fonsos they name.
///
/// While a computer can't read a part of a row, it names the part in `unavailableGroups`, and leaves its members out
/// of a whole row or sends them as null in a patch. That isn't news about them, so they keep the last value: a patch's
/// null for them is passed over, and a whole row takes them from `before`, the rows held until now.
fn merge(rows: &mut Held, entries: Vec<(String, Members)>, before: Option<&Held>) -> Vec<String> {
    let mut touched = Vec::with_capacity(entries.len());
    for (id, entry) in entries {
        if entry.get("removed").is_some_and(|raw| raw.get() == "true") {
            rows.remove(&id);
            touched.push(id);
            continue;
        }
        let kept: Vec<&str> = entry
            .get("unavailableGroups")
            .and_then(|raw| plain::<Vec<RowGroup>>(raw).ok())
            .unwrap_or_default()
            .iter()
            .flat_map(|group| group.members())
            .copied()
            .collect();
        let row = rows.entry(id.clone()).or_default();
        if let Some(old) = before.and_then(|before| before.get(&id)) {
            for name in &kept {
                if let (false, Some(value)) = (row.contains_key(*name), old.get(*name)) {
                    row.insert((*name).to_owned(), value.clone());
                }
            }
        }
        for (name, value) in entry {
            if value.get() != "null" {
                row.insert(name, value);
            } else if !kept.contains(&name.as_str()) {
                row.remove(&name);
            }
        }
        touched.push(id);
    }
    touched
}
