//! What a sealed text is about: its kind, the one thing that it names, and when it happened.

use std::fmt::Write as _;

use phone_merge::Millis;
use serde_json::Value;
use sha2::{Digest as _, Sha256};

use crate::NotOpened;
use crate::open::Text;

/// The kinds inside a seal.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Question,
    Clarification,
    Approval,
    ReviewReply,
    RoomMention,
    Notice,
    NoticeSummary,
    Message,
    Confirmation,
    /// Takes away what an earlier one has shown.
    Withdrawal,
    /// One that this version of the app doesn't know.
    Unknown,
}

impl Kind {
    /// `None` when the text doesn't say it, although every text has to.
    pub fn of(text: &Text) -> Option<Self> {
        Some(match text.get("kind")?.as_str()? {
            "delivery" => Self::Question,
            "thread_update" => Self::Clarification,
            "elicitation" => Self::Approval,
            "review_reply" => Self::ReviewReply,
            "room_mention" => Self::RoomMention,
            "notice" => Self::Notice,
            "notice_summary" => Self::NoticeSummary,
            "agent_message" => Self::Message,
            "confirmation_waiting" => Self::Confirmation,
            "retraction" | "ask_resolved" | "resolved" => Self::Withdrawal,
            _ => Self::Unknown,
        })
    }
}

/// The one thing that a text is about, with what is needed to find it again.
#[derive(Clone)]
pub(crate) enum Thing {
    Question,
    Approval { card: String, round: u64 },
    Review,
    Room { room: String, post: u64 },
    Notice { number: i64 },
    NoticeSummary,
    Message(Option<Place>),
    Confirmation { reference: String },
}

/// Where a Fonso's message is.
#[derive(Clone)]
pub(crate) struct Place {
    pub fonso: String,
    pub chat: String,
    pub call: String,
    pub runner: String,
    pub harness: String,
}

impl Thing {
    /// The name that a ticket has it under.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Question => "question",
            Self::Approval { .. } => "approval",
            Self::Review => "review",
            Self::Room { .. } => "room",
            Self::Notice { .. } => "notice",
            Self::NoticeSummary => "summary",
            Self::Message(_) => "message",
            Self::Confirmation { .. } => "confirmation",
        }
    }

    /// Whether it can go to another computer. A question and a message belong to a Fonso and move with it. Everything else
    /// stays, and two computers can have the same number for two of them.
    pub fn moves(&self) -> bool {
        matches!(self, Self::Question | Self::Message(_))
    }
}

/// The members that name a thing. A text has those of one thing. With two, it would be a guess which one is meant, and
/// the wrong one could be opened or taken away.
const NAMES: [&str; 9] = [
    "askId",
    "elicitationId",
    "reviewId",
    "roomId",
    "postSeq",
    "noticeId",
    "noticeIds",
    "agentMessageId",
    "request_ref",
];

/// Finds the one thing that a text is about, and its id. That is the tag of its notification, too.
pub(crate) fn thing(kind: Kind, text: &Text) -> Result<(Thing, String), NotOpened> {
    let names: Vec<&str> = NAMES
        .into_iter()
        .filter(|name| text.contains_key(*name))
        .collect();
    let any = kind == Kind::Withdrawal;
    let found = match (kind, &names[..]) {
        (Kind::Question | Kind::Clarification | Kind::Withdrawal, ["askId"]) => {
            id(text, "askId").map(|id| (Thing::Question, id))
        }
        (_, ["elicitationId"]) if any || kind == Kind::Approval => approval(text),
        (_, ["reviewId"]) if any || kind == Kind::ReviewReply => {
            id(text, "reviewId").map(|id| (Thing::Review, id))
        }
        (_, ["roomId", "postSeq"]) if any || kind == Kind::RoomMention => room(text),
        (_, ["noticeId"]) if any || kind == Kind::Notice => notice(text),
        (_, ["noticeIds"]) if any || kind == Kind::NoticeSummary => text["noticeIds"]
            .as_array()
            .and_then(|_| of_this_computer(text, "notice-summary".into()))
            .map(|id| (Thing::NoticeSummary, id)),
        (Kind::Withdrawal, ["agentMessageId"]) => id(text, "agentMessageId")
            .filter(|id| is_message_id(id))
            .map(|id| (Thing::Message(None), id)),
        (Kind::Message, []) => message(text),
        (_, ["request_ref"]) if any || kind == Kind::Confirmation => confirmation(text),
        _ => None,
    };
    found.ok_or(NotOpened::NotOneThing)
}

/// When it happened, by the clock of the computer.
pub(crate) fn event(text: &Text) -> Result<Millis, NotOpened> {
    moment(text, "eventAtMs").ok_or(NotOpened::NoTime)
}

