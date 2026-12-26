//! How a secret is written: sealed with the file's key, and bound to the place it stands in.

use std::fmt;

use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};
use zeroize::Zeroizing;

use crate::error::Error;

const KEY_LENGTH: usize = 32;
const NONCE_LENGTH: usize = 24;

/// The key that the secrets of one file are sealed with, in the open. It is wiped from memory when it's dropped.
///
/// It must never be written anywhere. Only its wrapped form is on the disk, which nobody but this phone can open.
pub struct OpenKey(Zeroizing<Vec<u8>>);

impl OpenKey {
    /// The key from what Android has unwrapped.
    pub fn from_unwrapped(bytes: Zeroizing<Vec<u8>>) -> Result<Self, Error> {
        if bytes.len() == KEY_LENGTH {
            Ok(Self(bytes))
        } else {
            Err(Error::WrongKey)
        }
    }

    pub(crate) fn random() -> Result<Self, Error> {
        let mut key = Zeroizing::new(vec![0; KEY_LENGTH]);
        fill_with_random(&mut key)?;
        Ok(Self(key))
    }

    /// The bytes, for Android to wrap. Whoever copies them has to wipe the copy.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// Seals a value for one place. Two seals of the same value look different.
    pub(crate) fn seal(&self, place: &Place<'_>, value: &[u8]) -> Result<Vec<u8>, Error> {
        let mut nonce = [0; NONCE_LENGTH];
        fill_with_random(&mut nonce)?;
        let sealed = self.cipher().encrypt(
            &XNonce::from(nonce),
            Payload {
                msg: value,
                aad: &place.bytes(),
            },
        );
        // The cipher refuses only a value of more than 256 GB.
        let sealed = sealed.map_err(|_| Error::System("the value is too long to seal".into()))?;
        Ok([&nonce[..], &sealed].concat())
    }

    /// Opens what was sealed for this place with this key, and nothing else.
    pub(crate) fn open(
        &self,
        place: &Place<'_>,
        sealed: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, Error> {
        let (nonce, sealed) =
            (sealed.split_first_chunk::<NONCE_LENGTH>()).ok_or(Error::SealBroken)?;
        self.cipher()
            .decrypt(
                &XNonce::from(*nonce),
                Payload {
                    msg: sealed,
                    aad: &place.bytes(),
                },
            )
            .map(Zeroizing::new)
            .map_err(|_| Error::SealBroken)
    }

    /// Made for each use. The cipher has a copy of the key in itself and wipes it at its end, so there's a copy only
    /// while it's needed.
    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new_from_slice(&self.0).expect("a key has 32 bytes")
    }
}

impl fmt::Debug for OpenKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OpenKey(..)")
    }
}

/// Where a sealed value stands. It is part of the seal, so that a value moved to another line or column isn't opened.
pub(crate) struct Place<'a> {
    pub table: &'a str,
    pub column: &'a str,
    pub row: &'a str,
}

impl Place<'_> {
    /// Each part with its length before it. Without that, `ab` and `c` would be the same place as `a` and `bc`.
    fn bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for part in [self.table, self.column, self.row] {
            bytes.extend_from_slice(&(part.len() as u64).to_be_bytes());
            bytes.extend_from_slice(part.as_bytes());
        }
        bytes
    }
}

pub(crate) fn fill_with_random(bytes: &mut [u8]) -> Result<(), Error> {
    getrandom::fill(bytes).map_err(|_| Error::System("the system has no random numbers".into()))
}
