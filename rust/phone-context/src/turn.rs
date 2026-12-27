//! What every part needs while one event is handled: the time, how the computers stand, what is open, and the way out.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use phone_link::{Patience, Refusal, RefusalDetail};
use phone_merge::FonsoId;
use phone_wire::services::{ASTROCYTE, ENTORHINAL, MAGIC_CONTEXT};
use serde_json::Value;

use crate::{
    events::{Address, Call, ComputerId, Millis, Now, Number, Order, Output, Session},
    rows::NoSteps,
    wire,
};

pub(crate) const SECOND: Millis = 1_000;

/// So often something is read while no watch tells of it, and two readings of what fills a context are so far apart at least.
pub(crate) const OFTEN: Millis = 5 * SECOND;

/// The longest wait after failures.
const LONGEST: Millis = 60 * SECOND;

/// The wait after a failure: twice as long each time, up to a minute.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pause(Millis);

impl Pause {
    pub fn new(first: Millis) -> Self {
        Self(first)
    }

    pub fn next(&mut self) -> Millis {
        let now = self.0;
        self.0 = (self.0 * 2).min(LONGEST);
        now
    }
}

/// What is asked or watched for a chat. Of each there is one at a time at most, and never one of the two that read the older steps
/// beside the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum What {
    Runner,
    FeedWatch,
    /// The newest of the older steps.
    History,
    /// A page of those before them.
    Earlier,
    /// A snapshot of the newest steps with its live position, or a page before them.
    NewestSnapshot,
    EarlierSnapshot,
    Feed,
    ContextWatch,
    Filling,
    Summarizer,
    Why,
}

impl What {
    fn call(self) -> (&'static str, &'static str) {
        match self {
            Self::Runner => (ENTORHINAL, wire::FIND_RUNNER),
            Self::FeedWatch => (ASTROCYTE, wire::FEED_WATCH),
            Self::History | Self::Earlier => (ASTROCYTE, wire::HISTORY),
            Self::NewestSnapshot | Self::EarlierSnapshot => (ASTROCYTE, wire::SNAPSHOT),
            Self::Feed => (ASTROCYTE, wire::FEED),
            Self::ContextWatch => (MAGIC_CONTEXT, wire::CONTEXT_WATCH),
            Self::Filling | Self::Summarizer => (MAGIC_CONTEXT, wire::SECTION),
            Self::Why => (MAGIC_CONTEXT, wire::WHY),
        }
    }

    pub fn operation(self) -> &'static str {
        self.call().1
    }

    pub fn is_watch(self) -> bool {
        matches!(self, Self::FeedWatch | Self::ContextWatch)
    }
}

/// Something that is waited for.
#[derive(Clone, Debug)]
pub(crate) struct Open {
    pub fonso: FonsoId,
    pub what: What,
    computer: ComputerId,
    asked: Millis,
}

/// A computer, as far as this crate cares. All but the session itself holds only for this session, because the computer can have
/// been updated in between.
#[derive(Debug, Default)]
pub(crate) struct Computer {
    pub session: Option<Session>,
    steps_summary: bool,
    /// It doesn't show steps.
    pub no_steps: Option<NoSteps>,
    /// Operations that it doesn't offer.
    refused: BTreeSet<&'static str>,
    /// Chats whose older steps it can't read.
    no_older: BTreeSet<Which>,
    /// Chats whose older steps it can only read up to the newest ones.
    no_way_back: BTreeSet<Which>,
    /// By operation: the older steps can take long where a page of the feed doesn't, and a quick answer to the one says nothing
    /// about the other.
    patience: BTreeMap<&'static str, Patience>,
}

/// For which chats of a computer something holds.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Which {
    All,
    /// Those of this program.
    Of(Arc<str>),
    /// This session of this program.
    One(Arc<str>, Arc<str>),
}

impl Which {
    fn has(&self, at: &Address) -> bool {
        match self {
            Self::All => true,
            Self::Of(harness) => *harness == at.harness,
            Self::One(harness, session) => *harness == at.harness && *session == at.session,
        }
    }
}

impl Computer {
    pub fn offers(&self, what: What) -> bool {
        !self.refused.contains(what.operation())
    }

    pub fn uses_snapshot(&self) -> bool {
        self.steps_summary && self.offers(What::NewestSnapshot)
    }

    /// Whether it can read the older steps of this chat.
    pub fn has_older(&self, at: &Address) -> bool {
        (self.uses_snapshot() || self.offers(What::History))
            && !self.no_older.iter().any(|which| which.has(at))
    }

    /// Whether it can read them further back than the newest ones.
    pub fn goes_back(&self, at: &Address) -> bool {
        self.has_older(at) && !self.no_way_back.iter().any(|which| which.has(at))
    }
}

/// One event being handled.
pub(crate) struct Turn<'a> {
    pub now: Now,
    pub computers: &'a mut BTreeMap<ComputerId, Computer>,
    pub open: &'a mut BTreeMap<Number, Open>,
    pub last_number: &'a mut u64,
    pub wake: &'a mut Option<Millis>,
    pub out: &'a mut Output,
}

