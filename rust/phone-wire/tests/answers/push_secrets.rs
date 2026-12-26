use phone_wire::{RefusalClass, SECRETS_READ, VaultCode, VaultReply, read_push_secrets};
use serde_json::{Value, json as value};

use super::{bytes, json, sample};

/// Everything that the vault has recorded for this operation: the name of the case, what was asked, and the answer.
fn recorded() -> Vec<(String, Value, Value)> {
    let whole = json(sample!("push-secret-v1/cases.json"));
    let cases = whole["cases"].as_array().unwrap().iter();
    let ours = cases.filter(|case| case["request"]["method"] == SECRETS_READ);
    ours.map(|case| {
        let name = case["case"].as_str().unwrap().to_owned();
        (
            name,
            case["request"]["params"].clone(),
            case["reply"].clone(),
        )
    })
    .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The keys with their secrets, or `None` when the answer isn't one. An error may never have a word of it.
fn read(answer: &Value) -> Option<Vec<(String, String)>> {
    match read_push_secrets(&bytes(answer)) {
        Ok(VaultReply::Done(secrets)) => {
            let secrets = secrets.into_iter();
            Some(secrets.map(|its| (its.key_id, hex(&*its.secret))).collect())
        }
        Ok(VaultReply::Refused(_)) => panic!("a refusal"),
        Err(error) => {
            let said = format!("{error} {error:?}");
            assert!(
                !said.contains(SECRET) && !said.contains(&SECRET[..12]),
                "{said}"
            );
            None
        }
    }
}

const KEY: &str = "67bae02a79edbd95";
const SECRET: &str = "oyO7-gQHxoERTUCe770iibeQM3qa5RdYfuuLtykn-fM";

#[test]
fn every_recorded_answer_is_read() {
    // What each secret is, the recording says a second time in another form.
    let whole = json(sample!("push-secret-v1/cases.json"));
    let known: Vec<(String, String, String)> = (whole["derivation"].as_array().unwrap().iter())
        .map(|its| {
            let text = |name: &str| its[name].as_str().unwrap().to_owned();
            (text("key_id"), text("psk_b64url"), text("psk_hex"))
        })
        .collect();
    let (mut answers, mut secrets, mut refusals) = (0, 0, 0);
    for (name, params, reply) in recorded() {
        if name.contains("refused") {
            refusals += 1;
            if name == "secrets_refused_named_phone" {
                // The answer isn't one at all, because nobody may name a phone. The app sends no parameters.
                assert_ne!(params, value!({}));
                continue;
            }
            let Ok(VaultReply::Refused(refused)) = read_push_secrets(&bytes(&reply)) else {
                panic!("{name}");
            };
            assert_eq!(refused.class, Some(RefusalClass::Permanent));
            assert!(matches!(
                refused.code,
                VaultCode::NotFound | VaultCode::PhoneNotRegistered
            ));
            continue;
        }
        assert_eq!(params, value!({}), "{name}");
        answers += 1;
        let listed = reply["result"]["secrets"].as_array().unwrap();
        let expected: Vec<(String, String)> = (listed.iter())
            .map(|its| {
                let known = known
                    .iter()
                    .find(|(key, letters, _)| its["key_id"] == **key && its["psk"] == **letters);
                let (key, _, digits) = known.expect("the recording lists it");
                (key.clone(), digits.clone())
            })
            .collect();
        secrets += expected.len();
        assert_eq!(read(&reply), Some(expected), "{name}");
    }
    assert_eq!((answers, secrets, refusals), (6, 6, 5));
}

#[test]
fn an_answer_that_isnt_exactly_in_its_form_is_none() {
    let good = |psk: &str| value!({"result": {"secrets": [{"key_id": KEY, "psk": psk}]}});
    assert_eq!(read(&good(SECRET)).unwrap().len(), 1);
    let last = |letter: char| format!("{}{letter}", &SECRET[..42]);
    for psk in [
        format!("{SECRET}="),
        SECRET[..42].to_owned(),
        format!("{SECRET}A"),
        // The ordinary base64, which isn't for names and addresses.
        SECRET.replace('-', "+"),
        // The same 32 bytes, with something in the two bits that are left over.
        last('N'),
        last('P'),
        SECRET.replacen('o', " ", 1),
        String::new(),
    ] {
        assert_eq!(read(&good(&psk)), None, "{psk}");
    }
    let entry = value!({"key_id": KEY, "psk": SECRET});
    let other = value!({"key_id": "4969893a6e6d46f7", "psk": SECRET});
    for secrets in [
        value!([entry, entry]),
        value!([other, {"key_id": KEY, "psk": "short"}]),
        value!([other, {"key_id": KEY.to_uppercase(), "psk": SECRET}]),
        value!([{"key_id": KEY[1..], "psk": SECRET}]),
        value!([{"key_id": KEY}]),
        value!([{"psk": SECRET}]),
        value!([[KEY, SECRET]]),
        value!([{"key_id": KEY, "psk": [SECRET]}]),
        value!([SECRET]),
        value!({"key_id": KEY, "psk": SECRET}),
        value!(null),
        value!(SECRET),
    ] {
        assert_eq!(read(&value!({"result": {"secrets": secrets}})), None);
    }
    assert_eq!(read(&value!({"result": {}})), None);
    assert_eq!(read(&value!(SECRET)), None);
    // A member twice, which `Value` can't have.
    let twice =
        format!(r#"{{"secrets":[{{"key_id":"{KEY}","psk":"{SECRET}","psk":"{SECRET}"}}]}}"#);
    assert!(read_push_secrets(twice.as_bytes()).is_err());
    let escaped = format!(
        r#"{{"secrets":[{{"key_id":"{KEY}","psk":"\u006f{}"}}]}}"#,
        &SECRET[1..]
    );
    assert!(read_push_secrets(escaped.as_bytes()).is_err());
}

/// A later vault may say more about a secret.
#[test]
fn a_member_that_isnt_known_costs_nothing() {
    let more = value!({"secrets": [{"key_id": KEY, "psk": SECRET, "since": 5}], "next": null});
    assert_eq!(read(&more).unwrap().len(), 1);
    assert_eq!(read(&value!({"secrets": []})), Some(Vec::new()));
}
