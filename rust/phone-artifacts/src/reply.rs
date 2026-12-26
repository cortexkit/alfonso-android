//! What a computer says about the artifacts of a Fonso.

use std::sync::Arc;

use phone_merge::{FonsoId, Millis};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::{kind::is_a_web_page, list::Row};

/// An artifact in the list. Copies with the same bytes are one row, which has the members of the newest copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Artifact {
    pub id: Arc<str>,
    pub fonso: Option<FonsoId>,
    pub title: Option<Arc<str>>,
    /// It has no bytes and only names an address.
    pub is_link: bool,
    pub mime: Option<Arc<str>>,
    pub bytes: Option<u64>,
    pub created_at: Option<Millis>,
    pub url: Option<Arc<str>>,
    /// The list says this is a finished HTML file, rather than a link or a file still being written.
    pub opens_as_page: bool,
    /// The ids of all copies.
    pub copies: Vec<Arc<str>>,
}

impl Row for Artifact {
    fn id(&self) -> &str {
        &self.id
    }

    fn is_for(&self, id: &str) -> bool {
        *self.id == *id || self.copies.iter().any(|copy| **copy == *id)
    }
}

impl Row for phone_notes::ListedReview {
    fn id(&self) -> &str {
        self.id.as_str()
    }
}

/// Reads a member that may be missing, null, or of another kind than this version knows.
fn soft<'de, D: Deserializer<'de>, T: DeserializeOwned>(from: D) -> Result<Option<T>, D::Error> {
    let value = Value::deserialize(from)?;
    Ok(serde_json::from_value(value).ok())
}

/// The names of the artifact itself are written with underscores, and those that the list puts beside them aren't.
#[derive(Deserialize)]
struct Raw {
    artifact_id: Arc<str>,
    #[serde(default, deserialize_with = "soft", rename = "agentId")]
    agent_id: Option<String>,
    #[serde(default, deserialize_with = "soft")]
    title: Option<Arc<str>>,
    #[serde(default, deserialize_with = "soft")]
    kind: Option<Arc<str>>,
    #[serde(default, deserialize_with = "soft")]
    mime: Option<Arc<str>>,
    #[serde(default, deserialize_with = "soft")]
    byte_count: Option<u64>,
    #[serde(default, deserialize_with = "soft")]
    created_at: Option<Millis>,
    #[serde(default, deserialize_with = "soft")]
    url: Option<Arc<str>>,
    #[serde(default, deserialize_with = "soft")]
    sealed: Option<bool>,
    #[serde(default, deserialize_with = "soft")]
    copies: Option<Vec<Value>>,
}

/// Reads an answer to `artifact.list_for_user`: the rows that can be read, and what the next page is asked for with. `None` if it isn't
/// one. Where a row comes from (`origin`) decides nothing, because the computer leaves out by itself what it has made for its own use.
pub(crate) fn read_artifacts(body: &[u8]) -> Option<(Vec<Artifact>, Option<Arc<str>>)> {
    let mut answer: Value = serde_json::from_slice(body).ok()?;
    if let Some(result) = answer.get_mut("result") {
        answer = result.take();
    }
    let rows = answer.get("items")?.as_array()?;
    let next = answer.get("nextCursor").and_then(Value::as_str);
    Some((rows.iter().filter_map(row).collect(), next.map(Into::into)))
}

fn row(row: &Value) -> Option<Artifact> {
    let raw = Raw::deserialize(row).ok()?;
    let copies = raw.copies.unwrap_or_default();
    let copies = copies.iter().filter_map(|copy| copy["artifactId"].as_str());
    Some(Artifact {
        copies: copies.map(Into::into).collect(),
        id: raw.artifact_id,
        fonso: raw.agent_id.map(Into::into),
        title: raw.title,
        is_link: raw.kind.as_deref() == Some("link"),
        opens_as_page: raw.kind.as_deref() == Some("file")
            && raw.sealed == Some(true)
            && is_a_web_page(raw.mime.as_deref()),
        mime: raw.mime,
        bytes: raw.byte_count,
        created_at: raw.created_at,
        url: raw.url,
    })
}
