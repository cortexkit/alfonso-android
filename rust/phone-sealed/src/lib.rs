//! Seals a typed value once, for the card that asked for it.

use std::{
    convert::Infallible,
    fmt,
    sync::{Arc, Mutex, PoisonError},
};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use hpke::{
    Deserializable, Kem, OpModeS, Serializable, aead::ChaCha20Poly1305, kdf::HkdfSha256,
    kem::X25519HkdfSha256, rand_core, setup_sender_with_rng,
};
use zeroize::{Zeroize, Zeroizing};

pub use phone_approval::{Sealed, ToSeal};

type Suite = X25519HkdfSha256;

/// A typed value in UTF-8 bytes. No length or content can be read from it.
pub struct Typed(Zeroizing<Vec<u8>>);

impl Typed {
    /// Takes ownership of bytes that will be overwritten on drop.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// Copies the value and overwrites the caller's buffer.
    pub fn take(bytes: &mut [u8]) -> Self {
        let value = Self::new(bytes.to_vec());
        bytes.zeroize();
        value
    }
}

/// Carries a submission through a queue that may copy its events. All copies share one take.
#[derive(Clone)]
pub struct Submission(Arc<Mutex<Option<Pending>>>);

type Pending = (Typed, Zeroizing<[u8; 32]>);

impl Submission {
    /// Takes the value and 32 fresh random bytes from the caller.
    pub fn new(value: Typed, random: [u8; 32]) -> Self {
        Self(Arc::new(Mutex::new(Some((value, Zeroizing::new(random))))))
    }

    fn consume(&self) -> Option<Pending> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }

    /// Overwrites a value that was queued for a page that no longer exists.
    pub fn discard(self) {
        self.consume();
    }

    /// Seals a submission once, even if the caller queued copies of it.
    pub fn seal(&self, what: &ToSeal) -> Option<Sealed> {
        let (typed, random) = self.consume()?;
        seal(what, typed, random)
    }
}

impl fmt::Debug for Submission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Submission(..)")
    }
}

impl PartialEq for Submission {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Submission {}

/// Encrypts UTF-8 bytes for the public key and context of this request.
pub fn seal(what: &ToSeal, mut value: Typed, random: Zeroizing<[u8; 32]>) -> Option<Sealed> {
    if value.0.is_empty()
        || value.0.len() > what.max_bytes
        || std::str::from_utf8(&value.0).is_err()
    {
        return None;
    }
    // HPKE's labeled expansion has a two-byte length limit.
    if what.info.len() >= (1 << 16) - 5 {
        return None;
    }
    let key = <Suite as Kem>::PublicKey::from_bytes(&what.public_key).ok()?;
    let mut random = Once {
        bytes: Some(random),
        valid: true,
    };
    let (enc, mut sender) = setup_sender_with_rng::<ChaCha20Poly1305, HkdfSha256, Suite>(
        &OpModeS::Base,
        &key,
        &what.info,
        &mut random,
    )
    .ok()?;
    if !random.valid || random.bytes.is_some() {
        return None;
    }
    let tag = sender
        .seal_inout_detached(value.0.as_mut_slice().into(), b"")
        .ok()?;
    let tag = tag.to_bytes();
    // Only ciphertext is copied. The buffer that held the typed value is still overwritten on drop.
    let mut ciphertext = Vec::with_capacity(value.0.len() + tag.len());
    ciphertext.extend_from_slice(&value.0);
    ciphertext.extend_from_slice(&tag);
    Some(Sealed {
        enc: URL_SAFE_NO_PAD.encode(enc.to_bytes()),
        ciphertext: URL_SAFE_NO_PAD.encode(ciphertext),
    })
}

struct Once {
    bytes: Option<Zeroizing<[u8; 32]>>,
    valid: bool,
}

impl rand_core::TryRng for Once {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        self.valid = false;
        Ok(0)
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        self.valid = false;
        Ok(0)
    }

    fn try_fill_bytes(&mut self, to: &mut [u8]) -> Result<(), Infallible> {
        if let Some(bytes) = self.bytes.take().filter(|bytes| bytes.len() == to.len()) {
            to.copy_from_slice(&*bytes);
        } else {
            // This suite asks for 32 bytes once. If that changes, no answer can leave.
            self.valid = false;
            to.fill(0);
        }
        Ok(())
    }
}

impl rand_core::TryCryptoRng for Once {}
