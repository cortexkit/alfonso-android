//! From the bytes of an answer to a held board. Everything that neither time nor the phone can change is decided here,
//! once.

use std::{collections::HashSet, sync::Arc};

use phone_merge::{FonsoId, Millis};
use phone_words::{StyledText, among_words};
use serde_json::value::RawValue;

use crate::{
    json::{Member, Members, Unexpected},
    rows::{OwnWords, Running, WorkKind},
    wait::{Phone, Wait},
};

/// What an answer to `board.state` says.
#[derive(Clone, Debug)]
pub enum Reading {
    /// The whole board.
    Board(Board),
    /// The board is still the one whose version the question named.
    Unchanged {
        /// That version, as far as the answer repeats it.
        version: Option<Arc<str>>,
    },
}

/// A board as a computer sent it, read once and ready to be shown at any moment. See [`Board::page`].
#[derive(Clone, Debug)]
pub struct Board {
    pub(crate) fonso: Option<FonsoId>,
    pub(crate) version: Option<Arc<str>>,
    /// In the order of the answer.
    pub(crate) lanes: Vec<HeldLane>,
    pub(crate) unreadable_lanes: u32,
}

impl Board {
    /// The Fonso whose board it is, if the answer names it.
    pub fn fonso(&self) -> Option<&FonsoId> {
        self.fonso.as_ref()
    }

    /// What to send along with the next question, so that the computer can answer that nothing has changed. It's only
    /// ever compared; what it's made of means nothing. `None` from a computer that has no versions.
    pub fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }
}

#[derive(Clone, Debug)]
pub(crate) struct HeldLane {
    pub id: Arc<str>,
    pub title: OwnWords,
    pub status: Option<Arc<StyledText>>,
    pub changed_at: Option<Millis>,
    pub finished: u32,
    pub unreadable_items: u32,
    /// Each piece of work that runs for it, once.
    pub works: Vec<(WorkKind, Arc<str>)>,
    pub running: Arc<[Running]>,
    /// The finished ones first.
    pub items: Vec<HeldItem>,
}

#[derive(Clone, Debug)]
pub(crate) struct HeldItem {
    pub id: Arc<str>,
    pub text: Arc<StyledText>,
    pub state: State,
    /// Never there for a finished item, and neither are the members below.
    pub wait: Waiting,
    pub due: Option<Millis>,
    /// The time comes from what the item waits for. Otherwise the Fonso or the computer has guessed it.
    pub due_by_wait: bool,
    pub changed_at: Option<Millis>,
    pub follow_up: Option<Arc<StyledText>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Done,
    Active,
    Blocked,
    Pending,
    /// A word that this version doesn't know, or none.
    Unknown,
}

#[derive(Clone, Debug)]
pub(crate) enum Waiting {
    No,
    For(Wait),
    /// It waits, and nobody can say for whom.
    Unreadable,
}

/// Reads an answer to `board.state`: the bare answer, or one that stands inside `{"result": ...}`.
///
/// What can't be read costs as little as possible. A member that can't is as if it weren't there, an item that can't is
/// left out and counted in its lane, and a lane that can't is left out and counted on the page.
///
/// # Errors
///
/// [`Unexpected`] if the answer isn't a board at all. One without a list of lanes isn't one: to show it as an empty
/// board would say that the Fonso has nothing to do.
pub fn read_board(answer: &[u8]) -> Result<Reading, Unexpected> {
    let members = Members::of_answer(answer)?;
    let version = members.text("version").map(Into::into);
    if members.is_true("unchanged") {
        return Ok(Reading::Unchanged { version });
    }
    let sent = (members.list("laneBlocks"))
        .ok_or_else(|| Unexpected::new("the list `laneBlocks` is missing or not a list"))?;
    let (lanes, unreadable_lanes) = readable(sent, lane, |lane| &lane.id);
    Ok(Reading::Board(Board {
        fonso: members.text("agentId").map(Into::into),
        version,
        lanes,
        unreadable_lanes,
    }))
}

