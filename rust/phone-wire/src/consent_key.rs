//! `callosum.consent_key_status` and `callosum.consent_key_register`: whether a computer knows the key with which this phone signs
//! approvals.
//!
//! The phone proves with the certificates of the key that it lies in secure hardware and asks for the person each time. The
//! computer keeps the key only as long as the phone's own proof is accepted there, see [`OwnProof`](crate::OwnProof), and forgets
//! it with a new pairing.

use serde::{Deserialize, Serialize};

use crate::answer::{Unexpected, body, object};

/// The operation that says which key the computer has. It takes no parameters.
pub const CONSENT_KEY_STATUS: &str = "callosum.consent_key_status";

/// The operation that gives it one. Its parameters are those of [`consent_key`].
pub const CONSENT_KEY_REGISTER: &str = "callosum.consent_key_register";

/// The length of the key: a point on P-256, not compressed.
const KEY: usize = 65;

/// So many certificates are taken at most, and so many bytes in all of them together.
const MOST_CERTIFICATES: usize = 10;
const MOST_BYTES: usize = 16 * 1024;

open_words! {
    /// Whether the computer has a key of this phone.
    ConsentKeyState {
        /// It has none for this pairing.
        NoKey => "none",
        /// It has one.
        Registered => "registered",
        /// It had this very one when it was registered again.
        AlreadyRegistered => "already_registered",
        /// It had another one before.
        Replaced => "replaced",
    }
}

open_words! {
    /// Why a computer refuses a key, or can't take it.
    ConsentKeyRefusal {
        /// It has no usable copy of Google's list of withdrawn keys just now. That passes.
        Unavailable => "attestation_unavailable",
        /// It has looked at the certificates and doesn't take the key. The detail says why.
        Refused => "attestation_refused",
        /// It can't check certificates of Android yet.
        Required => "attestation_required",
    }
}

/// What both operations say.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ConsentKey {
    /// Whether it has one.
    pub state: ConsentKeyState,
    /// Which one: 64 hex digits, the SHA-256 of the key's 65 bytes. Only when it has one.
    pub fingerprint: Option<String>,
    /// The computer's public key, 64 hex digits.
    pub computer: String,
    /// The fingerprint under which the computer knows this phone, 32 hex digits.
    pub device_fingerprint: String,
    /// The name of this pairing.
    pub pairing_id: String,
}

/// The parameters of [`CONSENT_KEY_REGISTER`]: the key, and its certificates as Android gives them, the key's own first and the
/// root last. `None` when no computer would take so many certificates, or none at all.
pub fn consent_key(key: &[u8; KEY], chain: &[Vec<u8>]) -> Option<String> {
    #[derive(Serialize)]
    struct Wire {
        public_key: String,
        chain: Vec<String>,
    }
    let wire = Wire {
        public_key: base64url(key),
        chain: all_as_text(chain)?,
    };
    serde_json::to_string(&wire).ok()
}

/// The certificates as they go out, or `None` when no computer would take so many, or none at all.
pub(crate) fn all_as_text(chain: &[Vec<u8>]) -> Option<Vec<String>> {
    let bytes: usize = chain.iter().map(Vec::len).sum();
    let fits = (1..=MOST_CERTIFICATES).contains(&chain.len()) && bytes <= MOST_BYTES;
    fits.then(|| chain.iter().map(|one| base64url(one)).collect())
}

/// Reads the answer of both operations.
pub fn read_consent_key(bytes: &[u8]) -> Result<ConsentKey, Unexpected> {
    object(body(bytes)?).map_err(Unexpected::new)
}

/// Why the certificates were refused: a word of the computer in the detail of
/// [`Refused`](ConsentKeyRefusal::Refused), such as `unlocked` or `person_check`. Only for the app's record.
pub fn read_refused_key(detail: &[u8]) -> Option<String> {
    #[derive(Deserialize)]
    struct Wire {
        reason: String,
    }
    let is_a_word = |letter: u8| letter.is_ascii_lowercase() || letter == b'_';
    let Wire { reason } = serde_json::from_slice(detail).ok()?;
    ((1..=32).contains(&reason.len()) && reason.bytes().all(is_a_word)).then_some(reason)
}

/// Base64 with the letters for addresses, without the signs at the end that only fill it up.
pub(crate) fn base64url(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let byte = |place: usize| u32::from(three.get(place).copied().unwrap_or(0));
        let number = byte(0) << 16 | byte(1) << 8 | byte(2);
        for place in 0..=three.len() {
            let six = number >> (18 - 6 * place) & 63;
            text.push(char::from(LETTERS[six as usize]));
        }
    }
    text
}
