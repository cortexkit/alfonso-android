//! The rest of a long message that another device has sent and that couldn't be delivered.
//!
//! A chat's list has only the beginning of a very long text. For such a message that isn't enough: "Edit" and "Send again" take its
//! words over and have its entry taken back, and then the rest would be nowhere any more. So while its row is on the screen, the rest is
//! read here, piece by piece, and the two are offered as soon as all of it is there. Nobody has to ask for it.
//!
//! One piece is read at a time. What was read is held for as long as the chat lists the message as undelivered, and isn't kept.

use std::collections::{BTreeMap, BTreeSet};

use alfonso_chat::list::shared::{Entry, Held, State};
use serde_json::{Value, json};

use crate::asking::{Calls, Refused};
use crate::events::{Address, Failure, Millis, Number, Service};
use crate::names;
use crate::rows::is_cut;
use crate::turn::{Pause, Turn};

/// What is there of one message.
#[derive(Debug)]
struct Words {
    /// From the beginning on, without a hole.
    text: String,
    /// So many bytes the whole text has.
    length: u64,
    /// The computer can't say the rest, for example because it's an older one.
    cannot: bool,
}

impl Words {
    fn is_whole(&self) -> bool {
        self.text.len() as u64 == self.length
    }

    /// Whether they are those of this entry. The words of an undelivered message never change.
    fn are_of(&self, entry: &Entry) -> bool {
        is_wanted(entry)
            && length(entry) == Some(self.length)
            && (entry.text()).is_some_and(|beginning| self.text.starts_with(beginning))
    }

    /// Takes the next piece, and says whether it was one.
    fn goes_on(&mut self, answer: &Value) -> bool {
        let answer = answer.get("result").unwrap_or(answer);
        let number = |name: &str| answer.get(name).and_then(Value::as_u64);
        let is_next = number("from") == Some(self.text.len() as u64);
        let is_same = number("length") == Some(self.length);
        let piece = answer.get("text").and_then(Value::as_str);
        let Some(piece) = piece.filter(|piece| is_next && is_same && !piece.is_empty()) else {
            return false;
        };
        self.text.push_str(piece);
        self.text.len() as u64 <= self.length
    }
}

/// An undelivered message of which the list has only the beginning.
pub(crate) fn is_wanted(entry: &Entry) -> bool {
    entry.state == State::Refused && is_cut(entry)
}

fn length(entry: &Entry) -> Option<u64> {
    entry.content.get("length").and_then(Value::as_u64)
}

#[derive(Debug, Default)]
pub(crate) struct Rest {
    words: BTreeMap<String, Words>,
    /// The message that each call is about.
    calls: Calls<String>,
    /// After a failure, not before this moment.
    again_at: Option<Millis>,
    pause: Pause,
}

impl Rest {
    /// All words of this message, if they are there.
    pub fn whole(&self, entry: &Entry) -> Option<&str> {
        let words = self.words.get(&entry.id)?;
        (words.is_whole() && words.are_of(entry)).then_some(&*words.text)
    }

    /// The messages whose full text can be used again, by their ids.
    pub fn whole_ones(&self, held: &Held) -> BTreeSet<String> {
        let ids = self.words.keys();
        let is_whole = |id: &&String| {
            held.entry(id)
                .and_then(|entry| self.whole(entry))
                .is_some_and(|text| !text.trim().is_empty())
        };
        ids.filter(is_whole).cloned().collect()
    }

    /// Reads the next piece for one of these messages, which are on the screen.
    pub fn read(&mut self, on_screen: &[&str], held: &Held, at: &Address, turn: &mut Turn) {
        self.words
            .retain(|id, words| held.entry(id).is_some_and(|entry| words.are_of(entry)));
        let has_to_wait = self.again_at.is_some_and(|at| turn.now.display < at);
        if !self.calls.is_empty() || has_to_wait {
            return;
        }
        for id in on_screen {
            let entry = held.entry(id).filter(|entry| is_wanted(entry));
            let Some((entry, length)) = entry.and_then(|its| Some((its, length(its)?))) else {
                continue;
            };
            let begins = || Words {
                text: entry.text().unwrap_or_default().to_owned(),
                length,
                cannot: false,
            };
            let words = self.words.entry((*id).to_owned()).or_insert_with(begins);
            if words.is_whole() || words.cannot {
                continue;
            }
            let params = json!({
                "harness": at.harness, "session": at.session, "text": id, "from": words.text.len(),
            });
            let what = (Service::Occipital, names::READ);
            (self.calls).ask((*id).to_owned(), Some(at), what, params, None, turn);
            return;
        }
    }

    /// Whether this was the answer to such a call.
    pub fn answer(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        turn: &mut Turn,
    ) -> bool {
        let Some(id) = self.calls.answered(number, turn) else {
            return false;
        };
        let passes = match result {
            Err(failure) => Refused::of(failure) == Refused::Passes,
            Ok(_) => false,
        };
        if passes {
            self.pauses(turn);
            return true;
        }
        let answer = result.as_ref().ok();
        let answer = answer.and_then(|body| serde_json::from_slice::<Value>(body).ok());
        // Its entry can have gone meanwhile.
        if let Some(words) = self.words.get_mut(&id) {
            words.cannot = !answer.is_some_and(|answer| words.goes_on(&answer));
        }
        self.pause = Pause::default();
        true
    }

    pub fn too_slow(&mut self, number: Number, turn: &mut Turn) -> bool {
        let is_ours = self.calls.too_slow(number, turn).is_some();
        if is_ours {
            self.pauses(turn);
        }
        is_ours
    }

    pub fn did_not_run(&mut self, number: Number, turn: &mut Turn) -> bool {
        let is_ours = self.calls.did_not_run(number).is_some();
        if is_ours {
            self.pauses(turn);
        }
        is_ours
    }

    fn pauses(&mut self, turn: &Turn) {
        self.again_at = Some(turn.now.display + self.pause.next());
    }

    /// The session with the chat's computer is over, or there is a new one. The computer can be a newer one by now.
    pub fn session(&mut self, turn: &mut Turn) {
        self.calls.give_up(turn);
        self.words.values_mut().for_each(|its| its.cannot = false);
        (self.again_at, self.pause) = (None, Pause::default());
    }

    pub fn forget_the_chat(&mut self, turn: &mut Turn) {
        self.calls.give_up(turn);
        *self = Self::default();
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.again_at.into_iter().chain(self.calls.wake_at()).min()
    }

    pub fn tick(&mut self, turn: &mut Turn) {
        self.calls.tick(turn);
        self.again_at.take_if(|at| turn.now.display >= *at);
    }
}
