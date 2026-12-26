//! What stands on a card of the library. The library has checked it, so nothing here can fail.

use cortexkit_fed_client::approvals::{Answer, Card, CardKind, PredecessorView};

use crate::code;
use crate::events::{Millis, PromptFor};
use crate::facts::{About, CardId, How, Kind, SignIn, Silence, System, Then, Who};

/// A list of the library, as this crate names it.
pub(crate) fn kind(kind: CardKind) -> Kind {
    match kind {
        CardKind::Device => Kind::Device,
        CardKind::Removal => Kind::Removal,
        CardKind::Link => Kind::Link,
    }
}

pub(crate) fn id(card: &Card) -> CardId {
    match card {
        Card::Device(device) => CardId {
            kind: Kind::Device,
            id: device.view().enrollment_id.clone(),
        },
        Card::Removal(removal) => CardId {
            kind: Kind::Removal,
            id: removal.view().removal_id.clone(),
        },
        Card::Link(link) => CardId {
            kind: Kind::Link,
            id: link.view().merge_id.clone(),
        },
    }
}

/// The library takes only decimal numbers of at most 2^53, so this is never the 0.
fn number(text: &str) -> u64 {
    text.parse().unwrap_or(0)
}

fn time(text: &str) -> Millis {
    Millis::try_from(number(text)).unwrap_or(Millis::MAX)
}

/// The version of the request. The account counts it up with every change.
pub(crate) fn version(card: &Card) -> u64 {
    number(match card {
        Card::Device(device) => &device.view().state_version,
        Card::Removal(removal) => &removal.view().state_version,
        Card::Link(link) => &link.view().state_version,
    })
}

pub(crate) fn about(card: &Card) -> About {
    match card {
        Card::Device(_) => About::Joins,
        Card::Removal(removal) if removal.view().kind == "rotate-token" => About::GetsNewToken,
        Card::Removal(_) => About::IsRemoved,
        Card::Link(_) => About::Links,
    }
}

pub(crate) fn who(card: &Card, own_device: &str) -> Who {
    let (device, roster) = match card {
        Card::Device(device) => (&device.view().device_id, &device.view().roster),
        Card::Removal(removal) => (
            &removal.view().target_device_id,
            &removal.view().target_roster,
        ),
        Card::Link(_) => return Who::Account,
    };
    if device == own_device {
        Who::ThisPhone
    } else if roster != "rendezvous" || system(card).is_some_and(|system| system != System::Android)
    {
        // The other two rosters are for computers only.
        Who::Computer
    } else {
        Who::Device
    }
}

pub(crate) fn name(card: &Card) -> Option<String> {
    code::name(match card {
        Card::Device(device) => device.display_name(),
        Card::Removal(removal) => removal.display_name(),
        // The account names neither of the two.
        Card::Link(_) => return None,
    })
}

pub(crate) fn sign_in(card: &Card) -> SignIn {
    let method = match card {
        Card::Device(device) => &device.view().signin_method,
        Card::Removal(removal) => &removal.view().signin_method,
        Card::Link(_) => return SignIn::NotRecorded,
    };
    match method.as_str() {
        "email" => SignIn::Email,
        "github" => SignIn::GitHub,
        "passkey" => SignIn::Passkey,
        "apple" => SignIn::Apple,
        "google" => SignIn::Google,
        _ => SignIn::NotRecorded,
    }
}

pub(crate) fn system(card: &Card) -> Option<System> {
    let platform = match card {
        Card::Device(device) => &device.view().platform,
        Card::Removal(removal) => &removal.view().platform,
        Card::Link(_) => return None,
    };
    match platform.as_str() {
        "macos" => Some(System::MacOs),
        "linux" => Some(System::Linux),
        "windows" => Some(System::Windows),
        "android" => Some(System::Android),
        _ => None,
    }
}

pub(crate) fn asked(card: &Card) -> Millis {
    time(match card {
        Card::Device(device) => &device.view().created_at_ms,
        Card::Removal(removal) => &removal.view().created_at_ms,
        Card::Link(link) => &link.view().created_at_ms,
    })
}

/// When it happens by itself.
pub(crate) fn at(card: &Card) -> Millis {
    time(match card {
        Card::Device(device) => &device.view().activate_after_ms,
        Card::Removal(removal) => &removal.view().execute_after_ms,
        Card::Link(link) => &link.view().execute_after_ms,
    })
}

pub(crate) fn silence(card: &Card, real: Millis) -> Silence {
    let hold = match card {
        Card::Device(device) => &device.view().automatic_hold,
        Card::Removal(removal) => &removal.view().automatic_hold,
        Card::Link(link) => &link.view().automatic_hold,
    };
    let at = at(card);
    Silence {
        then: match about(card) {
            About::Joins => Then::Joins,
            About::IsRemoved => Then::IsRemoved,
            About::GetsNewToken => Then::GetsNewToken,
            About::Links => Then::Links,
        },
        at,
        is_earliest: hold.is_some(),
        is_due: at <= real,
    }
}

