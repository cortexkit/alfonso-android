//! An address that has an account already, and a second account that somebody wants all the same.

use serde_json::Value;

use phone_join::{
    Account, AccountWays, AndroidAnswer, Event, Page, RandomBytes, Request, Route, Secret,
    SignInWith, Trouble, Way,
};

use crate::support::{
    APPLE, BROWSER_CODE, CONTEXT, GITHUB, HANDLE, HOUR, ID_TOKEN, MAILED, NONCE, PASSKEY, Phone,
    RANDOM, SECOND, address_has_account, apple, asked, at_the_address, complete, email, github,
    joins, mail_sent, sent, token, ways,
};

const FLAG: &str = r#""second_account":true"#;

fn second() -> Event {
    Event::SecondAccount(RandomBytes::new(RANDOM))
}

fn with(way: Way) -> SignInWith {
    match way {
        Way::Email => email(),
        Way::Passkey => SignInWith::Passkey,
        Way::GitHub => github(),
        Way::Google => SignInWith::Google,
        Way::Apple => apple(),
    }
}

/// Goes this way from its first event to the request that finishes it.
fn goes(phone: &mut Phone, way: Way, first: Event) -> Request {
    let request = sent(&phone.does(first));
    assert!(!request.body.expose().contains("second_account"));
    let (route, more) = match way {
        Way::Email => (Route::EmailStart, r#""status":"sent""#.to_owned()),
        Way::Passkey => (Route::PasskeyStart, r#""options":{}"#.to_owned()),
        Way::GitHub => (Route::GitHubStart, format!(r#""authorize_url":"{GITHUB}""#)),
        Way::Google => (Route::GoogleStart, format!(r#""nonce":"{NONCE}""#)),
        Way::Apple => (Route::AppleStart, format!(r#""authorize_url":"{APPLE}""#)),
    };
    assert_eq!(request.route, route);
    let body = format!(r#"{{"login_handle":"{HANDLE}",{more},"expires_in":600}}"#);
    let actions = phone.answers(&request, 200, &body);
    match way {
        Way::Email => phone.enters(MAILED),
        Way::GitHub | Way::Apple => {
            let query = format!("login_handle={HANDLE}&code={BROWSER_CODE}");
            sent(&phone.returns_with(&query))
        }
        Way::Google => {
            let answer = AndroidAnswer::Google(Secret::new(ID_TOKEN));
            sent(&phone.does(Event::Android(asked(&actions).0, answer)))
        }
        Way::Passkey => {
            let answer = AndroidAnswer::Passkey(Secret::new(PASSKEY));
            let request = sent(&phone.does(Event::Android(asked(&actions).0, answer)));
            let ready = format!(r#"{{"status":"code_ready","code":"{MAILED}"}}"#);
            sent(&phone.answers(&request, 200, &ready))
        }
    }
}

/// The person has taken this way, and the service says that their address has an account.
fn is_refused(way: Way) -> Phone {
    let mut phone = Phone::new();
    let request = goes(&mut phone, way, Event::SignIn(with(way)));
    assert!(!request.body.expose().contains("second_account"));
    let said = address_has_account(r#"["github","passkey"]"#);
    assert_eq!(phone.answers(&request, 409, &said), []);
    phone
}

fn there(ways: &[Way]) -> Option<Trouble> {
    Some(Trouble::AddressHasAccount(AccountWays(ways.to_vec())))
}

fn page_of(way: Way, trouble: Option<Trouble>) -> Page {
    match way {
        Way::Email => at_the_address(trouble),
        _ => ways(trouble),
    }
}

/// All that can open an account.
const WAYS: [Way; 4] = [Way::Email, Way::GitHub, Way::Google, Way::Apple];

/// A recorded request with its answer: the body of the one, and the HTTP code and the body of the other.
fn recorded(name: &str) -> (String, u16, String) {
    let all = include_str!("../../fixtures/address-has-account.json");
    let all: Vec<Value> = serde_json::from_str(all).expect("recorded answers");
    let its = all.iter().find(|its| its["name"] == name).expect(name);
    let fill = |text: &Value| {
        let text = text.as_str().expect("a text");
        text.replace("<login_handle>", HANDLE)
            .replace("<email_code>", MAILED)
            .replace("<id_token>", ID_TOKEN)
            .replace("<account_jwt>", &token())
            .replace("<signin_context>", CONTEXT)
    };
    let status = its["status"].as_u64().expect("a number");
    let status = u16::try_from(status).expect("an HTTP code");
    (fill(&its["request"]["body"]), status, fill(&its["body"]))
}

#[test]
fn the_recorded_answers_end_the_sign_in_with_the_ways() {
    // This app neither polls nor has Apple's way of the iPhone. The answer to those calls is the same one, so it's given to the call with
    // which the app finishes that sign-in itself.
    for (name, way, is_ours, known) in [
        (
            "verify-address-has-account",
            Way::Email,
            true,
            &[Way::GitHub][..],
        ),
        (
            "google-native-address-has-account",
            Way::Google,
            true,
            &[Way::GitHub, Way::Email],
        ),
        (
            "poll-address-has-account",
            Way::GitHub,
            false,
            &[Way::GitHub],
        ),
        (
            "poll-address-has-account-again",
            Way::GitHub,
            false,
            &[Way::GitHub],
        ),
        (
            "apple-native-address-has-account",
            Way::Apple,
            false,
            &[Way::GitHub],
        ),
    ] {
        let (request, status, body) = recorded(name);
        let mut phone = Phone::new();
        let sent = goes(&mut phone, way, Event::SignIn(with(way)));
        if is_ours {
            assert_eq!(sent.body.expose(), request, "{name}");
        }
        assert_eq!(phone.answers(&sent, status, &body), [], "{name}");
        assert_eq!(phone.page(), page_of(way, there(known)), "{name}");
        assert_eq!(phone.stored, None, "{name}");
        assert_eq!(phone.waits(HOUR), [], "{name}");
    }
    let (request, status, body) = recorded("verify-second-account");
    let mut phone = is_refused(Way::Email);
    let sent = goes(&mut phone, Way::Email, second());
    assert_eq!(sent.body.expose(), request);
    joins(&phone.answers(&sent, status, &body));
}

/// Each of the ways on the page can be begun from there, as always.
#[test]
fn the_named_ways_lead_on() {
    for way in WAYS {
        for next in [Way::GitHub, Way::Passkey] {
            let mut phone = is_refused(way);
            let request = goes(&mut phone, next, Event::SignIn(with(next)));
            assert!(!request.body.expose().contains("second_account"));
            joins(&phone.answers(&request, 200, &complete()));
        }
    }
}

#[test]
fn it_is_over_and_the_page_has_the_ways_that_lead_to_the_account() {
    for way in WAYS {
        let mut phone = is_refused(way);
        let page = page_of(way, there(&[Way::GitHub, Way::Passkey]));
        assert_eq!(phone.page(), page);
        // Nothing is asked again, and nothing of it is kept.
        assert_eq!((&phone.stored, phone.joining.wake_at()), (&None, None));
        assert_eq!(phone.waits(HOUR), []);
        assert_eq!(phone.page(), page);
        assert_eq!(phone.starts_again(Account::None, SECOND), []);
        assert_eq!(phone.page(), ways(None));
        assert_eq!(phone.does(second()), [], "the person tries again first");
    }
}

#[test]
fn a_second_account_is_opened_by_the_same_way_after_the_persons_word() {
    for way in WAYS {
        let mut phone = is_refused(way);
        let request = goes(&mut phone, way, second());
        assert!(request.body.expose().contains(FLAG), "{way:?}");
        joins(&phone.answers(&request, 200, &complete()));
    }
}

#[test]
fn a_repeat_and_another_mail_belong_to_the_same_attempt() {
    // The answer is lost. The one repeat is the same request.
    let mut phone = is_refused(Way::Email);
    let request = goes(&mut phone, Way::Email, second());
    phone.does(Event::NotAnswered(request.number));
    let again = sent(&phone.waits(2 * SECOND));
    assert_eq!(again.body, request.body);
    // The mail doesn't come, and the person asks for another one on the same page.
    let mut phone = is_refused(Way::Email);
    let request = sent(&phone.does(second()));
    phone.answers(&request, 200, &mail_sent());
    phone.waits(60 * SECOND);
    let request = sent(&phone.does(Event::SendAgain));
    phone.answers(&request, 200, &mail_sent());
    assert!(phone.enters(MAILED).body.expose().contains(FLAG));
}

/// The person's word holds for one attempt, however it ends.
#[test]
fn the_word_is_gone_with_its_attempt() {
    type End = fn(&mut Phone, &Request);
    let ends: [(&str, End); 4] = [
        ("it has failed", |phone, request| {
            phone.answers(request, 200, r#"{"status":"expired"}"#);
        }),
        ("the person goes back", |phone, _| {
            phone.does(Event::Close);
        }),
        ("another way", |phone, _| {
            phone.does(Event::SignIn(SignInWith::Passkey));
            phone.does(Event::Close);
        }),
        ("the app ends", |phone, _| {
            phone.starts_again(Account::None, SECOND);
        }),
    ];
    for way in WAYS {
        for (name, end) in ends {
            let mut phone = is_refused(way);
            let request = goes(&mut phone, way, second());
            end(&mut phone, &request);
            assert_eq!(phone.does(second()), [], "{way:?}, {name}");
            for next in WAYS {
                let request = goes(&mut phone, next, Event::SignIn(with(next)));
                let body = request.body.expose();
                assert!(
                    !body.contains("second_account"),
                    "{way:?}, {name}, {next:?}"
                );
            }
        }
    }
}

/// The attempt itself goes on in a new process, and the person's word doesn't. So the service says once more that there's an account.
#[test]
fn an_end_of_the_app_forgets_only_the_word() {
    let mut phone = is_refused(Way::Email);
    let request = sent(&phone.does(second()));
    phone.answers(&request, 200, &mail_sent());
    let record = phone.stored.clone().expect("the open attempt is kept");
    let record = String::from_utf8_lossy(record.bytes()).into_owned();
    assert!(!record.contains("second"), "{record}");
    phone.starts_again(Account::None, SECOND);
    let request = phone.enters(MAILED);
    assert!(!request.body.expose().contains("second_account"));
    phone.answers(&request, 409, &address_has_account(r#"["github"]"#));
    assert_eq!(phone.page(), at_the_address(there(&[Way::GitHub])));

    let mut phone = is_refused(Way::GitHub);
    let request = sent(&phone.does(second()));
    let body = format!(r#"{{"login_handle":"{HANDLE}","authorize_url":"{GITHUB}"}}"#);
    phone.answers(&request, 200, &body);
    phone.starts_again(Account::None, SECOND);
    let query = format!("login_handle={HANDLE}&code={BROWSER_CODE}");
    let request = sent(&phone.returns_with(&query));
    assert!(!request.body.expose().contains("second_account"));
}

/// While the mail for the second account is being asked for, the person taps the ordinary button with the same address.
#[test]
fn the_ordinary_button_is_an_ordinary_sign_in() {
    let mut phone = is_refused(Way::Email);
    sent(&phone.does(second()));
    let request = goes(&mut phone, Way::Email, Event::SignIn(email()));
    assert!(!request.body.expose().contains("second_account"));
}

/// The service never says it to a passkey. If it did, no way would lead on to a second account.
#[test]
fn a_passkey_never_leads_there() {
    let mut phone = Phone::new();
    let first = Event::SignIn(SignInWith::Passkey);
    let request = goes(&mut phone, Way::Passkey, first);
    phone.answers(&request, 409, &address_has_account(r#"["github"]"#));
    assert_eq!(phone.page(), ways(Some(Trouble::DidntWork)));
    assert_eq!(phone.does(second()), []);
}

#[test]
fn only_known_ways_are_named_each_once_and_in_their_order() {
    use Way::{Apple, Email, GitHub, Google, Passkey};
    let says = |body: &str| {
        let mut phone = Phone::new();
        let request = goes(&mut phone, Google, Event::SignIn(SignInWith::Google));
        phone.answers(&request, 409, body);
        phone.page()
    };
    let table: [(&str, &[Way]); 8] = [
        (r#"["github"]"#, &[GitHub]),
        (
            r#"["github","google","apple","passkey","email"]"#,
            &[GitHub, Google, Apple, Passkey, Email],
        ),
        (r#"["email","github","email"]"#, &[Email, GitHub]),
        (r#"["a new one","apple",7,null,{"a":1}]"#, &[Apple]),
        (r#"["a new one"]"#, &[]),
        ("[]", &[]),
        ("null", &[]),
        (r#""github""#, &[]),
    ];
    for (methods, known) in table {
        let page = says(&address_has_account(methods));
        assert_eq!(page, ways(there(known)), "{methods}");
    }
    let page = says(r#"{"error":"address_has_account"}"#);
    assert_eq!(page, ways(there(&[])));
}

#[test]
fn neither_the_address_nor_the_ways_are_in_a_text_for_a_log() {
    let phone = is_refused(Way::Email);
    let text = format!("{:?} {:?}", phone.page(), phone.joining);
    for word in ["GitHub", "Passkey", "example.test"] {
        assert!(!text.contains(word), "{text}");
    }
}
