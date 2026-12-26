//! The calls, and what their answers say. This is the only place that knows the words of the computers.

use std::borrow::Cow;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use phone_wire::{PAGE_BUNDLE, PageTarget};
use phone_words::Target;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{json, value::RawValue};

use crate::events::{Call, Chat, PictureKey, Video};
use crate::kind::{Facts, Kind};
use crate::limits::{SMALL_BYTES, SMALL_SIDE};

const FONSOS: &str = "prefrontal";
const CHATS: &str = "occipital";

/// How an artifact is named: by its own id, or by the question it hangs on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Named {
    Id(Arc<str>),
    OfQuestion(Arc<str>, u64),
}

impl Named {
    fn params(&self) -> serde_json::Value {
        match self {
            Self::Id(id) => json!({ "artifactId": id }),
            Self::OfQuestion(question, index) => json!({ "requestID": question, "index": index }),
        }
    }
}

/// Asks which of these files are there.
pub(crate) fn file_status(paths: &[Arc<str>]) -> Call {
    Call {
        service: FONSOS,
        operation: "operator.file_status",
        params: json!({ "paths": paths }).to_string(),
    }
}

/// Reads a piece of a file. With `held`, the computer sends no bytes if the file has this checksum.
pub(crate) fn file_piece(path: &str, at: u64, length: u64, held: Option<&str>) -> Call {
    let mut params = json!({ "path": path, "offset": at, "maxBytes": length });
    if let Some(held) = held {
        params["ifUnchangedSha256"] = held.into();
    }
    Call {
        service: FONSOS,
        operation: "operator.file_read",
        params: params.to_string(),
    }
}

/// Reads a large piece of a file of which the first one is there. The answer is the bytes themselves, or a refusal if the
/// file doesn't have this checksum any more. Older computers don't know the call.
pub(crate) fn file_range(path: &str, at: u64, length: u64, sha256: &str) -> Call {
    let params = json!({ "path": path, "offset": at, "length": length, "sha256": sha256 });
    Call {
        service: FONSOS,
        operation: "operator.file_read_range",
        params: params.to_string(),
    }
}

/// Asks for the size and the checksum of an artifact.
pub(crate) fn stat(named: &Named) -> Call {
    Call {
        service: FONSOS,
        operation: "artifact.stat",
        params: named.params().to_string(),
    }
}

/// Reads a piece of an artifact. The answer is the bytes themselves.
pub(crate) fn artifact_piece(named: &Named, at: u64, length: u64) -> Call {
    let mut params = named.params();
    params["offset"] = at.into();
    params["length"] = length.into();
    Call {
        service: FONSOS,
        operation: "artifact.read_range",
        params: params.to_string(),
    }
}

/// Has a page of the web sealed.
pub(crate) fn page_bundle(page: &PageTarget<'_>) -> Call {
    Call {
        service: FONSOS,
        operation: PAGE_BUNDLE,
        params: page.params(),
    }
}

/// Asks where an artifact leads that is only a link. The other call doesn't say it.
pub(crate) fn link(id: &str) -> Call {
    Call {
        service: FONSOS,
        operation: "artifact.get",
        params: json!({ "artifact_id": id }).to_string(),
    }
}

/// Asks for the small picture.
pub(crate) fn small(chat: &Chat, key: &PictureKey) -> Call {
    let mut params = json!({ "session": chat.session, "harness": chat.harness, "size": "thumb" });
    match key {
        PictureKey::Checksum(sha256) => params["sha256"] = (**sha256).into(),
        PictureKey::Sent { artifact, message } => {
            params["artifact"] = (**artifact).into();
            params["messageId"] = (**message).into();
        }
    }
    Call {
        service: CHATS,
        operation: "session.media",
        params: params.to_string(),
    }
}

/// Reads a piece of a file with a checksum in a chat.
pub(crate) fn media_piece(chat: &Chat, sha256: &str, at: u64, length: u64) -> Call {
    let params = json!({
        "session": chat.session, "harness": chat.harness, "sha256": sha256,
        "size": "full", "offset": at, "length": length,
    });
    Call {
        service: CHATS,
        operation: "session.media",
        params: params.to_string(),
    }
}

