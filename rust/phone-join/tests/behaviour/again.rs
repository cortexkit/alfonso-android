//! Signing in once more on a phone that is in its account, for something that needs a proof.

use phone_join::{
    AccountWays, Action, Address, AgainEnd, AgainPage, AndroidAnswer, Answer, Ask, AskId, Event,
    Fresh, Now, RandomBytes, Record, Request, Route, Secret, SignInAgain, SignInWith, Trouble, Way,
};
use serde_json::{Value, json};

use crate::support::*;

const PROOF: &str = "proof-head.proof-claims.proof-signature";

fn now() -> Now {
    Now {
        steady: 5 * HOUR,
        real: 1_800_000_000_000,
    }
}

fn answer(body: Value) -> Answer {
    Answer {
        status: 200,
        retry_after: None,
        clock_ahead: None,
        body: Secret::new(body.to_string()),
    }
}

fn done() -> Answer {
    answer(json!({"status": "complete", "account_jwt": token(), "attestation": PROOF}))
}

fn request(actions: &[Action]) -> Request {
    let mut sent = actions.iter().filter_map(|action| match action {
        Action::Send(request) => Some(request.clone()),
        _ => None,
    });
    sent.next().expect("something is sent")
}

fn asked(actions: &[Action]) -> (AskId, Ask) {
    let mut asked = actions.iter().filter_map(|action| match action {
        Action::Ask(number, ask) => Some((*number, ask.clone())),
        _ => None,
    });
    asked.next().expect("Android is asked")
}

fn kept(actions: &[Action]) -> Option<Record> {
    match actions.first() {
        Some(Action::Keep(record)) => Some(record.clone()),
        _ => None,
    }
}

fn says(
    again: &mut SignInAgain,
    request: &Request,
    answer: Answer,
) -> (Vec<Action>, Option<AgainEnd>) {
    again.handle(Event::Answered(request.number, answer), now())
}

/// How the recorded first request of each way says what the sign-in is for.
#[test]
fn the_first_request_of_each_way_is_the_recorded_one() {
    let recorded = include_str!("../../fixtures/phone-replies.json");
    let recorded: Vec<Value> = serde_json::from_str(recorded).unwrap();
    let body = |name: &str| -> Value {
        let case = recorded.iter().find(|case| case["name"] == name);
        let body = case.expect(name)["request"]["body"].as_str().unwrap();
        serde_json::from_str(body).unwrap()
    };
    let random = || RandomBytes::new(RANDOM);
    for (with, route, name) in [
        (
            SignInWith::Passkey,
            Route::PasskeyStart,
            "Passkey Android deletion start",
        ),
        (
            SignInWith::Google,
            Route::GoogleStart,
            "Google Android deletion start",
        ),
        (
            SignInWith::GitHub(random()),
            Route::GitHubStart,
            "GitHub deletion start",
        ),
        (
            SignInWith::Apple(random()),
            Route::AppleStart,
            "Apple app deletion start",
        ),
    ] {
        let mut again = SignInAgain::to_delete_the_account(now());
        let (actions, _) = again.handle(Event::SignIn(with), now());
        let sent = request(&actions);
        assert_eq!(sent.route, route);
        let sent: Value = serde_json::from_str(sent.body.expose()).unwrap();
        let mut recorded = body(name);
        if recorded.get("code_challenge").is_some() {
            recorded["code_challenge"] = json!(CHALLENGE);
        }
        assert_eq!(sent, recorded, "{name}");
    }
    let mut again = SignInAgain::to_delete_the_account(now());
    let with = SignInWith::Email(Address::new(ADDRESS));
    let sent = request(&again.handle(Event::SignIn(with), now()).0);
    let sent: Value = serde_json::from_str(sent.body.expose()).unwrap();
    assert_eq!(sent, json!({"email": ADDRESS, "intent": "account_delete"}));
}

