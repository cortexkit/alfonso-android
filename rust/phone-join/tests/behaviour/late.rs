//! What comes too late, or from somebody else.

use phone_join::{
    Account, AndroidAnswer, Event, JoinFailure, PairedAlready, PairingResult, Progress, Proof,
    Refusal, Secret, SignInWith, Trouble, Way,
};

use crate::support::{
    BROWSER_CODE, FOREIGN, HANDLE, HOUR, ID_TOKEN, MAILED, MINUTE, Phone, complete, email, github,
    good_code, mail_sent, pending, return_address, sent, under_way, ways, words,
};

impl Phone {
    /// This may come, but it changes nothing at all.
    fn ignores(&mut self, event: Event) {
        let page = self.page();
        let stored = self.stored.clone();
        let wake = self.joining.wake_at();
        assert_eq!(self.does(event.clone()), [], "{event:?}");
        assert_eq!(self.page(), page, "{event:?}");
        assert_eq!(self.stored, stored, "{event:?}");
        assert_eq!(self.joining.wake_at(), wake, "{event:?}");
    }
}

#[test]
fn the_answer_for_a_dropped_attempt_finds_nobody() {
    let mut phone = Phone::new();
    let mail = phone.begins(email());
    let google = phone.begins(SignInWith::Google);
    phone.ignores(Event::NotAnswered(mail.number));
    phone.ignores(Event::Answered(
        mail.number,
        crate::support::answer(200, &mail_sent()),
    ));
    let body = r#"{"login_handle":"x","nonce":"y","expires_in":600}"#;
    phone.answers(&google, 200, body);
    phone.ignores(Event::Answered(
        google.number,
        crate::support::answer(200, body),
    ));

    let mut phone = Phone::new();
    let ask = phone.is_at_google();
    phone.does(Event::Close);
    phone.ignores(Event::Android(
        ask,
        AndroidAnswer::Google(Secret::new(ID_TOKEN)),
    ));
    phone.ignores(Event::Android(ask, AndroidAnswer::NotAvailable));

    // The person has gone back while the code was being checked. Nobody is signed in behind their back.
    let mut phone = Phone::new();
    phone.has_mail();
    let check = phone.enters(MAILED);
    phone.does(Event::Close);
    phone.ignores(Event::Answered(
        check.number,
        crate::support::answer(200, &complete()),
    ));
}

#[test]
fn a_dropped_second_try_isnt_sent() {
    let mut phone = Phone::new();
    phone.has_mail();
    let check = phone.enters(MAILED);
    phone.does(Event::NotAnswered(check.number));
    phone.does(Event::Close);
    assert_eq!(phone.waits(crate::support::HOUR), []);
}

/// Any app can open the return address with anything in it.
#[test]
fn a_return_address_that_the_service_never_made_does_nothing() {
    let mut phone = Phone::new();
    phone.is_at_github();
    for query in [
        String::new(),
        format!("login_handle={FOREIGN}&code={BROWSER_CODE}"),
        format!("login_handle={FOREIGN}&error=cancelled"),
        format!("code={BROWSER_CODE}"),
        "error=cancelled".to_owned(),
        format!("login_handle=&code={BROWSER_CODE}"),
        format!("login_handle&code={BROWSER_CODE}"),
        format!("login_handle={HANDLE}"),
        format!("login_handle={HANDLE}&code="),
        format!("login_handle={HANDLE}&code={BROWSER_CODE}&error=cancelled"),
        format!("login_handle={HANDLE}&error=expired&code={BROWSER_CODE}"),
        format!("login_handle={HANDLE}&code={BROWSER_CODE}&code=other"),
        format!("login_handle={FOREIGN}&login_handle={HANDLE}&code={BROWSER_CODE}"),
        format!("login_handle={HANDLE}&login_handle={HANDLE}&code={BROWSER_CODE}"),
        format!("#login_handle={HANDLE}&code={BROWSER_CODE}"),
    ] {
        phone.ignores(Event::Returned(return_address(&query)));
    }
    for address in [
        "",
        "https://account.cortexkit.io/v1/login/app-return",
        "http://account.cortexkit.io/v1/login/app-return?",
        "https://account.cortexkit.io.example.test/v1/login/app-return?",
        "alfonso://return?",
    ] {
        let address = format!("{address}login_handle={HANDLE}&code={BROWSER_CODE}");
        phone.ignores(Event::Returned(Secret::new(address)));
    }
    // And the real one still counts, with something new in it, too.
    assert_eq!(phone.page(), under_way(Way::GitHub));
    sent(&phone.returns_with(&format!(
        "code={BROWSER_CODE}&new=1&login_handle={HANDLE}#x"
    )));
    // Once.
    phone.ignores(Event::Returned(return_address(&format!(
        "login_handle={HANDLE}&code={BROWSER_CODE}"
    ))));
}

