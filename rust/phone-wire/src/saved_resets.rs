//! Using a saved reset of a subscription: what goes to Usage Limits, and what its answer means.
//!
//! A person has only a few of them, and a use can't be undone. Usage Limits keeps the end of each request under its id, and gives
//! the same end to a repeat. **So a repeat under the same id to the same computer can't use a second one, and everything else
//! can.** One thing ends that: a computer with a restored backup, or one that was set up anew, doesn't know the id. That's why the answers are read in one place: who sends it has to know whether it's over, and the page what to say.

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::answer::body;
use crate::moments::read_moment;

/// The operation.
pub const USE_SAVED_RESET: &str = "usage.use_saved_reset";

/// The saved reset that a person wants to use: of which account, and of which kind.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SavedReset {
    /// The provider's id, such as `codex`.
    pub provider: String,
    /// The account's id at the provider.
    pub account: String,
    /// The person, for an account that several share.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    /// What it restores, for a provider that has several kinds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

impl SavedReset {
    /// The parameters of the call, always as the same bytes. `request` names the request: 8 to 128 letters, digits or hyphens.
    pub fn params(&self, request: &str) -> String {
        let mut params = json!({"provider": self.provider, "account": self.account});
        if let Some(person) = &self.person {
            params["person_id"] = person.as_str().into();
        }
        if let Some(kind) = &self.kind {
            params["kind"] = kind.as_str().into();
        }
        params["request_id"] = request.into();
        params.to_string()
    }

    /// Whether both can be about the same saved resets. Without a person nobody knows whose they are, so then they can.
    pub fn may_be_of_one_account(&self, other: &Self) -> bool {
        let is_one_person = match (&self.person, &other.person) {
            (Some(one), Some(other)) => one == other,
            _ => true,
        };
        self.provider == other.provider && self.account == other.account && is_one_person
    }
}

/// What a computer has answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SavedResetReply {
    /// A saved reset was used, by this request or by an earlier one with its id.
    Reset {
        /// When that was decided. An older computer doesn't say it.
        redeemed_at: Option<i64>,
    },
    /// The account had none left.
    NoCredit,
    /// No limit was reached, so none was used.
    NothingToReset,
    /// An outcome that isn't known here.
    Other(String),
    /// The account was reset a short while ago.
    RecentlyReset {
        /// When.
        last_reset_at: Option<i64>,
        /// Until when the provider allows no other one.
        cooldown_until: Option<i64>,
    },
    /// The provider has refused.
    ProviderRefused {
        /// The provider's own words, on one line.
        said: Option<String>,
        /// The provider's word for the result.
        result: Option<String>,
        /// The provider's word for the reason.
        reason: Option<String>,
    },
    /// The provider doesn't answer. The request stays open at the computer, and has to be repeated under its id.
    ProviderUnavailable,
    /// The computer has refused with this code.
    Refused(String),
    /// Nobody can say what the answer means, so a reset may have been used.
    Unclear,
}

/// Whether an answer settles a request, so that the next one is a new one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settles {
    /// It says what became of the request.
    Everywhere,
    /// It's an end only for the computer that has said it. It's about this repeat, and an earlier one whose answer was lost may
    /// have used a reset all the same.
    ThisComputer,
    /// The request is still open.
    Not,
}

impl SavedResetReply {
    /// The body of an answer to a request about this person. One that names another person says nothing about this request.
    pub fn read(bytes: &[u8], person: Option<&str>) -> Self {
        #[derive(Deserialize)]
        struct Wire {
            outcome: String,
            #[serde(default)]
            redeemed_at: serde_json::Value,
            #[serde(default)]
            person_id: serde_json::Value,
        }
        let wire = body(bytes).ok();
        let Some(wire) = wire.and_then(|raw| serde_json::from_str::<Wire>(raw.get()).ok()) else {
            return Self::Unclear;
        };
        if person.is_some() && wire.person_id.as_str() != person {
            return Self::Unclear;
        }
        match wire.outcome.as_str() {
            "reset" | "already_redeemed" => Self::Reset {
                redeemed_at: wire.redeemed_at.as_str().and_then(read_moment),
            },
            "no_credit" => Self::NoCredit,
            "nothing_to_reset" => Self::NothingToReset,
            _ => Self::Other(wire.outcome),
        }
    }

    /// A refusal, with its detail as JSON.
    pub fn refused(code: &str, detail: Option<&[u8]>) -> Self {
        let detail = detail.and_then(|detail| serde_json::from_slice(detail).ok());
        let detail: serde_json::Value = detail.unwrap_or_default();
        let text = |name: &str| {
            let words: Vec<&str> = detail.get(name)?.as_str()?.split_whitespace().collect();
            (!words.is_empty()).then(|| words.join(" "))
        };
        let moment = |name: &str| text(name).as_deref().and_then(read_moment);
        match code {
            "recently_reset" => Self::RecentlyReset {
                last_reset_at: moment("last_reset_at"),
                cooldown_until: moment("cooldown_until"),
            },
            "provider_refused" => Self::ProviderRefused {
                said: text("excerpt"),
                result: text("result"),
                reason: text("reason"),
            },
            "provider_unavailable" => Self::ProviderUnavailable,
            code => Self::Refused(code.to_owned()),
        }
    }

    /// Whether the request is over.
    pub fn settles(&self) -> Settles {
        match self {
            // The computer has looked at the request itself, also when the word for its end is a new one.
            Self::Reset { .. } | Self::NoCredit | Self::NothingToReset | Self::Other(_) => {
                Settles::Everywhere
            }
            Self::RecentlyReset { .. } | Self::ProviderRefused { .. } => Settles::Everywhere,
            Self::Refused(_) => Settles::ThisComputer,
            Self::ProviderUnavailable | Self::Unclear => Settles::Not,
        }
    }
}
