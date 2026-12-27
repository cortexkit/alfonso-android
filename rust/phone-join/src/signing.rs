//! Signing in: the ways to do it, and the code from a mail.
//!
//! Only one attempt is open at a time. Beginning another one drops it, and what still comes for it finds nobody.
//!
//! Two machines use it: [`Joining`](crate::Joining), whose phone joins the account with what comes out, and
//! [`SignInAgain`](crate::SignInAgain), whose phone is in the account already and wants a proof that it's still the same person.
//!
//! **That a second account may be opened is part of an attempt** and stands nowhere else, so it ends with the attempt, whatever ends that.
//! It isn't in the record either: after a start the same attempt goes on without it, and the service asks the person anew.

use crate::events::{AndroidAnswer, Ask, AskId, Millis, SignInWith};
use crate::limits::{CHECK_AGAIN, MINUTE, NEXT_MAIL, UNFINISHED};
use crate::machine::PhoneName;
use crate::page::{AccountWays, Page, Trouble, Way};
use crate::record::Kept;
use crate::secret::{Address, RandomBytes, Secret};
use crate::service::{self, Begun, Pass, Purpose, Reply, Returned, Route};
use crate::turn::{Ending, Open, Turn};

/// Where a step of signing in has led.
#[derive(Debug)]
pub(crate) enum Step {
    SignIn(SignIn),
    EmailCode(EmailCode),
    /// The sign-in is done, with the address if it was a code from a mail. What follows is the caller's matter.
    Done(Pass, Option<Address>),
}

impl From<SignIn> for Step {
    fn from(state: SignIn) -> Self {
        Self::SignIn(state)
    }
}

impl From<EmailCode> for Step {
    fn from(state: EmailCode) -> Self {
        Self::EmailCode(state)
    }
}

/// The page with the ways to sign in.
#[derive(Debug, Default)]
pub(crate) struct SignIn {
    attempt: Option<Attempt>,
    address: Option<Address>,
    trouble: Option<Trouble>,
    /// The way that has led to the trouble, if one did.
    tried: Option<Way>,
}

/// An attempt that shows no page of its own.
#[derive(Debug)]
enum Attempt {
    /// The first request is on its way.
    Beginning {
        with: Beginning,
        open: Open,
        /// It may open a second account.
        second_account: bool,
    },
    /// Android shows a sheet over the app. It can't outlive the app, so nothing is kept.
    Sheet {
        ask: AskId,
        way: Way,
        handle: Secret,
        ends: Ending,
        second_account: bool,
    },
    /// The person is on GitHub's or Apple's page. `ask` is `None` after a start of the app: whoever was asked to open the
    /// browser is gone then, and only the address with which the browser comes back can still end this.
    Browser {
        way: Way,
        ask: Option<AskId>,
        handle: Secret,
        verifier: Secret,
        ends: Ending,
        second_account: bool,
    },
    /// What the sheet gave is with the service.
    Proving {
        way: Way,
        handle: Secret,
        open: Open,
    },
    /// The last code of a passkey or of the browser is being exchanged.
    Checking {
        way: Way,
        check: Check,
        /// The browser's code came from outside and is used up, so a start would wait for nothing. It says why instead.
        used: Option<Ending>,
    },
}

/// What the first request was for.
#[derive(Debug)]
enum Beginning {
    Email(Address),
    Passkey,
    /// GitHub's or Apple's page.
    Browser {
        way: Way,
        verifier: Secret,
    },
    Google,
}

impl Beginning {
    fn way(&self) -> Way {
        match self {
            Self::Email(_) => Way::Email,
            Self::Passkey => Way::Passkey,
            Self::Browser { way, .. } => *way,
            Self::Google => Way::Google,
        }
    }
}

/// The exchange of a code for the finished sign-in.
///
/// A code works once. If the answer is lost, it may have been used up, and nobody knows. So it's sent once more, and
/// then the service says `expired` if it was.
#[derive(Debug)]
struct Check {
    body: Secret,
    stage: Stage,
    is_second: bool,
}

