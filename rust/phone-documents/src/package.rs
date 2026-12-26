//! Whether a file is an app package, whatever it's called.
//!
//! An app package is an ordinary archive (ZIP) with one entry that no other archive has: `AndroidManifest.xml` at its top.
//! That name stands in the list at the end of the file and once more in front of the entry itself. Where the entry stands
//! is up to whoever has packed it, so the beginning of the file says nothing. All of it is looked through while it comes.

use memchr::memmem;

use crate::limits::ENTRY_NAME;

/// In front of an entry, and its length before the name.
const ENTRY: (&[u8; 4], usize, usize) = (b"PK\x03\x04", 30, 26);
/// A line of the list at the end.
const LISTED: (&[u8; 4], usize, usize) = (b"PK\x01\x02", 46, 28);
/// The last thing in an archive. Without it, nothing can be unpacked.
const END: &[u8; 4] = b"PK\x05\x06";

/// The longest header with its name.
const HEADER: usize = 46 + ENTRY_NAME;

/// Looks through a file that comes in pieces.
#[derive(Clone, Debug, Default)]
pub(crate) struct Packed {
    /// The end of what has come, as far as a header can begin in it.
    rest: Vec<u8>,
    /// It has the end of an archive.
    pub has_end: bool,
    /// It installs something.
    pub is_package: bool,
}

impl Packed {
    /// The next bytes of the file.
    pub fn take(&mut self, bytes: &[u8]) {
        if self.is_package || bytes.is_empty() {
            return;
        }
        let border = bytes.len().min(HEADER);
        let mut joined = std::mem::take(&mut self.rest);
        joined.extend_from_slice(&bytes[..border]);
        if border == bytes.len() {
            let from = self.look(&joined);
            joined.drain(..from);
            self.rest = joined;
        } else {
            // A header that began in the last piece is whole in this one.
            self.look(&joined);
            let from = self.look(bytes);
            self.rest = bytes[from..].to_vec();
        }
    }

    /// Looks at each header in these bytes. The result is from where on they are needed once more.
    fn look(&mut self, bytes: &[u8]) -> usize {
        self.has_end |= memmem::find(bytes, END).is_some();
        // The beginning of a mark can stand at the end.
        let mut needed = bytes.len().saturating_sub(3);
        for (mark, before_the_name, length) in [ENTRY, LISTED] {
            for at in memmem::find_iter(bytes, mark) {
                let header = &bytes[at..];
                let name = header.get(length..length + 2).map(|two| {
                    let long = usize::from(u16::from_le_bytes([two[0], two[1]]));
                    (long, header.get(before_the_name..before_the_name + long))
                });
                match name {
                    // Nobody packs such a name by accident.
                    Some((long, _)) if long > ENTRY_NAME => self.is_package = true,
                    Some((_, Some(name))) => self.is_package |= installs(name),
                    _ => needed = needed.min(at),
                }
            }
        }
        needed
    }
}

/// Whether only something that is meant to be installed has an entry of this name. Several apps unpack an archive of
/// packages and install them all.
fn installs(name: &[u8]) -> bool {
    if matches!(
        name,
        b"AndroidManifest.xml" | b"base/manifest/AndroidManifest.xml"
    ) {
        return true;
    }
    let name = name.to_ascii_lowercase();
    PACKAGES.iter().any(|end| {
        name.strip_suffix(end.as_bytes())
            .is_some_and(|before| before.ends_with(b"."))
    })
}

/// The endings of what a phone installs.
pub(crate) const PACKAGES: [&str; 6] = ["apk", "apks", "apkm", "xapk", "aab", "apex"];