#[test]
fn each_way_ends_with_the_token_and_the_proof() {
    let fresh = |way| {
        AgainEnd::Fresh(Fresh {
            account_id: "01ACCOUNT".to_owned(),
            token: Secret::new(token()),
            proof: Secret::new(PROOF),
            way,
        })
    };
    // A mail.
    let mut again = SignInAgain::to_delete_the_account(now());
    let with = SignInWith::Email(Address::new(ADDRESS));
    let sent = request(&again.handle(Event::SignIn(with), now()).0);
    let begun = json!({"status": "sent", "login_handle": HANDLE, "expires_in": 600});
    let (actions, _) = says(&mut again, &sent, answer(begun));
    assert!(kept(&actions).is_some());
    assert!(matches!(again.page(), AgainPage::EmailCode { .. }));
    let sent = request(&again.handle(Event::EnterCode(Secret::new(MAILED)), now()).0);
    let (actions, end) = says(&mut again, &sent, done());
    assert_eq!(end, Some(fresh(Way::Email)));
    // Nothing of it is kept, least of all what has come out of it.
    assert_eq!(actions, [Action::Forget]);

    // Google's sheet.
    let mut again = SignInAgain::to_delete_the_account(now());
    let sent = request(&again.handle(Event::SignIn(SignInWith::Google), now()).0);
    let begun = json!({"login_handle": HANDLE, "nonce": NONCE, "expires_in": 600});
    let (number, _) = asked(&says(&mut again, &sent, answer(begun)).0);
    assert_eq!(again.open_ask(), Some(number));
    let google = AndroidAnswer::Google(Secret::new(ID_TOKEN));
    let sent = request(&again.handle(Event::Android(number, google), now()).0);
    let (_, end) = says(&mut again, &sent, done());
    assert_eq!(end, Some(fresh(Way::Google)));

    // A passkey.
    let mut again = SignInAgain::to_delete_the_account(now());
    let sent = request(&again.handle(Event::SignIn(SignInWith::Passkey), now()).0);
    let begun = json!({"login_handle": HANDLE, "options": {}, "expires_in": 600});
    let (number, _) = asked(&says(&mut again, &sent, answer(begun)).0);
    let passkey = AndroidAnswer::Passkey(Secret::new(PASSKEY));
    let sent = request(&again.handle(Event::Android(number, passkey), now()).0);
    let ready = json!({"status": "code_ready", "code": MAILED});
    let sent = request(&says(&mut again, &sent, answer(ready)).0);
    let (_, end) = says(&mut again, &sent, done());
    assert_eq!(end, Some(fresh(Way::Passkey)));
}

/// The person is at GitHub, and Android has closed the app meanwhile.
#[test]
fn a_new_process_goes_on_where_the_last_one_was() {
    let mut again = SignInAgain::to_delete_the_account(now());
    let with = SignInWith::GitHub(RandomBytes::new(RANDOM));
    let sent = request(&again.handle(Event::SignIn(with), now()).0);
    let begun = json!({"login_handle": HANDLE, "authorize_url": GITHUB, "expires_in": 600});
    let (actions, _) = says(&mut again, &sent, answer(begun));
    // It's written before the browser opens.
    assert!(matches!(actions[..], [Action::Keep(_), Action::Ask(..)]));
    let record = kept(&actions).unwrap();
    let later = Now {
        steady: 7 * SECOND,
        real: now().real + MINUTE,
    };
    let mut again = SignInAgain::found(record.clone(), later).expect("it goes on");
    let address = format!(
        "https://account.cortexkit.io/v1/login/app-return?login_handle={HANDLE}&code={BROWSER_CODE}"
    );
    let (actions, _) = again.handle(Event::Returned(Secret::new(address)), later);
    let sent = request(&actions);
    let used = kept(&actions).expect("that it's used up is noted");
    let (_, end) = again.handle(Event::Answered(sent.number, done()), later);
    assert!(matches!(end, Some(AgainEnd::Fresh(fresh)) if fresh.way == Way::GitHub));
    // The app ends in the moment before that. The code is spent, so the person begins anew and hears why.
    let again = SignInAgain::found(used, later).expect("there's something to say");
    let interrupted = Some(Trouble::Interrupted);
    assert!(matches!(again.page(), AgainPage::SignIn { trouble, .. } if trouble == interrupted));
    // An hour later there's nothing to go on with.
    let much_later = Now {
        steady: 0,
        real: later.real + HOUR,
    };
    assert!(SignInAgain::found(record, much_later).is_none());
}