/// Until when a confirmation can be answered.
pub(crate) fn expiry(text: &Text) -> Option<Millis> {
    moment(text, "expires_at_ms")
}

fn moment(text: &Text, name: &str) -> Option<Millis> {
    text.get(name).and_then(whole)?.try_into().ok()
}

fn approval(text: &Text) -> Option<(Thing, String)> {
    let card = id(text, "elicitationId")?;
    // Without it, the card was never opened again. One that can't be read could lead to the wrong opening of the card.
    let round = text.get("round").map_or(Some(0), whole)?;
    let id = of_this_computer(text, card.clone())?;
    Some((Thing::Approval { card, round }, id))
}

fn notice(text: &Text) -> Option<(Thing, String)> {
    let number = text.get("noticeId").and_then(whole)?.try_into().ok()?;
    let id = of_this_computer(text, format!("notice-{number}"))?;
    Some((Thing::Notice { number }, id))
}

fn room(text: &Text) -> Option<(Thing, String)> {
    let room = id(text, "roomId")?;
    let post = text.get("postSeq").and_then(whole)?;
    let id = format!("{room}:{post}");
    Some((Thing::Room { room, post }, id))
}

fn message(text: &Text) -> Option<(Thing, String)> {
    let place = Place {
        fonso: id(text, "agentId")?,
        chat: id(text, "sessionId")?,
        call: id(text, "callKey")?,
        runner: id(text, "runner")?,
        harness: id(text, "harness")?,
    };
    // The title names the sender, and the picture and the chat are those of the Fonso. They have to be the same.
    if sender_fonso(text) != Some(&place.fonso) {
        return None;
    }
    let id = match text.get("key") {
        Some(key) => {
            let length = (place.fonso.len() as u64).to_be_bytes();
            let parts = [
                &length[..],
                place.fonso.as_bytes(),
                key.as_str()?.as_bytes(),
            ];
            format!("m:k:{}", hash(&parts, 16))
        }
        None => {
            let parts = [place.runner.as_bytes(), b"\n", place.call.as_bytes()];
            format!("m:{}", hash(&parts, 16))
        }
    };
    Some((Thing::Message(Some(place)), id))
}

fn confirmation(text: &Text) -> Option<(Thing, String)> {
    let reference = id(text, "request_ref")?;
    // The key of the computer has to be named here. That it's the right one was checked with the seal.
    id(text, "computer")?;
    let id = id(text, "notificationId")?;
    Some((Thing::Confirmation { reference }, id))
}

/// The Fonso that has sent a notice or a message, also by way of an automation.
pub(crate) fn sender_fonso(text: &Text) -> Option<&str> {
    let sender = text.get("sender")?;
    let member = match sender.get("kind")?.as_str()? {
        "agent" => "id",
        "flow" => "subject",
        _ => return None,
    };
    sender.get(member)?.as_str()
}

/// The id of a thing that two computers can have the same number for. The new form ends with a part that is different for
/// each computer, and it has to be the one of the computer that the text names.
fn of_this_computer(text: &Text, id: String) -> Option<String> {
    let Some(whole) = text.get("notificationId") else {
        return Some(id);
    };
    let machine = text.get("machineId")?.as_str()?;
    let expected = format!("{id}.{}", hash(&[machine.as_bytes()], 8));
    (whole.as_str()? == expected).then_some(expected)
}

/// An id is a text that isn't empty. Control characters have no place in one.
fn id(text: &Text, name: &str) -> Option<String> {
    let id = text.get(name)?.as_str()?;
    (!id.is_empty() && !id.contains(char::is_control)).then(|| id.to_owned())
}

/// Whether it has the form that ids of messages have, so that a withdrawal of one can't name something else.
fn is_message_id(id: &str) -> bool {
    let hash = (id.strip_prefix("m:k:")).or_else(|| id.strip_prefix("m:"));
    hash.is_some_and(|hash| {
        hash.len() == 32 && hash.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
    })
}

/// A positive whole number. JSON has only one sort of number, so `5.0` is one, too.
pub(crate) fn whole(value: &Value) -> Option<u64> {
    // Above this, a number with a point has gaps.
    const EXACT: f64 = 9_007_199_254_740_992.0;
    let number = value.as_u64().or_else(|| {
        let number = value.as_f64()?;
        ((0.0..=EXACT).contains(&number) && number.fract() == 0.0).then_some(number as u64)
    });
    number.filter(|number| *number > 0)
}

/// The first bytes of a SHA-256 in hex.
fn hash(parts: &[&[u8]], bytes: usize) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update(part);
    }
    (hash.finalize().iter().take(bytes)).fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}
