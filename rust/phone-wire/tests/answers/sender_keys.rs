use phone_wire::{
    SENDER_KEY_ACK, SENDER_KEYS, SenderKeyRefusal, SenderKeyState, acknowledged_keys, is_seal_key,
    read_sender_key_ack, read_sender_keys,
};
use serde_json::{Value, json as value};

use super::{bytes, json, sample};

const FIRST: &str = "d19bf3f082782c87";
const SECOND: &str = "19bd195f8fa9ecb9";

fn ids(answer: &Value) -> Vec<(String, Option<SenderKeyState>)> {
    let keys = read_sender_keys(&bytes(answer)).unwrap().keys;
    keys.into_iter().map(|key| (key.id, key.state)).collect()
}

#[test]
fn the_recorded_keys_are_read() {
    let current = json(sample!("push-auth-v1/sender-keys-current.json"));
    assert_eq!(
        (&current["method"], &current["params"]),
        (&value!(SENDER_KEYS), &value!({}))
    );
    assert_eq!(
        ids(&current),
        [(FIRST.into(), Some(SenderKeyState::Current))]
    );
    let retiring = json(sample!("push-auth-v1/sender-keys-retiring.json"));
    let expected = [
        (SECOND.into(), Some(SenderKeyState::Current)),
        (FIRST.into(), Some(SenderKeyState::Retiring)),
    ];
    assert_eq!(ids(&retiring), expected);
    // Without its envelope it reads the same.
    let keys = read_sender_keys(&bytes(&retiring["result"])).unwrap().keys;
    assert_eq!(
        keys[0].public_key,
        retiring["result"]["keys"][0]["publicKey"]
    );
}

#[test]
fn an_answer_with_one_key_that_cant_be_read_is_none() {
    let good = json(sample!("push-auth-v1/sender-keys-retiring.json"));
    for change in [
        |key: &mut Value| key["keyId"] = value!("19bd195f8fa9ecb"),
        |key: &mut Value| key["keyId"] = value!("19BD195F8FA9ECB9"),
        |key: &mut Value| key["keyId"] = value!(7),
        |key: &mut Value| key["publicKey"] = value!("7b4e"),
        |key: &mut Value| key["publicKey"] = value!(null),
        |key: &mut Value| key["publicKey"] = value!("g".repeat(64)),
        |key: &mut Value| key["state"] = value!(1),
        |key: &mut Value| *key = value!([SECOND, "7b4e"]),
    ] {
        for place in 0..2 {
            let mut answer = good.clone();
            change(&mut answer["result"]["keys"][place]);
            let error = read_sender_keys(&bytes(&answer)).unwrap_err();
            assert!(!error.reason().contains("7b4e"), "it quotes the answer");
        }
    }
    for none in [
        value!({}),
        value!({"keys": []}),
        value!({"keys": null}),
        value!([]),
    ] {
        assert!(read_sender_keys(&bytes(&none)).is_err(), "{none}");
    }
}

/// What a computer says about its key decides nothing, so a new word mustn't silence its alerts.
#[test]
fn a_state_that_isnt_known_costs_nothing() {
    let mut answer = json(sample!("push-auth-v1/sender-keys-retiring.json"));
    answer["result"]["keys"][0]["state"] = value!("next");
    answer["result"]["keys"][1]
        .as_object_mut()
        .unwrap()
        .remove("state");
    let expected = [
        (SECOND.into(), Some(SenderKeyState::Other("next".into()))),
        (FIRST.into(), None),
    ];
    assert_eq!(ids(&answer), expected);
}

#[test]
fn the_acknowledgement_is_the_recorded_one() {
    let recorded = json(sample!("push-auth-v1/sender-key-ack.json"));
    assert_eq!(recorded["method"], SENDER_KEY_ACK);
    let params = acknowledged_keys(&[FIRST, SECOND], None, &[]).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&params).unwrap(),
        recorded["params"]
    );
    assert_eq!(acknowledged_keys::<&str>(&[], None, &[]), None);
    assert_eq!(read_sender_key_ack(&bytes(&recorded)).unwrap(), SECOND);
    for strange in [
        value!({}),
        value!({"sealWith": "Ada"}),
        value!({"sealWith": null}),
    ] {
        assert!(read_sender_key_ack(&bytes(&strange)).is_err(), "{strange}");
    }
}

