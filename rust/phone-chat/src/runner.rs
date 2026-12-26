//! Who runs a chat's session. Only Magic Context wants to know it: it finds a chat's messages by that name. So it's asked for
//! while a search is open, and at no other time.

use serde_json::{Value, json};

use crate::asking::Calls;
use crate::events::{Address, Failure, Millis, Number, Service};
use crate::names;
use crate::turn::{Pause, Turn};

/// Such a session is never recorded, and always runs at the runner of the same name.
const OWN: &str = "broca";

#[derive(Debug, Default)]
pub(crate) struct Finding {
    at: Option<Address>,
    name: Option<String>,
    asking: Calls<()>,
    /// Nobody knew it. It's asked again at this moment.
    again_at: Option<Millis>,
    pause: Pause,
}

impl Finding {
    /// The runner's name, once it's known.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Asks for it, if the chat is there and nobody has said it yet.
    pub fn after(&mut self, at: Option<&Address>, turn: &mut Turn) {
        if self.at.as_ref() != at {
            self.asking.give_up(turn);
            *self = Self {
                at: at.cloned(),
                ..Self::default()
            };
        }
        let Some(at) = self.at.clone().filter(|_| self.name.is_none()) else {
            return;
        };
        if at.harness == OWN {
            self.name = Some(OWN.to_owned());
            return;
        }
        let is_due = self.again_at.is_none_or(|at| turn.now.display >= at);
        if is_due && self.asking.is_empty() {
            let params = json!({"harness": at.harness, "session": at.session});
            let what = (Service::Entorhinal, names::FIND_RUNNER);
            self.asking.ask((), Some(&at), what, params, None, turn);
            self.again_at = None;
        }
    }

    pub fn answer(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        turn: &mut Turn,
    ) -> bool {
        let is_ours = self.asking.answered(number, turn).is_some();
        if is_ours {
            self.name = result.as_ref().ok().and_then(|body| runner_in(body));
            self.waits(turn);
        }
        is_ours
    }

    pub fn too_slow(&mut self, number: Number, turn: &mut Turn) -> bool {
        let is_ours = self.asking.too_slow(number, turn).is_some();
        if is_ours {
            self.waits(turn);
        }
        is_ours
    }

    fn waits(&mut self, turn: &Turn) {
        if self.name.is_none() {
            self.again_at = Some(turn.now.display + self.pause.next());
        }
    }

    /// The session with the computer is over, or there's a new one.
    pub fn session(&mut self, turn: &mut Turn) {
        self.asking.give_up(turn);
        self.again_at = None;
        self.pause = Pause::default();
    }

    pub fn close(mut self, turn: &mut Turn) {
        self.asking.give_up(turn);
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let again = self.again_at.filter(|_| self.at.is_some());
        again.into_iter().chain(self.asking.wake_at()).min()
    }

    pub fn tick(&mut self, turn: &mut Turn) {
        self.asking.tick(turn);
    }
}

/// By whom a session is run, as the answer to [`names::FIND_RUNNER`] says it. When its data lie on another computer, this one
/// can't say it.
fn runner_in(body: &[u8]) -> Option<String> {
    let body: Value = serde_json::from_slice(body).ok()?;
    let answer = body.get("result")?;
    if answer.get("heldOn").is_some_and(|on| !on.is_null()) {
        return None;
    }
    Some(answer.get("runner")?.as_str()?.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The recordings are Entorhinal's own.
    #[test]
    fn the_question_and_its_answers_are_as_they_were_recorded() {
        let recorded = include_str!("../fixtures/agent-sessions-v1/session-for-harness.json");
        let recorded: Vec<Value> = serde_json::from_str(recorded).expect("a list");
        let read = recorded.iter().map(|exchange| {
            assert_eq!(exchange["request"]["method"], names::FIND_RUNNER);
            let reply = &exchange["reply"];
            // A refusal never has a runner.
            reply["code"]
                .is_null()
                .then(|| runner_in(reply.to_string().as_bytes()))
                .flatten()
        });
        let read: Vec<Option<String>> = read.collect();
        assert_eq!(read[..3], [Some("broca".to_owned()), None, None]);
    }
}
