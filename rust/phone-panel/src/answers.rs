//! What a computer says to a change.

use phone_wire::OnAMove;
use serde::Deserialize;

use crate::json::answer;

/// Why the model wasn't changed, or why nobody knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotChanged {
    /// The Fonso's program chooses its model itself.
    NotFromThePhone,
    /// What runs the Fonso can't change its model yet. A newer version may.
    NotYet,
    /// The Fonso has a new chat since its computer looked last.
    HasANewChat,
    /// The model doesn't have this speed. The Fonso keeps the one that it has.
    NoSuchSpeed,
    /// The Fonso can't run this model, and keeps the one that it has.
    NoSuchModel,
    /// The Fonso is just moving to another computer.
    Moves,
    /// It has moved to another computer.
    HasMoved,
    /// The computer didn't do it, for another reason.
    Refused,
    /// The phone couldn't reach the computer.
    NotSent,
    /// The phone couldn't write it down, and without that nothing leaves.
    Storage {
        /// Its storage is full. Otherwise it has refused for another reason.
        is_full: bool,
    },
    /// The answer was lost, and the Fonso doesn't run with that model. It can still come. **It never goes out again by itself.**
    NotKnown,
}

impl NotChanged {
    pub(crate) fn of(code: &str, detail: Option<&[u8]>) -> Self {
        match code {
            "runner_head_not_runner_head" => Self::NotFromThePhone,
            "runner_head_head_selection_unadvertised"
            | "runner_head_session_change_unadvertised" => Self::NotYet,
            "runner_head_scope_mismatch" => Self::HasANewChat,
            "invalid_params" => match reason(detail).as_deref() {
                Some("unsupported_tier") => Self::NoSuchSpeed,
                Some("unsupported_model") => Self::NoSuchModel,
                _ => Self::Refused,
            },
            code => match OnAMove::of(code) {
                Some(OnAMove::Frozen | OnAMove::NoSettings) => Self::Moves,
                Some(OnAMove::Released) => Self::HasMoved,
                Some(OnAMove::NotHere) | None => Self::Refused,
            },
        }
    }
}

fn reason(detail: Option<&[u8]>) -> Option<String> {
    #[derive(Deserialize)]
    struct Detail {
        reason: Option<String>,
    }
    serde_json::from_slice::<Detail>(detail?).ok()?.reason
}

/// Whether the computer has changed something. An answer that can't be read may have, so the details have to say it.
pub(crate) fn has_changed(body: &[u8]) -> bool {
    #[derive(Deserialize)]
    struct Wire {
        changed: Option<bool>,
    }
    answer::<Wire>(body).map_or(true, |wire| wire.changed != Some(false))
}
