//! The person deletes a message that waits at its computer and that another device has sent. This phone's outbox doesn't know it,
//! so the page asks for it itself.
//!
//! **Its row stays until the message is surely gone.** The Fonso can take it at any moment, and nobody may read that it was deleted
//! when it wasn't. The computer's answer means here what it means for the outbox ([`TookBack`]), and the list of the chat can
//! settle it first. While nobody can say what has become of it, the same call goes again. Nothing of this is kept: when the app
//! ends, the message waits as before, or its entry is withdrawn.

use std::collections::BTreeMap;

use alfonso_chat::list::shared::Held;
use chat_outbox::{MessageId, NotRun, Outcome, Shows, TookBack};
use serde_json::json;

use crate::asking::Calls;
use crate::events::{Address, Failure, Millis, Number, Service};
use crate::names;
use crate::own::{MOST, stands};
use crate::rows::Stays;
use crate::turn::{SECOND, Turn};

/// When surely no call has run for so long, the person hears that it didn't work.
const SURE: Millis = 30 * SECOND;

/// The next call comes so long after one that has settled nothing.
const SOON: Millis = 5 * SECOND;

/// After so many of them, which is about a minute, it comes after [`LATER`].
const QUICK: u32 = 12;

const LATER: Millis = 30 * SECOND;

/// A message that the person has deleted.
#[derive(Debug)]
struct Wanted {
    /// Why it's still there, when it has come to nothing.
    stays: Option<Stays>,
    /// No call can have run yet. `None` as soon as one may have.
    sure_until: Option<Millis>,
    again_at: Option<Millis>,
    vain: u32,
}

impl Wanted {
    fn pauses(&mut self, now: Millis) {
        self.vain = self.vain.saturating_add(1);
        let pause = if self.vain <= QUICK { SOON } else { LATER };
        self.again_at = Some(now + pause);
    }

    fn may_have_run(&mut self, now: Millis) {
        self.sure_until = None;
        self.pauses(now);
    }
}

#[derive(Debug, Default)]
pub(crate) struct Back {
    wanted: BTreeMap<String, Wanted>,
    calls: Calls<Vec<String>>,
    /// The computer has answered that it can't do it, although the list says so.
    cannot: bool,
    /// What the outbox was told of the chat last, since the watch was opened.
    told: Option<bool>,
}

/// Whether the chat says that messages that wait in it can be taken back.
fn says(held: &Held) -> bool {
    let sender = held.chat().and_then(|chat| chat.content.get("sender"));
    sender.is_some_and(|sender| sender.get("takeBack") == Some(&true.into()))
}

impl Back {
    /// Whether the page offers it for a message of another device.
    pub fn is_offered(&self, held: &Held) -> bool {
        says(held) && !self.cannot
    }

    /// What the outbox has to hear of the chat, if it's news. After the watch was opened it always is: the outbox may have stopped
    /// to believe it.
    pub fn news(&mut self, held: &Held) -> Option<bool> {
        let says = says(held);
        if self.told == Some(says) {
            return None;
        }
        self.told = Some(says);
        self.cannot = false;
        Some(says)
    }

    pub fn is_opened(&mut self) {
        self.told = None;
    }

    pub fn forget_the_chat(&mut self, turn: &mut Turn) {
        self.calls.give_up(turn);
        *self = Self::default();
    }

    /// The person deletes this message, which waits.
    pub fn takes_back(&mut self, id: &str, now: Millis) {
        let is_wanted = |wanted: &Wanted| wanted.stays.is_none();
        if self.wanted.get(id).is_some_and(is_wanted) {
            return;
        }
        let wanted = Wanted {
            stays: None,
            sure_until: Some(now + SURE),
            again_at: None,
            vain: 0,
        };
        self.wanted.insert(id.to_owned(), wanted);
    }

    /// What the rows of these messages say: `None` that it's being taken back, or why it stays.
    pub fn rows(&self) -> impl Iterator<Item = (&str, Option<Stays>)> {
        let wanted = self.wanted.iter();
        wanted.map(|(id, wanted)| (id.as_str(), wanted.stays))
    }

    /// Lets the list settle what it can. Gives those that have ended there without reaching the Fonso, or of which nobody knows:
    /// their entries stay until they are taken back, too.
    pub fn compare(&mut self, held: &Held) -> Vec<String> {
        let mut ended = Vec::new();
        self.wanted.retain(|id, wanted| {
            let shows = stands(held, id);
            if matches!(shows, Some(Shows::Refused(_) | Shows::Unknown)) && wanted.stays.is_none() {
                ended.push(id.clone());
            }
            matches!(shows, Some(Shows::Waits { .. } | Shows::Other))
        });
        ended
    }