/// Reads an object, out of its `{"result": …}` if it stands in one. A derived reader would also take a list and fill the
/// fields by their place, so a list is refused.
fn read<'a, T: Deserialize<'a>>(body: &'a [u8]) -> Option<T> {
    #[derive(Deserialize)]
    struct Envelope<'a> {
        #[serde(borrow)]
        result: Option<&'a RawValue>,
    }
    let whole: &RawValue = serde_json::from_slice(body).ok()?;
    let envelope = object::<Envelope<'_>>(whole);
    object(envelope.and_then(|one| one.result).unwrap_or(whole))
}

fn object<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Option<T> {
    let text = raw.get();
    text.starts_with('{')
        .then(|| serde_json::from_str(text).ok())?
}

/// A part of an answer that may be missing or broken without costing the rest.
fn part<T: DeserializeOwned>(raw: Option<&RawValue>) -> Option<T> {
    object(raw?)
}

/// What a computer says about one path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FileStatus {
    There(u64),
    /// It's missing, it's a folder, or the computer doesn't give it out.
    Not,
}

/// One status for each path, in the order asked.
pub(crate) fn read_file_status(body: &[u8], asked: usize) -> Option<Vec<FileStatus>> {
    #[derive(Deserialize)]
    struct Statuses<'a> {
        #[serde(borrow)]
        entries: Vec<&'a RawValue>,
    }
    #[derive(Deserialize)]
    struct Entry<'a> {
        #[serde(borrow)]
        status: Option<Cow<'a, str>>,
        size: Option<u64>,
    }
    let statuses: Statuses<'_> = read(body)?;
    if statuses.entries.len() != asked {
        // Nobody knows which one belongs to which path.
        return None;
    }
    let one = |raw: &RawValue| match object::<Entry<'_>>(raw) {
        Some(Entry {
            status: Some(status),
            size: Some(size),
        }) if status == "exists" => FileStatus::There(size),
        _ => FileStatus::Not,
    };
    Some(statuses.entries.into_iter().map(one).collect())
}

/// What a computer says about an artifact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stat {
    pub id: Option<Arc<str>>,
    pub size: u64,
    pub sealed: bool,
    /// `None` while it's still being written.
    pub sha256: Option<Arc<str>>,
    pub title: Option<Arc<str>>,
    pub mime: Option<Arc<str>>,
}

pub(crate) fn read_stat(body: &[u8]) -> Option<Stat> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Said {
        artifact_id: Option<Arc<str>>,
        size: u64,
        sealed: bool,
        sha256: Option<Arc<str>>,
        title: Option<Arc<str>>,
        mime: Option<Arc<str>>,
    }
    let said: Said = read(body)?;
    // The checksum of something that still grows would be wrong a moment later.
    let sha256 = said.sha256.filter(|_| said.sealed);
    if sha256.as_ref().is_some_and(|sha256| !is_checksum(sha256)) {
        return None;
    }
    Some(Stat {
        id: said.artifact_id,
        size: said.size,
        sealed: said.sealed,
        sha256,
        title: said.title,
        mime: said.mime,
    })
}

/// The address on the web of an artifact that is only a link. One that leads elsewhere opens nothing.
pub(crate) fn read_link(body: &[u8]) -> Option<Option<Arc<str>>> {
    #[derive(Deserialize)]
    struct Said {
        kind: String,
        url: Option<String>,
    }
    let said: Said = read(body)?;
    let url = said.url.filter(|_| said.kind == "link");
    Some(url.and_then(|url| match Target::of(&url) {
        Target::Web { address, .. } => Some(address),
        _ => None,
    }))
}

/// A piece of a file or of a file with a checksum in a chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Piece {
    Bytes {
        at: u64,
        bytes: Vec<u8>,
        /// The size of the whole.
        size: u64,
        /// The checksum of the whole, which each piece of a file names.
        sha256: Option<Arc<str>>,
        mime: Option<Arc<str>>,
    },
    /// The file still has the checksum that was asked about.
    Unchanged(Arc<str>),
}

pub(crate) fn read_file_piece(body: &[u8]) -> Option<Piece> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Said<'a> {
        #[serde(borrow)]
        bytes_b64: Option<Cow<'a, str>>,
        unchanged: Option<bool>,
        offset: Option<u64>,
        size: u64,
        sha256: Arc<str>,
    }
    let said: Said<'_> = read(body)?;
    if !is_checksum(&said.sha256) {
        return None;
    }
    if said.unchanged == Some(true) {
        return Some(Piece::Unchanged(said.sha256));
    }
    Some(Piece::Bytes {
        at: said.offset?,
        bytes: STANDARD.decode(&*said.bytes_b64?).ok()?,
        size: said.size,
        sha256: Some(said.sha256),
        mime: None,
    })
}

