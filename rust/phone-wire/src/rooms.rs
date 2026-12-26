//! `rooms.list_for_user` and `rooms.watch_for_user`: the rooms the person can see, and those being made for them.

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    answer::{Fields, Json, Listed, Unexpected, Unreadable, body, filled, object},
    shown::Row,
    watched_list::{WatchNotice, Watched, WatchedList},
};

/// One room, with what a list shows of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomRow {
    /// The room's id.
    pub id: String,
    /// Its title, if it has one.
    pub title: Option<String>,
    /// The number of the newest event in the room.
    pub head_seq: u64,
    /// When something last happened in it, in Unix milliseconds.
    pub updated_at_ms: Option<i64>,
    /// How many events the person hasn't read. `None` if the computer doesn't count them, which isn't zero.
    pub unread_count: Option<u64>,
    /// How many of those name the person. A post to everybody doesn't count.
    pub mention_count: Option<u64>,
    /// Whether the person may post in it now. A room that has ended takes no posts, for example.
    pub can_post: bool,
    /// The whole row as it came.
    pub raw: Json,
}

open_words! {
    /// How far the making of a room is.
    PendingRoomState {
        /// The computer holds the wish, and the room doesn't exist yet.
        Sending => "sending",
        /// The room won't come to be. The computer goes on listing it for a day, or until the person dismisses it.
        Rejected => "rejected",
    }
}

/// A room that the person has made and that doesn't exist yet, or never will.
///
/// It isn't a room: it can't be opened. Once it exists, it is a [`RoomRow`] with the same id and no longer here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingRoom {
    /// The id the room will have.
    pub id: String,
    /// The title it will have.
    pub title: Option<String>,
    /// How far it is.
    pub state: PendingRoomState,
    /// The whole row as it came. It also has the reason of a refusal, and the `sendId` that a dismissal has to name.
    pub raw: Json,
}

/// An answer of `rooms.list_for_user`. [`RoomList::replace`](WatchedList::replace) takes it over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rooms {
    /// The rooms.
    pub rooms: Listed<RoomRow>,
    /// The rooms still being made. The computer leaves them out of the answer if there are none.
    pub pending: Listed<PendingRoom>,
}

/// Reads an answer of `rooms.list_for_user`.
pub fn read_rooms(bytes: &[u8]) -> Result<Rooms, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        rooms: Vec<&'a RawValue>,
    }
    let raw = body(bytes)?;
    let wire: Wire<'_> = object(raw).map_err(Unexpected::new)?;
    Ok(Rooms {
        rooms: Listed::read(wire.rooms, read_room),
        pending: read_pending(raw).map_err(Unexpected::new)?,
    })
}

/// The rooms as one computer has them, kept up to date with the notices of `rooms.watch_for_user`.
pub type RoomList = WatchedList<RoomRow>;

impl RoomList {
    /// The rooms still being made, as last said. Every notice of changes carries all of them.
    pub fn pending(&self) -> &Listed<PendingRoom> {
        self.beside()
    }

    /// The whole list as an answer of `rooms.list_for_user`, to be kept while the app isn't running.
    ///
    /// [`read_rooms`] reads it, and `RoomList::from` makes the same list of it again. A room without a readable id is
    /// missing in it, as it is in the list.
    pub fn to_body(&self) -> Vec<u8> {
        #[derive(Serialize)]
        struct Wire<'a> {
            rooms: Vec<&'a RawValue>,
            pending: Vec<&'a RawValue>,
        }
        let rooms = (self.rows().values().map(|row| &*row.raw))
            .chain(self.unreadable().values().map(|row| &*row.raw));
        let pending = (self.pending().rows.iter().map(|row| &*row.raw))
            .chain(self.pending().unreadable.iter().map(|row| &*row.raw));
        let wire = Wire {
            rooms: rooms.collect(),
            pending: pending.collect(),
        };
        // Rows that were JSON when they came can always be written. An empty body is refused when it's read.
        serde_json::to_vec(&wire).unwrap_or_default()
    }
}

