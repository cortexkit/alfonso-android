//! What the phone accepts of a sealed page.
//!
//! The computer has limits of its own. The phone doesn't rely on them, because the manifest decides what is loaded and
//! what a page can reach. One that breaks a single rule is refused as a whole: a page without the one bad file would be a
//! page that nobody has made.

use std::sync::Arc;

use phone_wire::{ManifestFile, OmissionReason, PageNetwork, PageOmission, read_page_manifest};

use crate::limits::{PAGE_BYTES, PAGE_FILE, PAGE_FILES};
use crate::paths;

/// Which rule a manifest breaks. The person reads the same words for all of them. A log may say which one it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManifestFault {
    /// It isn't written as a manifest is, or something in it is.
    Unreadable,
    /// The manifest itself is too large.
    TooLarge,
    /// It names too many files.
    TooManyFiles,
    /// One of its files is too large.
    FileTooLarge,
    /// All its files together are too large.
    TooLargeInAll,
    /// One of its paths leads out of the page, or could to some reader.
    BadPath,
    /// The page itself isn't among its files.
    EntryNotListed,
    /// It's the manifest of another page than the one that the computer has announced.
    AnotherPage,
}

/// A manifest that keeps every rule.
#[derive(Debug)]
pub(crate) struct Accepted {
    pub entry: Arc<str>,
    pub files: Vec<(Arc<str>, ManifestFile)>,
    pub may_use_the_network: bool,
    /// What the person has to hear of.
    pub left_out: Arc<[PageOmission]>,
}

/// Looks at a manifest. `entry` is the page that the computer has announced.
pub(crate) fn accept(bytes: &[u8], entry: &str) -> Result<Accepted, ManifestFault> {
    let manifest = read_page_manifest(bytes).map_err(|_| ManifestFault::Unreadable)?;
    if manifest.files.len() > PAGE_FILES {
        return Err(ManifestFault::TooManyFiles);
    }
    let mut all: u64 = 0;
    for (path, file) in &manifest.files {
        if !paths::is_good(path) {
            return Err(ManifestFault::BadPath);
        }
        if file.size > PAGE_FILE {
            return Err(ManifestFault::FileTooLarge);
        }
        all += file.size;
        if all > PAGE_BYTES {
            return Err(ManifestFault::TooLargeInAll);
        }
    }
    if !manifest
        .files
        .iter()
        .any(|(path, _)| *path == manifest.entry)
    {
        return Err(ManifestFault::EntryNotListed);
    }
    if manifest.entry != entry {
        return Err(ManifestFault::AnotherPage);
    }
    // When nobody knows, the page may. Any other word than these two is no yes.
    let may_use_the_network = matches!(manifest.network, PageNetwork::Yes | PageNetwork::Unknown);
    // A page with the network loads by itself what is on the web, so it isn't missing there.
    let is_missing =
        |one: &PageOmission| !(may_use_the_network && one.reason == OmissionReason::Remote);
    Ok(Accepted {
        entry: manifest.entry.into(),
        files: (manifest.files.into_iter())
            .map(|(path, file)| (path.into(), file))
            .collect(),
        may_use_the_network,
        left_out: manifest.omitted.into_iter().filter(is_missing).collect(),
    })
}
