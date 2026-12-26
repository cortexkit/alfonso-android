//! Why something came to nothing, as a word for the page. The crate has no sentences.

use std::sync::Arc;

use crate::{seal::ValueTrouble, wire::Refusal};

/// Why nothing can be changed from this phone at a vault. The list can still be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoChanges {
    /// The vault has other keys of this phone, until it's paired anew.
    OtherKeys,
    /// The computer hasn't accepted that this is the genuine app.
    NotAccepted,
    /// The computer hasn't confirmed the key that this phone signs with.
    KeyNotProven,
}

impl NoChanges {
    pub(crate) fn of(code: &str) -> Option<Self> {
        Some(match code {
            "phone_key_conflict" => Self::OtherKeys,
            "phone_not_attested" => Self::NotAccepted,
            "approval_key_unproven" => Self::KeyNotProven,
            _ => return None,
        })
    }
}

/// Why something came to nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// Nobody knows whether it arrived.
    NoAnswer,
    /// It surely never arrived.
    NotReached,
    /// The vault can't at the moment. Nothing has changed.
    NotNow,
    /// The vault isn't ready to keep secrets.
    NotReady,
    /// Nothing can be changed from this phone.
    NoChanges(NoChanges),
    /// The vault doesn't know this phone's keys, although it was told them once more.
    NotRegistered,
    /// The secrets are kept on another computer.
    KeptElsewhere,
    /// The vault already has a secret with this name.
    NameTaken,
    /// No Fonso could use the key.
    Unusable(Option<ValueTrouble>),
    /// The vault doesn't take a key or a login for several addresses.
    NoSeveral,
    /// The vault doesn't take "Sign in with this token".
    NoSignIn,
    /// The vault doesn't take passwords for `sudo`.
    NoSudo,
    /// The vault doesn't take one of the fields.
    Refused,
    /// Too many addresses, or something is too long.
    TooLong,
    /// The vault can't open the seal any more, because its key or the pairing is another one.
    SealNotOpened,
    /// It was saved, and somebody has deleted it since.
    DeletedSince,
    /// The vault has given no key to seal for, or that of another vault.
    NoKeyToSeal,
    /// The phone couldn't write it down, so it wasn't sent.
    NotWritten,
    /// The computers hold different versions, and somebody has to choose one there first.
    DifferentVersions,
    /// An automation uses another key for this connection.
    AlreadyConnected,
    /// The person has declined when the computer asked who is there.
    Declined,
    /// Nobody has answered when the computer asked who is there.
    NotAnswered,
    /// The computer doesn't share its secrets with the others at the moment.
    SyncOff,
    /// Sharing is switched off. Say the vault's plain text, if it gave one, and don't offer to try again.
    SyncDisabled {
        /// The vault's sentence, without control characters or markup interpretation.
        message: Option<Arc<str>>,
    },
    /// A newer CortexKit on another computer has changed the secret in a way that this one can't read. It needs an update.
    ComputerTooOld,
    /// The computers never share something of this kind, so it can't be kept on one of them or shared again.
    NeverShared,
    /// The computer doesn't have this phone among its paired ones. Only pairing anew helps.
    PhoneNotListed,
    /// The vault already has a key for this service.
    KeyExists,
    /// The vault doesn't know the service, or signs in to it in another way.
    NoSuchService,
    /// Another reason. The code is for the record and not for the person. `None` if it's nothing that can go there.
    Other(Option<Arc<str>>),
}

impl Why {
    pub(crate) fn of(refusal: &Refusal) -> Self {
        let code = refusal.code.as_str();
        if let Some(why) = NoChanges::of(code) {
            return Self::NoChanges(why);
        }
        match code {
            "phone_not_registered" => Self::NotRegistered,
            "secret_home_elsewhere" | "remote_setup_incomplete" => Self::KeptElsewhere,
            "secret_setup_incomplete" => Self::NotReady,
            "name_exists" => Self::NameTaken,
            "secret_key_unusable" => Self::Unusable(match refusal.reason.as_deref() {
                Some("too_short") => Some(ValueTrouble::TooShort {
                    least: refusal.min_length.unwrap_or(secret_rules::MIN_KEY_LEN),
                }),
                Some("placeholder_text") => Some(ValueTrouble::Placeholder),
                Some("unsendable_character") => Some(ValueTrouble::CantBeSent),
                _ => None,
            }),
            "secret_multi_host_disabled" => Self::NoSeveral,
            "secret_basic_auth_disabled" => Self::NoSignIn,
            "secret_local_programs_disabled" => Self::NoSudo,
            "invalid_params" | "invalid_fields" | "invalid_field" => Self::Refused,
            "limit_exceeded" => Self::TooLong,
            "deposit_conflict" => Self::DeletedSince,
            "sync_conflict_unresolved" => Self::DifferentVersions,
            "approval_declined" => Self::Declined,
            "approval_unavailable" => Self::NotAnswered,
            "sync_not_ready" if refusal.sync_is_off => Self::SyncDisabled {
                message: refusal.message.as_deref().map(Into::into),
            },
            "sync_not_ready" => Self::SyncOff,
            "sync_update_needed" => Self::ComputerTooOld,
            "this_computer_only_not_applicable" => Self::NeverShared,
            "connect_ref_bound" => Self::AlreadyConnected,
            "exists" => Self::KeyExists,
            "unknown_provider" | "wrong_provider_mode" | "account_id_required" => {
                Self::NoSuchService
            }
            _ if refusal.passes => Self::NotNow,
            code => Self::Other(is_code(code).then(|| code.into())),
        }
    }
}

/// Only something that surely isn't a private text may go to a record.
fn is_code(code: &str) -> bool {
    (1..=64).contains(&code.len())
        && (code.bytes()).all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
