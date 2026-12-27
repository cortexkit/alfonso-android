//! What stands in the store, so that an app that was ended can go on without a second signature.
//!
//! **Nothing in it is a secret that opens anything.** It has the request as it goes to the vault, in which the passkey's
//! value is locked for the vault, and later the file, which is locked with the passkey. The value itself, the recovery key
//! and the words have no place in these types.

use std::fmt;

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use phone_approval::Millis;
use serde::{Deserialize, Serialize};

use crate::file::LockedFile;

/// The line of one request in the store. There's one for each computer and request, and a new one takes the place of the last.
#[derive(Clone, PartialEq, Eq)]
pub struct Kept {
    /// The computer that has asked, by its public key.
    pub computer: String,
    /// The vault's id of the request.
    pub request: String,
    /// Everything else, as JSON. It holds a signature, so it has to be sealed like every line with one.
    pub content: String,
}

/// A line as the store has it at the start of the app. **Without a line there's none of these,** and then nothing was signed for the
/// request.
#[derive(Clone, PartialEq, Eq)]
pub struct Found {
    /// The computer that has asked, by its public key.
    pub computer: String,
    /// The vault's id of the request.
    pub request: String,
    /// What was kept, or `None` when the store can't open the seal any more. Such a line has to be handed in, too: it says that a
    /// signature was given for this request.
    pub content: Option<String>,
}

impl From<Kept> for Found {
    fn from(kept: Kept) -> Self {
        Self {
            computer: kept.computer,
            request: kept.request,
            content: Some(kept.content),
        }
    }
}

/// Without the content.
impl fmt::Debug for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Found")
            .field("computer", &self.computer)
            .field("request", &self.request)
            .field("bytes", &self.content.as_ref().map(String::len))
            .finish()
    }
}

/// Without the content, which holds a signature.
impl fmt::Debug for Kept {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Kept")
            .field("computer", &self.computer)
            .field("request", &self.request)
            .field("bytes", &self.content.len())
            .finish()
    }
}

/// What stands in the line.
#[derive(Serialize, Deserialize)]
pub(crate) struct Content {
    /// The card's id.
    pub card: String,
    /// The id of the recovery key.
    pub key: String,
    /// When the statement runs out, by the clock of the vault's computer.
    pub expires: Millis,
    /// When this was written, by the same clock, as far as it was known.
    pub written: Millis,
    /// The same moment on the phone's clock for ages. A file that waits is as old as this says, because the date can be set.
    pub aged: Millis,
    /// The parameters of the call, as long as the file isn't there.
    pub params: Option<String>,
    /// The file, as long as nobody has saved it. With neither of the two, the request is over.
    pub file: Option<KeptFile>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct KeptFile {
    bytes_b64url: String,
    pub name: String,
    /// This phone has opened it.
    pub was_opened: bool,
    /// The passkey that opens it, as base64url.
    credential_b64url: String,
}

impl KeptFile {
    pub fn new(file: &LockedFile, name: &str, credential: &[u8], was_opened: bool) -> Self {
        Self {
            bytes_b64url: URL_SAFE_NO_PAD.encode(file.bytes()),
            name: name.to_owned(),
            was_opened,
            credential_b64url: URL_SAFE_NO_PAD.encode(credential),
        }
    }

    pub fn file(&self) -> Option<(LockedFile, Vec<u8>)> {
        let bytes = URL_SAFE_NO_PAD.decode(&self.bytes_b64url).ok()?;
        let credential = URL_SAFE_NO_PAD.decode(&self.credential_b64url).ok()?;
        Some((LockedFile::new(bytes), credential))
    }
}

impl Content {
    pub fn write(&self) -> String {
        // It has only texts and numbers, so it can always be written.
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn read(content: &str) -> Option<Self> {
        serde_json::from_str(content).ok()
    }
}