/// The person comes back from the browser to an app that knows nothing of it: the note couldn't be written, or it was too old.
#[test]
fn a_return_to_an_app_that_knows_no_sign_in_says_that_it_was_interrupted() {
    for result in ["code=x", "error=expired", "error=refused"] {
        let address = return_address(&format!("login_handle={HANDLE}&{result}"));
        let mut phone = Phone::new();
        assert_eq!(phone.does(Event::Returned(address.clone())), []);
        assert_eq!(phone.page(), ways(Some(Trouble::Interrupted)));
        // Once is enough, and the next attempt begins as always.
        phone.ignores(Event::Returned(address));
        phone.is_at_github();
    }
    // Ten minutes later, the note is worth nothing any more.
    let mut phone = Phone::new();
    phone.is_at_github();
    phone.starts_again(Account::None, 10 * MINUTE);
    assert_eq!(phone.page(), ways(None));
    phone.returns_with(&format!("login_handle={HANDLE}&code=x"));
    assert_eq!(phone.page(), ways(Some(Trouble::Interrupted)));
}

/// Any app can open the address, so it changes nothing that the page says already, and what the service never makes is nothing.
#[test]
fn a_return_that_nobody_waits_for_pushes_nothing_aside() {
    let address = return_address(&format!("login_handle={HANDLE}&code=x"));
    let mut phone = Phone::new();
    for query in ["code=x", "login_handle=&code=x", "login_handle=x", ""] {
        phone.ignores(Event::Returned(return_address(query)));
    }
    // The person has given it up there. They know.
    let cancelled = return_address(&format!("login_handle={HANDLE}&error=cancelled"));
    phone.ignores(Event::Returned(cancelled));
    phone.is_at_github();
    phone.waits(HOUR);
    assert_eq!(phone.page(), ways(Some(Trouble::Expired)));
    phone.ignores(Event::Returned(address.clone()));
    phone.begins(github());
    phone.ignores(Event::Returned(address.clone()));
    phone.is_at_google();
    phone.ignores(Event::Returned(address.clone()));
    phone.has_mail();
    phone.ignores(Event::Returned(address.clone()));
    Phone::joined().ignores(Event::Returned(address));
}

#[test]
fn an_old_call_of_the_library_changes_nothing() {
    let mut phone = Phone::new();
    let first = phone.signs_in();
    phone.does(Event::Pending(first, pending()));
    let all = |number| {
        [
            Event::Joined(number),
            Event::Pending(number, pending()),
            Event::Withdrawn(number),
            Event::NotJoined(number, JoinFailure::Refused(Refusal::AccountDeleted)),
            Event::NotJoined(number, JoinFailure::Broken),
        ]
    };
    all(first)
        .into_iter()
        .for_each(|event| phone.ignores(event));
    phone.does(Event::SignedOut(None));
    all(first)
        .into_iter()
        .for_each(|event| phone.ignores(event));
}

#[test]
fn an_old_pairing_changes_nothing() {
    let mut phone = Phone::joined();
    let look = phone.scans();
    phone.does(Event::Close);
    phone.ignores(Event::CodeRead(look, good_code(PairedAlready::No)));

    let first = phone.pairs(PairedAlready::No);
    phone.is_asked(first);
    phone.does(Event::Close);
    let all = [
        Event::Pairing(first, words()),
        Event::Pairing(first, Progress::Granted),
        Event::PairingEnded(first, PairingResult::Paired),
        Event::PairingEnded(first, PairingResult::Proved),
        Event::PairingEnded(first, PairingResult::Declined),
        Event::ProofRead(first, Proof::Accepted),
    ];
    all.iter().for_each(|event| phone.ignores(event.clone()));
    let second = phone.pairs(PairedAlready::No);
    all.iter().for_each(|event| phone.ignores(event.clone()));
    phone.is_asked(second);
    all.iter().for_each(|event| phone.ignores(event.clone()));
}

/// The page may have changed under the person's finger.
#[test]
fn what_belongs_to_another_page_does_nothing() {
    let everything = || {
        [
            Event::EnterCode(Secret::new(MAILED)),
            Event::SendAgain,
            Event::TryAgain,
            Event::StopWaiting,
            Event::PairItToo,
            Event::Accepted(true),
            Event::Accepted(false),
            Event::Tick,
            Event::Front,
        ]
    };
    let mut phone = Phone::new();
    everything()
        .into_iter()
        .for_each(|event| phone.ignores(event));
    phone.ignores(Event::Scanned(Secret::new("x")));
    phone.ignores(Event::SignedOut(Some(Refusal::DeviceRemoved)));
    phone.begins(SignInWith::Passkey);
    everything()
        .into_iter()
        .for_each(|event| phone.ignores(event));
    let mut phone = Phone::joined();
    everything()
        .into_iter()
        .for_each(|event| phone.ignores(event));
    phone.ignores(Event::SignIn(email()));
    phone.ignores(Event::Close);
    let pairing = phone.pairs(PairedAlready::No);
    everything()
        .into_iter()
        .for_each(|event| phone.ignores(event));
    phone.ignores(Event::Scanned(Secret::new("x")));
    phone.has_words(pairing);
    everything()
        .into_iter()
        .for_each(|event| phone.ignores(event));
}