#[test]
fn the_recorded_refusals_are_known() {
    let code = |sample: &str| -> SenderKeyRefusal {
        let code = json(sample)["error"]["code"].as_str().unwrap().to_owned();
        code.into()
    };
    assert_eq!(
        code(sample!("push-auth-v1/sender-keys-vault-outage.json")),
        SenderKeyRefusal::Unavailable
    );
    assert_eq!(
        code(sample!("push-auth-v1/sender-key-ack-unknown.json")),
        SenderKeyRefusal::UnknownKey
    );
}

/// Each of them is one that has gone out, with what the computer has said to it.
fn recorded(name: &str) -> (Value, Value) {
    let all = [
        (
            "with",
            sample!("push-sender-keys-v2/ack-with-seal-key.json"),
        ),
        (
            "another",
            sample!("push-sender-keys-v2/ack-another-seal-key.json"),
        ),
        (
            "without",
            sample!("push-sender-keys-v2/ack-without-seal-key.json"),
        ),
        (
            "length",
            sample!("push-sender-keys-v2/ack-seal-key-wrong-length.json"),
        ),
        (
            "uppercase",
            sample!("push-sender-keys-v2/ack-seal-key-uppercase.json"),
        ),
        (
            "zeros",
            sample!("push-sender-keys-v2/ack-seal-key-all-zeros.json"),
        ),
    ];
    let (_, sample) = all.into_iter().find(|(its, _)| *its == name).unwrap();
    let whole = json(sample);
    assert_eq!(whole["method"], SENDER_KEY_ACK);
    (whole["params"].clone(), whole)
}

#[test]
fn an_acknowledgement_with_the_phones_key_is_the_recorded_one_byte_by_byte() {
    for (name, digits) in [
        ("with", Some("a1")),
        ("another", Some("b2")),
        ("without", None),
    ] {
        let (params, answer) = recorded(name);
        let key = digits.map(|digits| digits.repeat(32));
        let ours = acknowledged_keys(&[FIRST], key.as_deref(), &[]).unwrap();
        assert_eq!(ours, params.to_string(), "{name}");
        assert_eq!(read_sender_key_ack(&bytes(&answer)).unwrap(), FIRST);
    }
    // Written out once, so that nothing depends on how JSON is put together here.
    assert_eq!(
        acknowledged_keys(&[FIRST], Some(&"a1".repeat(32)), &[]).unwrap(),
        format!(
            r#"{{"keyIds":["{FIRST}"],"sealKey":"{}"}}"#,
            "a1".repeat(32)
        )
    );
}

/// The computer would refuse all of it, and the earlier acknowledgement would stand without anybody knowing.
#[test]
fn what_the_computer_refuses_as_a_key_is_never_sent() {
    for name in ["length", "uppercase", "zeros"] {
        let (params, answer) = recorded(name);
        let key = params["sealKey"].as_str().unwrap();
        assert!(!is_seal_key(key), "{name}");
        assert_eq!(acknowledged_keys(&[FIRST], Some(key), &[]), None, "{name}");
        let code = answer["error"]["code"].as_str().unwrap().to_owned();
        assert_eq!(
            SenderKeyRefusal::from(code),
            SenderKeyRefusal::Other("invalid_params".into())
        );
        assert!(read_sender_key_ack(&bytes(&answer)).is_err(), "{name}");
    }
    assert!(is_seal_key(&"a1".repeat(32)));
}

#[test]
fn only_a_computer_that_says_so_hears_the_phones_key() {
    let takes = |answer: &Value| read_sender_keys(&bytes(answer)).unwrap().takes_seal_key;
    let recorded = json(sample!("push-sender-keys-v2/sender-keys.json"));
    assert!(takes(&recorded));
    // An older one.
    assert!(!takes(&json(sample!(
        "push-auth-v1/sender-keys-current.json"
    ))));
    for (members, expected) in [
        (value!(["secretIds", "sealKey"]), true),
        (value!([7, null, {"a": 1}, "sealKey"]), true),
        (value!([]), false),
        (value!(["secretIds", "sealkey"]), false),
        // The keys are good all the same.
        (value!("sealKey"), false),
        (value!({"sealKey": true}), false),
        (value!(null), false),
    ] {
        let mut answer = recorded.clone();
        answer["result"]["ack_members"] = members.clone();
        assert_eq!(takes(&answer), expected, "{members}");
        assert_eq!(ids(&answer).len(), 1);
    }
}