#[derive(Debug)]
enum Stage {
    Sent(Open),
    Again(Millis),
}

impl Check {
    fn new(body: Secret, turn: &mut Turn) -> Self {
        Self {
            stage: Stage::Sent(turn.send(Route::Verify, body.clone())),
            body,
            is_second: false,
        }
    }

    fn open(&self) -> Option<&Open> {
        match &self.stage {
            Stage::Sent(open) => Some(open),
            Stage::Again(_) => None,
        }
    }

    /// Gives the answer back if it counts, and prepares the second try if it was lost for the first time.
    fn take(&mut self, reply: Reply, turn: &Turn) -> Option<Reply> {
        if matches!(reply, Reply::Unanswered) && !self.is_second {
            self.is_second = true;
            self.stage = Stage::Again(turn.after(CHECK_AGAIN));
            return None;
        }
        Some(reply)
    }

    /// Sends the second try when its moment has come.
    fn settle(&mut self, turn: &mut Turn) {
        if let Stage::Again(at) = self.stage
            && turn.has_come(at)
        {
            self.stage = Stage::Sent(turn.send(Route::Verify, self.body.clone()));
        }
    }
}

fn in_the_browser(
    way: Way,
    route: Route,
    random: &RandomBytes,
    turn: &Turn,
) -> (Beginning, Route, Secret) {
    let verifier = service::verifier(random);
    let body = service::browser_start(&verifier, turn.purpose, turn.language);
    (Beginning::Browser { way, verifier }, route, body)
}

impl SignIn {
    /// The person is here again, because of this.
    pub fn because(trouble: Trouble) -> Self {
        Self {
            trouble: Some(trouble),
            ..Self::default()
        }
    }

    /// The same after a mail, with the address still in its field.
    fn with_address(address: Address, trouble: Option<Trouble>) -> Self {
        Self {
            attempt: None,
            address: Some(address),
            trouble,
            tried: Some(Way::Email),
        }
    }

    /// Goes on after a start of the app.
    pub fn in_the_browser(way: Way, handle: Secret, verifier: Secret, ends: Ending) -> Self {
        Self {
            attempt: Some(Attempt::Browser {
                way,
                ask: None,
                handle,
                verifier,
                ends,
                second_account: false,
            }),
            ..Self::default()
        }
    }

    pub fn page(&self, name: &PhoneName) -> Page {
        Page::SignIn {
            under_way: self.attempt.as_ref().map(Attempt::way),
            address: self.address.clone(),
            trouble: self.trouble.clone(),
            phone_name: name.shown.clone(),
            name_is_empty: name.is_empty,
        }
    }

    pub fn kept(&self) -> Option<Kept> {
        match self.attempt.as_ref()? {
            Attempt::Browser {
                way,
                handle,
                verifier,
                ends,
                ..
            } => Some(Kept::Browser {
                way: *way,
                handle: handle.clone(),
                verifier: verifier.clone(),
                ends: *ends,
            }),
            Attempt::Checking { used, .. } => used.map(|ends| Kept::SignInUsed { ends }),
            _ => None,
        }
    }

    pub fn open(&self) -> Option<&Open> {
        match self.attempt.as_ref()? {
            Attempt::Beginning { open, .. } | Attempt::Proving { open, .. } => Some(open),
            Attempt::Checking { check, .. } => check.open(),
            Attempt::Sheet { .. } | Attempt::Browser { .. } => None,
        }
    }

    /// What Android was asked and hasn't answered.
    pub fn open_ask(&self) -> Option<AskId> {
        match self.attempt.as_ref()? {
            Attempt::Sheet { ask, .. } => Some(*ask),
            Attempt::Browser { ask, .. } => *ask,
            Attempt::Beginning { .. } | Attempt::Proving { .. } | Attempt::Checking { .. } => None,
        }
    }

