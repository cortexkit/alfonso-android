//! A review as a computer tells it, and how its events change it.
//!
//! An unknown word stays what it is, an unknown member is ignored, and something that can be missing never makes the rest
//! unreadable: a computer may be newer than the app. The same form is used for keeping a review on the phone.

use std::sync::Arc;

use phone_merge::{FonsoId, Millis};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::anchor::Passage;
use crate::events::{Document, ReviewId};

/// A note's kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Arc<str>", into = "Arc<str>")]
pub enum Kind {
    /// A comment.
    Comment,
    /// A question.
    Question,
    /// Another wording for the passage.
    Change,
    /// Something that a Fonso has found.
    Finding,
    /// A word that this version doesn't know.
    Other(Arc<str>),
}

/// The mark that a note has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Arc<str>", into = "Arc<str>")]
pub enum State {
    /// Nobody has settled it.
    Open,
    /// It's done.
    Done,
    /// It won't be done.
    WontFix,
    /// A word that this version doesn't know.
    Other(Arc<str>),
}

/// Both ways between a word of the computers and its value.
macro_rules! words {
    ($name:ident { $($value:ident = $word:literal),+ $(,)? }) => {
        impl From<Arc<str>> for $name {
            fn from(word: Arc<str>) -> Self {
                match &*word {
                    $($word => Self::$value,)+
                    _ => Self::Other(word),
                }
            }
        }

        impl From<$name> for Arc<str> {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$value => $word.into(),)+
                    $name::Other(word) => word,
                }
            }
        }
    };
}

words!(Kind { Comment = "comment", Question = "question", Change = "change", Finding = "finding" });
words!(State { Open = "open", Done = "done", WontFix = "wont_fix" });

