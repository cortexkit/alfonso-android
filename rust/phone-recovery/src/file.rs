//! A recovery file as bytes, and the two looks at one that a vault has sent.

use std::fmt;
use std::sync::Arc;

use cortexkit_recovery_file::{
    PASSKEY_FILE_MAX_BYTES, PASSKEY_FILE_TAG, PasskeyFile, recovery_key_id,
};

use crate::secrets::LockingValue;

/// The most bytes that a recovery file can have. One more says already that it isn't one, so nobody needs to read on.
pub const LARGEST_FILE: usize = PASSKEY_FILE_MAX_BYTES;

/// Whether this may be a recovery file at all, by its size and by how it begins. To be asked before the bytes of a chosen file are copied
/// for [`ChooseEnd::File`](crate::opening::ChooseEnd::File): the person may have chosen something private by mistake, and nobody wipes the
/// copy.
pub fn may_be_a_file(bytes: &[u8]) -> bool {
    bytes.len() <= LARGEST_FILE && bytes.starts_with(PASSKEY_FILE_TAG)
}

/// A recovery file. It's locked, so nobody can do anything with it without its passkey.
#[derive(Clone, PartialEq, Eq)]
pub struct LockedFile(Arc<Vec<u8>>);

impl LockedFile {
    pub(crate) fn new(bytes: Vec<u8>) -> Self {
        Self(Arc::new(bytes))
    }

    /// All of it, as it has to be written.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub(crate) fn read(&self) -> Option<PasskeyFile> {
        PasskeyFile::from_bytes(self.bytes().to_vec()).ok()
    }

    /// Whether this is the file for what was asked, as far as its open part says. `input` is the one that the passkey was
    /// asked with, if that's still known.
    pub(crate) fn is_for(&self, credential: &[u8], input: Option<&[u8; 32]>, key: &str) -> bool {
        self.read().is_some_and(|file| {
            file.credential_id() == credential
                && input.is_none_or(|input| file.prf_input() == input)
                && file.header_id() == key
        })
    }

    /// Opens it once and compares the id of the key in it. The key is wiped before this returns.
    pub(crate) fn opens(&self, value: &LockingValue, key: &str) -> bool {
        let opened = self.read().zip(value.output());
        opened
            .and_then(|(file, value)| file.open(&value).ok())
            .is_some_and(|its| recovery_key_id(&its) == key)
    }
}

/// Only its size.
impl fmt::Debug for LockedFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "LockedFile({} bytes)", self.0.len())
    }
}
