//! How what is asked looks to the service, and what its answers and refusals mean.

use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use crate::anchor::Passage;
use crate::events::{Document, Refusal, Request, ReviewId, TOO_LONG_FOR_THE_WAY};
use crate::page::{Problem, TooLong};
use crate::review::Kind;
use crate::written::{Set, WrittenNote};

impl Request {
    fn new(operation: &str, params: &Value) -> Self {
        Self {
            operation: operation.into(),
            params: params.to_string().into(),
        }
    }

    pub(crate) fn list(document: &Document, cursor: Option<&str>) -> Self {
        let mut params = match document {
            Document::File { fonso, path } => json!({
                "agent": fonso.as_str(),
                "subject": { "kind": "file", "path": path },
            }),
            Document::Attachment { question, artifact } => json!({
                "subject": { "kind": "artifact", "artifact": artifact, "ask": question.as_str() },
            }),
        };
        if let Some(cursor) = cursor {
            params["cursor"] = cursor.into();
        }
        Self::new("review.list", &params)
    }

    pub(crate) fn get(review: &ReviewId) -> Self {
        Self::new("review.get", &json!({ "review": review }))
    }

    pub(crate) fn watch(review: &ReviewId, cursor: Option<&str>) -> Self {
        let mut params = json!({ "review": review });
        if let Some(cursor) = cursor {
            params["cursor"] = cursor.into();
        }
        Self::new("review.watch", &params)
    }

    /// The first set for a document: it begins the review.
    pub(crate) fn create(document: &Document, set: &Set) -> Self {
        let version = set.version.as_deref();
        let mut params = Map::new();
        let subject = match document {
            Document::File { fonso, path } => {
                params.insert("agent".into(), fonso.as_str().into());
                json!({ "kind": "file", "path": path, "sha256": version })
            }
            // The computer finds the Fonso by the question. Without the question it might take another one's.
            Document::Attachment { question, artifact } => json!({
                "artifact": artifact, "ask": question.as_str(), "kind": "artifact", "sha256": version,
            }),
        };
        params.insert("notes".into(), notes(&set.notes));
        params.insert("sendId".into(), set.number.as_str().into());
        params.insert("subject".into(), subject);
        Self::new("review.create", &params.into())
    }

    /// A further set for a review.
    pub(crate) fn round(review: &ReviewId, set: &Set) -> Self {
        let mut params = Map::new();
        if !set.notes.is_empty() {
            params.insert("notes".into(), notes(&set.notes));
        }
        if !set.answers.is_empty() {
            let answers = (set.answers.iter())
                .map(|answer| json!({ "note": answer.note, "text": answer.text }))
                .collect();
            params.insert("replies".into(), Value::Array(answers));
        }
        params.insert("review".into(), review.as_str().into());
        params.insert("sendId".into(), set.number.as_str().into());
        if !set.marks.is_empty() {
            let marks = (set.marks.iter())
                .map(|mark| {
                    let state: Arc<str> = mark.state.clone().into();
                    json!({ "note": mark.note, "state": state })
                })
                .collect();
            params.insert("states".into(), Value::Array(marks));
        }
        if let Some(version) = set.version.as_deref().filter(|_| !set.notes.is_empty()) {
            params.insert("version".into(), version.into());
        }
        Self::new("review.round", &params.into())
    }
}

/// What goes with a question's answer. The service takes only notes there and drops everything else without a word.
pub(crate) fn review_round(set: &Set) -> String {
    json!({ "notes": notes(&set.notes) }).to_string()
}

fn notes(notes: &[WrittenNote]) -> Value {
    notes.iter().map(note).collect()
}

fn note(note: &WrittenNote) -> Value {
    let mut members = Map::new();
    if let Some(passage) = note.passage_to_send() {
        members.insert("anchor".into(), anchor(passage));
    }
    members.insert("clientNoteId".into(), note.id.as_str().into());
    let kind: Arc<str> = note.kind.clone().into();
    members.insert("kind".into(), (*kind).into());
    if let Some(wording) = &note.wording {
        members.insert("replacement".into(), (**wording).into());
    }
    if note.kind != Kind::Change || !note.text.trim().is_empty() {
        members.insert("text".into(), (*note.text).into());
    }
    members.into()
}