pub(crate) fn read_media_piece(body: &[u8]) -> Option<Piece> {
    #[derive(Deserialize)]
    struct Said<'a> {
        #[serde(borrow)]
        data: Cow<'a, str>,
        offset: u64,
        size: u64,
        mime: Option<Arc<str>>,
    }
    let said: Said<'_> = read(body)?;
    Some(Piece::Bytes {
        at: said.offset,
        bytes: STANDARD.decode(&*said.data).ok()?,
        size: said.size,
        sha256: None,
        mime: said.mime,
    })
}

/// What a computer has made of a picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Thumb {
    /// `None` for a video that this computer can't decode.
    pub bytes: Option<Vec<u8>>,
    pub size: (u32, u32),
    pub video: Option<Video>,
}

pub(crate) fn read_small(body: &[u8]) -> Option<Thumb> {
    #[derive(Deserialize)]
    struct Said<'a> {
        #[serde(borrow)]
        data: Option<Cow<'a, str>>,
        width: Option<u32>,
        height: Option<u32>,
        #[serde(borrow)]
        video: Option<&'a RawValue>,
    }
    let said: Said<'_> = read(body)?;
    let video: Option<Video> = part(said.video);
    let video = video.filter(|video| video.width > 0 && video.height > 0);
    let Some(data) = said.data else {
        let size = video.as_ref().map(|video| (video.width, video.height))?;
        return Some(Thumb {
            bytes: None,
            size,
            video,
        });
    };
    let size @ (width, height) = (said.width?, said.height?);
    if width.min(height) == 0 || width.max(height) > SMALL_SIDE || data.len() > SMALL_BYTES / 3 * 4
    {
        return None;
    }
    let bytes = STANDARD.decode(&*data).ok()?;
    // A checksum doesn't come with it, so this is all that can be looked at.
    let is_one = matches!(
        Facts::of(&bytes).kind("", None, false),
        Kind::Picture { width, height, .. } if (width, height) == size
    );
    is_one.then_some(Thumb {
        bytes: Some(bytes),
        size,
        video,
    })
}

/// Whether this is a SHA-256 as the computers write it.
pub(crate) fn is_checksum(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// What a refusal says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// It isn't there.
    Gone,
    /// No artifact with this id is known at this computer.
    UnknownArtifact,
    /// The artifact is only a link.
    OnlyALink,
    /// The computer doesn't give it out, or it was changed just when it was read. There's one code for both.
    Denied,
    /// It's another one than before: it has another checksum, or it's shorter than the place that was asked for.
    Changed,
    TooLarge,
    /// The computer can't make a small picture of it.
    NoSmallOne,
    /// This phone doesn't get it, or an older version doesn't know the question.
    NotOffered,
    /// The question wasn't answered at all. It will be in a moment.
    NotNow,
    Other,
}

pub(crate) fn refusal(code: &str) -> Refusal {
    match code {
        "file_missing" | "not_a_regular_file" | "path_not_absolute" | "unknown_media" => {
            Refusal::Gone
        }
        "artifact_unknown" => Refusal::UnknownArtifact,
        "artifact_not_byte_backed" => Refusal::OnlyALink,
        "path_denied" => Refusal::Denied,
        "file_changed" | "range_invalid" => Refusal::Changed,
        "file_too_large" => Refusal::TooLarge,
        "media_not_image" | "media_too_large_to_thumb" | "unsupported" => Refusal::NoSmallOne,
        "caller_not_phone"
        | "artifact_foreign_project"
        | "artifact_identity_required"
        | "unknown_method"
        | "fed_not_exposed"
        | "fed_unknown_module"
        | "fed_bad_call"
        | "fed_mutability_stale" => Refusal::NotOffered,
        "provider_unavailable" | "store_busy" => Refusal::NotNow,
        // The computer itself says the others of this kind: a service that starts, a clock that has run out.
        code if code.starts_with("fed_") => Refusal::NotNow,
        _ => Refusal::Other,
    }
}
