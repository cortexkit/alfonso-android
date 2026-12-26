//! What the phone says to Google: answers to the voice's questions, and what the Fonso wants spoken. All of it goes in one order.
//!
//! A message is said once the channel has taken it. One that it hadn't taken when the connection was lost goes again over the next
//! one, in its old place.

use std::collections::VecDeque;

use serde_json::json;

use crate::events::{Action, CallNumber, Message, Millis, SayId};
use crate::google::link::Gone;
use crate::limits::STALL;
use crate::turn::Turn;
use crate::wire;

#[derive(Debug, Default)]
pub(super) struct Outbox {
    waiting: VecDeque<Waiting>,
    /// The channel of the last connection took nothing. A second one like that means that a new connection doesn't help.
    has_stalled: bool,
}

struct Waiting {
    message: Message,
    /// The id of what the Fonso wants spoken.
    say_id: Option<String>,
    out: Option<(SayId, Millis)>,
}

impl std::fmt::Debug for Waiting {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Waiting({:?}, {:?})", self.message, self.out)
    }
}

/// Google's own word for "the call is over", from the phone.
pub(super) fn complete() -> Message {
    Message(wire::text(&json!({ "event_type": "interaction.complete" })).into())
}

impl Outbox {
    /// The answer to a question of the voice. The name has no prefix, or Google would close the connection.
    pub fn answers(&mut self, id: &str, name: &str, text: &str, is_error: bool) {
        let message = json!({
            "event_type": "function_result",
            "call_id": id,
            "name": name,
            "is_error": is_error,
            "result": { "text": text },
        });
        self.add(&message, None);
    }

    /// Something that the voice is to tell the person.
    pub fn speaks(&mut self, say_id: String, text: &str) {
        let message = json!({
            "event_type": "input",
            "content": [{ "type": "text", "text": text }],
        });
        self.add(&message, Some(say_id));
    }

    fn add(&mut self, message: &serde_json::Value, say_id: Option<String>) {
        self.waiting.push_back(Waiting {
            message: Message(message.to_string().into()),
            say_id,
            out: None,
        });
    }

    /// Gives out what waits. Says whether the channel takes anything at all.
    pub fn go_on(&mut self, call: CallNumber, turn: &mut Turn) -> bool {
        for waiting in &mut self.waiting {
            if waiting.out.is_none() {
                let say = turn.say_number();
                waiting.out = Some((say, turn.now.steady));
                let message = waiting.message.clone();
                turn.act(Action::Say { call, say, message });
            }
        }
        let first = self.waiting.front().and_then(|waiting| waiting.out);
        first.is_none_or(|(_, since)| !turn.is_overdue(since.saturating_add(STALL)))
    }

    /// The channel has taken this one. Returns the id of what is spoken now.
    pub fn told(&mut self, say: SayId) -> Option<String> {
        let is_it = |waiting: &Waiting| waiting.out.is_some_and(|(it, _)| it == say);
        let at = self.waiting.iter().position(is_it)?;
        self.has_stalled = false;
        self.waiting.remove(at)?.say_id
    }

    /// The channel hasn't taken a message for too long. A second time in a row it's no use to connect again.
    pub fn stalls(&mut self) -> Result<(), Gone> {
        if std::mem::replace(&mut self.has_stalled, true) {
            return Err(Gone);
        }
        Ok(())
    }

    /// The connection is closed, so nothing that it hadn't taken will arrive.
    pub fn closed(&mut self) {
        for waiting in &mut self.waiting {
            waiting.out = None;
        }
    }
}
