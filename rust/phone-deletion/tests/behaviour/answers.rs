//! What the account answers to the wish: every recorded answer, and what the page says to it.

use phone_deletion::{Action, Apple, Event, Line, Step};
use phone_devices::{
    AppleRevocation, DeletionError, DeletionRequestStatus, TerminalReason, deletion_asked,
    deletion_looked_at,
};
use serde_json::Value;

use crate::support::*;

const RECORDED: &str =
    include_str!("../../../phone-devices/fixtures/account-deletion/account.json");

fn reply(name: &str) -> (u16, Option<String>, String) {
    let recorded: Value = serde_json::from_str(RECORDED).unwrap();
    let mut all = recorded["cases"].as_array().unwrap().iter();
    let reply = &all.find(|its| its["name"] == name).expect(name)["reply"];
    let retry_after = reply["headers"]["retry-after"].as_str().map(str::to_owned);
    let status = u16::try_from(reply["status"].as_u64().unwrap()).unwrap();
    (
        status,
        retry_after,
        reply["body"].as_str().unwrap().to_owned(),
    )
}

/// The page after the account has given this recorded answer.
fn after(name: &str) -> (Phone, Vec<Action>) {
    let (status, retry_after, body) = reply(name);
    let end = deletion_asked(status, retry_after.as_deref(), body.as_bytes());
    let mut phone = Phone::ready();
    let call = phone.holds();
    let actions = phone.is_told(call, end);
    (phone, actions)
}

#[test]
fn every_recorded_answer_to_the_wish_has_its_own_word() {
    for (name, apple) in [
        ("request-pending", Apple::Offered),
        ("request-repeat-same-attestation", Apple::Offered),
        ("request-apple-second-call", Apple::Ready),
        ("computer-deletion-request", Apple::Nothing),
    ] {
        let (phone, actions) = after(name);
        assert_eq!(phone.step(), Step::Asked { apple }, "{name}");
        assert!(matches!(actions[..], [Action::Pending(_)]), "{name}");
    }
    let (phone, _) = after("request-org-admin-required");
    assert_eq!(phone.step(), Step::OnlyAdmin);
    let (phone, _) = after("request-approval-unavailable");
    assert!(
        matches!(phone.step(), Step::Hold { .. }),
        "it can be held once more"
    );
    assert_eq!(phone.page().line, Some(Line::NotNow { wait_s: 60 }));
    let (phone, _) = after("request-step-up-required");
    assert!(matches!(phone.step(), Step::SignIn { .. }));
    assert_eq!(phone.page().line, Some(Line::SignInAgain));
    let (phone, _) = after("request-rate-limited");
    assert_eq!(phone.step(), Step::Overview);
    let again_at = phone.now.real + 75_355 * SECOND;
    assert_eq!(phone.page().line, Some(Line::TooManyRequests { again_at }));
    // Both are the end of the account.
    for name in ["request-erasing", "request-account-deleted"] {
        let (phone, actions) = after(name);
        assert_eq!(actions, [Action::AccountEnded], "{name}");
        assert_eq!(phone.asking.page(), None);
    }
}

#[test]
fn every_recorded_answer_to_a_look_is_read() {
    let looks = |name: &str| {
        let (status, _, body) = reply(name);
        deletion_looked_at(status, body.as_bytes())
    };
    let pending = looks("person-read-pending").unwrap();
    assert_eq!(pending.apple_revocation, AppleRevocation::Ready);
    assert!(pending.deletion.unwrap().cancel_reason.is_none());
    let cancelled = looks("person-read-cancelled").unwrap();
    assert!(cancelled.deletion.unwrap().cancel_reason.is_some());
    assert_eq!(looks("person-read-null").unwrap().deletion, None);
    let gone = DeletionError::Terminal(TerminalReason::AccountDeleted);
    assert_eq!(looks("person-read-account-deleted"), Err(gone));
}

/// The recorded ends of the sign-in for it: the proof that comes out is the one that goes with the request.
#[test]
fn the_recorded_sign_in_leads_to_the_button() {
    for name in ["completed-verify", "completed-poll"] {
        let (_, _, body) = reply(name);
        let body: Value = serde_json::from_str(&body).unwrap();
        let account = match name {
            "completed-verify" => "01VPE31M48DVYXCTTN8QJ6094W",
            _ => "01KDY02188DE1E710000000007",
        };
        let mut phone = Phone::new();
        let (asking, _) = phone_deletion::Asking::new(account.to_owned(), None, phone.now);
        phone.asking = asking;
        phone.opens();
        let actions = phone.does(Event::SignIn(mail()));
        let begun =
            serde_json::json!({"status": "sent", "login_handle": HANDLE, "expires_in": 600});
        phone.says(&actions, &begun);
        let code = phone_join::Secret::new("89464549");
        let actions = phone.does(Event::EnterCode(code));
        phone.says(&actions, &body);
        phone.holds();
        let pass = &phone.requests[0].1;
        assert_eq!(pass.proof.expose(), body["attestation"].as_str().unwrap());
        assert_eq!(pass.token.expose(), body["account_jwt"].as_str().unwrap());
    }
}

#[test]
fn the_answers_that_arent_recorded_have_a_word_too() {
    let after = |status: u16, body: &str| {
        let mut phone = Phone::ready();
        let call = phone.holds();
        phone.is_told(call, deletion_asked(status, None, body.as_bytes()));
        phone
    };
    // The way isn't open to this account yet.
    let phone = after(404, r#"{"error":"not_found"}"#);
    assert_eq!(phone.page().line, Some(Line::NotAvailable));
    assert_eq!(phone.step(), Step::Overview);
    let phone = after(426, "");
    assert_eq!(phone.page().line, Some(Line::AppTooOld));
    let phone = after(400, r#"{"error":"bad_request"}"#);
    assert_eq!(phone.page().line, Some(Line::Refused));
    // The token of the sign-in isn't taken. Only another one helps.
    let phone = after(401, r#"{"error":"unauthorized"}"#);
    assert_eq!(phone.page().line, Some(Line::SignInAgain));
    // Nobody has said whether it has arrived.
    for (status, body) in [(500, ""), (200, "<html>"), (200, r#"{"status":"pending"}"#)] {
        let phone = after(status, body);
        assert!(
            matches!(phone.step(), Step::Sending { .. }),
            "{status} {body}"
        );
    }
    let end = deletion_asked(200, None, reply("request-pending").2.as_bytes()).unwrap();
    assert_eq!(end.status, DeletionRequestStatus::Pending);
}
