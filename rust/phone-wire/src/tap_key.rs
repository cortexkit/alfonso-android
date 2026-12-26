//! `callosum.tap_key_status` and `callosum.tap_key_register`: whether a computer knows this phone's second key.
//!
//! The first key, that of [`consent_key`](crate::consent_key), asks for the person at every signature. It signs once for a second one,
//! which asks nobody. With that the person allows everyday things with a tap. The first key's signature is over a statement that names no
//! computer. The second key signs the same statement, which shows that the phone really has it. So the same four things go to each
//! computer: the statement, both signatures, and the certificates of the second key.
//!
//! Both operations answer in the form of [`ConsentKey`](crate::ConsentKey), which [`read_consent_key`](crate::read_consent_key) reads. Its
//! fingerprint is then that of the second key. A computer forgets this key together with the first one.

use serde::Serialize;

use crate::consent_key::{all_as_text, base64url};

/// The operation that says which second key the computer has. It takes no parameters.
pub const TAP_KEY_STATUS: &str = "callosum.tap_key_status";

/// The operation that gives it one. Its parameters are those of [`tap_key`].
pub const TAP_KEY_REGISTER: &str = "callosum.tap_key_register";

open_words! {
    /// Why a computer refuses a second key, or can't take it.
    TapKeyRefusal {
        /// The statement isn't one, or the key isn't a second one.
        Invalid => "tap_key_invalid",
        /// The statement doesn't fit the first key that the computer has. The detail says how, see [`TapKeyReason`].
        Refused => "tap_key_refused",
        /// It couldn't read its records just now. The same call can succeed later.
        Unavailable => "tap_key_unavailable",
        /// It has no usable copy of Google's list of withdrawn keys just now. The same call can succeed later.
        AttestationUnavailable => "attestation_unavailable",
        /// It has looked at the certificates and doesn't take the key.
        AttestationRefused => "attestation_refused",
        /// It wants certificates and has got none.
        AttestationRequired => "attestation_required",
    }
}

open_words! {
    /// What doesn't fit, in the detail of [`Refused`](TapKeyRefusal::Refused).
    TapKeyReason {
        /// The computer has no first key of this phone just now.
        NoApprovalKey => "no_approval_key",
        /// It has another one than the statement names.
        OtherApprovalKey => "other_approval_key",
        /// The first key hasn't signed this statement.
        Signature => "signature",
        /// The second key hasn't.
        TapKeySignature => "tap_key_signature",
    }
}

/// The parameters of [`TAP_KEY_REGISTER`]: the statement with the signature of the first key and that of the second one
/// (`tap_key_signature`), byte for byte as they were kept, and the second key's certificates as Android gives them. `None` when no
/// computer would take so many certificates, or none at all: **a statement never goes without them.**
pub fn tap_key(
    statement: &[u8],
    signature: &[u8],
    tap_key_signature: &[u8],
    chain: &[Vec<u8>],
) -> Option<String> {
    #[derive(Serialize)]
    struct Wire {
        statement: String,
        signature: String,
        tap_key_signature: String,
        chain: Vec<String>,
    }
    let wire = Wire {
        statement: base64url(statement),
        signature: base64url(signature),
        tap_key_signature: base64url(tap_key_signature),
        chain: all_as_text(chain)?,
    };
    serde_json::to_string(&wire).ok()
}
