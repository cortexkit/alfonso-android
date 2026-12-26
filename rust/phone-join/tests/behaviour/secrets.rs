//! What must never be found anywhere: in a log or on the storage.

use phone_join::{Event, PairedAlready, Secret, SignInWith};

use crate::support::{
    ADDRESS, BROWSER_CODE, CONTEXT, HANDLE, ID_TOKEN, MAILED, NONCE, Phone, QR, RANDOM, VERIFIER,
    answer, complete, four_words, github, sent, token, words,
};

const SECRETS: [&str; 10] = [
    ADDRESS,
    BROWSER_CODE,
    CONTEXT,
    HANDLE,
    ID_TOKEN,
    MAILED,
    NONCE,
    QR,
    VERIFIER,
    // The first bytes of the random ones, as a list would show them.
    "116, 24, 223",
];

fn shows_nothing(text: &str) {
    let token = token();
    for secret in SECRETS.iter().copied().chain([token.as_str()]) {
        assert!(!text.contains(secret), "{secret} is in {text}");
    }
}

#[test]
fn debug_shows_no_secret() {
    assert_eq!(RANDOM[..3], [116, 24, 223]);
    let looks = |phone: &Phone| {
        shows_nothing(&format!("{:?} {:?}", phone.joining, phone.page()));
        shows_nothing(&format!("{:?}", phone.stored));
    };
    let mut phone = Phone::new();
    shows_nothing(&format!("{:?}", Event::SignIn(github())));
    phone.is_at_github();
    looks(&phone);
    let query = format!("login_handle={HANDLE}&code={BROWSER_CODE}");
    let request = sent(&phone.returns_with(&query));
    shows_nothing(&format!("{request:?}"));
    looks(&phone);
    let event = Event::Answered(request.number, answer(200, &complete()));
    shows_nothing(&format!("{event:?}"));
    let actions = phone.does(event);
    shows_nothing(&format!("{actions:?}"));
    looks(&phone);

    let mut phone = Phone::new();
    phone.has_mail();
    looks(&phone);
    phone.enters(MAILED);
    looks(&phone);
    let ask = phone.is_at_google();
    let token = phone_join::AndroidAnswer::Google(Secret::new(ID_TOKEN));
    let actions = phone.does(Event::Android(ask, token));
    shows_nothing(&format!("{actions:?}"));
    looks(&phone);

    let mut phone = Phone::joined();
    let look = phone.scans();
    looks(&phone);
    let read = crate::support::good_code(PairedAlready::No);
    phone.does(Event::CodeRead(look, read));
    looks(&phone);
    let actions = phone.does(Event::ListThere);
    shows_nothing(&format!("{actions:?}"));

    // The words are for the person's eyes, and only while the page shows them.
    let mut phone = Phone::joined();
    let pairing = phone.pairs(PairedAlready::No);
    phone.has_words(pairing);
    let shown = format!("{:?} {:?} {:?}", phone.joining, phone.page(), words());
    for word in four_words() {
        assert!(!shown.contains(&word), "{word} is in {shown}");
    }

    // The same for the code that is compared.
    let mut phone = Phone::joined();
    let (_, progress) = crate::confirming::is_comparing(&mut phone);
    let shown = format!("{:?} {progress:?}", phone.page());
    assert!(!shown.contains(crate::confirming::CODE), "{shown}");
}

#[test]
fn the_record_holds_only_what_is_needed() {
    let has = |phone: &Phone, text: &str| {
        let bytes = phone
            .stored
            .as_ref()
            .map_or(&[][..], |record| record.bytes());
        String::from_utf8_lossy(bytes).contains(text)
    };
    let mut phone = Phone::new();
    phone.signs_in();
    assert!(phone.stored.is_some());
    for secret in SECRETS.iter().copied().chain([token().as_str()]) {
        assert!(!has(&phone, secret), "{secret}");
    }
    let mut phone = Phone::new();
    phone.is_at_github();
    assert!(has(&phone, HANDLE) && has(&phone, VERIFIER));
    phone.returns_with(&format!("login_handle={HANDLE}&code={BROWSER_CODE}"));
    assert!(phone.stored.is_some());
    assert!(!has(&phone, HANDLE) && !has(&phone, VERIFIER) && !has(&phone, BROWSER_CODE));
    // The typed code isn't kept either.
    let mut phone = Phone::new();
    phone.has_mail();
    phone.enters(MAILED);
    assert!(has(&phone, HANDLE) && !has(&phone, MAILED));
    // The passkey's sheet can't go on in a new process, so nothing is kept for it.
    let mut phone = Phone::new();
    phone.begins(SignInWith::Passkey);
    phone.is_at_the_passkey();
    assert_eq!(phone.stored, None);
}
