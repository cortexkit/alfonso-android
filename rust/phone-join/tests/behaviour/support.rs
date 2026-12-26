//! A phone around the machine, and small helpers for the tests.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use phone_join::{
    Account, Action, Address, Answer, Ask, AskId, CodeDigest, CodeRead, Event, Found, Joining,
    LookId, Millis, Now, Page, PairedAlready, PairingId, Pending, Progress, RandomBytes, Record,
    Request, Secret, SignInWith, Trouble, Way,
};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
pub const HOUR: Millis = 60 * MINUTE;

/// 43 letters, as the service makes them.
pub const HANDLE: &str = "handle-Aa0_handle-Aa0_handle-Aa0_handle-Aa0";
pub const FOREIGN: &str = "foreign-Bb1foreign-Bb1foreign-Bb1foreign-Bb";
pub const MAILED: &str = "04711234";
pub const BROWSER_CODE: &str = "browser-Cc2browser-Cc2browser-Cc2browser-Cc";
pub const CONTEXT: &str = "context-payload.context-tag";
pub const NONCE: &str = "nonce-Dd3nonce-Dd3nonce-Dd3nonce-Dd3nonce-D";
pub const ID_TOKEN: &str = "google-head.google-claims.google-signature";
pub const ADDRESS: &str = "account-login-vectors@example.test";
pub const GITHUB: &str = "https://github.com/login/oauth/authorize?state=x";
pub const APPLE: &str = "https://appleid.apple.com/auth/authorize?state=app.x";
pub const PASSKEY: &str = r#"{"id":"x","rawId":"x","type":"public-key","response":{}}"#;

/// The example of RFC 7636, appendix B: these bytes make this verifier, and the verifier this challenge.
pub const RANDOM: [u8; 32] = [
    116, 24, 223, 180, 151, 153, 224, 37, 79, 250, 96, 125, 216, 173, 187, 186, 22, 212, 37, 77,
    105, 214, 191, 240, 91, 88, 5, 88, 83, 132, 141, 121,
];
pub const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
pub const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

pub const QR: &str = "ckpair:1/a-code-that-only-the-library-can-read";
pub const DIGEST: CodeDigest = CodeDigest([5; 32]);

/// What the phone is called.
pub const PHONE: &str = "Mina's phone";

/// The page of a phone that has just joined, as nearly everybody sees it.
pub const NO_COMPUTER: Page = Page::NoComputer { after_all: false };

