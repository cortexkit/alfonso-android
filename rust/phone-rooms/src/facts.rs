//! What a computer says about a room as a whole: what it is, how it stands, and what is wrong with it.

use std::sync::Arc;

use phone_merge::{ComputerKey, RoomId};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    json::{Members, Unexpected},
    text,
};

/// What kind of room it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomKind {
    /// It's open until somebody ends it.
    Channel,
    /// It begins, has turns and ends.
    Meeting,
    /// A word that this version doesn't know, or none.
    #[default]
    Unknown,
}

/// How a room stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomState {
    /// It goes on.
    Active,
    /// A meeting that was called and hasn't begun.
    Convened,
    /// A meeting that is about to begin.
    Starting,
    /// It was ended.
    Adjourned,
    /// It was called off.
    Cancelled,
    /// It was put away.
    Archived,
    /// A word that this version doesn't know, or none. It isn't taken for ended.
    #[default]
    Unknown,
}

impl RoomState {
    /// Whether nothing comes any more.
    pub fn has_ended(self) -> bool {
        matches!(self, Self::Adjourned | Self::Cancelled | Self::Archived)
    }
}

/// Why a room doesn't come together with its copies on the person's other computers. It takes no posts until it's repaired.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fault {
    /// Two computers have different events under the same number.
    Collided,
    /// Some of its events are missing on this computer.
    Gapped,
    /// A word that this version doesn't know.
    Unknown,
}

/// Why the hub, where the computers put their shared rooms together, can't be reached for the moment. Posts wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HubTrouble {
    /// There is none yet.
    NotSetUp,
    /// The computer can't reach it.
    Unreachable,
    /// It's moving to another computer.
    Moving,
    /// A word that this version doesn't know. The rooms wait all the same.
    Unknown,
}

impl HubTrouble {
    pub(crate) fn from_word(word: Option<&str>) -> Self {
        match word {
            Some("not_set_up") => Self::NotSetUp,
            Some("unreachable") => Self::Unreachable,
            Some("moving") => Self::Moving,
            _ => Self::Unknown,
        }
    }
}

/// The object `room`, which the rows of the list and the readings of a room have in common.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct About {
    pub title: Option<Arc<str>>,
    pub kind: RoomKind,
    pub state: RoomState,
    pub fault: Option<Fault>,
}

impl About {
    pub(crate) fn read(room: &Members<'_>) -> Self {
        Self {
            title: room.text("title").and_then(|title| text::name(&title)),
            kind: kind(room.text("mode").as_deref()),
            state: match room.text("state").as_deref() {
                Some("active") => RoomState::Active,
                Some("convened") => RoomState::Convened,
                Some("starting") => RoomState::Starting,
                Some("adjourned") => RoomState::Adjourned,
                Some("cancelled" | "canceled") => RoomState::Cancelled,
                Some("archived") => RoomState::Archived,
                _ => RoomState::Unknown,
            },
            fault: fault(room),
        }
    }
}

fn kind(word: Option<&str>) -> RoomKind {
    match word {
        Some("channel") => RoomKind::Channel,
        Some("meeting") => RoomKind::Meeting,
        _ => RoomKind::Unknown,
    }
}

fn fault(from: &Members<'_>) -> Option<Fault> {
    // Healthy rooms don't have the member, so whatever stands there is a fault.
    from.has("hubFault")
        .then(|| match from.text("hubFault").as_deref() {
            Some("collided") => Fault::Collided,
            Some("gapped") => Fault::Gapped,
            _ => Fault::Unknown,
        })
}

/// What the list needs from a computer's row of a room, beside what [`phone_merge::RoomRow`] has already.
///
/// The caller lets `phone-merge` carry it along: `type Room = Arc<RoomFacts>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomFacts {
    pub(crate) about: About,
    pub(crate) member_count: Option<u64>,
    pub(crate) unread: Option<u64>,
    read_seq: Option<u64>,
    pub(crate) names_person: Option<u64>,
    pub(crate) can_post: Option<bool>,
}

impl RoomFacts {
    /// Reads one row of `rooms.list_for_user` or `rooms.watch_for_user`, as the computer sent it.
    ///
    /// # Errors
    ///
    /// [`Unexpected`] if it isn't the row of a room. One member that can't be read is only missing.
    pub fn read(row: &[u8]) -> Result<Self, Unexpected> {
        let row = Members::of_answer(row)?;
        let room = (row.object("room")).ok_or_else(|| Unexpected::new("no `room` in the row"))?;
        let mut about = About::read(&room);
        about.fault = about.fault.or_else(|| fault(&row));
        Ok(Self {
            about,
            member_count: row.number("memberCount"),
            unread: row.number("unreadCount"),
            read_seq: row.number("readSeq"),
            names_person: row.number("mentionCount"),
            can_post: row.truth("canPost"),
        })
    }

    /// How many posts of others the person hasn't read there, for [`InList`](crate::InList). `None` if the computer
    /// doesn't count them.
    pub fn unread(&self) -> Option<u64> {
        self.unread
    }

    /// How far the computer says the person has read, bounded by the head of this copy.
    pub fn read_through(&self, head: u64) -> Option<u64> {
        self.read_seq
            .map(|read| read.min(head))
            .or_else(|| (self.unread == Some(0)).then_some(head))
    }
}

/// How far the making of a room is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MakingState {
    /// The computer holds the wish, and the room doesn't exist yet.
    OnItsWay {
        /// What it waits for, if that isn't only the next moment.
        waits_for: Option<HubTrouble>,
    },
    /// The room won't come to be.
    Refused {
        /// The computer's code for the reason, such as `already_exists`. It's never shown itself.
        reason: Option<Arc<str>>,
    },
    /// A word that this version doesn't know.
    Unknown,
}

/// A room that the person has made and that doesn't exist yet, or never will.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Making {
    /// The id that the room will have.
    pub room: RoomId,
    /// The computer that makes it.
    pub computer: ComputerKey,
    /// Its title.
    pub title: Option<Arc<str>>,
    /// What kind it will be.
    pub kind: RoomKind,
    /// How far it is.
    pub state: MakingState,
    /// The id of the person's command. `rooms.dismiss_rejected` has to name it.
    pub send_id: Option<Arc<str>>,
}

impl Making {
    /// Reads one entry of `pending` in an answer of `rooms.list_for_user` or a notice of `rooms.watch_for_user`.
    ///
    /// # Errors
    ///
    /// [`Unexpected`] if it isn't one, or names no room.
    pub fn read(computer: &ComputerKey, entry: &[u8]) -> Result<Self, Unexpected> {
        let entry = Members::of_answer(entry)?;
        let room = entry
            .text("roomId")
            .ok_or_else(|| Unexpected::new("no `roomId` in the entry"))?;
        Ok(Self {
            room: room.into(),
            computer: computer.clone(),
            title: entry.text("title").and_then(|title| text::name(&title)),
            kind: kind(entry.text("kind").as_deref()),
            state: MakingState::read(&entry),
            send_id: entry.text("sendId").map(Into::into),
        })
    }
}

/// A list of raw values, one by one.
pub(crate) fn each<'a, T>(
    all: Option<Vec<&'a RawValue>>,
    read: impl Fn(Members<'a>) -> Option<T>,
) -> (Vec<T>, usize) {
    let all = all.unwrap_or_default();
    let count = all.len();
    let read: Vec<T> = (all.into_iter())
        .filter_map(|raw| Members::of(raw).and_then(&read))
        .collect();
    let lost = count - read.len();
    (read, lost)
}
