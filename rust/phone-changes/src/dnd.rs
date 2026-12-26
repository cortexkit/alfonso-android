//! Do not disturb, for one Fonso or for all of a computer, and putting a Fonso to sleep. To the computer that's the same
//! change with another scope. With "Do not disturb" a Fonso works on and only its notices wait; asleep, nothing reaches it.

use phone_wire::{Conditional, FleetList, FleetRow, HoldHolder, HoldLayer, read_fleet_status};
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::ends::{Done, End, Refused};
use crate::events::{Answer, Millis};
use crate::reading::{Read, Seen, object};
use crate::table::Stamp;

/// Whom it's about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whom {
    /// All Fonsos of the computer.
    All,
    /// The Fonso with this id.
    Fonso(String),
    /// The Fonso with this id, and it's put to sleep or woken: nothing at all is delivered to it.
    Asleep(String),
}

/// What the person has set, by a computer's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Set {
    /// Nothing.
    No,
    /// It's on until then, or until somebody ends it.
    Until(Option<Millis>),
    /// The computer itself keeps the Fonso asleep until it has restarted. The person's "wake it" ends that, too.
    ForARestart,
}

/// Turns it on, or gives it another end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetDnd {
    /// For whom.
    pub whom: Whom,
    /// When it ends, in Unix milliseconds. `None` if it stays until somebody turns it off.
    pub until: Option<Millis>,
}

/// Turns it off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClearDnd {
    /// For whom.
    pub whom: Whom,
}

impl Whom {
    /// It's about one Fonso, and what is set for that one goes along with it.
    pub(crate) fn is_one(&self) -> bool {
        matches!(self, Self::Fonso(_) | Self::Asleep(_))
    }

    fn scope(&self) -> Value {
        match self {
            Self::All => json!({ "kind": "fleet" }),
            Self::Fonso(id) => json!({ "kind": "agent", "agent_id": id }),
            Self::Asleep(id) => json!({ "kind": "agent_move", "agent_id": id }),
        }
    }

    /// What is set for them, by the computer's answer of `fleet.status`: one entry for each Fonso of the answer that it's
    /// about. `None` if the answer can't be read.
    fn set(&self, bytes: &[u8]) -> Option<Vec<Set>> {
        let Ok(Conditional::Full(fleet)) = read_fleet_status(bytes) else {
            return None;
        };
        let fleet = FleetList::from(fleet);
        let only = match self {
            Self::All => None,
            Self::Fonso(id) | Self::Asleep(id) => Some(id),
        };
        let rows = (fleet.rows().iter()).filter(|(id, _)| only.is_none_or(|only| only == *id));
        Some(rows.map(|(_, row)| self.set_in(row)).collect())
    }

    fn set_in(&self, row: &FleetRow) -> Set {
        let hold = |layer| row.holds.iter().find(|hold| hold.layer == layer);
        let hold = match self {
            Self::All => hold(HoldLayer::UserFleet),
            Self::Fonso(_) => hold(HoldLayer::UserAgent),
            Self::Asleep(_) => {
                // Several can keep a Fonso asleep at once, and each has an entry of its own.
                let claims = hold(HoldLayer::MoveHold).map_or(&[][..], |hold| &hold.held_by);
                let its = |who| claims.iter().find(|claim| claim.claim == who);
                return match (its(HoldHolder::Person), its(HoldHolder::Restart)) {
                    (Some(person), _) => Set::Until(person.until_ms),
                    (None, Some(_)) => Set::ForARestart,
                    (None, None) => Set::No,
                };
            }
        };
        hold.map_or(Set::No, |hold| Set::Until(hold.until_ms))
    }

    fn see(&self, bytes: &[u8], wished: Set) -> Seen {
        match self.set(bytes) {
            None => Seen::Unclear,
            Some(set) if set.is_empty() && self.is_one() => Seen::NotHere,
            // Without a Fonso it's about, the answer doesn't say anything.
            Some(set) if set.is_empty() => Seen::Unclear,
            Some(set) if set.iter().all(|set| *set == wished) => {
                Seen::Settled(End::Done(Done::Plain))
            }
            Some(_) => Seen::NotDone,
        }
    }
}

