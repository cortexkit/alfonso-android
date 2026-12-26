//! `page.bundle`: a page of the web that a Fonso has written, sealed by its computer.
//!
//! The computer reads the page and the files beside it, and makes an artifact of each. One more artifact is their list,
//! the **manifest**. The answer of the call names it, and the phone reads all of them with `artifact.read_range`. An
//! unchanged page gives the same manifest again.
//!
//! What is read here is the shape alone. How much a phone takes and which paths it accepts belongs to `phone-documents`.

use serde::de::DeserializeOwned;
use serde_json::json;
use serde_json::value::RawValue;

use crate::answer::{Fields, Unexpected, body, plain};

/// Seals a page. Asked twice for an unchanged page, it gives the same.
pub const PAGE_BUNDLE: &str = "page.bundle";

/// Which page [`PAGE_BUNDLE`] seals. No form takes a member more: the computer refuses one that names the caller, too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageTarget<'a> {
    /// A file, read with the rights of a Fonso's session.
    File {
        /// The program that runs the session.
        harness: &'a str,
        /// The session.
        session: &'a str,
        /// The file, as the Fonso has written it.
        path: &'a str,
    },
    /// Something that hangs on a question and has no id of its own.
    Attachment {
        /// The question.
        ask: &'a str,
        /// Its place among everything that hangs there.
        index: u64,
    },
    /// An artifact that hangs on a question.
    AttachedArtifact {
        /// The question.
        ask: &'a str,
        /// The artifact.
        artifact: &'a str,
    },
    /// Any other artifact. The computer answers this form only to the person's own apps.
    Artifact(&'a str),
}

impl PageTarget<'_> {
    /// The parameters of [`PAGE_BUNDLE`].
    pub fn params(&self) -> String {
        let params = match self {
            Self::File {
                harness,
                session,
                path,
            } => json!({ "harness": harness, "session": session, "path": path }),
            // The place is a text, too.
            Self::Attachment { ask, index } => json!({ "ask": ask, "artifact": index.to_string() }),
            Self::AttachedArtifact { ask, artifact } => json!({ "ask": ask, "artifact": artifact }),
            Self::Artifact(artifact) => json!({ "artifact": artifact }),
        };
        params.to_string()
    }
}

/// The answer of [`PAGE_BUNDLE`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageBundleReply {
    /// The page is sealed.
    Made(PageBundle),
    /// A refusal that came as a body. Mostly it comes as the refusal of the call, with the same codes.
    Refused(PageRefusal),
}

/// A sealed page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageBundle {
    /// The artifact with the manifest.
    pub bundle: String,
    /// The path of the page itself in the manifest.
    pub entry: String,
    /// So many files are in it.
    pub files: u64,
    /// So many bytes they have in all.
    pub bytes: u64,
    /// What isn't in it. The manifest says it, too.
    pub omitted: Vec<PageOmission>,
    /// The computer had sealed this same page before.
    pub reused: bool,
}

/// A file that a page names and that isn't in its bundle. Its path is only for the person: it can be an address on the web
/// or lead out of the page's folder, and that's often why it was left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageOmission {
    /// What the page has named.
    pub path: String,
    /// Why it was left out.
    pub reason: OmissionReason,
}

open_words! {
    /// Why a file isn't in a bundle.
    OmissionReason {
        /// The Fonso may not read it.
        Denied => "denied",
        /// It isn't there.
        Missing => "missing",
        /// It doesn't hang on the question.
        NotInAttachment => "not_in_attachment",
        /// It's no file in the page's folder.
        NotRelative => "not_relative",
        /// It's too large.
        OverFileLimit => "over_file_limit",
        /// The page was already too large.
        OverTotalLimit => "over_total_limit",
        /// The page already had too many files.
        OverCountLimit => "over_count_limit",
        /// It's named by a file that is itself named by another.
        DepthLimit => "depth_limit",
        /// Reading it took too long.
        Deadline => "deadline",
        /// It's on the web. The page itself can load it if it may use the network.
        Remote => "remote",
        /// The file from which the page was made can't be found any more, so nothing beside it was read.
        SourceMissing => "source_missing",
        /// That file has changed since.
        SourceChanged => "source_changed",
        /// Nobody can read the files of the page's Fonso just now.
        SourceUnavailable => "source_unavailable",
    }
}