/// A list that was kept while the app wasn't running.
///
/// Its rows can be shown, and it's no beginning for a watch: it has no cursor, and it still
/// [has to be read](WatchedList::must_be_read).
impl From<Rooms> for RoomList {
    fn from(kept: Rooms) -> Self {
        Self::kept(kept)
    }
}

/// One notice of `rooms.watch_for_user`. [`RoomList::apply`](WatchedList::apply) takes it over.
pub type RoomNotice = WatchNotice<RoomRow>;

/// Reads a notice of `rooms.watch_for_user`.
///
/// If it can't be read, tell the list with [`notice_lost`](WatchedList::notice_lost).
pub fn read_room_notice(bytes: &[u8]) -> Result<RoomNotice, Unexpected> {
    WatchNotice::read(bytes)
}

impl Row for RoomRow {
    fn key(&self) -> &str {
        &self.id
    }

    fn json(&self) -> &Json {
        &self.raw
    }
}

impl Watched for RoomRow {
    const STAMPED: bool = false;

    type Answer = Rooms;
    type Beside = Listed<PendingRoom>;

    fn read(raw: &RawValue) -> Result<Self, Unreadable> {
        read_room(raw)
    }

    fn beside(notice: &RawValue) -> Result<Self::Beside, String> {
        read_pending(notice)
    }

    fn parts(answer: Rooms) -> (Listed<Self>, Self::Beside) {
        (answer.rooms, answer.pending)
    }
}

/// The rooms being made, from an answer or a notice.
fn read_pending(raw: &RawValue) -> Result<Listed<PendingRoom>, String> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        pending: Option<Vec<&'a RawValue>>,
    }
    let wire: Wire<'_> = object(raw)?;
    Ok(Listed::read(
        wire.pending.unwrap_or_default(),
        read_pending_room,
    ))
}

fn read_pending_room(raw: &RawValue) -> Result<PendingRoom, Unreadable> {
    #[derive(Deserialize)]
    struct Wire {
        #[serde(rename = "roomId")]
        id: String,
        title: Option<String>,
        state: PendingRoomState,
    }
    object(raw)
        .and_then(|wire: Wire| {
            Ok(PendingRoom {
                id: filled(wire.id).ok_or("roomId is empty")?,
                title: wire.title.and_then(filled),
                state: wire.state,
                raw: Json::copy(raw),
            })
        })
        .map_err(|reason| Unreadable {
            id: Fields::of(raw).text("roomId"),
            agent_id: None,
            reason,
            raw: Json::copy(raw),
        })
}

/// Reads one room, in the shape that the list and the notices of its watch share.
pub fn read_room(raw: &RawValue) -> Result<RoomRow, Unreadable> {
    row(raw).map_err(|reason| Unreadable {
        id: Fields::of(raw)
            .one("room")
            .and_then(|room| Fields::of(room).text("roomId")),
        agent_id: None,
        reason,
        raw: Json::copy(raw),
    })
}

fn row(raw: &RawValue) -> Result<RoomRow, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Wire<'a> {
        #[serde(borrow)]
        room: &'a RawValue,
        head_seq: u64,
        unread_count: Option<u64>,
        mention_count: Option<u64>,
        can_post: bool,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Room {
        room_id: String,
        title: Option<String>,
        updated_at: Option<i64>,
    }
    let wire: Wire<'_> = object(raw)?;
    let room: Room = object(wire.room).map_err(|reason| format!("room: {reason}"))?;
    Ok(RoomRow {
        id: filled(room.room_id).ok_or("roomId is empty")?,
        title: room.title.and_then(filled),
        head_seq: wire.head_seq,
        updated_at_ms: room.updated_at,
        unread_count: wire.unread_count,
        mention_count: wire.mention_count,
        can_post: wire.can_post,
        raw: Json::copy(raw),
    })
}
