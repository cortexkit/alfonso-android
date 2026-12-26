use phone_wire::{
    CONSENT_KEY_REGISTER, CONSENT_KEY_STATUS, ConsentKeyRefusal, ConsentKeyState, consent_key,
    read_consent_key, read_refused_key,
};
use serde_json::{Value, json};

use super::{bytes, json as read, sample};

/// The same letters as the recorded key, which is written by the computer's own code.
pub fn decoded(text: &str) -> Vec<u8> {
    let letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let bits: String = (text.chars())
        .map(|letter| format!("{:06b}", letters.find(letter).unwrap()))
        .collect();
    let (whole, _) = bits.as_bytes().as_chunks::<8>();
    whole
        .iter()
        .map(|byte| u8::from_str_radix(std::str::from_utf8(byte).unwrap(), 2).unwrap())
        .collect()
}

#[test]
fn every_recorded_operation_is_understood() {
    let recorded =
        include_str!("../../../phone-signed/fixtures/config-consent-v3/key-operations.json");
    let mut states = Vec::new();
    for case in read(recorded)["cases"].as_array().unwrap() {
        let (request, reply) = (&case["request"], &case["reply"]);
        let its = read_consent_key(&bytes(&json!({ "result": reply }))).unwrap();
        assert_eq!(json!(its.computer), reply["computer"]);
        assert_eq!(json!(its.pairing_id), reply["pairing_id"]);
        assert_eq!(json!(its.device_fingerprint), reply["device_fingerprint"]);
        let fingerprint = reply.get("fingerprint").and_then(Value::as_str);
        assert_eq!(its.fingerprint.as_deref(), fingerprint);
        if let Some(recorded) = request["params"]["public_key"].as_str() {
            assert_eq!(request["method"], CONSENT_KEY_REGISTER);
            let key: [u8; 65] = decoded(recorded).try_into().unwrap();
            let ours = read(&consent_key(&key, &[vec![1, 2], vec![3]]).unwrap());
            // Android's certificates come beside it. The other member stays as it is recorded.
            let chain = json!(["AQI", "Aw"]);
            assert_eq!(ours, json!({"public_key": recorded, "chain": chain}));
        } else {
            assert_eq!(request["method"], CONSENT_KEY_STATUS);
        }
        states.push(its.state);
    }
    for state in ["none", "registered", "already_registered", "replaced"] {
        assert!(states.contains(&ConsentKeyState::from(state.to_owned())));
    }
}

/// What an Android phone sends, and every answer to it, from the computer's own code.
#[test]
fn every_recorded_registration_of_an_android_phone_is_understood() {
    let recorded = read(sample!("android-approval-key-v1/cases.json"));
    let mut reasons = Vec::new();
    let mut taken = 0;
    for case in recorded["cases"].as_array().unwrap() {
        let (request, reply) = (&case["request"], &case["reply"]);
        let name = &case["name"];
        if let Some(chain) = request["params"]["chain"].as_array() {
            let key = decoded(request["params"]["public_key"].as_str().unwrap());
            let chain: Vec<Vec<u8>> = chain
                .iter()
                .map(|one| decoded(one.as_str().unwrap()))
                .collect();
            let ours = consent_key(&key.try_into().unwrap(), &chain).unwrap();
            assert_eq!(read(&ours), request["params"], "{name}");
        }
        let Some(code) = reply["code"].as_str() else {
            let its = read_consent_key(&bytes(&json!({ "result": reply }))).unwrap();
            assert_eq!(
                its.fingerprint.is_some(),
                its.state != ConsentKeyState::NoKey
            );
            assert!(!matches!(its.state, ConsentKeyState::Other(_)), "{name}");
            taken += 1;
            continue;
        };
        match ConsentKeyRefusal::from(code.to_owned()) {
            ConsentKeyRefusal::Refused => {
                let reason = read_refused_key(&bytes(&reply["detail"]));
                assert_eq!(reason.as_deref(), reply["detail"]["reason"].as_str());
                reasons.extend(reason);
            }
            ConsentKeyRefusal::Unavailable | ConsentKeyRefusal::Required => {}
            ConsentKeyRefusal::Other(code) => panic!("{name}: {code}"),
        }
    }
    assert!(taken >= 5 && reasons.len() >= 8);
    for reason in [
        "unlocked",
        "not_hardware",
        "revoked",
        "other_app",
        "invalid",
        "person_check",
    ] {
        assert!(reasons.iter().any(|its| its == reason), "{reason}");
    }
}

#[test]
fn no_more_certificates_go_out_than_a_computer_takes() {
    let key = [4; 65];
    let goes = |count: usize, length: usize| consent_key(&key, &vec![vec![0; length]; count]);
    assert!(goes(10, 1_638).is_some());
    for (count, length) in [(0, 0), (11, 1), (10, 1_639), (1, 16_385)] {
        assert_eq!(goes(count, length), None, "{count} with {length} bytes");
    }
}

/// It goes into the record, so nothing but a word may come through.
#[test]
fn a_reason_is_a_word_or_nothing() {
    let reason = |detail: Value| read_refused_key(&bytes(&detail));
    let word = Some("person_check".to_owned());
    assert_eq!(reason(json!({"reason": "person_check"})), word);
    for detail in [
        json!({}),
        json!({"reason": "the key of Ada"}),
        json!({"reason": ""}),
        json!({"reason": "a".repeat(33)}),
        json!({"reason": 4}),
    ] {
        assert_eq!(reason(detail), None);
    }
}
