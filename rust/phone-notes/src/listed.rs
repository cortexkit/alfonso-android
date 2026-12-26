//! The reviews of a Fonso, as its computer lists them for a page that shows more than one document.
//!
//! A page of notes only asks the list which review belongs to its document, and there a row that can't be read makes the whole
//! answer useless: a review that nobody has noticed would get a second one beside it. Here such a row is left out, because the
//! others are still worth being shown.

use std::sync::Arc;

use phone_merge::{FonsoId, Millis, QuestionId};
use serde::Deserialize;
use serde_json::Value;

use crate::events::{Document, ReviewId};
use crate::review::{ListRow, soft};
use crate::wire;

/// A review in the list of a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedReview {
    /// Its id. It stays the same when its Fonso moves to another computer.
    pub id: ReviewId,
    /// The Fonso that gets the notes. `None` if the computer doesn't say it.
    pub fonso: Option<FonsoId>,
    /// What it's on.
    pub on: Reviewed,
    /// The document that can be opened with its notes. `None` for everything that this phone can't show with notes: a change of
    /// code, an artifact without a question, and what this version doesn't know.
    pub document: Option<Document>,
    /// The question that asks for this review.
    pub question: Option<QuestionId>,
    /// Its title.
    pub title: Option<Arc<str>>,
    /// How many notes it has.
    pub notes: u32,
    /// How many of them are open.
    pub open: u32,
    /// When it was made. The list is ordered by it.
    pub created_at: Option<Millis>,
    /// When something in it has changed last.
    pub updated_at: Option<Millis>,
    /// When a Fonso has answered a note in it last. `None` if none ever has.
    pub answered_at: Option<Millis>,
}

/// What a review is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reviewed {
    /// A file on the computer.
    File {
        /// Its whole path.
        path: Option<Arc<str>>,
    },
    /// An artifact.
    Artifact {
        /// Its id.
        id: Option<Arc<str>>,
        /// Its type, if the computer says it. The artifact itself needn't be in any list.
        mime: Option<Arc<str>>,
    },
    /// A change of code.
    CodeChange {
        /// The folder of its repository.
        folder: Option<Arc<str>>,
    },
    /// Something that this version doesn't know.
    Other,
}

/// A page of that list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReviewList {
    /// The reviews that could be read, the newest first.
    pub reviews: Vec<ListedReview>,
    /// What the next page is asked for with. `None` when this was the last one.
    pub next: Option<Arc<str>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    reviews: Vec<Value>,
    #[serde(default, deserialize_with = "soft")]
    next_cursor: Option<Arc<str>>,
}

/// What a row has beside the review and its subject. Nothing of it makes a row unreadable.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Beside {
    #[serde(default, deserialize_with = "soft")]
    ask_id: Option<String>,
    #[serde(default, deserialize_with = "soft")]
    title: Option<Arc<str>>,
    #[serde(default, deserialize_with = "soft")]
    notes: Option<u32>,
    #[serde(default, deserialize_with = "soft")]
    open_notes: Option<u32>,
    #[serde(default, deserialize_with = "soft")]
    created_at_ms: Option<Millis>,
    #[serde(default, deserialize_with = "soft")]
    updated_at_ms: Option<Millis>,
    #[serde(default, deserialize_with = "soft")]
    last_agent_reply_at_ms: Option<Millis>,
}

impl ReviewList {
    /// Reads an answer to `review.list`. `None` if it isn't one.
    pub fn read(body: &[u8]) -> Option<Self> {
        let page: Page = wire::read(body)?;
        Some(Self {
            reviews: page.reviews.iter().filter_map(row).collect(),
            next: page.next_cursor,
        })
    }
}

fn row(row: &Value) -> Option<ListedReview> {
    let its = ListRow::deserialize(row).ok()?;
    let beside = Beside::deserialize(row).ok()?;
    let of_the_subject = |name: &str| row["subject"][name].as_str().map(Arc::from);
    let text = |text: &Option<String>| text.as_deref().map(Arc::from);
    let on = match &*its.subject.kind {
        "file" => Reviewed::File {
            path: text(&its.subject.path),
        },
        "artifact" => Reviewed::Artifact {
            id: text(&its.subject.artifact),
            mime: of_the_subject("mime"),
        },
        "diff" => Reviewed::CodeChange {
            folder: of_the_subject("repository"),
        },
        _ => Reviewed::Other,
    };
    Some(ListedReview {
        document: its.subject.document(&its.agent_id),
        fonso: (!its.agent_id.is_empty()).then(|| its.agent_id.into()),
        id: its.id,
        on,
        question: beside.ask_id.map(Into::into),
        title: beside.title,
        notes: beside.notes.unwrap_or_default(),
        open: beside.open_notes.unwrap_or_default(),
        created_at: beside.created_at_ms,
        updated_at: beside.updated_at_ms,
        answered_at: beside.last_agent_reply_at_ms,
    })
}
