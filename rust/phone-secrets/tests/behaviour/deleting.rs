//! "Delete": the vault's statement against the card, one signature, one send.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use phone_signed::{Clock, DeleteStatement, Now, Pairing, PublicKey, SignsAs};

use crate::{recorded::sample, support::*};

const ENDS: Millis = NOW + 10 * MINUTE;

/// What the vault would write for this secret. The names stand in their order, as canonical JSON has them.
fn statement(name: &str, versions: Option<Value>) -> Value {
    let secret = json!({"incarnation": incarnation(1), "kind": "agent_api_key", "name": name});
    let request = format!("01HF7YAT00{:016}", 1);
    match versions {
        None => json!({
            "member_id": vault(0), "request_expires_at_ms": ENDS, "request_id": request, "secret": secret,
            "v": "ck-secret-delete-statement/v1",
        }),
        Some(items) => json!({
            "all_computers": true, "items": items, "member_id": vault(0), "request_expires_at_ms": ENDS,
            "request_id": request, "secret": secret, "v": "ck-secret-delete-statement/v2",
        }),
    }
}

fn asked(statement: &Value) -> Vec<u8> {
    answer(json!({
        "status": "approval_required", "request_id": statement["request_id"],
        "statement_b64url": URL_SAFE_NO_PAD.encode(statement.to_string()), "expires_at_ms": ENDS,
    }))
}

fn question(all: &Secrets) -> DeleteQuestion {
    match all.sheet() {
        Some(Sheet::Delete(question)) => question,
        other => panic!("no question: {other:?}"),
    }
}

/// The tap on "Delete", and what the vault says to it.
fn taps(all: &mut Secrets, says: &[u8]) -> SheetId {
    let sheet = all
        .press_delete(&card(all, "github").key)
        .expect("it's offered");
    assert_eq!(card(all, "github").delete, Delete::Checking);
    let call = only_call(&all.orders(), "secret.delete");
    assert_eq!(params(&call), json!({"name": "github"}));
    ends(all, &call, says);
    sheet
}

fn signing_key() -> SigningKey {
    SigningKey::from_slice(&[7; 32]).unwrap()
}

fn signed(statement: &DeleteStatement) -> String {
    let key = signing_key();
    let public = PublicKey::new(key.verifying_key().to_encoded_point(false).as_bytes()).unwrap();
    let pairing = Pairing::new(&"1".repeat(32)).unwrap();
    let by = SignsAs {
        key: public.fingerprint(),
        pairing: Some(&pairing),
        session: None,
    };
    let now = Now {
        ms: NOW,
        by: Clock::Computer,
    };
    let to_sign = statement.prepare(by, now).unwrap();
    let signature: Signature = key.sign(to_sign.bytes());
    to_sign
        .params(signature.to_der().as_bytes(), &public)
        .unwrap()
}

/// The person says yes, and the delete goes out.
fn confirms(all: &mut Secrets, sheet: SheetId) -> Call {
    all.confirm(sheet);
    let orders = all.orders();
    let [Order::Sign(id, statement)] = &orders[..] else {
        panic!("nothing to sign: {orders:?}");
    };
    assert_eq!(*id, sheet);
    // A second yes changes nothing.
    all.confirm(sheet);
    assert_eq!(all.orders(), []);
    all.signed(sheet, Ok(signed(statement)));
    assert_eq!(card(all, "github").delete, Delete::Deleting);
    only_call(&all.orders(), "secret.delete")
}

/// The recorded statement gives the recorded envelope, byte by byte.
#[test]
fn what_is_signed_is_what_the_vault_has_taken() {
    let recorded = sample("vault-wire-contract-v1/delete.result.statement.json");
    let encoded = recorded["statement_b64url"].as_str().unwrap();
    let statement = DeleteStatement::read(encoded).unwrap();
    assert_eq!(statement.name(), "key");
    let made: Value = serde_json::from_str(&signed(&statement)).unwrap();
    let taken = sample("vault-wire-contract-v1/delete.request.signed.json");
    assert_eq!(made["envelope_b64url"], taken["envelope_b64url"]);
}

/// The statement for a secret that all computers have, as the vault writes it.
#[test]
fn the_recorded_statement_for_all_computers_is_understood() {
    let recorded = sample("sync-change-sets-v1.1-1224/phone.json")["v2_statement"].clone();
    // It's recorded as an object. The vault sends its canonical bytes, and there the names stand in their order as here.
    let encoded = URL_SAFE_NO_PAD.encode(recorded.to_string());
    let statement = DeleteStatement::read(&encoded).unwrap();
    assert_eq!(statement.name(), "desktop-key");
    let versions = statement.versions().expect("on all computers");
    assert_eq!(versions.len(), recorded["items"].as_array().unwrap().len());
    assert_eq!(versions[0].item_id, recorded["items"][0]["item_id"]);
    assert_eq!(versions[0].version, recorded["items"][0]["version"]);
}

