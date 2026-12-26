//! `secret.phone_keys_register`, `secret.approve` and `access.approve`: what the Credential Vault of a computer says to a
//! phone that approves the use of saved keys.
//!
//! The vault says no in two ways. Most refusals are an answer with `{"error": {"code", "class"}}` in it, and they are read
//! here. A call that never got as far as the vault, or that it can't read at all, is refused in place of an answer, and then
//! there is only a code. [`crate::VaultCode`] has the words of both.

use serde::{Deserialize, Serialize};

use crate::answer::{Unexpected, object};
pub(crate) use service_answers::{VaultReply, read_vault_reply as read};

/// The operation that tells a vault this phone's keys. Its parameters are those of [`phone_keys`].
pub const PHONE_KEYS_REGISTER: &str = "secret.phone_keys_register";

/// The length of a public key for approvals: a point on P-256, not compressed.
const APPROVAL_KEY: usize = 65;

open_words! {
    /// What a vault has made of this phone's keys. All three mean that it has them now.
    PhoneKeysStatus {
        /// They are its first ones for this pairing.
        Stored => "stored",
        /// It had the same ones.
        AlreadyStored => "already_stored",
        /// They have taken the place of others.
        Replaced => "replaced",
    }
}

/// Whether sharing is switched off, rather than temporarily unavailable.
pub fn vault_sync_is_off(code: &str, class: Option<&str>, reason: Option<&str>) -> bool {
    code == "sync_not_ready"
        && class == Some("permanent")
        && matches!(
            reason,
            Some("secrets_sync_off" | "login_sharing_off" | "member_mapping_off")
        )
}

/// The parameters of [`PHONE_KEYS_REGISTER`]: the phone's public key for things that are sealed for the vault's owner
/// (X25519), and the one that its approvals are signed with (P-256, 65 bytes).
///
/// The same keys give the same text each time.
pub fn phone_keys(deposit: &[u8; 32], approval: &[u8; APPROVAL_KEY]) -> String {
    #[derive(Serialize)]
    struct Wire {
        deposit_pub: String,
        approval_pub: String,
    }
    let wire = Wire {
        deposit_pub: hex(deposit),
        approval_pub: hex(approval),
    };
    serde_json::to_string(&wire).unwrap_or_default()
}

/// Reads the answer of [`PHONE_KEYS_REGISTER`].
pub fn read_phone_keys_registered(bytes: &[u8]) -> Result<VaultReply<PhoneKeysStatus>, Unexpected> {
    #[derive(Deserialize)]
    struct Wire {
        status: PhoneKeysStatus,
    }
    read(bytes, |raw| Ok(object::<Wire>(raw)?.status))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
