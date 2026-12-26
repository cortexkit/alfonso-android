//! Which file of a page a request means.
//!
//! There's one rule for a path. The manifest's own paths have to pass it, and so has each request, so the two can never
//! disagree about what a path means. Whatever isn't sure is refused. A path is decoded once and never again, `~` is a
//! letter like any other, and neither capital letters nor the spellings of one letter are made the same: a request that
//! reaches a file has exactly the bytes that the manifest has.
//!
//! The process that draws the page has none of this code and follows the same rule in Kotlin. `fixtures/page-paths.json`
//! has the cases that both have to pass.

use std::sync::Arc;

/// A file that a page may have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageFile {
    /// Its number. No other file ever has it as long as the app runs, also not one of the same page in a newer bundle.
    pub number: u64,
    /// Its path in the manifest, as it is and not encoded.
    pub path: Arc<str>,
    /// Its type. It can stand in a header as it is.
    pub mime: Arc<str>,
    /// Its bytes.
    pub size: u64,
    /// It's on the phone. If not, [`Event::NeedsFile`](crate::Event::NeedsFile) waits for it.
    pub is_there: bool,
}

/// Everything that a page may have. There's nothing else for it: a request that means none of these gets nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageFiles(Arc<[PageFile]>);

impl PageFiles {
    /// These files. Their paths have to be right, or no request ever finds them.
    pub fn new(files: impl Into<Arc<[PageFile]>>) -> Self {
        Self(files.into())
    }

    /// All of them, in the order of the manifest.
    pub fn all(&self) -> &[PageFile] {
        &self.0
    }

    /// The number of the file that a request means, or `None` if it means none.
    ///
    /// `request` is the path of the address as it was asked for, still encoded, with its slash in front. What follows a `?`
    /// or a `#` never chooses a file. The host isn't looked at here: a request to another one isn't for these files.
    ///
    /// ```
    /// use phone_documents::{PageFile, PageFiles};
    ///
    /// let file = |number, path: &str| PageFile {
    ///     number, path: path.into(), mime: "text/html".into(), size: 1, is_there: true,
    /// };
    /// let files = PageFiles::new([file(7, "index.html"), file(8, "img/my logo.png")]);
    /// assert_eq!(files.number_of("/img/my%20logo.png?v=2"), Some(8));
    /// assert_eq!(files.number_of("/img/../index.html"), None);
    /// ```
    pub fn number_of(&self, request: &str) -> Option<u64> {
        let path = path_of(request)?;
        let file = self.0.iter().find(|file| *file.path == *path)?;
        Some(file.number)
    }
}

/// The path that a request means. `None` if it's refused.
fn path_of(request: &str) -> Option<String> {
    let path = request.split(['?', '#']).next()?.strip_prefix('/')?;
    let parts: Option<Vec<_>> = path
        .split('/')
        .map(|part| decoded(part).filter(|part| is_good_part(part)))
        .collect();
    Some(parts?.join("/"))
}

/// Whether a path of a manifest is one that a request can mean. It's a plain path: a percent sign in it is one.
pub(crate) fn is_good(path: &str) -> bool {
    path.split('/').all(is_good_part)
}

/// The path of an address that means this file.
pub(crate) fn address(path: &str) -> String {
    let mut address = String::with_capacity(path.len() + 1);
    address.push('/');
    for byte in path.bytes() {
        match byte {
            b'/' | b'-' | b'.' | b'_' | b'~' => address.push(byte.into()),
            _ if byte.is_ascii_alphanumeric() => address.push(byte.into()),
            _ => address.push_str(&format!("%{byte:02X}")),
        }
    }
    address
}

fn is_good_part(part: &str) -> bool {
    // `..` walks out of the folder, and what else begins with a dot is hidden, or a walk in disguise.
    let is_named = !part.is_empty() && !part.starts_with('.');
    // One part would be two with a slash in it. To Windows, the other one is a separator, too, and two of them name another
    // computer.
    let is_one = !part.contains(|c: char| matches!(c, '/' | '\\') || c.is_control());
    // `C:` names a drive, and what follows would begin there.
    let mut bytes = part.bytes();
    let has_a_drive =
        bytes.next().is_some_and(|b| b.is_ascii_alphabetic()) && bytes.next() == Some(b':');
    is_named && is_one && !has_a_drive
}

/// The text with `%20` and its like as what they stand for, once. `None` if a percent sign begins nothing, or if the bytes
/// are no text.
fn decoded(part: &str) -> Option<String> {
    let mut decoded = Vec::with_capacity(part.len());
    let mut bytes = part.bytes();
    while let Some(byte) = bytes.next() {
        if byte != b'%' {
            decoded.push(byte);
            continue;
        }
        let mut digit = || char::from(bytes.next()?).to_digit(16);
        let (high, low) = (digit()?, digit()?);
        decoded.push((high * 16 + low) as u8);
    }
    String::from_utf8(decoded).ok()
}
