//! What every part needs while one event is handled: the time, the way to the computer, and the way out.

use phone_link::{Refusal, RefusalDetail};
use serde_json::Value;

use crate::events::{ComputerId, Failure, Millis, Now, Number, Order, Session};

pub(crate) const SECOND: Millis = 1_000;

/// A watch that has stood for so long was fine, whatever ended it.
const STOOD: Millis = 10 * SECOND;

/// A session with a computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Link {
    pub computer: ComputerId,
    pub session: Session,
}

/// One event being handled.
pub(crate) struct Turn<'a> {
    pub now: Now,
    /// The way to the computer that has the Fonso, if there is one.
    pub link: Option<Link>,
    pub last_number: &'a mut u64,
    pub out: &'a mut Vec<Order>,
}

impl Turn<'_> {
    pub fn number(&mut self) -> Number {
        *self.last_number += 1;
        Number(*self.last_number)
    }
}

/// The wait after a failure: one second, then twice as long each time, up to a minute.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pause(Millis);

impl Default for Pause {
    fn default() -> Self {
        Self(SECOND)
    }
}

impl Pause {
    pub fn next(&mut self) -> Millis {
        let now = self.0;
        self.0 = (self.0 * 2).min(60 * SECOND);
        now
    }
}

/// An open watch.
#[derive(Debug)]
pub(crate) struct Watch {
    pub number: Number,
    link: Link,
    since: Millis,
}

impl Watch {
    pub fn open(operation: &'static str, params: Value, turn: &mut Turn) -> Option<Self> {
        let link = turn.link?;
        let number = turn.number();
        turn.out.push(Order::Watch {
            number,
            computer: link.computer,
            session: link.session,
            operation,
            params,
        });
        Some(Self {
            number,
            link,
            since: turn.now.steady,
        })
    }

    /// Without its session it's over already.
    pub fn close(self, turn: &mut Turn) {
        if turn.link == Some(self.link) {
            turn.out.push(Order::Close(self.number));
        }
    }

    /// It has ended by itself. Gives the moment for the next one.
    pub fn again_at(&self, pause: &mut Pause, now: Now) -> Millis {
        if now.steady >= self.since + STOOD {
            *pause = Pause::default();
        }
        now.steady + pause.next()
    }
}

/// Whether a refusal says that this computer doesn't do this at all, or not for this phone. Asking again changes nothing until there
/// is a new session: the computer can have been updated in between.
pub(crate) fn is_never(code: &str) -> bool {
    Refusal::from_word(code, RefusalDetail::default()) == Refusal::NotAllowed
        || matches!(
            code,
            "unknown_method"
                | "unknown_operation"
                | "unknown_op"
                | "method_not_found"
                | "not_implemented"
                | "shells_operator_required"
        )
}

impl Failure {
    pub(crate) fn is_never(&self) -> bool {
        matches!(self, Self::Refused(code) if is_never(code))
    }
}

/// What an answer or a notice says. An answer can stand inside of `{"result": ...}`.
pub(crate) fn read(body: &[u8]) -> Value {
    let mut value = serde_json::from_slice::<Value>(body).unwrap_or_default();
    match value.get_mut("result") {
        // The answer to a stop has a member of the same name, which is a word.
        Some(inner) if inner.is_object() => inner.take(),
        _ => value,
    }
}
