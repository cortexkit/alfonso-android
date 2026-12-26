//! What is signed, and what is sent.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use cingulate_grant::canonicalize;
use serde_json::json;

use crate::read::{About, Signs};
use crate::sheet::Scope;

/// For a request that only this phone got.
const THIS_DEVICE: &str = "cortexkit-operator-presence-v1";
/// For one that went to all devices.
const ALL_DEVICES: &str = "cortexkit-operator-presence-any-v1";
/// For a review.
const REVIEW: &str = "cortexkit-operator-presence-review-v1";

/// The bytes of a yes: canonical JSON with exactly the members of the contract, all of them texts.
///
/// There's no such text for a no. The computer takes that one without a signature, from the phone that it has asked.
pub(crate) fn approve(id: &str, scope: Scope, signs: &Signs) -> Option<Vec<u8>> {
    let mut statement = json!({
        "answer": "approve",
        "computer": signs.computer,
        "device_fingerprint": signs.device_fingerprint,
        "expires_at_ms": signs.expires_at_ms.to_string(),
        "pairing_id": signs.pairing_id,
        "request_id": id,
    });
    match &signs.about {
        About::Text { sha256, .. } => {
            statement["summary_sha256"] = sha256.as_str().into();
            statement["v"] = match scope {
                Scope::ThisDevice => THIS_DEVICE.into(),
                Scope::AllDevices => ALL_DEVICES.into(),
            };
        }
        About::Review { digest } => {
            statement["review_digest"] = digest.as_str().into();
            statement["scope"] = scope.word().into();
            statement["v"] = REVIEW.into();
        }
    }
    canonicalize(&serde_json::to_vec(&statement).ok()?).ok()
}

/// The parameters of a yes, with the signature as Android has given it, in DER.
pub(crate) fn signed(id: &str, statement: &[u8], signature: &[u8]) -> Option<String> {
    let statement = std::str::from_utf8(statement).ok()?;
    let signature = STANDARD.encode(signature);
    let params = json!({"request_id": id, "signature": signature, "statement": statement});
    Some(params.to_string())
}

/// The parameters of a no.
pub(crate) fn decline(id: &str) -> String {
    json!({"answer": "decline", "request_id": id}).to_string()
}