    /// The ways that lead to the account of the address, if that is why the person is here.
    pub fn account_ways(&self) -> Option<&AccountWays> {
        match &self.trouble {
            Some(Trouble::AddressHasAccount(ways)) => Some(ways),
            _ => None,
        }
    }

    /// The person has chosen a way.
    pub fn begin(&mut self, with: SignInWith, turn: &mut Turn) {
        self.begins(with, false, turn);
    }

    /// The person wants a second account although their address has one. The way that has said so begins anew. **Only an ordinary sign-in
    /// may do that:** whoever signs in to delete their account would delete the new one, and the real one would stay.
    pub fn begin_a_second_account(&mut self, random: RandomBytes, turn: &mut Turn) {
        if self.account_ways().is_none() || turn.purpose != Purpose::SignIn {
            return;
        }
        let with = match (self.tried, &self.address) {
            (Some(Way::Email), Some(address)) => SignInWith::Email(address.clone()),
            (Some(Way::GitHub), _) => SignInWith::GitHub(random),
            (Some(Way::Apple), _) => SignInWith::Apple(random),
            (Some(Way::Google), _) => SignInWith::Google,
            (Some(Way::Email | Way::Passkey) | None, _) => return,
        };
        self.begins(with, true, turn);
    }

    fn begins(&mut self, with: SignInWith, second_account: bool, turn: &mut Turn) {
        let (with, route, body) = match with {
            SignInWith::Email(address) => {
                if address.as_str().is_empty() {
                    return;
                }
                // Tapping twice mustn't send two mails with two codes, of which only one works.
                if let Some(Attempt::Beginning {
                    with: Beginning::Email(open),
                    second_account: its,
                    ..
                }) = &self.attempt
                    && *open == address
                    && *its == second_account
                {
                    return;
                }
                let body = service::email_start(&address, turn.purpose, turn.language);
                self.address = Some(address.clone());
                (Beginning::Email(address), Route::EmailStart, body)
            }
            SignInWith::Passkey => {
                let body = service::start(turn.purpose, turn.language);
                (Beginning::Passkey, Route::PasskeyStart, body)
            }
            SignInWith::GitHub(random) => {
                in_the_browser(Way::GitHub, Route::GitHubStart, &random, turn)
            }
            SignInWith::Apple(random) => {
                in_the_browser(Way::Apple, Route::AppleStart, &random, turn)
            }
            SignInWith::Google => {
                let body = service::start(turn.purpose, turn.language);
                (Beginning::Google, Route::GoogleStart, body)
            }
        };
        self.trouble = None;
        self.attempt = Some(Attempt::Beginning {
            with,
            open: turn.send(route, body),
            second_account,
        });
    }

    /// The person doesn't want to go on with the way under way.
    pub fn close(&mut self) {
        if self.attempt.take().is_some() {
            self.trouble = None;
        }
    }

    /// The answer to the open request.
    pub fn answered(mut self, reply: Reply, turn: &mut Turn) -> Step {
        let Some(attempt) = self.attempt.take() else {
            return self.into();
        };
        let way = attempt.way();
        self.tried = Some(way);
        match (attempt, reply) {
            (
                Attempt::Beginning {
                    with,
                    second_account,
                    ..
                },
                Reply::Begun(begun),
            ) => {
                return self.begun(with, begun, second_account, turn);
            }
            (Attempt::Proving { way, handle, .. }, Reply::CodeReady(code)) => {
                // Only a passkey ends this way, and it never opens an account.
                let body = service::verify(&handle, &code, None, false);
                self.attempt = Some(Attempt::Checking {
                    way,
                    check: Check::new(body, turn),
                    used: None,
                });
            }
            (Attempt::Proving { .. }, Reply::Complete(pass)) => {
                return Step::Done(pass, None);
            }
            (
                Attempt::Checking {
                    way,
                    mut check,
                    used,
                },
                reply,
            ) => match check.take(reply, turn) {
                None => self.attempt = Some(Attempt::Checking { way, check, used }),
                Some(Reply::Complete(pass)) => return Step::Done(pass, None),
                Some(reply) => self.trouble = Some(reply.trouble(way)),
            },
            (_, reply) => self.trouble = Some(reply.trouble(way)),
        }
        self.into()
    }

