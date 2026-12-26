use phone_wire::{
    PhoneKeysStatus, RefusalClass, RequestResult, VaultCode, VaultRefusal, VaultReply, phone_keys,
    read_access_approval, read_phone_keys_registered, read_secret_approval,
};
use serde_json::json;

use super::{bytes, sample};

fn unhex<const N: usize>(text: &str) -> [u8; N] {
    let byte = |place| u8::from_str_radix(&text[2 * place..][..2], 16).unwrap();
    assert_eq!(text.len(), 2 * N);
    std::array::from_fn(byte)
}

#[test]
fn the_keys_are_registered_with_the_recorded_bytes() {
    let recorded = sample!("vault-wire-contract-v1/phone_keys_register.request.json");
    let its = super::json(recorded);
    let deposit = unhex(its["deposit_pub"].as_str().unwrap());
    let approval = unhex(its["approval_pub"].as_str().unwrap());
    assert_eq!(phone_keys(&deposit, &approval), recorded);

    let recorded = sample!("vault-wire-contract-v1/phone_keys_register.result.json");
    let stored = VaultReply::Done(PhoneKeysStatus::Stored);
    assert_eq!(read_phone_keys_registered(recorded.as_bytes()), Ok(stored));
    for (word, status) in [
        ("already_stored", PhoneKeysStatus::AlreadyStored),
        ("replaced", PhoneKeysStatus::Replaced),
        ("kept", PhoneKeysStatus::Other("kept".into())),
    ] {
        let answer = bytes(&json!({"result": {"status": word}}));
        let read = read_phone_keys_registered(&answer);
        assert_eq!(read, Ok(VaultReply::Done(status)));
    }
}

#[test]
fn the_recorded_results_say_what_became_of_each_request() {
    let recorded = sample!("vault-wire-contract-v1/approve.result.json");
    let results = vec![
        RequestResult {
            request: "01HF7YAT000000000000000001".into(),
            refused: None,
        },
        RequestResult {
            request: "00000000000000000000000000".into(),
            refused: Some(VaultCode::ApprovalInvalid),
        },
    ];
    let read = read_secret_approval(recorded.as_bytes());
    assert_eq!(read, Ok(VaultReply::Done(results)));
}

#[test]
fn the_recorded_refusals_have_a_code_and_a_class() {
    for (recorded, code) in [
        (
            sample!("vault-wire-contract-v1/error.result.json"),
            VaultCode::ApprovalInvalid,
        ),
        (
            sample!("vault-wire-contract-v1/error.phone_not_attested.json"),
            VaultCode::PhoneNotAttested,
        ),
        (
            sample!("vault-wire-contract-v1/home.refused.elsewhere.json"),
            VaultCode::HomeElsewhere,
        ),
    ] {
        let refusal = VaultRefusal {
            code,
            class: Some(RefusalClass::Permanent),
            reason: None,
            message: None,
        };
        // On its way it stands in a `result`, as the text above the samples says.
        for answer in [recorded.to_owned(), format!(r#"{{"result":{recorded}}}"#)] {
            let answer = answer.as_bytes();
            assert_eq!(
                read_secret_approval(answer),
                Ok(VaultReply::Refused(refusal.clone()))
            );
            assert_eq!(
                read_access_approval(answer),
                Ok(VaultReply::Refused(refusal.clone()))
            );
            assert_eq!(
                read_phone_keys_registered(answer),
                Ok(VaultReply::Refused(refusal.clone()))
            );
        }
    }
}

/// No vault 0.7.0 recording with the new refusal fields is available yet.
#[test]
fn the_vault_refusal_keeps_the_reason_and_bounded_plain_text() {
    let answer = json!({"error": {"code": "sync_not_ready", "class": "permanent",
        "reason": "member_mapping_off", "message": format!("  Turn\n on\u{202e} {}  ", "x".repeat(500))}});
    let read = read_phone_keys_registered(&bytes(&answer));
    let Ok(VaultReply::Refused(refusal)) = read else {
        panic!("{read:?}")
    };
    assert_eq!(refusal.code, VaultCode::SyncNotReady);
    assert_eq!(refusal.reason.as_deref(), Some("member_mapping_off"));
    let message = refusal.message.as_deref().unwrap();
    assert_eq!(message, format!("Turn  on  {}…", "x".repeat(490)));
    assert!(!format!("{refusal:?}").contains("Turn"));
}

/// The form is the one in the contract's text. It has no recorded sample of it.
#[test]
fn an_approved_access_names_its_request() {
    let id = "ab".repeat(32);
    let answer = json!({"result": {"state": "approved", "request_id": id,
        "result": {"grant_created": true}}});
    let read = read_access_approval(&bytes(&answer));
    assert_eq!(read, Ok(VaultReply::Done(id)));
}

#[test]
fn an_answer_that_leaves_a_doubt_is_no_answer() {
    let granted = json!({"request_id": "r", "outcome": "granted"});
    for answer in [
        json!({}),
        json!([[granted]]),
        json!({"results": granted}),
        json!({"results": [granted, 7]}),
        json!({"results": [["r", "granted", null]]}),
        json!({"results": [{"request_id": "r", "outcome": "granted", "code": "approval_invalid"}]}),
        json!({"results": [{"request_id": "r", "outcome": "refused"}]}),
        json!({"results": [{"request_id": "r", "outcome": "waits"}]}),
        json!({"results": [granted], "error": {"code": "store_error"}}),
        json!({"error": null, "results": [granted]}),
        json!({"error": "store_error"}),
    ] {
        read_secret_approval(&bytes(&answer)).unwrap_err();
    }
    for state in ["pending", "failed"] {
        let answer = json!({"state": state, "request_id": "r"});
        read_access_approval(&bytes(&answer)).unwrap_err();
    }
    read_secret_approval(b"[1").unwrap_err();
}

/// The codes of the vault's tables that one of the three operations can answer with. A new one is kept as it came.
#[test]
fn every_code_of_the_contract_has_its_word() {
    for word in [
        "invalid_params",
        "not_found",
        "limit_exceeded",
        "approval_invalid",
        "phone_not_registered",
        "phone_not_attested",
        "phone_key_conflict",
        "approval_key_unproven",
        "secret_setup_incomplete",
        "remote_setup_incomplete",
        "secret_home_elsewhere",
        "secret_local_programs_disabled",
        "pairing_unavailable",
        "expired",
        "already_decided",
        "statement_changed",
        "principal_not_enrolled",
        "enrollment_name_in_use",
        "enrollment_name_has_grants",
        "grant_conflict",
        "credential_replaced",
        "grant_revocations_pending",
        "store_error",
        "unknown_method",
        // The contract's tables don't have it. The app has a sentence for it, for a vault that takes no phones.
        "phone_access_off",
    ] {
        let code = VaultCode::from(word.to_owned());
        assert!(!matches!(code, VaultCode::Other(_)), "{word}");
        assert_eq!(code.as_str(), word);
    }
    let new = VaultCode::from("moon_too_full".to_owned());
    assert_eq!(new, VaultCode::Other("moon_too_full".into()));
}
