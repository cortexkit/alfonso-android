//! Signing in with a token that somebody has brought along.
//!
//! In the app a sign-in ends with an answer of the account service that has the token and its context in it. Here everything goes
//! that way, too: the person signs in "with Google", and this driver, which stands before the real one, gives the two answers that
//! the account service would give. From the second one on, nothing is different from the app any more.

use phone_core::phone_join::{
    Action, AndroidAnswer, Answer, Event, JoinFailure, Refusal, Request, Route, Secret,
};
use phone_core::{Driver, Order, Report, Reports};
use serde::Serialize;
use zeroize::Zeroizing;

/// A finished sign-in.
#[derive(Clone)]
pub struct Pass {
    pub account_id: String,
    pub token: Secret,
    pub context: Option<Secret>,
}

/// The driver of the app, with somebody in front of it who answers for the account service.
pub struct WithPass {
    inner: Box<dyn Driver>,
    open: Option<(Pass, Reports)>,
}

impl WithPass {
    /// `reports` goes as soon as the phone joins. As long as there's a copy of it here, the core couldn't hear that the real driver
    /// has died.
    pub fn new(inner: Box<dyn Driver>, pass: Pass, reports: Reports) -> Self {
        Self {
            inner,
            open: Some((pass, reports)),
        }
    }
}

impl Driver for WithPass {
    fn take(&mut self, order: Order) {
        let Some((pass, reports)) = &self.open else {
            return self.inner.take(order);
        };
        match order {
            Order::Joining(Action::Send(request)) => {
                reports.send(Report::Joining(answer(&request, pass)));
            }
            Order::Joining(Action::Join {
                join, account_id, ..
            }) if account_id != pass.account_id => {
                // The token names its account itself. Another one than the script believes must not get this phone.
                let no = JoinFailure::Refused(Refusal::Refused);
                reports.send(Report::Joining(Event::NotJoined(join, no)));
                self.open = None;
            }
            order @ Order::Joining(Action::Join { .. }) => {
                self.open = None;
                self.inner.take(order);
            }
            order => self.inner.take(order),
        }
    }
}

/// What Google's sheet on the phone would give. Nobody looks at it here.
pub fn from_google() -> AndroidAnswer {
    AndroidAnswer::Google(Secret::new("none"))
}

fn answer(request: &Request, pass: &Pass) -> Event {
    #[derive(Serialize)]
    struct Complete<'a> {
        status: &'a str,
        account_jwt: &'a str,
        signin_context: Option<&'a str>,
    }
    let body = match request.route {
        Route::GoogleStart => Secret::new(r#"{"login_handle":"probe","nonce":"probe"}"#),
        Route::GoogleComplete => {
            let complete = Complete {
                status: "complete",
                account_jwt: pass.token.expose(),
                signin_context: pass.context.as_ref().map(Secret::expose),
            };
            // Its whole length at once, so that no copy is left behind by growing. Nothing in a token has to be escaped.
            let length =
                200 + complete.account_jwt.len() + complete.signin_context.map_or(0, str::len);
            let mut json = Zeroizing::new(Vec::with_capacity(length));
            let _ = serde_json::to_writer(&mut *json, &complete);
            Secret::new(String::from_utf8(std::mem::take(&mut *json)).unwrap_or_default())
        }
        _ => return Event::NotAnswered(request.number),
    };
    let answer = Answer {
        status: 200,
        retry_after: None,
        clock_ahead: None,
        body,
    };
    Event::Answered(request.number, answer)
}
