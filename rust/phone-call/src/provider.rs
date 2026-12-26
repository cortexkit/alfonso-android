//! What the provider says over the channel for messages. Everything that isn't here is passed over.

use std::borrow::Cow;

use serde::Deserialize;

use crate::events::{Message, Side};

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Heard {
    /// Its side of the call has begun.
    Started,
    /// Its side is over.
    Closed,
    /// A piece of what somebody said, to be put behind the piece before it exactly as it is.
    Words(Side, String),
}

pub(crate) fn read(message: &Message) -> Option<Heard> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow, rename = "type")]
        kind: Cow<'a, str>,
        #[serde(borrow)]
        delta: Option<Cow<'a, str>>,
    }
    if !message.0.trim_ascii_start().starts_with(b"{") {
        return None;
    }
    let wire: Wire<'_> = serde_json::from_slice(&message.0).ok()?;
    let side = match &*wire.kind {
        "session.started" => return Some(Heard::Started),
        "session.closed" => return Some(Heard::Closed),
        "session.input_transcript.delta" => Side::Person,
        "session.output_transcript.delta" => Side::Fonso,
        _ => return None,
    };
    let words = wire.delta.filter(|delta| !delta.is_empty())?;
    Some(Heard::Words(side, words.into_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Option<Heard> {
        super::read(&Message(text.as_bytes().to_vec()))
    }

    #[test]
    fn only_the_known_messages_say_something() {
        assert!(read(r#"{"type":"session.started","session":{"id":"x"}}"#) == Some(Heard::Started));
        assert!(read(r#"{"type":"session.closed","reason":"x"}"#) == Some(Heard::Closed));
        let words = read(r#"{"type":"session.input_transcript.delta","delta":" two\nlines"}"#);
        assert!(words == Some(Heard::Words(Side::Person, " two\nlines".to_owned())));
        let words = read(r#"{"type":"session.output_transcript.delta","delta":"a"}"#);
        assert!(words == Some(Heard::Words(Side::Fonso, "a".to_owned())));
        for other in [
            r#"{"type":"session.output_transcript.delta","delta":""}"#,
            r#"{"type":"session.output_transcript.delta"}"#,
            r#"{"type":"session.output_transcript.delta","delta":7}"#,
            r#"{"type":"session.updated"}"#,
            r#"["session.started"]"#,
            r#"{"kind":"session.started"}"#,
            "session.started",
            "",
        ] {
            assert!(read(other).is_none(), "{other}");
        }
    }
}