/// Whether a yes adds a computer with both of its parts: its place in the account and its way to the other devices.
pub(crate) fn is_whole_computer(card: &Card) -> bool {
    matches!(card, Card::Device(device) if device.view().is_computer_pair())
}

pub(crate) fn predecessor(card: &Card) -> Option<&PredecessorView> {
    match card {
        Card::Device(device) => device.view().predecessor.as_ref(),
        Card::Removal(_) | Card::Link(_) => None,
    }
}

/// Whether the device that this card is about is one of a list that has only computers.
pub(crate) fn is_machine(card: &Card) -> bool {
    matches!(card, Card::Device(device) if device.view().roster == "machine")
}

/// Whether a yes exists at all. A link happens by itself or is stopped, and nobody can allow it.
pub(crate) fn can_be_approved(card: &Card) -> bool {
    !matches!(card, Card::Link(_))
}

/// The 12 digits, if there are any to be typed for a yes. **What this gives for a device that wants to join is only compared,
/// and never put into anything that leaves the crate.**
pub(crate) fn digits(card: &Card) -> Option<&str> {
    card.code()
}

/// Whether two cards ask for the same thing, so that an answer to one is an answer to the other.
///
/// The time, the hold and the marks of the account's own progress may differ: they move a line on the page, and nobody would
/// decide otherwise because of them. Everything else counts, the version first of all: the account counts it up when it sees
/// another request in it, and takes an answer only for the newest.
pub(crate) fn same_request(one: &Card, other: &Card) -> bool {
    match (one, other) {
        (Card::Device(one), Card::Device(other)) => {
            let mut moved = one.view().clone();
            let other = other.view();
            moved.automatic_hold.clone_from(&other.automatic_hold);
            moved.activate_after_ms.clone_from(&other.activate_after_ms);
            moved
                .projection_failure
                .clone_from(&other.projection_failure);
            moved.installation_acknowledged = other.installation_acknowledged;
            moved.access_ready = other.access_ready;
            moved == *other
        }
        (Card::Removal(one), Card::Removal(other)) => {
            let mut moved = one.view().clone();
            let other = other.view();
            moved.automatic_hold.clone_from(&other.automatic_hold);
            moved.execute_after_ms.clone_from(&other.execute_after_ms);
            moved.owner_fenced = other.owner_fenced;
            moved.external_cleanup_pending = other.external_cleanup_pending;
            moved == *other
        }
        (Card::Link(one), Card::Link(other)) => {
            let mut moved = one.view().clone();
            let other = other.view();
            moved.automatic_hold.clone_from(&other.automatic_hold);
            moved.execute_after_ms.clone_from(&other.execute_after_ms);
            moved.owner_fenced = other.owner_fenced;
            moved.external_cleanup_pending = other.external_cleanup_pending;
            moved == *other
        }
        _ => false,
    }
}

pub(crate) fn prompt(card: &Card, answer: Answer) -> PromptFor {
    match (about(card), answer) {
        (About::Joins, Answer::Approve) => PromptFor::ApproveDevice,
        (About::Joins, Answer::Cancel) => PromptFor::CancelDevice,
        (About::IsRemoved, Answer::Approve) => PromptFor::RemoveDevice,
        (About::GetsNewToken, Answer::Approve) => PromptFor::ReplaceToken,
        (About::IsRemoved | About::GetsNewToken, Answer::Cancel) => PromptFor::CancelRemoval,
        // There's no other answer to one. The library refuses it without asking for a signature.
        (About::Links, Answer::Cancel | Answer::Approve) => PromptFor::StopLink,
    }
}

/// What a state of the account means for a request that was about this. `None` for one that isn't an end, and for a word that
/// this version doesn't know.
pub(crate) fn how(about: About, state: &str) -> Option<How> {
    match (about, state) {
        (About::Joins, "active") => Some(How::Joined),
        (About::Joins, "cancelled") => Some(How::NotJoined),
        (About::Joins, _) => None,
        (About::Links, "cancelled") => Some(How::LinkStopped),
        (About::Links, "closing" | "merged") => Some(How::Linked),
        (About::Links, _) => None,
        (About::IsRemoved, "cancelled") => Some(How::Kept),
        (About::GetsNewToken, "cancelled") => Some(How::TokenKept),
        // The service names the replacing of a token like a removal as long as it isn't through.
        (About::GetsNewToken, "retiring" | "rotated") => Some(How::TokenReplaced),
        (About::IsRemoved, "retiring") => Some(How::Removed),
        (_, "removed") => Some(How::RemovedForGood),
        (_, "superseded") => Some(How::Superseded),
        _ => None,
    }
}
