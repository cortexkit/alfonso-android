//! What the computers answer to a change of a room.

use std::sync::Arc;

use phone_merge::RoomId;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::{limits::Millis, page::Refusal};

/// The receipt that every change is answered with.
pub(crate) enum Receipt {
    /// It's done on this computer, and everybody in the room can see it.
    Committed(RoomId),
    /// The computer holds it, and the hub hasn't said yes yet.
    Sending(RoomId),
    /// It was refused, and the computer keeps that under the id.
    Rejected {
        /// The code.
        reason: String,
        /// The id of the event that it would have been.
        event: Option<Arc<str>>,
    },
}

impl Receipt {
    /// `None` for something that this version can't read. Then nobody knows what has come of the change.
    pub(crate) fn read(body: &[u8]) -> Option<Self> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Wire {
            room_id: String,
            event_id: Option<String>,
            state: String,
            reason: Option<String>,
        }
        let its: Wire = read(body)?;
        let room = || its.room_id.as_str().into();
        Some(match its.state.as_str() {
            "committed" => Self::Committed(room()),
            "sending" => Self::Sending(room()),
            "rejected" => Self::Rejected {
                reason: its.reason.unwrap_or_default(),
                event: its.event_id.map(Into::into),
            },
            _ => return None,
        })
    }
}

/// How a repair was answered.
pub(crate) enum Repaired {
    KeptLocal,
    Rebuilding,
}

impl Repaired {
    pub(crate) fn read(body: &[u8]) -> Option<Self> {
        #[derive(Deserialize)]
        struct Wire {
            outcome: String,
        }
        let its: Wire = read(body)?;
        match its.outcome.as_str() {
            "kept_local" => Some(Self::KeptLocal),
            "rebuilding_copy" => Some(Self::Rebuilding),
            _ => None,
        }
    }
}

pub(crate) fn repair(room: &RoomId) -> String {
    json!({ "roomId": room.as_str() }).to_string()
}

/// So long a computer wants to be left alone, if it says so.
pub(crate) fn wait(detail: Option<&[u8]>) -> Option<Millis> {
    #[derive(Deserialize)]
    struct Detail {
        retry_after_ms: u64,
    }
    let detail: Detail = serde_json::from_slice(detail?).ok()?;
    Some(Millis::try_from(detail.retry_after_ms).unwrap_or(Millis::MAX))
}

/// The meaning of a code. [`Refusal::NotReady`] is only for a new room, so it isn't here.
pub(crate) fn refusal(code: &str) -> Refusal {
    match code {
        "title_empty" => Refusal::TitleEmpty,
        "title_too_long" => Refusal::TitleTooLong,
        "name_unknown" | "agent_unknown" => Refusal::NotKnownThere,
        "remote_invite_unavailable" => Refusal::NotRightNow,
        "remote_invite_requires_shared_room" => Refusal::NeedsSharedRoom,
        "forbidden" => Refusal::NotAllowed,
        "terminal" => Refusal::HasEnded,
        "invalid_state" => Refusal::RoomCannot,
        _ => Refusal::Other,
    }
}

/// An answer, bare or inside `{"result": ...}`.
fn read<T: DeserializeOwned>(body: &[u8]) -> Option<T> {
    let mut body: Value = serde_json::from_slice(body).ok()?;
    let its = match body.get_mut("result") {
        Some(result) => result.take(),
        None => body,
    };
    // A derived reader would also take a list, and fill the members by their places.
    its.is_object()
        .then(|| serde_json::from_value(its).ok())
        .flatten()
}
