use phone_signed_fakes::sample;
use phone_wire::{
    ConsentKeyState, TAP_KEY_REGISTER, TAP_KEY_STATUS, TapKeyReason, TapKeyRefusal,
    read_consent_key, read_refused_key, tap_key,
};
use serde_json::json;

use super::consent_key::decoded;
use super::{bytes, json as read};

/// What an Android phone sends is written byte for byte as recorded, and every answer to any phone is understood.
#[test]
fn every_recorded_call_of_a_second_key_is_understood() {
    let recorded = sample("tap-key-v1/cases.json");
    let (mut written, mut states, mut refusals) = (0, Vec::new(), Vec::new());
    let (mut reasons, mut incomplete) = (Vec::new(), Vec::new());
    for case in recorded["paired"].as_array().unwrap() {
        let name = &case["name"];
        let params = &case["request"]["params"];
        let part = |member: &str| decoded(params[member].as_str().unwrap());
        if case["request"]["method"] == TAP_KEY_STATUS {
            assert_eq!(params, &json!({}), "{name}");
        } else if params.get("tap_key_signature").is_none() {
            // This phone has no way to leave it out.
            assert_eq!(case["error"]["code"], "tap_key_invalid", "{name}");
            incomplete.push(name.as_str().unwrap());
        } else {
            assert_eq!(case["request"]["method"], TAP_KEY_REGISTER);
            let chain = params["chain"]
                .as_array()
                .filter(|_| case["device"] == "android");
            let chain: Option<Vec<Vec<u8>>> = chain.map(|chain| {
                chain
                    .iter()
                    .map(|one| decoded(one.as_str().unwrap()))
                    .collect()
            });
            let ours = tap_key(
                &part("statement"),
                &part("signature"),
                &part("tap_key_signature"),
                chain.as_deref().unwrap_or(&[]),
            );
            // Without certificates this phone sends nothing at all.
            assert_eq!(ours.is_some(), chain.is_some(), "{name}");
            if let Some(ours) = ours {
                assert_eq!(read(&ours), *params, "{name}");
                written += 1;
            }
        }
        let Some(error) = case.get("error") else {
            let its = read_consent_key(&bytes(&json!({ "result": case["reply"] }))).unwrap();
            assert_eq!(
                json!(its.fingerprint),
                case["reply"]["fingerprint"],
                "{name}"
            );
            states.push(its.state);
            continue;
        };
        let code = TapKeyRefusal::from(error["code"].as_str().unwrap().to_owned());
        assert!(!matches!(code, TapKeyRefusal::Other(_)), "{name}");
        if let Some(detail) = error.get("detail") {
            let reason = read_refused_key(&bytes(detail)).unwrap();
            assert_eq!(json!(reason), detail["reason"], "{name}");
            if code == TapKeyRefusal::Refused {
                let reason = TapKeyReason::from(reason);
                assert!(!matches!(reason, TapKeyReason::Other(_)), "{name}");
                reasons.push(reason);
            }
        }
        refusals.push(code);
    }
    assert!(written >= 10, "{written}");
    assert!(
        incomplete.contains(&"no_tap_key_signature"),
        "{incomplete:?}"
    );
    for reason in [
        TapKeyReason::NoApprovalKey,
        TapKeyReason::OtherApprovalKey,
        TapKeyReason::Signature,
        TapKeyReason::TapKeySignature,
    ] {
        assert!(reasons.contains(&reason), "{reason:?}");
    }
    for state in ["none", "registered", "already_registered", "replaced"] {
        assert!(
            states.contains(&ConsentKeyState::from(state.to_owned())),
            "{state}"
        );
    }
    for code in [
        TapKeyRefusal::Invalid,
        TapKeyRefusal::Refused,
        TapKeyRefusal::Unavailable,
        TapKeyRefusal::AttestationUnavailable,
        TapKeyRefusal::AttestationRefused,
        TapKeyRefusal::AttestationRequired,
    ] {
        assert!(refusals.contains(&code), "{code:?}");
    }
}

/// A computer's own app has calls of its own, which no phone makes. They give the same reasons, and what the two sides mean by them must not
/// drift apart.
#[test]
fn the_reasons_are_the_same_for_a_computers_own_app() {
    let recorded = sample("tap-key-v1/cases.json");
    let mut reasons = Vec::new();
    for case in recorded["local"].as_array().unwrap() {
        if case["error"]["code"] == "fed_tap_key_refused" {
            let reason = read_refused_key(&bytes(&case["error"]["detail"])).unwrap();
            let reason = TapKeyReason::from(reason);
            assert!(!matches!(reason, TapKeyReason::Other(_)), "{case}");
            reasons.push(reason);
        }
    }
    assert!(reasons.contains(&TapKeyReason::TapKeySignature));
}

#[test]
fn a_statement_never_goes_without_certificates_or_with_too_many() {
    let goes = |chain: &[Vec<u8>]| tap_key(b"a statement", b"a signature", b"another", chain);
    assert_eq!(goes(&[]), None);
    assert_eq!(goes(&vec![vec![0; 10]; 11]), None);
    assert!(goes(&vec![vec![0; 10]; 10]).is_some());
}