#[test]
fn the_ids_of_the_secrets_stand_beside_their_keys_and_only_there() {
    let id = |digits: &str| digits.repeat(8);
    let of = |key: &str, secret: &str| (key.to_owned(), secret.to_owned());
    let key = "a1".repeat(32);
    let both = [of(SECOND, &id("cd")), of(FIRST, &id("ab"))];
    assert_eq!(
        acknowledged_keys(&[FIRST, SECOND], Some(&key), &both).unwrap(),
        format!(
            r#"{{"keyIds":["{FIRST}","{SECOND}"],"sealKey":"{key}","secretIds":{{"{SECOND}":"{}","{FIRST}":"{}"}}}}"#,
            id("cd"),
            id("ab")
        )
    );
    // The computer would refuse all of it, and the keys with it.
    for wrong in [
        of(SECOND, &id("ab")),
        of(FIRST, &id("AB")),
        of(FIRST, "ab"),
        of(FIRST, ""),
    ] {
        assert_eq!(acknowledged_keys(&[FIRST], None, &[wrong]), None);
    }
}

#[test]
fn a_computer_says_whether_it_seals_with_a_secret() {
    let mut answer = json(sample!("push-sender-keys-v2/sender-keys.json"));
    let takes = |answer: &Value| {
        let read = read_sender_keys(&bytes(answer)).unwrap();
        (read.takes_seal_key, read.takes_secret_ids)
    };
    assert_eq!(takes(&answer), (true, false));
    answer["result"]["ack_members"] = value!(["sealKey", "secretIds"]);
    assert_eq!(takes(&answer), (true, true));
    answer["result"]["ack_members"] = value!(["secretIds"]);
    assert_eq!(takes(&answer), (false, true));
}

/// The same phone at a computer whose vault has a secret for each phone.
#[test]
fn the_recorded_words_about_secrets_are_ours_byte_by_byte() {
    let answer = json(sample!("push-sender-keys-v3/sender-keys.json"));
    let named = read_sender_keys(&bytes(&answer)).unwrap();
    assert!(named.takes_seal_key && named.takes_secret_ids);
    let names: Vec<String> = named.keys.iter().map(|key| key.id.clone()).collect();
    let key = "a1".repeat(32);
    let secret = [(names[0].clone(), "c3".repeat(8))];
    for (sample, secrets) in [
        (
            sample!("push-sender-keys-v3/ack-with-secret-id.json"),
            &secret[..],
        ),
        (
            sample!("push-sender-keys-v3/ack-without-secret-ids.json"),
            &[],
        ),
    ] {
        let whole = json(sample);
        let ours = acknowledged_keys(&names, Some(&key), secrets).unwrap();
        assert_eq!(ours, whole["params"].to_string());
        assert_eq!(read_sender_key_ack(&bytes(&whole)).unwrap(), names[0]);
    }
    // What that computer refuses never goes out. The fourth recorded refusal, `secretIds` as a list, can't be written with these types.
    for sample in [
        sample!("push-sender-keys-v3/ack-secret-of-a-key-not-held.json"),
        sample!("push-sender-keys-v3/ack-secret-id-wrong-length.json"),
        sample!("push-sender-keys-v3/ack-secret-id-uppercase.json"),
    ] {
        let whole = json(sample);
        assert_eq!(whole["error"]["code"], "invalid_params");
        let ids: Vec<&str> = (whole["params"]["keyIds"].as_array().unwrap().iter())
            .map(|id| id.as_str().unwrap())
            .collect();
        let secrets: Vec<(String, String)> = (whole["params"]["secretIds"].as_object().unwrap())
            .iter()
            .map(|(key, secret)| (key.clone(), secret.as_str().unwrap().to_owned()))
            .collect();
        assert!(!secrets.is_empty());
        assert_eq!(acknowledged_keys(&ids, Some(&key), &secrets), None);
        assert!(acknowledged_keys(&ids, Some(&key), &[]).is_some());
    }
}