/// The computer looks at the lines and the quote. The places come back as they were sent, and nobody reads them.
fn anchor(passage: &Passage) -> Value {
    let mut members = Map::new();
    if let Some(made) = passage.made() {
        members.insert("end".into(), made.end.into());
        members.insert("endLine".into(), made.last_line.into());
        members.insert("start".into(), made.start.into());
        members.insert("startLine".into(), made.first_line.into());
    }
    members.insert("exact".into(), (**passage.exact()).into());
    members.insert("prefix".into(), passage.prefix().into());
    members.insert("suffix".into(), passage.suffix().into());
    members.into()
}

/// Reads an answer, bare or inside `{"result": ...}`.
pub(crate) fn read<T: DeserializeOwned>(body: &[u8]) -> Option<T> {
    let value: Value = serde_json::from_slice(body).ok()?;
    let value = match value {
        Value::Object(mut members) if members.contains_key("result") => members.remove("result")?,
        value => value,
    };
    // A derived reader would also take an array and fill the members by their position.
    if !value.is_object() {
        return None;
    }
    serde_json::from_value(value).ok()
}

/// The part of a set that a refusal is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Note(usize),
    Answer(usize),
    Mark(usize),
}

impl Refusal {
    fn details(&self) -> Value {
        (self.detail.as_deref())
            .and_then(|detail| serde_json::from_str(detail).ok())
            .unwrap_or(Value::Null)
    }

    pub(crate) fn is(&self, code: &str) -> bool {
        self.code == code
    }

    /// It says nothing about the set, and the same bytes can go again.
    ///
    /// After a try whose end isn't known, only a refusal about the content itself is believed. Any other one could come
    /// from somebody who doesn't know that the first try has arrived.
    pub(crate) fn passes(&self, is_in_doubt: bool) -> bool {
        let code = self.code.as_str();
        let is_away = matches!(
            code,
            "provider_unavailable" | "fed_target_unavailable" | "store_busy"
        );
        let is_away = is_away || self.is_frozen() || self.is_released();
        let is_about_the_content = matches!(
            code,
            "too_large"
                | "note_not_found"
                | "reason_required"
                | "invalid_state"
                | "invalid_subject"
                | "attachment_digest_mismatch"
                | "ambiguous_attachment_ask"
                | "invalid_request"
        );
        is_away || self.details()["class"] == "transient" || (is_in_doubt && !is_about_the_content)
    }

    /// Which part of the set it names. The places count in the order in which the set was sent.
    pub(crate) fn part(&self) -> Option<Part> {
        let details = self.details();
        let index = usize::try_from(details["index"].as_u64()?).ok()?;
        match details["part"].as_str()? {
            "notes" => Some(Part::Note(index)),
            "replies" => Some(Part::Answer(index)),
            "states" => Some(Part::Mark(index)),
            _ => None,
        }
    }

    /// What the person has to know of it.
    pub(crate) fn problem(&self) -> Problem {
        match self.code.as_str() {
            TOO_LONG_FOR_THE_WAY => Problem::TooLong {
                what: None,
                limit: None,
            },
            "too_large" => {
                let details = self.details();
                Problem::TooLong {
                    what: match details["field"].as_str() {
                        Some("text") => Some(TooLong::Words),
                        Some("replacement") => Some(TooLong::Wording),
                        Some("exact" | "anchor") => Some(TooLong::Quote),
                        _ => None,
                    },
                    limit: details["limit"].as_u64(),
                }
            }
            "note_not_found" => Problem::NoteGone,
            "review_not_found" => Problem::ReviewGone,
            "invalid_state" => Problem::MarkUnknown,
            "attachment_digest_mismatch" => Problem::AttachmentChanged,
            "invalid_subject" => Problem::NotText,
            "ambiguous_attachment_ask" => Problem::WhichQuestion,
            code => Problem::Refused(code.to_owned()),
        }
    }
}