    /// The service has taken the first request.
    fn begun(
        mut self,
        with: Beginning,
        begun: Begun,
        second_account: bool,
        turn: &mut Turn,
    ) -> Step {
        let Begun { handle, life, what } = begun;
        let ends = Ending::after(life, turn.now);
        // Only a mail comes without anything more.
        let what = what.unwrap_or_else(|| Secret::new(""));
        self.attempt = Some(match with {
            Beginning::Email(address) => {
                let again = Ending::after(NEXT_MAIL, turn.now);
                let mut state = EmailCode::new(address, handle, ends, again);
                state.second_account = second_account;
                return state.into();
            }
            Beginning::Passkey => Attempt::Sheet {
                ask: turn.ask(Ask::Passkey { options: what }),
                way: Way::Passkey,
                handle,
                ends,
                second_account,
            },
            Beginning::Google => Attempt::Sheet {
                ask: turn.ask(Ask::Google { nonce: what }),
                way: Way::Google,
                handle,
                ends,
                second_account,
            },
            Beginning::Browser { way, verifier } => Attempt::Browser {
                way,
                ask: Some(turn.ask(Ask::OpenBrowser { url: what })),
                handle,
                verifier,
                ends,
                second_account,
            },
        });
        self.into()
    }

    /// Android has answered.
    pub fn android(&mut self, number: AskId, answer: AndroidAnswer, turn: &mut Turn) {
        let way = match &self.attempt {
            Some(Attempt::Sheet { ask, way, .. }) if *ask == number => *way,
            Some(Attempt::Browser {
                ask: Some(ask),
                way,
                ..
            }) if *ask == number => *way,
            _ => return,
        };
        let Some(attempt) = self.attempt.take() else {
            return;
        };
        self.trouble = match (attempt, answer) {
            (_, AndroidAnswer::Cancelled) => None,
            (_, AndroidAnswer::NotAvailable) if way == Way::Passkey => Some(Trouble::NoSuchPasskey),
            (_, AndroidAnswer::NotAvailable) => Some(Trouble::WayNotThere(way)),
            (Attempt::Sheet { handle, .. }, AndroidAnswer::Passkey(response))
                if way == Way::Passkey =>
            {
                match service::passkey_callback(&handle, &response) {
                    Some(body) => {
                        self.prove(way, handle, Route::PasskeyCallback, body, turn);
                        None
                    }
                    None => Some(Trouble::DidntWork),
                }
            }
            (
                Attempt::Sheet {
                    handle,
                    second_account,
                    ..
                },
                AndroidAnswer::Google(token),
            ) if way == Way::Google => {
                let body = service::google_complete(&handle, &token, second_account);
                self.prove(way, handle, Route::GoogleComplete, body, turn);
                None
            }
            _ => Some(Trouble::DidntWork),
        };
    }

    fn prove(&mut self, way: Way, handle: Secret, route: Route, body: Secret, turn: &mut Turn) {
        self.attempt = Some(Attempt::Proving {
            way,
            handle,
            open: turn.send(route, body),
        });
    }