impl Turn<'_> {
    /// Whether this moment has come. If it hasn't, this crate wants to be woken then.
    ///
    /// Every rule with a wait asks here, so nothing can be waited for without a wake.
    pub fn has_come(&mut self, at: Option<Millis>) -> bool {
        let Some(at) = at.filter(|at| *at > self.now.steady) else {
            return true;
        };
        *self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    pub fn after(&self, wait: Millis) -> Option<Millis> {
        Some(self.now.steady + wait)
    }

    pub fn session(&self, at: &Address) -> Option<Session> {
        self.computers.get(&at.computer)?.session
    }

    pub fn no_steps(&self, at: &Address) -> Option<NoSteps> {
        self.computers.get(&at.computer)?.no_steps
    }

    pub fn has_no_steps(&mut self, at: &Address, why: NoSteps) {
        self.computers.entry(at.computer).or_default().no_steps = Some(why);
    }

    pub fn is_offered(&self, at: &Address, what: What) -> bool {
        let known = self.computers.get(&at.computer);
        known.is_none_or(|known| known.offers(what))
    }

    pub fn is_not_offered(&mut self, at: &Address, what: What) {
        let known = self.computers.entry(at.computer).or_default();
        known.refused.insert(what.operation());
    }

    pub fn has_older(&self, at: &Address) -> bool {
        let known = self.computers.get(&at.computer);
        known.is_none_or(|known| known.has_older(at))
    }

    pub fn goes_back(&self, at: &Address) -> bool {
        let known = self.computers.get(&at.computer);
        known.is_none_or(|known| known.goes_back(at))
    }

    pub fn uses_snapshot(&self, at: &Address) -> bool {
        self.computers
            .get(&at.computer)
            .is_some_and(Computer::uses_snapshot)
    }

    pub fn has_no_older(&mut self, at: &Address, which: Which) {
        let known = self.computers.entry(at.computer).or_default();
        known.no_older.insert(which);
    }

    pub fn has_no_way_back(&mut self, at: &Address, which: Which) {
        let known = self.computers.entry(at.computer).or_default();
        known.no_way_back.insert(which);
    }

    /// Asks or watches something for a chat. Nothing goes out without a session.
    pub fn ask(&mut self, fonso: &FonsoId, at: &Address, what: What, params: Value) {
        let Some(known) = self.computers.get_mut(&at.computer) else {
            return;
        };
        let Some(session) = known.session else {
            return;
        };
        *self.last_number += 1;
        let number = Number(*self.last_number);
        let (service, operation) = what.call();
        let call = Call {
            service,
            operation,
            params: params.to_string(),
        };
        let computer = at.computer;
        self.out.orders.push(if what.is_watch() {
            Order::Watch {
                number,
                computer,
                session,
                call,
            }
        } else {
            Order::Ask {
                number,
                computer,
                session,
                call,
                patience: known.patience.entry(operation).or_default().millis(),
            }
        });
        let open = Open {
            fonso: fonso.clone(),
            what,
            computer,
            asked: self.now.steady,
        };
        self.open.insert(number, open);
    }

    pub fn is_open(&self, fonso: &FonsoId, what: What) -> bool {
        (self.open.values()).any(|open| open.what == what && open.fonso == *fonso)
    }

    /// Nobody waits for these any more.
    pub fn give_up(&mut self, fonso: &FonsoId, which: impl Fn(What) -> bool) {
        let orders = &mut self.out.orders;
        self.open.retain(|number, open| {
            let stays = open.fonso != *fonso || !which(open.what);
            if !stays {
                orders.push(if open.what.is_watch() {
                    Order::Close(*number)
                } else {
                    Order::Forget(*number)
                });
            }
            stays
        });
    }

    /// Notes that something that was asked is over, and says what it was. `None` if nobody waits for it.
    pub fn is_over(&mut self, number: Number, was_too_slow: bool) -> Option<Open> {
        let open = self.open.remove(&number)?;
        if !open.what.is_watch()
            && let Some(known) = self.computers.get_mut(&open.computer)
        {
            let patience = known.patience.entry(open.what.operation()).or_default();
            if was_too_slow {
                patience.was_too_short();
            } else {
                patience.learn(open.asked, self.now.steady);
            }
        }
        Some(open)
    }

    pub fn log(&mut self, what: What, why: &str) {
        self.out.log.push(format!("{}: {why}", what.operation()));
    }

    /// Everything that was open with a computer is over without a word, and what it has refused in its last session may be
    /// different now.
    pub fn new_session(
        &mut self,
        computer: ComputerId,
        session: Option<Session>,
        steps_summary: bool,
    ) {
        self.open.retain(|_, open| open.computer != computer);
        let mut known = Computer {
            session,
            steps_summary,
            ..Computer::default()
        };
        // The adapter can report new offers without reconnecting. A snapshot refused in this session stays refused.
        if self
            .computers
            .get(&computer)
            .is_some_and(|before| before.session == session && !before.offers(What::NewestSnapshot))
        {
            known.refused.insert(wire::SNAPSHOT);
        }
        self.computers.insert(computer, known);
    }
}

/// Whether a computer says by this code that it doesn't have the operation, or doesn't let this phone use it.
pub(crate) fn is_not_offered(code: &str) -> bool {
    matches!(
        code,
        "not_exposed"
            | "revoked"
            | "unsupported"
            | "not_permitted"
            | "unknown_method"
            | "unknown_operation"
            | "unknown_op"
            | "method_not_found"
            | "not_implemented"
    ) || Refusal::from_word(code, RefusalDetail::default()) == Refusal::NotAllowed
}