fn read(raw: &RawValue) -> Read {
    #[derive(serde::Deserialize)]
    struct Wire {
        ok: bool,
    }
    if let Some(code) = Answer::refusal_in_the_body(raw) {
        return Read::refused(Refused::with_code(code));
    }
    match object::<Wire>(raw) {
        Some(Wire { ok: true }) => Read::Done(Done::Plain),
        _ => Read::Unclear(None),
    }
}

impl SetDnd {
    pub(crate) fn params(&self, _: &Stamp) -> Value {
        let mut params = json!({ "scope": self.whom.scope() });
        // Null is refused. Only a missing one means "until somebody turns it off".
        if let Some(until) = self.until {
            params["until_ms"] = until.into();
        }
        params
    }

    pub(crate) fn look(&self) -> Value {
        json!({})
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        read(raw)
    }

    pub(crate) fn see(&self, _: &Stamp, bytes: &[u8]) -> Seen {
        self.whom.see(bytes, Set::Until(self.until))
    }
}

impl ClearDnd {
    /// The one clear that accompanies a message. The outbox has already saved its first-try boundary.
    pub fn beside_message(&self) -> crate::Call {
        crate::Call {
            service: phone_wire::services::PREFRONTAL,
            operation: "dnd.clear",
            params: json!({"scope": self.whom.scope()}).to_string(),
        }
    }

    /// Whether the person no longer holds the Fonso. A move or restart can still finish on its own.
    pub fn woke_beside_message(answer: &Answer) -> bool {
        #[derive(serde::Deserialize)]
        struct Wake {
            cleared: Option<bool>,
            held: Option<bool>,
            held_by: Option<Vec<Claim>>,
        }
        #[derive(serde::Deserialize)]
        struct Claim {
            claim: String,
        }
        let Answer::Body(bytes) = answer else {
            return false;
        };
        let Some(wake) = crate::reading::body(bytes).and_then(object::<Wake>) else {
            return false;
        };
        wake.cleared == Some(true)
            || wake.held == Some(false)
            || (wake.held == Some(true)
                && wake.held_by.is_some_and(|claims| {
                    !claims.is_empty()
                        && claims
                            .iter()
                            .all(|who| matches!(who.claim.as_str(), "move" | "restart"))
                }))
    }

    pub(crate) fn params(&self, _: &Stamp) -> Value {
        json!({ "scope": self.whom.scope() })
    }

    pub(crate) fn look(&self) -> Value {
        json!({})
    }

    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        read(raw)
    }

    pub(crate) fn see(&self, _: &Stamp, bytes: &[u8]) -> Seen {
        self.whom.see(bytes, Set::No)
    }
}

#[cfg(test)]
mod message_tests {
    use super::*;

    #[test]
    fn a_wake_beside_a_message_uses_the_person_scope_and_checks_what_is_left() {
        let clear = ClearDnd {
            whom: Whom::Asleep("agent_*".into()),
        };
        let call = clear.beside_message();
        for raw in [
            include_str!("../fixtures/agent-dnd-v1/person-clear.json"),
            include_str!("../fixtures/agent-dnd-v1/person-wake-move-remains.json"),
        ] {
            let sample: Value = serde_json::from_str(raw).unwrap();
            let params: Value = serde_json::from_str(&call.params).unwrap();
            assert_eq!(
                sample["request"],
                json!({"method": call.operation, "params": params})
            );
            assert!(ClearDnd::woke_beside_message(&Answer::Body(
                sample["result"].to_string().into_bytes()
            )));
        }
        for (raw, success) in [
            (
                r#"{"cleared":false,"held":true,"held_by":[{"claim":"restart"},{"claim":"move"}]}"#,
                true,
            ),
            (
                r#"{"cleared":false,"held":true,"held_by":[{"claim":"person"}]}"#,
                false,
            ),
            (
                r#"{"cleared":false,"held":true,"held_by":[{"claim":"future"}]}"#,
                false,
            ),
            (r#"{"ok":true}"#, false),
        ] {
            assert_eq!(
                ClearDnd::woke_beside_message(&Answer::Body(raw.as_bytes().to_vec())),
                success,
                "{raw}"
            );
        }
    }
}
