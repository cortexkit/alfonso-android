//! Applying the plan that waits for a Fonso: its new instructions, tools or model.
//!
//! **It always names the plan that the person has seen.** When another one has taken its place, the computer refuses with
//! `pending_changed`, and nothing has happened.

use phone_wire::ApplyMode;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::ends::{Done, End, Refused};
use crate::events::Answer;
use crate::reading::{Read, Seen, body, object};
use crate::table::Stamp;

/// Has a Fonso take over the plan that waits for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplyPlan {
    /// The Fonso's id.
    pub fonso: String,
    /// The number of the plan that was on the screen (`generation` in the computer's answer).
    pub generation: u64,
    /// When it's taken over.
    pub when: When,
}

/// When a waiting plan is taken over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// With the next message.
    Now,
    /// When the Fonso's history is shortened next.
    NextReduction,
}

impl When {
    fn word(self) -> &'static str {
        match self {
            Self::Now => "now",
            Self::NextReduction => "next_view",
        }
    }

    /// Whether a plan that is taken over in this way does what was asked for. A computer can also give up waiting for the next
    /// time that the history is shortened, and then takes the plan over with the next message.
    fn is_met_by(self, mode: &ApplyMode) -> bool {
        match self {
            Self::Now => *mode == ApplyMode::Now,
            Self::NextReduction => matches!(mode, ApplyMode::NextView | ApplyMode::NextRun),
        }
    }
}

impl ApplyPlan {
    pub(crate) fn params(&self, _: &Stamp) -> Value {
        json!({
            "agent_id": self.fonso,
            "when": self.when.word(),
            "pending_generation": self.generation,
        })
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        #[derive(Deserialize)]
        struct Wire {
            agent_id: String,
            outcome: String,
            code: Option<String>,
        }
        if let Some(code) = Answer::refusal_in_the_body(raw) {
            return Read::refused(Refused::with_code(code));
        }
        let Some(wire) = object::<Wire>(raw).filter(|wire| wire.agent_id == self.fonso) else {
            return Read::Unclear(None);
        };
        match (wire.outcome.as_str(), wire.code) {
            // "Unchanged" means that nothing waits.
            ("accepted" | "already_pending" | "unchanged", _) => Read::Done(Done::Plain),
            ("refused", Some(code)) => Read::refused(Refused::with_code(code)),
            _ => Read::Unclear(Some(wire.outcome)),
        }
    }

    pub(crate) fn look(&self) -> Value {
        json!({ "agent_id": self.fonso })
    }

    pub(crate) fn see(&self, _: &Stamp, bytes: &[u8]) -> Seen {
        #[derive(Deserialize)]
        struct Wire<'a> {
            agent_id: String,
            pending: bool,
            generation: Option<u64>,
            apply_mode: Option<ApplyMode>,
            /// It only adds a proof, so one that can't be read is none.
            #[serde(borrow)]
            applied_generation: Option<&'a RawValue>,
        }
        let wire = body(bytes).and_then(object::<Wire<'_>>);
        let Some(wire) = wire.filter(|wire| wire.agent_id == self.fonso) else {
            return Seen::Unclear;
        };
        let applied = (wire.applied_generation)
            .and_then(|applied| serde_json::from_str::<u64>(applied.get()).ok());
        if !wire.pending {
            return Seen::Settled(match applied {
                Some(applied) if applied >= self.generation => End::Done(Done::Plain),
                // It could also have been withdrawn, or have become a part of another plan.
                _ => End::MaybeArrived {
                    looked: true,
                    word: None,
                },
            });
        }
        match wire.generation {
            // The computer gives a plan a new number when it takes it over with another timing, so a higher number alone says
            // nothing.
            Some(generation) if generation >= self.generation => {
                let is_met = |mode: &ApplyMode| self.when.is_met_by(mode);
                if wire.apply_mode.as_ref().is_some_and(is_met) {
                    Seen::Settled(End::Done(Done::Plain))
                } else {
                    Seen::NotDone
                }
            }
            _ => Seen::Unclear,
        }
    }
}