/// A token as the account service signs it. The signature is invented, because nobody here checks it.
pub fn token() -> String {
    let part = |json: &str| URL_SAFE_NO_PAD.encode(json);
    let claims = part(r#"{"sub":"01ACCOUNT","account_id":"01ACCOUNT","jti":"token-of-a-test"}"#);
    format!("{}.{claims}.signature", part(r#"{"alg":"EdDSA"}"#))
}

/// The app on a phone: it does what the machine says with the record, and hands back everything else.
pub struct Phone {
    pub joining: Joining,
    pub now: Now,
    pub stored: Option<Record>,
    /// Whether it wants to hear what computers offer. That goes along with other things, so the tests of those needn't know it.
    pub listens: bool,
}

impl Phone {
    pub fn new() -> Self {
        Self::with(Account::None)
    }

    pub fn joined() -> Self {
        Self::with(Account::Joined {
            has_computers: false,
        })
    }

    /// An app that starts and is in front.
    pub fn with(account: Account) -> Self {
        let now = Now {
            steady: 5 * HOUR,
            real: 1_800_000_000_000,
        };
        let found = Found {
            record: None,
            account,
            phone_name: PHONE.to_owned(),
        };
        let (joining, actions) = Joining::start(found, now);
        assert_eq!(actions, []);
        let mut phone = Self {
            joining,
            now,
            stored: None,
            listens: false,
        };
        phone.does(Event::Front);
        phone
    }

    /// Android ends the app, and the person opens it again after this time. The clock that only runs forward begins
    /// anew, as after a restart of the phone.
    pub fn starts_again(&mut self, account: Account, after: Millis) -> Vec<Action> {
        self.now = Now {
            steady: 7 * SECOND,
            real: self.now.real + after,
        };
        let found = Found {
            record: self.stored.clone(),
            account,
            phone_name: PHONE.to_owned(),
        };
        let (joining, actions) = Joining::start(found, self.now);
        self.joining = joining;
        self.listens = false;
        let mut left = self.keeps(actions);
        left.extend(self.does(Event::Front));
        left
    }

    /// Something happens now. The actions that are left are those that aren't about the record.
    pub fn does(&mut self, event: Event) -> Vec<Action> {
        let actions = self.joining.handle(event, self.now);
        self.keeps(actions)
    }

    fn keeps(&mut self, mut actions: Vec<Action>) -> Vec<Action> {
        match actions.first() {
            Some(Action::Keep(record)) => self.stored = Some(record.clone()),
            Some(Action::Forget) => {
                assert!(self.stored.take().is_some(), "there is nothing to forget");
            }
            _ => return self.has_no_record(actions),
        }
        actions.remove(0);
        self.has_no_record(actions)
    }

    /// The record comes first, or the app could be gone before it's written.
    fn has_no_record(&mut self, mut actions: Vec<Action>) -> Vec<Action> {
        actions.retain(|action| {
            if let Action::ListenForOffers(listens) = action {
                assert_ne!(self.listens, *listens, "it says nothing new");
                self.listens = *listens;
            }
            !matches!(action, Action::ListenForOffers(_))
        });
        let is_one = |action: &Action| matches!(action, Action::Keep(_) | Action::Forget);
        assert!(!actions.iter().any(is_one), "{actions:?}");
        actions
    }

    /// Lets the time pass, and wakes the machine whenever it wants to be.
    pub fn waits(&mut self, span: Millis) -> Vec<Action> {
        let end = self.now.steady + span;
        let mut actions = Vec::new();
        while let Some(at) = self.joining.wake_at().filter(|at| *at <= end) {
            self.passes(at - self.now.steady);
            actions.extend(self.does(Event::Tick));
            assert!(
                self.joining.wake_at() > Some(self.now.steady) || self.joining.wake_at().is_none()
            );
        }
        self.passes(end - self.now.steady);
        actions
    }

    /// Lets the time pass without waking anybody, as when Android has stopped the app.
    pub fn passes(&mut self, span: Millis) {
        self.now.steady += span.max(0);
        self.now.real += span.max(0);
    }

    pub fn page(&self) -> Page {
        self.joining.page()
    }

    /// The person begins a way, and the service has the first request.
    pub fn begins(&mut self, with: SignInWith) -> Request {
        sent(&self.does(Event::SignIn(with)))
    }

    /// The service answers.
    pub fn answers(&mut self, request: &Request, status: u16, body: &str) -> Vec<Action> {
        self.does(Event::Answered(request.number, answer(status, body)))
    }

    /// The mail is there, and the page asks for its code.
    pub fn has_mail(&mut self) {
        let request = self.begins(email());
        assert_eq!(self.answers(&request, 200, &mail_sent()), []);
        assert!(matches!(self.page(), Page::EmailCode { .. }));
    }

    /// The person has typed the code, and the service has it.
    pub fn enters(&mut self, code: &str) -> Request {
        sent(&self.does(Event::EnterCode(Secret::new(code))))
    }

    /// The person is at GitHub.
    pub fn is_at_github(&mut self) -> AskId {
        self.is_in_the_browser(Way::GitHub)
    }

    /// The person is at Apple.
    pub fn is_at_apple(&mut self) -> AskId {
        self.is_in_the_browser(Way::Apple)
    }

    /// The browser shows the page of this one.
    pub fn is_in_the_browser(&mut self, way: Way) -> AskId {
        let (with, page) = match way {
            Way::Apple => (apple(), APPLE),
            _ => (github(), GITHUB),
        };
        let request = self.begins(with);
        let body =
            format!(r#"{{"login_handle":"{HANDLE}","authorize_url":"{page}","expires_in":600}}"#);
        let (ask, what) = asked(&self.answers(&request, 200, &body));
        let url = Secret::new(page);
        assert_eq!(what, Ask::OpenBrowser { url });
        ask
    }

    /// Android shows its sheet for a passkey.
    pub fn is_at_the_passkey(&mut self) -> AskId {
        let request = self.begins(SignInWith::Passkey);
        let body = format!(r#"{{"login_handle":"{HANDLE}","options":{{"b":1,"a":2}}}}"#);
        asked(&self.answers(&request, 200, &body)).0
    }

    /// Android shows Google's button.
    pub fn is_at_google(&mut self) -> AskId {
        let request = self.begins(SignInWith::Google);
        let body = format!(r#"{{"login_handle":"{HANDLE}","nonce":"{NONCE}","expires_in":600}}"#);
        asked(&self.answers(&request, 200, &body)).0
    }

    pub fn returns_with(&mut self, query: &str) -> Vec<Action> {
        self.does(Event::Returned(return_address(query)))
    }

    /// The sign-in is done, and the library was asked to join the account.
    pub fn signs_in(&mut self) -> phone_join::JoinId {
        self.has_mail();
        let request = self.enters(MAILED);
        joins(&self.answers(&request, 200, &complete()))
    }

    /// The account wants another device to approve the phone.
    pub fn has_to_wait(&mut self) {
        let join = self.signs_in();
        assert_eq!(self.does(Event::Pending(join, pending())), []);
    }

    /// The person scans a code, and the phone looks at it.
    pub fn scans(&mut self) -> LookId {
        match &self.does(Event::Scanned(Secret::new(QR)))[..] {
            [Action::LookAt(look, code)] if code.expose() == QR => *look,
            other => panic!("it doesn't look at the code: {other:?}"),
        }
    }

    /// The code is good, and the library pairs.
    pub fn pairs(&mut self, paired: PairedAlready) -> PairingId {
        self.does(Event::ListThere);
        let look = self.scans();
        pairs(&self.does(Event::CodeRead(look, good_code(paired))))
    }

    /// The pairing goes on up to the four words.
    pub fn has_words(&mut self, pairing: PairingId) {
        self.connects(pairing);
        assert_eq!(
            self.does(Event::Pairing(pairing, Progress::GettingReady)),
            [Action::NoteUsed(DIGEST)]
        );
        assert_eq!(self.does(Event::Pairing(pairing, words())), []);
    }

    pub fn connects(&mut self, pairing: PairingId) {
        let name = "home-pc".to_owned();
        let progress = Progress::Connecting { name };
        assert_eq!(self.does(Event::Pairing(pairing, progress)), []);
    }

    pub fn is_asked(&mut self, pairing: PairingId) {
        self.has_words(pairing);
        assert_eq!(self.does(Event::Pairing(pairing, Progress::Granted)), []);
    }
}

pub fn email() -> SignInWith {
    SignInWith::Email(Address::new(ADDRESS))
}

pub fn github() -> SignInWith {
    SignInWith::GitHub(RandomBytes::new(RANDOM))
}

pub fn apple() -> SignInWith {
    SignInWith::Apple(RandomBytes::new(RANDOM))
}

pub fn answer(status: u16, body: &str) -> Answer {
    Answer {
        status,
        retry_after: None,
        clock_ahead: None,
        body: Secret::new(body),
    }
}

pub fn mail_sent() -> String {
    format!(r#"{{"login_handle":"{HANDLE}","status":"sent","expires_in":600}}"#)
}

pub fn complete() -> String {
    let token = token();
    format!(r#"{{"status":"complete","account_jwt":"{token}","signin_context":"{CONTEXT}"}}"#)
}

/// The answer to a sign-in that would open another account although the address has one. `methods` is JSON.
pub fn address_has_account(methods: &str) -> String {
    format!(r#"{{"error":"address_has_account","methods":{methods}}}"#)
}

pub fn return_address(query: &str) -> Secret {
    Secret::new(format!(
        "https://account.cortexkit.io/v1/login/app-return?{query}"
    ))
}

pub fn pending() -> Pending {
    Pending {
        code: "ABCD-EFGH".to_owned(),
        since: 1_799_999_990_000,
        retry_after_s: 15,
        errors: 0,
    }
}

pub fn good_code(paired: PairedAlready) -> CodeRead {
    CodeRead::Code {
        digest: DIGEST,
        used: false,
        paired,
    }
}

pub fn four_words() -> [String; 4] {
    ["river", "candle", "orbit", "maple"].map(str::to_owned)
}

pub fn words() -> Progress {
    Progress::Words(four_words())
}

/// The one request in these actions, and nothing else.
pub fn sent(actions: &[Action]) -> Request {
    match actions {
        [Action::Send(request)] => request.clone(),
        other => panic!("it doesn't send a request: {other:?}"),
    }
}

pub fn asked(actions: &[Action]) -> (AskId, Ask) {
    match actions {
        [Action::Ask(number, ask)] => (*number, ask.clone()),
        other => panic!("it doesn't ask Android: {other:?}"),
    }
}

/// The address belongs to the same account as the token. Only the first try after a sign-in says it.
pub fn joins(actions: &[Action]) -> phone_join::JoinId {
    match actions {
        [Action::KeepAddress { account_id, .. }, rest @ ..] => {
            assert_eq!(account_id, "01ACCOUNT");
            joins(rest)
        }
        [
            Action::Join {
                join,
                account_id,
                token: with,
                context,
            },
        ] => {
            assert_eq!(account_id, "01ACCOUNT");
            assert_eq!(with.expose(), token());
            assert_eq!(context.as_ref().map(Secret::expose), Some(CONTEXT));
            *join
        }
        other => panic!("it doesn't join: {other:?}"),
    }
}

pub fn pairs(actions: &[Action]) -> PairingId {
    match actions {
        [Action::Pair { pairing, code }] if code.expose() == QR => *pairing,
        other => panic!("it doesn't pair: {other:?}"),
    }
}

/// The page with the ways to sign in, when nothing is under way and no address was typed.
pub fn ways(trouble: Option<Trouble>) -> Page {
    Page::SignIn {
        under_way: None,
        address: None,
        trouble,
        phone_name: PHONE.to_owned(),
        name_is_empty: false,
    }
}

/// The same with the address in its field.
pub fn at_the_address(trouble: Option<Trouble>) -> Page {
    Page::SignIn {
        under_way: None,
        address: Some(Address::new(ADDRESS)),
        trouble,
        phone_name: PHONE.to_owned(),
        name_is_empty: false,
    }
}

pub fn under_way(way: Way) -> Page {
    Page::SignIn {
        under_way: Some(way),
        address: None,
        trouble: None,
        phone_name: PHONE.to_owned(),
        name_is_empty: false,
    }
}

/// What the page with the code says, without its times.
pub fn trouble_with_the_code(page: &Page) -> Option<Trouble> {
    match page {
        Page::EmailCode {
            sending: false,
            checking: false,
            trouble,
            ..
        } => trouble.clone(),
        other => panic!("it isn't the page with the code, at rest: {other:?}"),
    }
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    /// True once in `times`.
    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn between(&mut self, least: Millis, most: Millis) -> Millis {
        least + self.below((most - least + 1) as usize) as Millis
    }

    pub fn one_of<T: Clone>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())].clone()
    }
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `PHONE_JOIN_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_JOIN_CASE={} cargo test -p phone-join {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_JOIN_CASE") {
        return run(only);
    }
    let count = number("PHONE_JOIN_CASES").unwrap_or(count);
    const THREADS: u64 = 4;
    std::thread::scope(|scope| {
        for first in 0..THREADS {
            let run = &run;
            scope.spawn(move || {
                for case in (first..count).step_by(THREADS as usize) {
                    let _repeat = Repeat(test, case);
                    run(case);
                }
            });
        }
    });
}