    /// Somebody has opened the app's return address.
    pub fn returned(&mut self, address: &Secret, turn: &mut Turn) {
        let (way, handle, verifier, second_account) = match &self.attempt {
            Some(Attempt::Browser {
                way,
                handle,
                verifier,
                second_account,
                ..
            }) => (*way, handle, verifier, *second_account),
            Some(_) => return,
            None => return self.returned_too_late(address),
        };
        let Some(returned) = service::returned(address, handle) else {
            return;
        };
        let (attempt, trouble) = match returned {
            Returned::Code(code) => {
                let body = service::verify(handle, &code, Some(verifier), second_account);
                let attempt = Attempt::Checking {
                    way,
                    check: Check::new(body, turn),
                    used: Some(Ending::after(UNFINISHED, turn.now)),
                };
                (Some(attempt), None)
            }
            Returned::Cancelled => (None, None),
            Returned::Expired => (None, Some(Trouble::Expired)),
            Returned::DidntWork => (None, Some(Trouble::DidntWork)),
        };
        self.attempt = attempt;
        self.trouble = trouble;
    }

    /// The person comes back from the browser, and the sign-in that they began isn't known any more: its note couldn't be written
    /// before the app was closed, or its time was over at the start. Without a word they would wait here for something.
    ///
    /// Any app can open the address, so this never takes the place of anything that the page says already.
    fn returned_too_late(&mut self, address: &Secret) {
        let is_ours = service::read_return(address)
            .is_some_and(|(_, returned)| !matches!(returned, Returned::Cancelled));
        if is_ours && self.trouble.is_none() {
            self.trouble = Some(Trouble::Interrupted);
        }
    }

    /// Does what is due. Says whether anything has changed.
    pub fn settle(mut self, turn: &mut Turn) -> (Step, bool) {
        if let Some(until) = self.open().map(|open| open.until) {
            if turn.is_overdue(until) {
                return (self.answered(Reply::Unanswered, turn), true);
            }
            return (self.into(), false);
        }
        match &mut self.attempt {
            Some(Attempt::Checking { check, .. }) => check.settle(turn),
            Some(Attempt::Sheet { ends, .. } | Attempt::Browser { ends, .. })
                if turn.has_come(ends.steady) =>
            {
                self.attempt = None;
                self.trouble = Some(Trouble::Expired);
            }
            _ => {}
        }
        // A second try that was sent just now has a limit to wake up for.
        let has_sent = self.open().is_some();
        (self.into(), has_sent)
    }
}

impl Attempt {
    fn way(&self) -> Way {
        match self {
            Self::Beginning { with, .. } => with.way(),
            Self::Sheet { way, .. }
            | Self::Browser { way, .. }
            | Self::Proving { way, .. }
            | Self::Checking { way, .. } => *way,
        }
    }
}

/// The page with the field for the code from the mail.
#[derive(Debug)]
pub(crate) struct EmailCode {
    address: Address,
    handle: Secret,
    ends: Ending,
    /// When another mail can be asked for.
    again: Ending,
    work: Option<Work>,
    /// The answer to a check was lost, so the code may be used up by now.
    may_be_used: bool,
    trouble: Option<Trouble>,
    /// The code may open a second account. Also the next one, if the person asks for another mail on this page.
    second_account: bool,
}

/// One thing at a time. With a new mail the old code is void, so checking it meanwhile could only confuse.
#[derive(Debug)]
enum Work {
    Sending(Open),
    Checking(Check),
}

impl EmailCode {
    pub fn new(address: Address, handle: Secret, ends: Ending, again: Ending) -> Self {
        Self {
            address,
            handle,
            ends,
            again,
            work: None,
            may_be_used: false,
            trouble: None,
            second_account: false,
        }
    }

    pub fn page(&self) -> Page {
        Page::EmailCode {
            address: self.address.clone(),
            send_again_at: self.again.steady,
            sending: matches!(self.work, Some(Work::Sending(_))),
            checking: matches!(self.work, Some(Work::Checking(_))),
            trouble: self.trouble.clone(),
        }
    }

    pub fn kept(&self) -> Kept {
        Kept::Email {
            address: self.address.clone(),
            handle: self.handle.clone(),
            ends: self.ends,
            again: self.again,
        }
    }

    pub fn open(&self) -> Option<&Open> {
        match self.work.as_ref()? {
            Work::Sending(open) => Some(open),
            Work::Checking(check) => check.open(),
        }
    }

