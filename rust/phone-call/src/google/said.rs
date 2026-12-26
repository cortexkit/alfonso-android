//! Reads what Google says over its channel.
//!
//! Google's messages are flat JSON objects with an `event_type`. Each member is read by itself, so one that can't be read spoils
//! only what depends on it, and never what a message says about the cost.

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::events::{Message, Side};
use crate::limits::LONGEST_QUESTION_ID;

/// One message, taken apart.
pub(super) struct Read {
    pub heard: Heard,
    pub cost: Cost,
}

pub(super) enum Heard {
    /// The connection carries the call now.
    Connected,
    /// Google wants the call to go on over a new connection.
    WantsAnother,
    /// Google has ended the call.
    Over,
    /// A part of a line that somebody says.
    Piece(Piece),
    /// The voice wants something.
    Question(Asked),
    /// The voice wants something, and nobody can tell what or under which id.
    NoWayToAnswer,
    Error,
    /// The sound begins or ends, or something that a later version of the app will know.
    Else,
}

/// What a message says about the cost.
pub(super) enum Cost {
    Nothing,
    /// The whole message, byte for byte. The computer reads the numbers in it, and the phone never does.
    Whole(Box<RawValue>),
    Unreadable,
}

/// One message about a line.
pub(super) struct Piece {
    /// `None` when nobody can tell which line it belongs to.
    pub id: Option<String>,
    /// `None` when it brings words, and they can't be read, or it doesn't say whether they stay.
    pub part: Option<Part>,
    pub who: Who,
}

/// Who speaks, by one message.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Who {
    /// This message doesn't say it. Another one of the same line may.
    Unsaid,
    Is(Side),
    /// Somebody whom this app doesn't know, or it can't be read.
    Odd,
}

pub(super) enum Part {
    Start,
    /// Words that stay.
    Final(String),
    /// Words that Google may still change.
    Interim(String),
    Stop,
}

/// A question of the voice.
pub(super) struct Asked {
    pub id: String,
    /// The name without Google's prefix.
    pub name: String,
    /// `None` when they aren't an object.
    pub arguments: Option<Box<RawValue>>,
}

/// Why a message counts for nothing.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Cannot {
    /// Nobody can tell what it was. It may have been words of the person.
    Unreadable,
    /// It's about another call.
    AnotherInteraction,
}

/// Google sometimes puts this in front of the name of a tool. An answer that carries it back makes Google close the connection.
const PREFIX: &str = "thinker:";

#[derive(Deserialize)]
struct Wire<'a> {
    #[serde(borrow)]
    event_type: Option<&'a RawValue>,
    #[serde(borrow)]
    interaction_id: Option<&'a RawValue>,
    #[serde(borrow)]
    usage: Option<&'a RawValue>,
    #[serde(borrow)]
    transcript_id: Option<&'a RawValue>,
    #[serde(borrow)]
    source: Option<&'a RawValue>,
    #[serde(borrow)]
    transcription_type: Option<&'a RawValue>,
    #[serde(borrow)]
    text: Option<&'a RawValue>,
    #[serde(borrow)]
    call_id: Option<&'a RawValue>,
    #[serde(borrow)]
    name: Option<&'a RawValue>,
    #[serde(borrow)]
    arguments: Option<&'a RawValue>,
}

fn text(raw: Option<&RawValue>) -> Option<String> {
    serde_json::from_str(raw?.get()).ok()
}

/// Takes a message apart. `interaction` is Google's id of this call.
pub(super) fn read(message: &Message, interaction: &str) -> Result<Read, Cannot> {
    let whole: &RawValue = serde_json::from_slice(&message.0).map_err(|_| Cannot::Unreadable)?;
    if !whole.get().starts_with('{') {
        return Err(Cannot::Unreadable);
    }
    let wire: Wire<'_> = serde_json::from_str(whole.get()).map_err(|_| Cannot::Unreadable)?;
    let kind = text(wire.event_type).ok_or(Cannot::Unreadable)?;
    if wire.interaction_id.is_some() && text(wire.interaction_id).as_deref() != Some(interaction) {
        return Err(Cannot::AnotherInteraction);
    }
    let cost = match wire.usage {
        Some(usage) if usage.get().starts_with('{') => Cost::Whole(whole.to_owned()),
        Some(_) => Cost::Unreadable,
        // This one is there for nothing else.
        None if kind == "usage_update" => Cost::Unreadable,
        None => Cost::Nothing,
    };
    let heard = match &*kind {
        "interaction.connected" => Heard::Connected,
        "interaction.requires_reconnection" => Heard::WantsAnother,
        "interaction.completed" | "interaction.cancelled" => Heard::Over,
        "output.transcript.start" => Heard::Piece(piece(&wire, Some(Part::Start))),
        "output.transcript.delta" => Heard::Piece(piece(&wire, words(&wire))),
        "output.transcript.stop" => Heard::Piece(piece(&wire, Some(Part::Stop))),
        "function_call" => question(&wire).map_or(Heard::NoWayToAnswer, Heard::Question),
        "error" => Heard::Error,
        _ => Heard::Else,
    };
    Ok(Read { heard, cost })
}

fn words(wire: &Wire<'_>) -> Option<Part> {
    let words = text(wire.text)?;
    match text(wire.transcription_type).as_deref() {
        Some("final") => Some(Part::Final(words)),
        Some("interim") => Some(Part::Interim(words)),
        _ => None,
    }
}

fn piece(wire: &Wire<'_>, part: Option<Part>) -> Piece {
    let who = match (wire.source, text(wire.source).as_deref()) {
        (None, _) => Who::Unsaid,
        (_, Some("user")) => Who::Is(Side::Person),
        (_, Some("model")) => Who::Is(Side::Fonso),
        _ => Who::Odd,
    };
    Piece {
        id: text(wire.transcript_id).filter(|id| !id.is_empty()),
        part,
        who,
    }
}

fn question(wire: &Wire<'_>) -> Option<Asked> {
    let id = text(wire.call_id).filter(|id| (1..=LONGEST_QUESTION_ID).contains(&id.len()))?;
    let name = text(wire.name)?;
    let name = name.strip_prefix(PREFIX).unwrap_or(&name);
    if name.is_empty() {
        return None;
    }
    Some(Asked {
        id,
        name: name.to_owned(),
        arguments: (wire.arguments)
            .filter(|arguments| arguments.get().starts_with('{'))
            .map(ToOwned::to_owned),
    })
}