/// Reads a list one by one, and counts what can't be read. A second one with the same id can't be shown either: a list on
/// the screen knows its rows by their ids.
fn readable<T>(
    sent: Vec<&RawValue>,
    read: impl Fn(&Members<'_>) -> Option<T>,
    id: impl Fn(&T) -> &Arc<str>,
) -> (Vec<T>, u32) {
    let mut seen = HashSet::new();
    let mut unreadable = 0;
    let mut all = Vec::with_capacity(sent.len());
    for raw in sent {
        match Members::of(raw).and_then(|members| read(&members)) {
            Some(one) if seen.insert(id(&one).clone()) => all.push(one),
            _ => unreadable += 1,
        }
    }
    (all, unreadable)
}

/// The words of the Fonso without the signs of Markdown. It's done here, once for each board, because a page is made again and again.
fn styled(text: &str) -> Arc<StyledText> {
    Arc::new(among_words(text))
}

fn lane(from: &Members<'_>) -> Option<HeldLane> {
    let id = from.text("id")?;
    let title = from.text("title")?;
    let (mut items, unreadable_items) = readable(from.list("items")?, item, |item| &item.id);
    // It keeps the order within both halves.
    items.sort_by_key(|item| item.state != State::Done);
    let finished = items.partition_point(|item| item.state == State::Done);
    let works = works(from);
    Some(HeldLane {
        id: id.into(),
        title: title.into(),
        status: from.text("status").map(|text| styled(&text)),
        changed_at: from.number("updated_at_ms"),
        finished: count(finished),
        unreadable_items,
        running: running(&works).into(),
        works,
        items,
    })
}

fn item(from: &Members<'_>) -> Option<HeldItem> {
    let id = from.text("id")?;
    let text = from.text("text")?;
    let state = match from.text("state").as_deref() {
        Some("done") => State::Done,
        Some("active") => State::Active,
        Some("blocked") => State::Blocked,
        Some("pending") => State::Pending,
        _ => State::Unknown,
    };
    let nothing = HeldItem {
        id: id.into(),
        text: styled(&text),
        state,
        wait: Waiting::No,
        due: None,
        due_by_wait: false,
        changed_at: None,
        follow_up: None,
    };
    if state == State::Done {
        return Some(nothing);
    }
    Some(HeldItem {
        wait: match from.get("wait") {
            Member::Absent => Waiting::No,
            Member::Unclear => Waiting::Unreadable,
            Member::Value(raw) => Members::of(raw)
                .and_then(|wait| Wait::read(&wait))
                .map_or(Waiting::Unreadable, Waiting::For),
        },
        due: from.number("eta_ms"),
        due_by_wait: from.text("eta_source").as_deref() == Some("wait"),
        changed_at: from.number("changed_at_ms"),
        follow_up: from.text("follow_up").map(|text| styled(&text)),
        ..nothing
    })
}

impl HeldLane {
    /// Whether one of its items needs the person now.
    pub(crate) fn waits_for_you(&self, phone: Phone<'_>) -> bool {
        let mut waits = self.items.iter().filter_map(|item| match &item.wait {
            Waiting::For(wait) => Some(wait),
            Waiting::No | Waiting::Unreadable => None,
        });
        waits.any(|wait| wait.needs_person(phone))
    }

    /// The earliest time among the open items, if each of them waits for something that says itself when it comes, and
    /// nothing can go on in the lane before.
    ///
    /// A wait for the person never lets a lane rest, however far its time is: they may want to answer today. When they have
    /// put the question off, they have said that they don't. After a wait that has ended the Fonso can go on at any moment.
    pub(crate) fn rests_until(&self, phone: Phone<'_>) -> Option<Millis> {
        if self.unreadable_items > 0 {
            return None;
        }
        let open = self.items.iter().filter(|item| item.state != State::Done);
        let until = open.map(|item| {
            let rests = match &item.wait {
                Waiting::For(wait) => !wait.has_ended() && !wait.needs_person(phone),
                Waiting::No => true,
                Waiting::Unreadable => false,
            };
            (rests && item.state == State::Blocked && item.due_by_wait)
                .then_some(item.due)
                .flatten()
        });
        until.collect::<Option<Vec<_>>>()?.into_iter().min()
    }
}

/// The work attached to a lane that hasn't ended.
fn works(lane: &Members<'_>) -> Vec<(WorkKind, Arc<str>)> {
    let mut seen = HashSet::new();
    let attached = lane.list("attached").unwrap_or_default().into_iter();
    attached
        .filter_map(Members::of)
        .filter(|work| !work.is_true("terminal"))
        .filter_map(|work| {
            let kind = match work.text("kind")? {
                kind if kind == "work" => WorkKind::Worker,
                kind if kind == "consult" => WorkKind::Consult,
                kind => WorkKind::Other(kind.into()),
            };
            Some((kind, work.text("id")?.into()))
        })
        .filter(|work| seen.insert(work.clone()))
        .collect()
}

/// Counts work by its kind. Kinds without a name here keep the order in which they come.
pub(crate) fn running<'a>(
    works: impl IntoIterator<Item = &'a (WorkKind, Arc<str>)>,
) -> Vec<Running> {
    let mut all: Vec<Running> = Vec::new();
    for (kind, _) in works {
        match all.iter_mut().find(|running| running.kind == *kind) {
            Some(running) => running.count += 1,
            None => all.push(Running {
                kind: kind.clone(),
                count: 1,
            }),
        }
    }
    all.sort_by_key(|running| match running.kind {
        WorkKind::Worker => 0,
        WorkKind::Consult => 1,
        WorkKind::Other(_) => 2,
    });
    all
}

pub(crate) fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}