/// Who has written something.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "RawAuthor", into = "RawAuthor")]
pub enum Author {
    /// The person, on any of their devices.
    Person,
    /// A Fonso.
    Fonso(Option<FonsoId>),
    /// Somebody that this version doesn't know.
    Other(Arc<str>),
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct RawAuthor {
    #[serde(default)]
    kind: Arc<str>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    id: Option<String>,
}

impl From<RawAuthor> for Author {
    fn from(raw: RawAuthor) -> Self {
        match &*raw.kind {
            "user" => Self::Person,
            "agent" => Self::Fonso(raw.id.map(FonsoId::from)),
            _ => Self::Other(raw.kind),
        }
    }
}

impl From<Author> for RawAuthor {
    fn from(author: Author) -> Self {
        let (kind, id) = match author {
            Author::Person => ("user".into(), None),
            Author::Fonso(id) => ("agent".into(), id.map(|id| id.to_string())),
            Author::Other(kind) => (kind, None),
        };
        Self { kind, id }
    }
}

/// Reads a member that may be missing, null, or of another kind than this version knows.
pub(crate) fn soft<'de, D: Deserializer<'de>, T: serde::de::DeserializeOwned>(
    from: D,
) -> Result<Option<T>, D::Error> {
    let value = Value::deserialize(from)?;
    Ok(serde_json::from_value(value).ok())
}

/// A whole review.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Review {
    pub id: ReviewId,
    #[serde(default)]
    pub agent_id: Arc<str>,
    pub subject: Subject,
    #[serde(default, deserialize_with = "soft")]
    pub created_at_ms: Option<Millis>,
    #[serde(default, deserialize_with = "soft")]
    pub updated_at_ms: Option<Millis>,
    #[serde(default)]
    pub rounds: Vec<Round>,
    #[serde(default)]
    pub notes: Vec<Note>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Subject {
    #[serde(default)]
    pub kind: Arc<str>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<Arc<str>>,
}

impl Subject {
    /// The document, for the review of this Fonso. `None` for a change of code and for what this version doesn't know.
    pub fn document(&self, agent: &str) -> Option<Document> {
        match &*self.kind {
            "file" => Some(Document::File {
                fonso: agent.into(),
                path: self.path.clone()?,
            }),
            "artifact" => Some(Document::Attachment {
                question: self.ask.as_deref()?.into(),
                artifact: self.artifact.clone()?,
            }),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Round {
    pub number: u64,
    #[serde(default)]
    pub version: Arc<str>,
    #[serde(default)]
    pub send_id: Arc<str>,
    #[serde(default, deserialize_with = "soft")]
    pub created_at_ms: Option<Millis>,
    #[serde(default, deserialize_with = "soft")]
    pub snapshot: Option<Snapshot>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Snapshot {
    #[serde(default)]
    state: Arc<str>,
    #[serde(default, deserialize_with = "soft")]
    artifact_id: Option<Arc<str>>,
    #[serde(default, deserialize_with = "soft")]
    sha256: Option<Arc<str>>,
    #[serde(default, deserialize_with = "soft")]
    size_bytes: Option<u64>,
    #[serde(default, deserialize_with = "soft")]
    reason: Option<Arc<str>>,
}

/// What a computer has kept of one version of the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Copy {
    /// All of it, as this artifact.
    Stored {
        /// The artifact's id.
        artifact: Arc<str>,
        /// Its checksum.
        sha256: Arc<str>,
        /// Its size.
        bytes: u64,
    },
    /// Nothing, because the document was too large.
    TooLarge,
    /// Nothing. The computer's word for the reason, if it says one: `file_unreadable`, `remote_computer`,
    /// `version_mismatch` or `not_captured`.
    None(Option<Arc<str>>),
}

impl Round {
    pub fn copy(&self) -> Copy {
        let Some(snapshot) = &self.snapshot else {
            return Copy::None(None);
        };
        match &*snapshot.state {
            "stored" => match (&snapshot.artifact_id, &snapshot.sha256, snapshot.size_bytes) {
                (Some(artifact), Some(sha256), Some(bytes)) => Copy::Stored {
                    artifact: artifact.clone(),
                    sha256: sha256.clone(),
                    bytes,
                },
                // Without all three nothing could be loaded and checked.
                _ => Copy::None(None),
            },
            "too_large" => Copy::TooLarge,
            _ => Copy::None(snapshot.reason.clone()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Note {
    pub id: Arc<str>,
    #[serde(default, deserialize_with = "soft")]
    pub client_note_id: Option<Arc<str>>,
    #[serde(default)]
    pub round: u64,
    #[serde(default = "nobody")]
    pub author: Author,
    #[serde(default = "comment")]
    pub kind: Kind,
    #[serde(default, deserialize_with = "soft")]
    pub anchor: Option<Anchor>,
    #[serde(default, deserialize_with = "soft")]
    pub text: Option<Arc<str>>,
    #[serde(default, deserialize_with = "soft")]
    pub replacement: Option<Arc<str>>,
    #[serde(default = "open")]
    pub state: State,
    #[serde(default, deserialize_with = "soft")]
    pub reason: Option<Arc<str>>,
    #[serde(default, deserialize_with = "soft")]
    pub state_by: Option<Author>,
    #[serde(default, deserialize_with = "soft")]
    pub state_at_ms: Option<Millis>,
    #[serde(default, deserialize_with = "soft")]
    pub created_at_ms: Option<Millis>,
    #[serde(default)]
    pub replies: Vec<Reply>,
}

fn nobody() -> Author {
    Author::Other("".into())
}

fn comment() -> Kind {
    Kind::Comment
}

fn open() -> State {
    State::Open
}

/// The quote of a note, and the lines on which it stood in the version that it was written on.
///
/// The places of other apps, in bytes or letters, are left out on purpose: nobody says how they count. Lines are counted
/// by everybody in the same way.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Anchor {
    #[serde(default)]
    pub exact: Arc<str>,
    #[serde(default)]
    pub prefix: Arc<str>,
    #[serde(default)]
    pub suffix: Arc<str>,
    #[serde(default, deserialize_with = "soft")]
    pub start_line: Option<u32>,
    #[serde(default, deserialize_with = "soft")]
    pub end_line: Option<u32>,
}

impl Anchor {
    /// The first and the last line, if they can be lines at all.
    pub fn lines(&self) -> Option<(u32, u32)> {
        (self.start_line.zip(self.end_line)).filter(|(first, last)| *first >= 1 && first <= last)
    }
}

impl Note {
    pub fn passage(&self) -> Option<Passage> {
        let anchor = self.anchor.clone()?;
        Some(Passage::quoted(anchor.exact, anchor.prefix, anchor.suffix))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Reply {
    pub id: Arc<str>,
    #[serde(default = "nobody")]
    pub author: Author,
    #[serde(default)]
    pub text: Arc<str>,
    #[serde(default, deserialize_with = "soft")]
    pub created_at_ms: Option<Millis>,
}

/// One thing that has happened in a review.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Event {
    #[serde(default)]
    pub kind: String,
    #[serde(default, deserialize_with = "soft")]
    pub at_ms: Option<Millis>,
    #[serde(default)]
    pub body: Value,
}

impl Review {
    pub fn note(&self, id: &str) -> Option<&Note> {
        self.notes.iter().find(|note| &*note.id == id)
    }

    /// The round that a note was written in.
    pub fn round_of(&self, note: &Note) -> Option<&Round> {
        self.rounds.iter().find(|round| round.number == note.round)
    }

    /// The document that it's on.
    pub fn document(&self) -> Option<Document> {
        self.subject.document(&self.agent_id)
    }

    /// Takes over what an event says. `false` if it names something that isn't here, or can't be read: then the whole
    /// review has to be read.
    ///
    /// Events come in the review's own order, and that order alone counts. Times aren't compared, because the computer's
    /// clock can be set back between two of them.
    pub fn takes_over(&mut self, event: &Event) -> bool {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Answered {
            note: String,
            reply: Arc<str>,
            #[serde(default = "nobody")]
            author: Author,
            text: Arc<str>,
            #[serde(default, deserialize_with = "soft")]
            created_at_ms: Option<Millis>,
        }
        #[derive(Deserialize)]
        struct Marked {
            note: String,
            state: State,
            #[serde(default, deserialize_with = "soft")]
            reason: Option<Arc<str>>,
            #[serde(default, deserialize_with = "soft")]
            by: Option<Author>,
        }
        #[derive(Deserialize)]
        struct Sent {
            round: u64,
            notes: Vec<String>,
        }
        let body = event.body.clone();
        let is_known = match event.kind.as_str() {
            "reply" => serde_json::from_value(body).ok().and_then(|its: Answered| {
                let note = self.notes.iter_mut().find(|note| *note.id == *its.note)?;
                let reply = Reply {
                    id: its.reply,
                    author: its.author,
                    text: its.text,
                    created_at_ms: its.created_at_ms.or(event.at_ms),
                };
                match note.replies.iter_mut().find(|known| known.id == reply.id) {
                    Some(known) => *known = reply,
                    None => note.replies.push(reply),
                }
                Some(())
            }),
            "state" => serde_json::from_value(body).ok().and_then(|its: Marked| {
                let note = self.notes.iter_mut().find(|note| *note.id == *its.note)?;
                note.state = its.state;
                note.reason = its.reason;
                note.state_by = its.by;
                note.state_at_ms = event.at_ms;
                Some(())
            }),
            // It has only the names of its notes. If they are here already, there is nothing to read.
            "round" => serde_json::from_value(body).ok().and_then(|its: Sent| {
                let is_here = self.rounds.iter().any(|round| round.number == its.round)
                    && its.notes.iter().all(|note| self.note(note).is_some());
                is_here.then_some(())
            }),
            _ => None,
        };
        if is_known.is_some() {
            self.updated_at_ms = self.updated_at_ms.max(event.at_ms);
        }
        is_known.is_some()
    }
}

/// A page of `review.list`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListPage {
    pub reviews: Vec<ListRow>,
    #[serde(default)]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListRow {
    pub id: ReviewId,
    #[serde(default)]
    pub agent_id: String,
    pub subject: Subject,
}

/// A page of `review.watch`.
#[derive(Debug, Deserialize)]
pub(crate) struct WatchPage {
    pub review: ReviewId,
    pub cursor: String,
    pub events: Vec<Event>,
    #[serde(default)]
    pub more: bool,
}

/// The answer to `review.create` and `review.round`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Receipt {
    pub review: Review,
    #[serde(default)]
    pub client_note_ids: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub replayed: bool,
    /// The new answers in the order in which they were sent. Older computers leave them out.
    #[serde(default)]
    pub replies: Vec<TakenReply>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct TakenReply {
    pub reply: Arc<str>,
}
