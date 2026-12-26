use serde::Deserialize;
use serde_json::{Value, json};

/// The read-only Prefrontal question.
pub const OPERATION: &str = "peer.thread";

/// A position in the conversation. Cursors are opaque and direction-bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Position {
    /// Begin at the latest message.
    Newest,
    /// Include the tapped message and its neighbors.
    Around(String),
    /// Continue toward the oldest messages.
    Before(String),
    /// Continue toward the newest messages.
    After(String),
}

/// The exact question sent to a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    /// The Fonso whose chat was opened.
    pub agent: String,
    /// The other Fonso.
    pub other: String,
    /// Where to read.
    pub position: Position,
}

impl Query {
    /// The wire params, with at most one cursor.
    pub fn params(&self) -> Value {
        let mut params = json!({"agent_a": self.agent, "agent_b": self.other, "limit": 50});
        let (key, value) = match &self.position {
            Position::Newest => return params,
            Position::Around(value) => ("around", value),
            Position::Before(value) => ("before", value),
            Position::After(value) => ("after", value),
        };
        params[key] = json!(value);
        params
    }
}

/// The end of a read, either a body or a failure supplied by the caller.
#[derive(Clone, PartialEq, Eq)]
pub enum End {
    /// The computer's JSON bytes, possibly wrapped in `result`.
    Body(Vec<u8>),
    /// The computer refused the request with this code.
    Refused(String),
    /// Nothing usable came back.
    Failed,
}

impl std::fmt::Debug for End {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Body(bytes) => write!(f, "Body({} bytes)", bytes.len()),
            Self::Refused(code) => f.debug_tuple("Refused").field(code).finish(),
            Self::Failed => f.write_str("Failed"),
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct Batch {
    pub messages: Vec<Letter>,
    pub next: Option<String>,
    pub newer: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Letter {
    pub id: String,
    pub from_agent_id: String,
    pub to_agent_id: String,
    pub body: String,
    pub sent_at: i64,
    pub urgency: Option<String>,
}

pub(crate) enum Problem {
    Refused(String),
    Failed,
}

impl End {
    pub(crate) fn decode(self) -> Result<Batch, Problem> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Reply {
            Refusal { code: String },
            Wrapped { result: Batch },
            Bare(Batch),
        }
        match self {
            Self::Failed => Err(Problem::Failed),
            Self::Refused(code) => Err(Problem::Refused(code)),
            Self::Body(body) => match serde_json::from_slice(&body) {
                Ok(Reply::Wrapped { result } | Reply::Bare(result)) => Ok(result),
                Ok(Reply::Refusal { code }) => Err(Problem::Refused(code)),
                Err(_) => Err(Problem::Failed),
            },
        }
    }
}