open_words! {
    /// The code with which a computer refuses to seal a page.
    PageRefusal {
        /// The computer doesn't know the session.
        SessionUnknown => "session_unknown",
        /// Nothing at the computer can read the pages of this Fonso.
        NoPageProvider => "no_page_provider",
        /// The Fonso can't read the page: it's missing, or not allowed.
        EntryUnreadable => "entry_unreadable",
        /// The page itself is too large.
        EntryTooLarge => "entry_too_large",
        /// It's no page of the web.
        EntryNotHtml => "entry_not_html",
        /// The Fonso isn't connected, so nobody can read its files.
        SessionNotBound => "session_not_bound",
        /// The session runs in more than one place.
        SessionRouteAmbiguous => "session_route_ambiguous",
        /// The computer is just preparing several others.
        Busy => "busy",
        /// A file has changed or couldn't be read while the page was being prepared.
        CollectMismatch => "collect_mismatch",
        /// The computer couldn't keep a copy to read from.
        SnapshotUnavailable => "snapshot_unavailable",
        /// The computer doesn't understand the question.
        InvalidRequest => "invalid_request",
        /// Whoever reads the Fonso's files has refused the computer itself.
        PageCallerRefused => "page_caller_refused",
        /// The computer doesn't see that this phone is paired with it.
        OperatorCarrierRequired => "operator_carrier_required",
        /// The same for an artifact.
        OperatorRequired => "operator_required",
        /// The same, from an older computer.
        NonOperator => "non_operator",
        /// There's no such question.
        AskNotFound => "ask_not_found",
        /// There's no such artifact.
        ArtifactNotFound => "artifact_not_found",
        /// It's only a link.
        ArtifactNotByteBacked => "artifact_not_byte_backed",
        /// The same, from an older computer.
        EntryNotByteBacked => "entry_not_byte_backed",
        /// It doesn't hang on this question.
        ArtifactNotOnAsk => "artifact_not_on_ask",
        /// The same, from an older computer.
        ForeignArtifact => "foreign_artifact",
        /// Nothing hangs at this place of the question, from an older computer.
        IndexOutOfRange => "index_out_of_range",
    }
}

/// The list of everything that a page may have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageManifest {
    /// The path of the page itself.
    pub entry: String,
    /// All files in the order of the manifest, each with its path. No path stands twice.
    pub files: Vec<(String, ManifestFile)>,
    /// What isn't in it.
    pub omitted: Vec<PageOmission>,
    /// Whether the Fonso may use the network.
    pub network: PageNetwork,
    /// The Fonso.
    pub agent: String,
    /// The program that runs its session.
    pub harness: String,
    /// The session that has read the page.
    pub session: String,
    /// When it was sealed, by the computer's clock in Unix milliseconds.
    pub created_at: i64,
}

/// A file of a [`PageManifest`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestFile {
    /// The artifact with its bytes.
    pub artifact: String,
    /// The SHA-256 of its bytes: 64 hex digits in small letters.
    pub sha256: String,
    /// So many bytes it has.
    pub size: u64,
    /// Its type. It can stand in a header as it is: it has no sign in it that ends a line.
    pub mime: String,
}

open_words! {
    /// Whether a Fonso may use the network.
    PageNetwork {
        /// It may.
        Yes => "yes",
        /// It may not.
        No => "no",
        /// The computer doesn't know.
        Unknown => "unknown",
    }
}

