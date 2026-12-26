//! The requests that the shared rules know nothing of: those of a page that stands beside the chat, such as a step of the work or
//! the search, and what is asked about the person's own messages.
//!
//! They are questions now and then, so all that is needed is to know what is open, and to give it up when nobody waits for it any
//! more.

use std::collections::BTreeMap;

use phone_link::Patience;
use serde_json::Value;

use crate::events::{
    Address, ComputerId, Failure, Life, Millis, Number, Order, Request, Service, Session,
};
use crate::turn::{LONG, Turn};

/// Whether a session with a computer is still the one in which something was asked.
fn stands(computer: ComputerId, session: Session, turn: &Turn) -> bool {
    let known = turn.computers.get(&computer);
    known.is_some_and(|known| known.session == Some(session))
}

#[derive(Debug)]
struct Call<T> {
    what: T,
    computer: ComputerId,
    session: Session,
    service: Service,
    /// The time that it was given is its own, so the service isn't called slow for it.
    has_own_time: bool,
    asked: Millis,
    /// When it next counts as open for long.
    long_at: Millis,
}

/// The calls that a page has open.
#[derive(Debug)]
pub(crate) struct Calls<T> {
    open: BTreeMap<Number, Call<T>>,
}

impl<T> Default for Calls<T> {
    fn default() -> Self {
        Self {
            open: BTreeMap::new(),
        }
    }
}

impl<T> Calls<T> {
    /// Asks, if there is a session with the computer, and says whether the call went out. `patience` is for a call whose
    /// time doesn't depend on how the service has done lately.
    pub fn ask(
        &mut self,
        what: T,
        at: Option<&Address>,
        (service, operation): (Service, &'static str),
        params: Value,
        patience: Option<Millis>,
        turn: &mut Turn,
    ) -> bool {
        let Some((computer, session)) = turn.session(at) else {
            return false;
        };
        let Some(known) = turn.computers.get_mut(&computer) else {
            return false;
        };
        let has_own_time = patience.is_some();
        let patience = patience.unwrap_or_else(|| known.patience(service).millis());
        let number = turn.number();
        let asked = turn.now.display;
        let call = Call {
            what,
            computer,
            session,
            service,
            has_own_time,
            asked,
            long_at: asked + LONG,
        };
        self.open.insert(number, call);
        turn.out.orders.push(Order::Ask {
            number,
            computer,
            session,
            request: Request {
                service,
                operation,
                params,
            },
            patience,
        });
        true
    }

    pub fn is_empty(&self) -> bool {
        self.open.is_empty()
    }

    pub fn count(&self) -> usize {
        self.open.len()
    }

    /// Whether a call is open for which `is` says yes.
    pub fn has(&self, is: impl Fn(&T) -> bool) -> bool {
        self.open.values().any(|call| is(&call.what))
    }

    /// Notes that an answer has come, and says to what. None for a call of somebody else, or one that was given up.
    pub fn answered(&mut self, number: Number, turn: &mut Turn) -> Option<T> {
        let call = self.open.remove(&number)?;
        turn.heard_of(call.computer);
        if let Some(known) = turn.computers.get_mut(&call.computer) {
            let now = turn.now.display;
            known.patience(call.service).learn(call.asked, now);
        }
        Some(call.what)
    }

    /// The time of a call is over, and the driver has ended it.
    pub fn too_slow(&mut self, number: Number, turn: &mut Turn) -> Option<T> {
        let call = self.open.remove(&number)?;
        if !call.has_own_time
            && let Some(known) = turn.computers.get_mut(&call.computer)
        {
            known.patience(call.service).was_too_short();
        }
        Some(call.what)
    }

    /// The driver couldn't send it. That says nothing of how quick the service is.
    pub fn did_not_run(&mut self, number: Number) -> Option<T> {
        self.open.remove(&number).map(|call| call.what)
    }

    /// Nobody waits for any of them any more. Gives what they were for.
    pub fn give_up(&mut self, turn: &mut Turn) -> Vec<T> {
        self.give_up_those(|_| true, turn)
    }

    /// The same for the calls for which `is` says yes.
    pub fn give_up_those(&mut self, is: impl Fn(&T) -> bool, turn: &mut Turn) -> Vec<T> {
        let open = self.open.extract_if(.., |_, call| is(&call.what));
        let given_up = open.map(|(number, call)| {
            // Without its session a call is over already.
            if stands(call.computer, call.session, turn) {
                turn.out.orders.push(Order::Forget(number));
            }
            call.what
        });
        given_up.collect()
    }

    /// Everything that was open in the last session with a computer is over without a word.
    pub fn session_is_over(&mut self, computer: ComputerId) {
        self.open.retain(|_, call| call.computer != computer);
    }

    /// Whether one is open for longer than a quick answer takes.
    pub fn is_late(&self, now: Millis) -> bool {
        let mut calls = self.open.values();
        calls.any(|call| !Patience::is_quick(call.asked, now))
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.open.values().map(|call| call.long_at).min()
    }

    /// Tells the keeper of the connections when a call is open for long and nothing comes from its computer.
    pub fn tick(&mut self, turn: &mut Turn) {
        let now = turn.now.display;
        for call in self.open.values_mut().filter(|call| now >= call.long_at) {
            let since = call.long_at - LONG;
            call.long_at = now + LONG;
            let known = turn.computers.get(&call.computer);
            if known.is_some_and(|known| known.heard <= since) {
                turn.sign(Life::Waits(call.computer));
            }
        }
    }
}

/// A watch that a page has open.
#[derive(Debug)]
pub(crate) struct Watch {
    pub number: Number,
    computer: ComputerId,
    session: Session,
    /// Since when.
    pub since: Millis,
}

impl Watch {
    pub fn open(
        at: Option<&Address>,
        (service, operation): (Service, &'static str),
        params: Value,
        turn: &mut Turn,
    ) -> Option<Self> {
        let (computer, session) = turn.session(at)?;
        let number = turn.number();
        turn.out.orders.push(Order::Watch {
            number,
            computer,
            session,
            service,
            operation,
            params,
        });
        Some(Self {
            number,
            computer,
            session,
            since: turn.now.display,
        })
    }

    pub fn close(self, turn: &mut Turn) {
        if stands(self.computer, self.session, turn) {
            turn.out.orders.push(Order::Close(self.number));
        }
    }
}

/// What a refusal means for a page that only wants to know whether to ask again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// The way there was lost, or the service says itself that it passes. Asking again may help.
    Passes,
    /// The service doesn't do this, and waiting changes nothing.
    Stays,
}

/// Codes of refusals that pass, of services that don't say so with a class of its own.
const PASSING: [&str; 13] = [
    "busy",
    "store_busy",
    "store_unavailable",
    "route_busy",
    "overloaded",
    "rate_limited",
    "timeout",
    "deadline_exceeded",
    "unavailable",
    "provider_unavailable",
    "module_reloading",
    "restarting",
    "store_locked",
];

impl Refused {
    pub fn of(failure: &Failure) -> Self {
        let Failure::Refused { code, detail, .. } = failure else {
            return Self::Passes;
        };
        let class = detail.as_ref().and_then(|detail| detail.get("class"));
        match class.and_then(Value::as_str) {
            Some("transient") => Self::Passes,
            Some(_) => Self::Stays,
            None if PASSING.contains(&code.as_str()) => Self::Passes,
            None => Self::Stays,
        }
    }
}

/// The code of a service's own refusal.
pub(crate) fn code(failure: &Failure) -> Option<&str> {
    match failure {
        Failure::Refused { code, .. } => Some(code),
        _ => None,
    }
}