    /// Asks for those that it's time for.
    pub fn ask(&mut self, at: &Address, turn: &mut Turn) {
        if !self.calls.is_empty() {
            return;
        }
        let is_due = |wanted: &Wanted| wanted.stays.is_none() && wanted.again_at.is_none();
        let due = self.wanted.iter().filter(|(_, wanted)| is_due(wanted));
        let ids: Vec<String> = due.map(|(id, _)| id.clone()).take(MOST).collect();
        if !ids.is_empty() {
            let params = json!({"harness": at.harness, "session": at.session, "ids": ids});
            let what = (Service::Occipital, names::TAKE_BACK);
            self.calls.ask(ids, Some(at), what, params, None, turn);
        }
    }

    /// Whether this was the answer to such a call, and which messages are gone by it.
    pub fn answer(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        turn: &mut Turn,
    ) -> Option<Vec<String>> {
        let ids = self.calls.answered(number, turn)?;
        let outcome = match result {
            Ok(body) => match String::from_utf8(body.clone()) {
                Ok(body) => Outcome::Answered(body),
                Err(_) => Outcome::Unknown,
            },
            Err(Failure::Refused { code, .. }) => Outcome::Refused {
                code: code.clone(),
                detail: None,
            },
            Err(_) => Outcome::Unknown,
        };
        Some(self.ended(ids, &outcome, turn.now.display))
    }

    fn ended(&mut self, ids: Vec<String>, outcome: &Outcome, now: Millis) -> Vec<String> {
        let mut gone = Vec::new();
        for id in ids {
            let Some(wanted) = self.wanted.get_mut(&id) else {
                continue;
            };
            match TookBack::read(outcome, &MessageId::new(id.as_str())) {
                TookBack::Gone => {
                    self.wanted.remove(&id);
                    gone.push(id);
                }
                TookBack::HasArrived => wanted.stays = Some(Stays::HasArrived),
                TookBack::StillWaits => wanted.stays = Some(Stays::StillWaits),
                TookBack::CannotBe => {
                    wanted.stays = Some(Stays::CannotBe);
                    self.cannot = true;
                }
                TookBack::DidNotRun => wanted.pauses(now),
                TookBack::Unknown => wanted.may_have_run(now),
            }
        }
        gone
    }

    pub fn too_slow(&mut self, number: Number, turn: &mut Turn) -> bool {
        let Some(ids) = self.calls.too_slow(number, turn) else {
            return false;
        };
        self.ended(ids, &Outcome::Unknown, turn.now.display);
        true
    }

    /// Such a call has surely never run.
    pub fn did_not_run(&mut self, number: Number, turn: &mut Turn) -> bool {
        let Some(ids) = self.calls.did_not_run(number) else {
            return false;
        };
        let never_ran = Outcome::DidNotRun(NotRun::NotReady);
        self.ended(ids, &never_ran, turn.now.display);
        true
    }

    /// The session with the chat's computer is over, or there is a new one.
    pub fn session(&mut self, turn: &mut Turn) {
        for id in self.calls.give_up(turn).into_iter().flatten() {
            if let Some(wanted) = self.wanted.get_mut(&id) {
                wanted.sure_until = None;
            }
        }
        for wanted in self.wanted.values_mut() {
            (wanted.again_at, wanted.vain) = (None, 0);
        }
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let open = self.wanted.values().filter(|its| its.stays.is_none());
        let times = open.flat_map(|its| [its.again_at, its.sure_until]);
        times.flatten().chain(self.calls.wake_at()).min()
    }

    /// Says whether a row says something else now.
    pub fn tick(&mut self, turn: &mut Turn) -> bool {
        self.calls.tick(turn);
        let now = turn.now.display;
        // The call that is out may be running just then.
        let is_out = !self.calls.is_empty();
        let mut has_news = false;
        for wanted in self.wanted.values_mut().filter(|its| its.stays.is_none()) {
            wanted.again_at.take_if(|at| *at <= now);
            if let Some(at) = &mut wanted.sure_until
                && *at <= now
            {
                if is_out {
                    *at = now + SECOND;
                } else {
                    wanted.stays = Some(Stays::StillWaits);
                    has_news = true;
                }
            }
        }
        has_news
    }
}
