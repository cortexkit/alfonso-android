//! Reads the card with which a vault asks for a recovery file.
//!
//! Everything that the page shows and everything that is signed comes from the card's statement, and from the same reading of
//! it. The title and the texts beside it aren't used: they are only words of the service that keeps the cards.

use cortexkit_recovery_file::{Statement, seal_answer};
use phone_approval::Millis;
use serde::Deserialize;
use serde_json::value::RawValue;

/// The kind of such a card.
const KIND: &str = "vault_recovery_passkey";

/// A card, as far as it can be read.
pub(crate) struct Card {
    /// Its id at the computer. Without one it couldn't even be declined.
    pub id: String,
    pub state: State,
    /// What it asks. `None`: it can only be declined.
    pub asked: Option<Asked>,
}

/// How a card stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Pending,
    Answered {
        is_yes: bool,
    },
    Withdrawn,
    Expired,
    /// A word that this version doesn't know. It isn't pending, and that's enough.
    Other,
}

/// What a statement asks for.
#[derive(Clone)]
pub(crate) struct Asked {
    /// The vault's own id of the request. The card's id belongs to another service.
    pub request: String,
    /// The id of the recovery key, 32 hex digits.
    pub key: String,
    /// Both by the clock of the vault's computer.
    pub issued: Millis,
    pub expires: Millis,
    /// `None` for a request from before the app's start. It's signed already, so nothing of the statement is needed any more.
    pub statement: Option<Signs>,
}

/// The parts of the statement that go into what is signed.
#[derive(Clone)]
pub(crate) struct Signs {
    /// Its bytes, exactly those of the card.
    pub bytes: Vec<u8>,
    /// What the passkey is asked with.
    pub input: [u8; 32],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Wire<'a> {
    elicitation_id: String,
    kind: String,
    state: String,
    answered_choice_id: Option<String>,
    // Read by itself, so that a broken one still leaves a card that can be declined.
    #[serde(borrow)]
    vault_recovery_passkey: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct Body {
    statement_b64url: String,
}

/// Reads the card of a computer whose vault has the id `vault`. `None` if it isn't one for a recovery file.
pub(crate) fn read(raw: &RawValue, vault: Option<&str>) -> Option<Card> {
    let wire: Wire<'_> = serde_json::from_str(raw.get()).ok()?;
    if wire.kind != KIND || wire.elicitation_id.is_empty() {
        return None;
    }
    let state = match wire.state.as_str() {
        "pending" => State::Pending,
        "answered" => State::Answered {
            is_yes: wire.answered_choice_id.as_deref() != Some("decline"),
        },
        "withdrawn" => State::Withdrawn,
        "expired" => State::Expired,
        _ => State::Other,
    };
    Some(Card {
        id: wire.elicitation_id,
        state,
        asked: wire
            .vault_recovery_passkey
            .and_then(|body| asked(body, vault)),
    })
}

fn asked(body: &RawValue, vault: Option<&str>) -> Option<Asked> {
    let body: Body = serde_json::from_str(body.get()).ok()?;
    // The passkey's value is bound to the computer that the statement names, and it's locked with a key that the statement
    // brings. So a computer that names another one here would get the value that opens the other one's files. The library refuses
    // that.
    let statement = Statement::decode(&body.statement_b64url, vault?).ok()?;
    // The id becomes part of a passkey's name, and it has to be the one that is worked out from a real key.
    let is_an_id = statement.recovery_key_id.len() == 32
        && (statement.recovery_key_id.bytes())
            .all(|sign| matches!(sign, b'0'..=b'9' | b'a'..=b'f'));
    if !is_an_id {
        return None;
    }
    let bytes = statement.encode().ok()?;
    let input = statement.evaluated_prf_input().ok()?;
    // Only a try shows whether the vault's one-time key can be used. Now it costs nothing. Later there would be a passkey for
    // a file that nobody can make.
    seal_answer(&bytes, &[1], &[1; 32]).ok()?;
    Some(Asked {
        request: statement.request_id,
        key: statement.recovery_key_id,
        issued: Millis::try_from(statement.issued_at_ms).ok()?,
        expires: Millis::try_from(statement.expires_at_ms).ok()?,
        statement: Some(Signs { bytes, input }),
    })
}
