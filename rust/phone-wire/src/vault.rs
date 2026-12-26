//! `secret.phone_keys_register`, `secret.approve` and `access.approve`: what the Credential Vault of a computer says to a
//! phone that approves the use of saved keys.
//!
//! The vault says no in two ways. Most refusals are an answer with `{"error": {"code", "class"}}` in it, and they are read
//! here. A call that never got as far as the vault, or that it can't read at all, is refused in place of an answer, and then
//! there is only a code. [`VaultCode`] has the words of both.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;

use crate::answer::{Fields, Unexpected, body, object};

/// The operation that tells a vault this phone's keys. Its parameters are those of [`phone_keys`].
pub const PHONE_KEYS_REGISTER: &str = "secret.phone_keys_register";

/// The operation that brings a signed yes for the use of saved keys.
pub const SECRET_APPROVE: &str = "secret.approve";

/// The operation that brings a signed yes for a plugin or a module that wants into the vault.
pub const ACCESS_APPROVE: &str = "access.approve";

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

open_words! {
    /// What can be done about a refusal. Only the vault's own refusals say it.
    RefusalClass {
        /// It passes by itself.
        Transient => "transient",
        /// Trying again doesn't help.
        Permanent => "permanent",
        /// Somebody has to sign in anew.
        AuthRequired => "auth_required",
        /// The call was too large.
        ContextOverflow => "context_overflow",
    }
}

open_words! {
    /// The code with which a vault refuses a call or one of its items.
    VaultCode {
        /// Something about the envelope, its signature, its time or one of its requests isn't right. It never says what.
        ApprovalInvalid => "approval_invalid",
        /// The phone isn't paired, or the vault has no keys of it for this pairing.
        PhoneNotRegistered => "phone_not_registered",
        /// The session isn't one of a genuine app.
        PhoneNotAttested => "phone_not_attested",
        /// The vault has other keys of this phone.
        PhoneKeyConflict => "phone_key_conflict",
        /// The computer hasn't confirmed the phone's key for approvals.
        ApprovalKeyUnproven => "approval_key_unproven",
        /// The computer can't say at the moment whether the phone is paired.
        PairingUnavailable => "pairing_unavailable",
        /// The vault can't read or write its own file at the moment. Nothing has changed.
        StoreError => "store_error",
        /// The vault takes no phones, or there is no such thing.
        NotFound => "not_found",
        /// The person has switched off that phones may use the vault.
        PhoneAccessOff => "phone_access_off",
        /// The vault isn't ready to share keys or sign-ins.
        SyncNotReady => "sync_not_ready",
        /// Using saved passwords for programs is switched off.
        LocalProgramsDisabled => "secret_local_programs_disabled",
        /// The secrets are kept on another computer.
        HomeElsewhere => "secret_home_elsewhere",
        /// The vault doesn't know its own name yet, or its key for deposits can't be used.
        SetupIncomplete => "secret_setup_incomplete",
        /// The same for a vault whose secrets are kept on another computer.
        RemoteSetupIncomplete => "remote_setup_incomplete",
        /// Another envelope has decided this request, or somebody has declined it.
        AlreadyDecided => "already_decided",
        /// The request is over.
        Expired => "expired",
        /// What was signed isn't what the vault would do now.
        StatementChanged => "statement_changed",
        /// The plugin that the request is about isn't there any more.
        PrincipalNotEnrolled => "principal_not_enrolled",
        /// Another plugin has the name.
        EnrollmentNameInUse => "enrollment_name_in_use",
        /// The name still has permissions of an earlier plugin.
        EnrollmentNameHasGrants => "enrollment_name_has_grants",
        /// There is another permission in the way.
        GrantConflict => "grant_conflict",
        /// The saved key isn't the one that was signed for.
        CredentialReplaced => "credential_replaced",
        /// The vault still takes back other permissions.
        GrantRevocationsPending => "grant_revocations_pending",
        /// Something in the call is too large.
        LimitExceeded => "limit_exceeded",
        /// The call can't be read.
        InvalidParams => "invalid_params",
        /// The computer's vault is too old to know the operation.
        UnknownMethod => "unknown_method",
    }
}