    /// The person goes back to the address.
    pub fn close(self) -> SignIn {
        SignIn::with_address(self.address, None)
    }

    /// The person has typed a code.
    pub fn enter(&mut self, typed: &Secret, turn: &mut Turn) {
        if self.work.is_some() {
            return;
        }
        let Some(code) = service::digits(typed) else {
            // The service takes only five wrong codes, so none is wasted on a slip.
            self.trouble = Some(Trouble::WrongCode);
            return;
        };
        let body = service::verify(&self.handle, &code, None, self.second_account);
        self.trouble = None;
        self.work = Some(Work::Checking(Check::new(body, turn)));
    }

    /// The person wants another mail.
    pub fn send_again(&mut self, turn: &mut Turn) {
        if self.work.is_none() && self.again.steady <= turn.now.steady {
            self.trouble = None;
            let body = service::email_start(&self.address, turn.purpose, turn.language);
            self.work = Some(Work::Sending(turn.send(Route::EmailStart, body)));
        }
    }

    /// The answer to the open request.
    pub fn answered(mut self, reply: Reply, turn: &mut Turn) -> Step {
        let is_lost = matches!(reply, Reply::Unanswered);
        match self.work.take() {
            Some(Work::Sending(_)) => match reply {
                Reply::Begun(begun) => {
                    let ends = Ending::after(begun.life, turn.now);
                    let again = Ending::after(NEXT_MAIL, turn.now);
                    let second_account = self.second_account;
                    let mut state = Self::new(self.address, begun.handle, ends, again);
                    state.second_account = second_account;
                    return state.into();
                }
                // Then the first mail hasn't arrived either, and its code will never come.
                reply @ Reply::Undeliverable => {
                    let trouble = reply.trouble(Way::Email);
                    return SignIn::with_address(self.address, Some(trouble)).into();
                }
                // The new handle has no mail. The old code is still good, so nothing else changes.
                reply => {
                    if let Reply::TooManyRequests { minutes } = reply {
                        let wait = Millis::from(minutes) * MINUTE;
                        self.again = Ending::after(wait, turn.now);
                    }
                    self.trouble = Some(reply.trouble(Way::Email));
                }
            },
            Some(Work::Checking(mut check)) => {
                self.may_be_used |= is_lost;
                match check.take(reply, turn) {
                    None => self.work = Some(Work::Checking(check)),
                    Some(Reply::Complete(pass)) => return Step::Done(pass, Some(self.address)),
                    Some(
                        reply
                        @ (Reply::TooManyTries | Reply::Expired | Reply::AddressHasAccount(_)),
                    ) => {
                        let trouble = match reply {
                            // An earlier try may have used it up, and then it was right.
                            Reply::Expired if self.may_be_used => Trouble::MaybeAccepted,
                            reply => reply.trouble(Way::Email),
                        };
                        return SignIn::with_address(self.address, Some(trouble)).into();
                    }
                    Some(reply) => self.trouble = Some(reply.trouble(Way::Email)),
                }
            }
            None => {}
        }
        self.into()
    }

    /// Does what is due. Says whether anything has changed.
    pub fn settle(mut self, turn: &mut Turn) -> (Step, bool) {
        if let Some(until) = self.open().map(|open| open.until) {
            if turn.is_overdue(until) {
                return (self.answered(Reply::Unanswered, turn), true);
            }
            // The code may be accepted at the last moment, so its end waits for the answer.
            return (self.into(), false);
        }
        if let Some(Work::Checking(check)) = &mut self.work {
            check.settle(turn);
            let has_sent = check.open().is_some();
            return (self.into(), has_sent);
        }
        if turn.has_come(self.ends.steady) {
            let page = SignIn::with_address(self.address, Some(Trouble::Expired));
            return (page.into(), true);
        }
        (self.into(), false)
    }
}
