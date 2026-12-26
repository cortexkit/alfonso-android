//! Stopping the reply that a Fonso is writing.

use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::ends::Done;
use crate::reading::{Read, object};
use crate::table::Stamp;

/// Stops one reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    /// What runs the chat, as the computer calls it.
    pub harness: String,
    /// The chat.
    pub session: String,
    /// The reply. A late stop can't end the next one, because it names this one.
    pub run: String,
}

impl Stop {
    pub(crate) fn params(&self, stamp: &Stamp) -> Value {
        json!({
            "harness": self.harness,
            "session": self.session,
            "runId": self.run,
            "clientRequestId": stamp.id.text(),
        })
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        #[derive(Deserialize)]
        struct Wire {
            state: String,
        }
        match object::<Wire>(raw).as_ref().map(|wire| wire.state.as_str()) {
            Some("stopped") => Read::Done(Done::Stopped { was_running: true }),
            Some("not_active") => Read::Done(Done::Stopped { was_running: false }),
            _ => Read::Unclear(None),
        }
    }
}