/// Why a vault has refused a whole call.
#[derive(Clone, PartialEq, Eq, Deserialize)]
pub struct VaultRefusal {
    /// The code.
    pub code: VaultCode,
    /// What can be done about it. `None` when the vault doesn't say.
    pub class: Option<RefusalClass>,
    /// The vault's more specific reason, if it gave one.
    pub reason: Option<String>,
    /// The vault's words for the person, cleaned and limited as plain text.
    #[serde(default, deserialize_with = "read_sentence")]
    pub message: Option<String>,
}

impl fmt::Debug for VaultRefusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The extra members are not for the record: the vault can put any text in them.
        out.debug_struct("VaultRefusal")
            .field("code", &self.code)
            .field("class", &self.class)
            .finish_non_exhaustive()
    }
}

fn read_sentence<'de, D: Deserializer<'de>>(from: D) -> Result<Option<String>, D::Error> {
    Ok(Option::<String>::deserialize(from)?
        .as_deref()
        .and_then(vault_sentence))
}

/// A vault's sentence for the person, never a log entry or markup.
pub fn vault_sentence(text: &str) -> Option<String> {
    const MOST: usize = 500;
    let mut chars = text.trim().chars();
    let mut line: String = chars.by_ref().take(MOST).map(|ch| {
        if ch.is_control() || matches!(ch, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
            ' '
        } else {
            ch
        }
    }).collect();
    if line.trim().is_empty() {
        return None;
    }
    if chars.next().is_some() {
        line.push('…');
    }
    Some(line)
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

/// What a vault has answered: what was asked for, or a refusal of all of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VaultReply<T> {
    /// It has done what the call says.
    Done(T),
    /// It has refused.
    Refused(VaultRefusal),
}

/// What became of one of the requests in an envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestResult {
    /// The request.
    pub request: String,
    /// The code of a refusal. `None` when it's granted.
    pub refused: Option<VaultCode>,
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

/// Reads the answer of [`SECRET_APPROVE`]: what became of each request, in the order of the answer.
///
/// It's read as a whole or not at all, because the answer decides whether the Fonso hears of a yes. Whether these are the
/// requests that were signed is for the caller to look at.
pub fn read_secret_approval(bytes: &[u8]) -> Result<VaultReply<Vec<RequestResult>>, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        results: Vec<&'a RawValue>,
    }
    read(bytes, |raw| {
        let wire: Wire<'_> = object(raw)?;
        wire.results.into_iter().map(read_result).collect()
    })
}

fn read_result(raw: &RawValue) -> Result<RequestResult, String> {
    #[derive(Deserialize)]
    struct Wire {
        request_id: String,
        outcome: String,
        code: Option<VaultCode>,
    }
    let wire: Wire = object(raw)?;
    let refused = match (wire.outcome.as_str(), wire.code) {
        ("granted", None) => None,
        ("refused", Some(code)) => Some(code),
        _ => return Err("an outcome that isn't known".to_owned()),
    };
    Ok(RequestResult {
        request: wire.request_id,
        refused,
    })
}

/// Reads the answer of [`ACCESS_APPROVE`]: the id of the request that is granted now.
pub fn read_access_approval(bytes: &[u8]) -> Result<VaultReply<String>, Unexpected> {
    #[derive(Deserialize)]
    struct Wire {
        state: String,
        request_id: String,
    }
    read(bytes, |raw| {
        let wire: Wire = object(raw)?;
        match wire.state.as_str() {
            "approved" => Ok(wire.request_id),
            _ => Err("a state that isn't known".to_owned()),
        }
    })
}

/// Reads a refusal, or else what was asked for.
pub(crate) fn read<T>(
    bytes: &[u8],
    done: impl FnOnce(&RawValue) -> Result<T, String>,
) -> Result<VaultReply<T>, Unexpected> {
    let raw = body(bytes)?;
    if Fields::of(raw).has("error") {
        // An answer with both a refusal and something done says two things, and neither may be believed.
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            error: VaultRefusal,
        }
        let wire: Wire = object(raw).map_err(Unexpected::new)?;
        return Ok(VaultReply::Refused(wire.error));
    }
    done(raw).map(VaultReply::Done).map_err(Unexpected::new)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
