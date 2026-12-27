//! What must never be seen: what the passkey gives, the recovery key and the words.

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD_NO_PAD, URL_SAFE_NO_PAD};
use cortexkit_recovery_file::{RecoveryKey, encode_words};
use phone_recovery::opening::{self, ChooseEnd, Opening};
use phone_recovery::{Event, LockingValue};

use crate::support::{Passkey, Vault, asked, hex, sent, studio, unb64};

/// Every way in which some bytes could stand in a text by accident.
pub fn traces(secret: &[u8]) -> Vec<String> {
    let mut all = vec![hex(&secret[..12]), hex(&secret[..12]).to_uppercase()];
    let list: Vec<String> = secret[..6].iter().map(u8::to_string).collect();
    all.push(list.join(", "));
    all.push(list.join(","));
    for start in 0..3 {
        // Whatever stands before it, one of the three begins at a full group of four letters.
        let part = &secret[start..start + 15];
        all.push(URL_SAFE_NO_PAD.encode(part));
        all.push(STANDARD_NO_PAD.encode(part));
    }
    all
}

/// The same for a recovery key, with its words.
pub fn traces_of_a_key(key: &RecoveryKey) -> Vec<String> {
    let mut all = traces(key.expose());
    let text = encode_words(key);
    let words: Vec<&str> = text.expose().split(' ').collect();
    all.push(words[..2].join(" "));
    all.push(format!("{:?}, {:?}", words[0], words[1]));
    all
}

#[test]
fn the_traces_are_found_where_they_are() {
    let secret: Vec<u8> = (40..72).collect();
    let texts = [
        format!("{secret:?}"),
        hex(&secret),
        URL_SAFE_NO_PAD.encode([&[1], &secret[..]].concat()),
        URL_SAFE_NO_PAD.encode([&[1, 2], &secret[..]].concat()),
        STANDARD_NO_PAD.encode(&secret),
    ];
    for text in texts {
        assert!(
            traces(&secret).iter().any(|trace| text.contains(trace)),
            "{text}"
        );
    }
}

#[test]
fn no_debug_text_and_no_line_in_the_store_has_a_secret() {
    let passkey = Passkey::new(1);
    let (mut phone, mut vault, _) = asked();
    let statement = &vault.requests.values().next().expect("one").statement;
    let statement = cortexkit_recovery_file::Statement::from_bytes(statement).unwrap();
    let value = passkey.value(&statement.evaluated_prf_input().unwrap());
    let mut secrets = traces(&value);
    secrets.extend(traces_of_a_key(&vault.recovery));

    let mut texts = vec![format!("{:?}", LockingValue::new(value.clone()))];
    let end = passkey.gives(&statement.evaluated_prf_input().unwrap());
    texts.push(format!("{:?}", Event::Passkey(asked_id(), end)));
    phone.makes_and_approves(&passkey);
    let look = |phone: &crate::support::Phone, texts: &mut Vec<String>| {
        texts.push(format!("{:?}", phone.making.page()));
        texts.push(format!("{:?}", phone.store));
        texts.extend(phone.store.values().map(|kept| kept.content.clone()));
        texts.push(format!("{:?}", phone.actions));
    };
    look(&phone, &mut texts);
    let (id, call) = phone.sent_once();
    texts.push(call.params.clone());
    phone.is_answered(id, &vault.seals(&call.params, phone.now.real));
    look(&phone, &mut texts);
    phone.saves();
    look(&phone, &mut texts);
    for text in &texts {
        for secret in &secrets {
            assert!(!text.contains(secret), "{secret} in {text}");
        }
    }
    // What isn't secret but a permission doesn't belong into a log either.
    let signature = "signature_b64url";
    assert!(call.params.contains(signature));
    assert!(!format!("{call:?}").contains(signature));
}

/// A number for an event that is only printed.
fn asked_id() -> phone_recovery::PasskeyId {
    let (mut phone, ..) = asked();
    phone.touches(phone_recovery::Touch::Make);
    phone.asked_for().id
}

#[test]
fn the_words_are_only_in_the_page_and_go_with_it() {
    let passkey = Passkey::new(1);
    let (mut phone, mut vault, _, id, call) = sent(&passkey);
    phone.is_answered(id, &vault.seals(&call.params, phone.now.real));
    let (_, file) = phone.saves();
    let now = phone.now;
    let mut opening = Opening::new(now);
    let mut texts = Vec::new();
    let opening::Action::ChooseFile(id) = opening.handle(opening::Event::Choose, now).remove(0)
    else {
        panic!("a dialog");
    };
    let event = opening::Event::Chosen(id, ChooseEnd::File(file.bytes().to_vec()));
    texts.push(format!("{event:?}"));
    let actions = opening.handle(event, now);
    texts.push(format!("{actions:?}"));
    let opening::Action::AskPasskey(ask) = &actions[0] else {
        panic!("a passkey");
    };
    let event = opening::Event::Passkey(ask.id, passkey.gives(&ask.input));
    texts.push(format!("{event:?}"));
    texts.push(format!("{:?}", opening.handle(event, now)));
    let page = opening.page();
    texts.push(format!("{page:?}"));
    texts.push(format!("{page:#?}"));
    let opening::Page::Words { words, .. } = page else {
        panic!("the words");
    };
    let right = encode_words(&Vault::new(&studio(), 0x42).recovery);
    assert!(words.list().eq(right.expose().split(' ')));
    let mut secrets = traces_of_a_key(&vault.recovery);
    secrets.extend(traces(&passkey.value(&ask.input)));
    for text in &texts {
        for secret in &secrets {
            assert!(!text.contains(secret), "{secret} in {text}");
        }
    }
    // The screen has the last copy now. When it lets go of it, the words are wiped.
    assert_eq!(Arc::strong_count(&words), 2);
    opening.handle(opening::Event::Back, now);
    assert_eq!(Arc::strong_count(&words), 1);
}

/// The value is wiped as soon as the file was opened or given up, so a later look into the machine finds no use of it: after
/// a restart in the same place the passkey has to be asked again.
#[test]
fn what_is_stored_opens_nothing_by_itself() {
    let passkey = Passkey::new(1);
    let (mut phone, mut vault, _, id, call) = sent(&passkey);
    let reply = vault.seals(&call.params, phone.now.real);
    phone.is_answered(id, &reply);
    let kept = phone.store.values().next().expect("a line").content.clone();
    let kept: serde_json::Value = serde_json::from_str(&kept).unwrap();
    // The file is there, and nothing that opens it: every other member is one of these.
    assert_eq!(kept["file"]["bytes_b64url"], reply["result"]["file_b64url"]);
    assert_eq!(unb64(&kept["file"]["credential_b64url"]), passkey.id);
    let names: Vec<&String> = kept.as_object().unwrap().keys().collect();
    assert_eq!(
        names,
        [
            "card", "key", "expires", "written", "aged", "params", "file"
        ]
    );
    let names: Vec<&String> = kept["file"].as_object().unwrap().keys().collect();
    assert_eq!(
        names,
        ["bytes_b64url", "name", "was_opened", "credential_b64url"]
    );
    assert!(kept["params"].is_null(), "the request has done its work");
}