/// Reads the answer of [`PAGE_BUNDLE`].
///
/// Half an answer is none. A page that is named by a broken answer could be another one than the person has opened.
pub fn read_page_bundle(bytes: &[u8]) -> Result<PageBundleReply, Unexpected> {
    let fields = members(body(bytes)?)?;
    if let Some(code) = fields.one("code").and_then(|code| plain(code).ok()) {
        return Ok(PageBundleReply::Refused(code));
    }
    Ok(PageBundleReply::Made(PageBundle {
        bundle: checked(&fields, "bundle", is_artifact)?,
        entry: needed(&fields, "entry")?,
        files: needed(&fields, "files")?,
        bytes: needed(&fields, "bytes")?,
        omitted: omitted(&fields)?,
        reused: needed(&fields, "reused")?,
    }))
}

/// Reads a manifest, which is an artifact and no answer of a call.
///
/// It's read as a whole or not at all: unknown members are ignored, but one that is missing, that stands twice, or that
/// holds something else than it should makes all of it unreadable. A phone that read the rest would show a page that
/// nobody has sealed.
pub fn read_page_manifest(bytes: &[u8]) -> Result<PageManifest, Unexpected> {
    let fields = members(serde_json::from_slice(bytes)?)?;
    let session = members(member(&fields, "session")?)?;
    let mut files: Vec<(String, ManifestFile)> = Vec::new();
    for (path, raw) in members(member(&fields, "files")?)?.all() {
        // Compared byte for byte. Two spellings of the same letter are two files.
        if files.iter().any(|(other, _)| other == path) {
            return Err(Unexpected::new("a file stands twice in it"));
        }
        files.push((path.to_owned(), file(raw)?));
    }
    Ok(PageManifest {
        entry: needed(&fields, "entry")?,
        files,
        omitted: omitted(&fields)?,
        network: needed(&fields, "network")?,
        agent: needed(&fields, "agent")?,
        harness: needed(&session, "harness")?,
        session: needed(&session, "session")?,
        created_at: needed(&fields, "created_at_ms")?,
    })
}

fn file(raw: &RawValue) -> Result<ManifestFile, Unexpected> {
    let fields = members(raw)?;
    Ok(ManifestFile {
        artifact: checked(&fields, "artifact", is_artifact)?,
        sha256: checked(&fields, "sha256", is_checksum)?,
        size: needed(&fields, "size")?,
        mime: checked(&fields, "mime", is_type)?,
    })
}

fn omitted(fields: &Fields<'_>) -> Result<Vec<PageOmission>, Unexpected> {
    let list: Vec<&RawValue> = serde_json::from_str(member(fields, "omitted")?.get())?;
    let one = |raw| {
        let fields = members(raw)?;
        Ok(PageOmission {
            path: needed(&fields, "path")?,
            reason: needed(&fields, "reason")?,
        })
    };
    list.into_iter().map(one).collect()
}

fn members(raw: &RawValue) -> Result<Fields<'_>, Unexpected> {
    Ok(serde_json::from_str(raw.get())?)
}

fn member<'a>(fields: &Fields<'a>, name: &str) -> Result<&'a RawValue, Unexpected> {
    let found = fields.one(name);
    found.ok_or_else(|| Unexpected::new(format!("there is no {name}, or more than one")))
}

fn needed<T: DeserializeOwned>(fields: &Fields<'_>, name: &str) -> Result<T, Unexpected> {
    let read = plain(member(fields, name)?);
    read.map_err(|reason| Unexpected::new(format!("{name}: {reason}")))
}

fn checked(
    fields: &Fields<'_>,
    name: &str,
    is_right: fn(&str) -> bool,
) -> Result<String, Unexpected> {
    let text: String = needed(fields, name)?;
    is_right(&text)
        .then_some(text)
        .ok_or_else(|| Unexpected::new(format!("{name} isn't written as it should be")))
}

/// An id goes back to the computer as an address, so it's one plain word.
fn is_artifact(id: &str) -> bool {
    (1..=256).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_graphic())
}

fn is_checksum(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// A type becomes a header of an answer. A line that ends in it would begin another header.
fn is_type(mime: &str) -> bool {
    (1..=255).contains(&mime.len()) && mime.bytes().all(|b| (b' '..=b'~').contains(&b))
}
