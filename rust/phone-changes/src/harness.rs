//! Moving a Fonso to another harness, the program that runs it, and stopping such a move.
//!
//! A move takes seconds to hours, and the computer does it alone. So "started" is the end of the first tap, and what becomes of
//! the move is read by its page.

use phone_wire::SwitchState;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};

use phone_programs::Program;

use crate::ends::{Done, End, Refused};
use crate::events::Answer;
use crate::reading::{Read, Seen, body, object};
use crate::table::Stamp;

/// The code for a stop that comes when the move can only go on.
const TOO_LATE: &str = "switch_not_cancellable";

/// Moves a Fonso to another harness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartMove {
    /// The Fonso's id.
    pub fonso: String,
    /// The harness it goes to, as the computer calls it.
    pub harness: String,
    /// The model it has there.
    pub model: Model,
    /// The computer's notice about this move was on the screen. Without that word, the computer refuses a move that has one.
    pub notice_shown: bool,
    /// The last move of this Fonso that the computer knew before the tap. Only with that can a look tell a move that has just
    /// begun from an older one.
    pub before: Option<EarlierMove>,
}

/// A model, as the computer names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    /// Who offers it.
    pub provider: String,
    /// Its id there.
    pub model: String,
    /// A variant of it.
    pub variant: Option<String>,
}

/// A move that there was already.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EarlierMove {
    /// Its id.
    pub switch: String,
    /// It couldn't go on, and the tap is "Try again".
    pub is_stuck: bool,
}

/// Stops a move that can still be stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopMove {
    /// The Fonso's id.
    pub fonso: String,
    /// The move's id.
    pub switch: String,
}

/// A move as `agent.switch_status` and `agent.switch_harness_cancel` give it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    switch_id: String,
    agent_id: String,
    state: SwitchState,
    cancellable: bool,
    /// Why it goes back or can't go on. It's there before the move has ended.
    stopped: Option<serde::de::IgnoredAny>,
    to: Target,
}

#[derive(Deserialize)]
struct Target {
    harness: String,
    model: Of,
}

#[derive(Deserialize)]
struct Of {
    provider: String,
    model: String,
}

/// The move in an answer about this Fonso. The outer `None` stands for an answer that says nothing about it, the inner one for
/// "there was never one".
fn record(raw: &RawValue, fonso: &str) -> Option<Option<Record>> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        switch: &'a RawValue,
    }
    let switch = object::<Wire<'_>>(raw)?.switch;
    if switch.get() == "null" {
        return Some(None);
    }
    let record: Record = object(switch)?;
    (record.agent_id == fonso).then_some(Some(record))
}

impl StartMove {
    pub(crate) fn params(&self, _: &Stamp) -> Value {
        let mut model = json!({ "provider": self.model.provider, "model": self.model.model });
        if let Some(variant) = &self.model.variant {
            model["variant"] = variant.as_str().into();
        }
        let mut params = json!({
            "agentId": self.fonso,
            "harness": self.harness,
            "model": model,
        });
        if self.notice_shown {
            params["noticeShown"] = true.into();
        }
        params
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Wire {
            switch_id: String,
        }
        if let Some(code) = Answer::refusal_in_the_body(raw) {
            return Read::refused(Refused::with_code(code));
        }
        match object::<Wire>(raw) {
            Some(Wire { switch_id }) if !switch_id.is_empty() => {
                Read::Done(Done::Moves { switch: switch_id })
            }
            _ => Read::Unclear(None),
        }
    }

    pub(crate) fn look(&self) -> Value {
        json!({ "agentId": self.fonso })
    }

    pub(crate) fn see(&self, _: &Stamp, bytes: &[u8]) -> Seen {
        let Some(record) = body(bytes).and_then(|raw| record(raw, &self.fonso)) else {
            return Seen::Unclear;
        };
        match record {
            Some(record) if self.has_begun(&record) => Seen::Settled(End::Done(Done::Moves {
                switch: record.switch_id,
            })),
            // Also another device's move somewhere else: ours can have been refused because of it, or it's still under way.
            _ => Seen::NotDone,
        }
    }

    /// Whether this is the move that the tap wanted. Somebody may have started the same on another device, and then things are as
    /// the person wanted them, too.
    fn has_begun(&self, record: &Record) -> bool {
        match &self.before {
            // The computer goes on with a stuck move under its old id. Whatever another one does now, the tap hasn't begun it.
            Some(before) if before.switch == record.switch_id => {
                before.is_stuck && record.state != SwitchState::Stuck
            }
            _ => {
                let to = &record.to;
                // The computer can answer with the other word of the same program.
                Program::are_one(&to.harness, &self.harness)
                    && to.model.provider == self.model.provider
                    && to.model.model == self.model.model
            }
        }
    }
}

/// How a move stands towards somebody who wants to stop it.
enum Stopping {
    /// It has stopped, or it's on its way back.
    Stopped,
    /// It can only go on.
    TooLate,
    /// It goes on and can be stopped.
    GoesOn,
}

impl StopMove {
    pub(crate) fn params(&self, _: &Stamp) -> Value {
        json!({ "switchId": self.switch })
    }

    fn of(&self, record: Option<&Record>) -> Option<Stopping> {
        let record = record.filter(|record| record.switch_id == self.switch)?;
        Some(match record.state {
            SwitchState::Aborted => Stopping::Stopped,
            SwitchState::Done => Stopping::TooLate,
            _ if record.stopped.is_some() => Stopping::Stopped,
            _ if record.cancellable => Stopping::GoesOn,
            _ => Stopping::TooLate,
        })
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        if let Some(code) = Answer::refusal_in_the_body(raw) {
            return Read::refused(Refused::with_code(code));
        }
        let record = record(raw, &self.fonso).flatten();
        match self.of(record.as_ref()) {
            Some(Stopping::Stopped) => Read::Done(Done::Plain),
            Some(Stopping::TooLate) => Read::refused(Refused::with_code(TOO_LATE)),
            Some(Stopping::GoesOn) | None => Read::Unclear(None),
        }
    }

    pub(crate) fn look(&self) -> Value {
        json!({ "agentId": self.fonso })
    }

    pub(crate) fn see(&self, _: &Stamp, bytes: &[u8]) -> Seen {
        let Some(record) = body(bytes).and_then(|raw| record(raw, &self.fonso)) else {
            return Seen::Unclear;
        };
        match self.of(record.as_ref()) {
            Some(Stopping::Stopped) => Seen::Settled(End::Done(Done::Plain)),
            Some(Stopping::TooLate) => Seen::Settled(End::Refused(Refused::with_code(TOO_LATE))),
            Some(Stopping::GoesOn) => Seen::NotDone,
            // There's a newer one by now. How this one has ended, the computer doesn't say any more.
            None => Seen::Settled(End::MaybeArrived {
                looked: true,
                word: None,
            }),
        }
    }
}
