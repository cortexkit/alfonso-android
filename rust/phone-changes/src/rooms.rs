//! Creating a room, who is in it, and agreeing to a post.
//!
//! Each of these carries the command's id, and the computer answers a repeat with its first receipt.

use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::ends::{Done, Refused};
use crate::reading::{Read, object};
use crate::table::Stamp;
use crate::words::Words;

/// Creates a room that the person is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateRoom {
    /// Its title.
    pub title: Words,
    /// The Fonsos that are in it from the beginning.
    pub members: Vec<Member>,
    /// Every Fonso can join it. Otherwise only those who are invited.
    pub open: bool,
}

/// A Fonso, as a room takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Member {
    /// By its id. That is the better way, because two can have the same name.
    Id(String),
    /// By its name.
    Name(String),
}

/// Invites a Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invite {
    /// The room.
    pub room: String,
    /// The Fonso.
    pub member: Member,
}

/// Removes a Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remove {
    /// The room.
    pub room: String,
    /// The Fonso.
    pub member: Member,
}

/// The person leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leave {
    /// The room.
    pub room: String,
}

/// Ends a room for everybody.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndRoom {
    /// The room.
    pub room: String,
}

/// The person agrees to a post.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgreeToPost {
    /// The room.
    pub room: String,
    /// The post's number in the room.
    pub post: u64,
}

impl Member {
    fn value(&self) -> Value {
        match self {
            Self::Id(id) => json!({ "agent_id": id }),
            Self::Name(name) => json!({ "agent": name }),
        }
    }
}

/// Every one of them is answered with the same receipt.
fn receipt(raw: &RawValue) -> Read {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Receipt {
        room_id: String,
        state: String,
        reason: Option<String>,
    }
    let Some(receipt) = object::<Receipt>(raw) else {
        return Read::Unclear(None);
    };
    let finished = match receipt.state.as_str() {
        // The computer holds it and brings it to the others by itself.
        "sending" => false,
        "committed" => true,
        // This is kept under the id, so it's the end of the first send, too.
        "rejected" => {
            let reason = receipt.reason.unwrap_or(receipt.state);
            return Read::settled(Refused::with_code(reason));
        }
        _ => return Read::Unclear(Some(receipt.state)),
    };
    Read::Done(Done::Room {
        room: receipt.room_id,
        finished,
    })
}

/// The code for a room that the computer can't make yet, because it isn't connected to the hub of the shared rooms. **It names a wait, and
/// yet it's an end:** nothing was made and nothing was kept under the id. The person reads it and decides, because the room may wait
/// for the hub much longer than anybody waits for a tap.
pub(crate) const NOT_READY: &str = "invalid_state";

impl CreateRoom {
    pub(crate) fn params(&self, stamp: &Stamp) -> Value {
        let mut params = json!({
            "title": self.title.as_str(),
            "join_policy": if self.open { "open" } else { "invite_only" },
            "sendId": stamp.id.text(),
        });
        if !self.members.is_empty() {
            params["invitees"] = self.members.iter().map(Member::value).collect();
        }
        params
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        receipt(raw)
    }
}

impl Invite {
    pub(crate) fn params(&self, stamp: &Stamp) -> Value {
        json!({
            "roomId": self.room,
            "invitee": self.member.value(),
            "sendId": stamp.id.text(),
        })
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        receipt(raw)
    }
}

impl Remove {
    pub(crate) fn params(&self, stamp: &Stamp) -> Value {
        json!({
            "roomId": self.room,
            "member": self.member.value(),
            "sendId": stamp.id.text(),
        })
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        receipt(raw)
    }
}

impl Leave {
    pub(crate) fn params(&self, stamp: &Stamp) -> Value {
        json!({ "roomId": self.room, "sendId": stamp.id.text() })
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        receipt(raw)
    }
}

impl AgreeToPost {
    pub(crate) fn params(&self, stamp: &Stamp) -> Value {
        json!({
            "roomId": self.room,
            "kind": "ACK_AGREE",
            "seq": self.post,
            "sendId": stamp.id.text(),
        })
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        receipt(raw)
    }
}

impl EndRoom {
    pub(crate) fn params(&self, stamp: &Stamp) -> Value {
        json!({ "roomId": self.room, "sendId": stamp.id.text() })
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        receipt(raw)
    }
}