/// The service has done something else than what it was asked for. Without the proof nothing can be asked for, so it's no success.
#[test]
fn a_sign_in_without_a_proof_is_none() {
    let mut again = SignInAgain::to_delete_the_account(now());
    let with = SignInWith::Email(Address::new(ADDRESS));
    let sent = request(&again.handle(Event::SignIn(with), now()).0);
    let begun = json!({"status": "sent", "login_handle": HANDLE, "expires_in": 600});
    says(&mut again, &sent, answer(begun));
    let sent = request(&again.handle(Event::EnterCode(Secret::new(MAILED)), now()).0);
    let without = json!({"status": "complete", "account_jwt": token(), "signin_context": CONTEXT});
    let (_, end) = says(&mut again, &sent, answer(without));
    assert_eq!(end, None);
    let trouble = Some(Trouble::DidntWork);
    assert!(matches!(again.page(), AgainPage::SignIn { trouble: its, .. } if its == trouble));
}

/// They have taken another way than the one that their account has. A second account would be the one that is deleted, and the real one
/// would stay.
#[test]
fn an_address_with_an_account_ends_it_and_no_second_account_can_be_asked_for() {
    let recorded = include_str!("../../fixtures/address-has-account.json");
    let recorded = recorded
        .replace("<login_handle>", HANDLE)
        .replace("<email_code>", MAILED);
    let recorded: Vec<Value> = serde_json::from_str(&recorded).unwrap();
    let case = |name: &str| {
        let its = recorded.iter().find(|its| its["name"] == name).expect(name);
        let text = |text: &Value| text.as_str().unwrap().to_owned();
        let answer = Answer {
            status: u16::try_from(its["status"].as_u64().unwrap()).unwrap(),
            ..answer(serde_json::from_str(&text(&its["body"])).unwrap())
        };
        (text(&its["request"]["body"]), answer)
    };
    let mut again = SignInAgain::to_delete_the_account(now());
    let with = SignInWith::Email(Address::new("known-address@example.com"));
    let sent = request(&again.handle(Event::SignIn(with), now()).0);
    let (body, begun) = case("email-start-account-delete");
    assert_eq!(sent.body.expose(), body);
    says(&mut again, &sent, begun);
    let sent = request(&again.handle(Event::EnterCode(Secret::new(MAILED)), now()).0);
    let (body, refused) = case("verify-account-delete-address-has-account");
    assert_eq!(sent.body.expose(), body);
    let (actions, end) = says(&mut again, &sent, refused);
    assert_eq!(actions, [Action::Forget]);
    let ways = AccountWays(vec![Way::GitHub]);
    assert_eq!(end, Some(AgainEnd::AddressHasAccount(ways)));
    let page = again.page();
    let second = Event::SecondAccount(RandomBytes::new(RANDOM));
    assert_eq!(again.handle(second, now()), (Vec::new(), None));
    assert_eq!(again.page(), page);
    assert!(matches!(page, AgainPage::SignIn { trouble: None, .. }));
}

#[test]
fn nothing_of_it_is_in_a_text_for_a_log() {
    let fresh = Fresh {
        account_id: "01ACCOUNT".to_owned(),
        token: Secret::new("a-token-that-nobody-may-see"),
        proof: Secret::new("a-proof-that-nobody-may-see"),
        way: Way::Email,
    };
    assert!(!format!("{fresh:?}").contains("nobody-may-see"));
}