#[test]
fn a_secret_is_deleted_once_and_the_list_takes_it_away() {
    let mut all = opened(1, &list(&[secret("github"), secret("source")], &[]));
    let sheet = taps(&mut all, &asked(&statement("github", None)));
    assert_eq!(
        card(&all, "source").delete,
        Delete::NotNow(ChangeBlocked::Deleting)
    );
    assert_eq!(question(&all).everywhere, None);
    let call = confirms(&mut all, sheet);
    assert_eq!(all.sheet(), None);
    assert_eq!(
        card(&all, "source").delete,
        Delete::NotNow(ChangeBlocked::Deleting)
    );
    assert_eq!(
        card(&all, "github").keeping.works,
        Err(ChangeBlocked::Deleting)
    );
    let recorded = sample("vault-wire-contract-v1/delete.result.json");
    ends(&mut all, &call, recorded.to_string().as_bytes());
    assert_eq!(ended(&all), [Ended::Deleted]);
    assert_eq!(card(&all, "github").delete, Delete::Deleting);
    has_list(&mut all, &list(&[secret("source")], &[]));
    assert_eq!(shown(&all).cards.len(), 1);
    assert_eq!(card(&all, "source").delete, Delete::Offered);
}

#[test]
fn all_computers_lose_a_secret_that_they_share() {
    let items = json!([
        {"item_id": "a".repeat(32), "version": 1}, {"item_id": "b".repeat(32), "version": 4},
    ]);
    let synced = |items: &Value| with(secret("github"), json!({"sync": {"items": items}}));
    let mut all = opened(1, &list(&[synced(&items)], &[]));
    taps(&mut all, &asked(&statement("github", Some(items.clone()))));
    assert_eq!(question(&all).everywhere, Some(2));

    // Somebody has saved another version since the card was read.
    let other = json!([{"item_id": "a".repeat(32), "version": 2}, {"item_id": "b".repeat(32), "version": 4}]);
    let mut all = opened(1, &list(&[synced(&other)], &[]));
    taps(&mut all, &asked(&statement("github", Some(items.clone()))));
    assert_eq!(
        (all.sheet(), ended(&all)),
        (None, vec![Ended::NotDeletedChanged])
    );

    // The versions aren't on every card. Then they only have to be a set that a vault can write.
    let mut all = opened(1, &github(&[], &[]));
    taps(&mut all, &asked(&statement("github", Some(items))));
    assert_eq!(question(&all).everywhere, Some(2));
}

/// Whatever isn't as on the card, or isn't known: nothing is asked, and the list is read anew.
#[test]
fn a_statement_about_something_else_is_never_signed() {
    let good = || statement("github", None);
    let secret = |more: Value| with(good()["secret"].clone(), more);
    let one = json!({"item_id": "a".repeat(32), "version": 1});
    let bad = [
        with(good(), json!({"member_id": vault(1)})),
        with(good(), json!({"secret": secret(json!({"name": "gitlab"}))})),
        with(
            good(),
            json!({"secret": secret(json!({"kind": "site_login"}))}),
        ),
        with(
            good(),
            json!({"secret": secret(json!({"incarnation": incarnation(2)}))}),
        ),
        with(good(), json!({"v": "ck-secret-delete-statement/v3"})),
        with(good(), json!({"z": 1})),
        with(good(), json!({"request_expires_at_ms": ENDS + 1})),
        with(
            statement("github", Some(json!([one]))),
            json!({"all_computers": false}),
        ),
        statement("github", Some(json!([]))),
        statement("github", Some(json!([one, one]))),
    ];
    for statement in bad {
        let mut all = opened(1, &github(&[], &[]));
        taps(&mut all, &asked(&statement));
        assert_eq!(all.sheet(), None, "{statement}");
        assert_eq!(ended(&all), [Ended::NotDeletedChanged], "{statement}");
        let orders = all.orders();
        assert_eq!(orders.len(), 1, "{orders:?}");
        let _ = only_call(&orders, "secret.list");
    }
}

