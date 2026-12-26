//! "Do not disturb" and "Sleep": what their two rows say, and what can be chosen.
//!
//! With "Do not disturb" a Fonso works on, and its notices wait. Asleep, nothing reaches it until it's woken. Both can come from
//! somebody else than the person on this phone, and the row says from whom.

use phone_merge::Millis;
use phone_wire::{Hold, HoldHolder, HoldLayer};

/// One of the two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum QuietKind {
    /// "Do not disturb".
    DoNotDisturb,
    /// "Sleep".
    Sleep,
}

/// Why it's quiet, and until when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quiet {
    /// The person has set it for this Fonso, until this moment or until they end it.
    ByPerson {
        /// The moment, if there is one.
        until: Option<Millis>,
    },
    /// "Juniper quieted itself until 15:00."
    ByItself {
        /// The moment.
        until: Millis,
    },
    /// "All Fonsos are quiet until 08:00.", or until that is turned off.
    ForAll {
        /// The moment, if there is one.
        until: Option<Millis>,
    },
    /// "Asleep until the computer restarts".
    UntilRestart,
}

/// Until when the person wants it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Until {
    /// "For 1 hour".
    OneHour,
    /// "Until 08:00", by the phone's clock.
    Morning,
    /// "Until I turn it off", "Until I wake it".
    IEndIt,
}

impl Quiet {
    /// What the row of a Fonso says about it.
    pub(crate) fn of(holds: &[Hold], kind: QuietKind) -> Option<Self> {
        let hold = |layer| holds.iter().find(|hold| hold.layer == layer);
        match kind {
            QuietKind::DoNotDisturb => {
                if let Some(hold) = hold(HoldLayer::UserAgent) {
                    return Some(Self::ByPerson {
                        until: hold.until_ms,
                    });
                }
                // One of its own always has an end.
                if let Some(until) = hold(HoldLayer::AgentSelf).and_then(|hold| hold.until_ms) {
                    return Some(Self::ByItself { until });
                }
                hold(HoldLayer::UserFleet).map(|hold| Self::ForAll {
                    until: hold.until_ms,
                })
            }
            QuietKind::Sleep => {
                let claims = holds
                    .iter()
                    .filter(|hold| hold.layer == HoldLayer::MoveHold);
                let mut claims = claims.flat_map(|hold| &hold.held_by);
                if let Some(claim) = claims.clone().find(|one| one.claim == HoldHolder::Person) {
                    return Some(Self::ByPerson {
                        until: claim.until_ms,
                    });
                }
                // While a Fonso moves, nothing reaches it either. That has a card of its own.
                (claims.any(|one| one.claim == HoldHolder::Restart)).then_some(Self::UntilRestart)
            }
        }
    }

    /// Whether the person can end it here. What a Fonso or a whole computer has set, ends elsewhere.
    pub(crate) fn can_end(self) -> bool {
        matches!(self, Self::ByPerson { .. } | Self::UntilRestart)
    }
}