#[test]
fn a_card_that_changes_ends_the_question_and_the_signature() {
    let other = || with(secret("github"), json!({"incarnation": incarnation(2)}));
    let mut all = opened(1, &github(&[], &[]));
    let sheet = taps(&mut all, &asked(&statement("github", None)));
    all.confirm(sheet);
    let orders = all.orders();
    let [Order::Sign(_, to_sign)] = &orders[..] else {
        panic!("nothing to sign");
    };
    looks_again(&mut all, &list(&[other()], &[]));
    assert_eq!(all.sheet(), None);
    all.signed(sheet, Ok(signed(to_sign)));
    assert_eq!(all.orders(), []);
}

#[test]
fn a_delete_that_never_left_says_what_was_in_its_way() {
    for (end, why) in [
        (End::NotSent, Why::NotReached),
        (End::NotStored, Why::NotWritten),
    ] {
        let mut all = opened(1, &github(&[], &[]));
        let sheet = taps(&mut all, &asked(&statement("github", None)));
        let call = confirms(&mut all, sheet);
        all.ended(call.id, end, clocks(NOW));
        assert_eq!(ended(&all), [Ended::NotDeleted(why)]);
    }
}

/// Nobody knows whether it arrived. It doesn't go again, and the list says how it is.
#[test]
fn after_a_lost_answer_the_list_decides() {
    let ends_with = |body: &[u8]| {
        let mut all = opened(1, &github(&[], &[]));
        let sheet = taps(&mut all, &asked(&statement("github", None)));
        let call = confirms(&mut all, sheet);
        all.ended(call.id, End::NotKnown, clocks(NOW));
        assert_eq!(card(&all, "github").delete, Delete::NotKnown);
        let orders = all.orders();
        assert_eq!(calls(&orders, "secret.delete"), []);
        ends(&mut all, &only_call(&orders, "secret.list"), body);
        ended(&all)
    };
    assert_eq!(ends_with(&list(&[], &[])), [Ended::Deleted]);
    assert_eq!(
        ends_with(&github(&[], &[])),
        [Ended::NotConfirmedStillThere]
    );
    // Another life of the same name. The one that the person had in front of them is gone.
    let other = with(secret("github"), json!({"incarnation": incarnation(2)}));
    assert_eq!(ends_with(&list(&[other], &[])), [Ended::Deleted]);
    assert_eq!(
        ends_with(&list(&[json!({"name": 1})], &[])),
        [Ended::NotKnown]
    );
}

#[test]
fn a_signed_delete_never_goes_a_second_time() {
    let mut all = opened(1, &github(&[], &[]));
    let sheet = taps(&mut all, &asked(&statement("github", None)));
    let call = confirms(&mut all, sheet);
    ends(&mut all, &call, &refusal("phone_not_registered"));
    assert_eq!(ended(&all), [Ended::NotDeleted(Why::NotRegistered)]);
    assert!(all.orders().contains(&Order::Register(key(0))));
    all.registered(&key(0), Ok(()), clocks(NOW));
    assert_eq!(calls(&all.orders(), "secret.delete"), []);
}

#[test]
fn each_refusal_has_its_reason() {
    let first = |code: &str| {
        let mut all = opened(1, &github(&[], &[]));
        taps(&mut all, &refusal(code));
        assert_eq!(all.sheet(), None);
        ended(&all).remove(0)
    };
    assert_eq!(
        first("sync_conflict_unresolved"),
        Ended::NotDeleted(Why::DifferentVersions)
    );
    let second = |versions: Option<Value>, code: &str| {
        let mut all = opened(1, &github(&[], &[]));
        let sheet = taps(&mut all, &asked(&statement("github", versions)));
        let call = confirms(&mut all, sheet);
        ends(&mut all, &call, &refusal(code));
        ended(&all).remove(0)
    };
    let items = json!([{"item_id": "a".repeat(32), "version": 1}]);
    assert_eq!(second(None, "statement_outdated"), Ended::NotDeletedChanged);
    assert_eq!(second(Some(items), "not_found"), Ended::NotDeletedChanged);
    assert_eq!(
        second(None, "not_found"),
        Ended::NotDeleted(Why::Other(Some(text("not_found"))))
    );
    let mut all = opened(1, &github(&[], &[]));
    let sheet = taps(&mut all, &asked(&statement("github", None)));
    all.confirm(sheet);
    let _ = all.orders();
    all.signed(sheet, Err(NotSigned::NotVerified));
    assert_eq!(ended(&all), [Ended::NotDeletedNotVerified]);
    assert_eq!(card(&all, "github").delete, Delete::Offered);
}
