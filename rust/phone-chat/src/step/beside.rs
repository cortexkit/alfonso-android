//! What the page of a tool's maker reads beside the call: the detail that the maker has kept for it, and what its view declares to be read.
//!
//! The page says itself which of these it needs, and nothing else is asked for. **Nothing of it is kept:** a detail never changes but is only
//! for this page, and a read says what is true now, so each opening asks anew. What a command prints isn't among it: the page has that from
//! the watch that the plain page has, too.

use std::collections::BTreeMap;
use std::sync::Arc;

use alfonso_chat::list::shared::{Entry, State};
use phone_display::{Answer, Needs, Rest};
use serde_json::{Map, Value, json};

use super::{PATIENCE, SECOND};
use crate::asking::{self, Calls};
use crate::events::{Address, Failure, Millis, Service};
use crate::names;
use crate::turn::Turn;

/// So long the page waits at most for its detail and for the output of the call, both together, before it's shown. Without it, "No output
/// was kept." would flash each time.
const HELD_BACK: Millis = 500;

/// So many of a view's reads are on their way at once. Anybody can write a view, and it may declare any number of them.
const AT_ONCE: usize = 4;

/// The waits after refusals that pass: the first one, and the longest.
const FIRST_PAUSE: Millis = 2 * SECOND;
const LONGEST_PAUSE: Millis = 30 * SECOND;

/// The refusal that passes, and what everything else is called that no maker's page knows.
const UNAVAILABLE: &str = "read_unavailable";
/// The call doesn't have yet what the read is about.
const IDS_ABSENT: &str = "read_ids_absent";
/// What a maker's page can be told of a read that has failed.
const TOLD: [&str; 4] = [IDS_ABSENT, "read_not_declared", "read_refused", "not_found"];

/// How the detail stands that the maker's page of a call shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DetailState {
    /// The page has none, or needs none.
    #[default]
    None,
    /// It's on its way. The page shows what is there.
    Reading,
    /// It's here.
    Here,
    /// It couldn't be read. [`StepAct::Again`](crate::StepAct::Again) tries it once more, and so does the page itself when the computer is
    /// back.
    Failed,
}

/// What a page asks the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Asks {
    /// The whole call.
    Whole,
    /// What the maker has kept for its page.
    Detail,
    /// What the view declares under this name.
    Read(String),
}

/// What the call's entry says about all this.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Named {
    rev: u64,
    message: Option<String>,
    call: Option<String>,
    has_detail: bool,
    /// How large its output is. The list says nothing else about it.
    output: Option<u64>,
    /// It has a result, or at least it doesn't run any more. A command that goes on in the background has answered, too.
    has_answered: bool,
}

impl Named {
    fn of(entry: &Entry) -> Self {
        let call = entry.content.get("callKey").and_then(Value::as_str);
        Self {
            rev: entry.rev,
            message: entry.message.clone(),
            call: call.filter(|key| !key.is_empty()).map(str::to_owned),
            has_detail: entry.content.get("detail") == Some(&Value::Bool(true)),
            output: entry.content.get("outputBytes").and_then(Value::as_u64),
            has_answered: entry.state != State::Running,
        }
    }
}

/// One of the reads that the view declares.
#[derive(Debug)]
struct Read {
    /// What the page is told. `None` as long as nothing has come.
    told: Option<Answer>,
    is_due: bool,
    is_away: bool,
    /// The call has changed while it was away, so it's asked for once more.
    has_changed: bool,
    /// Asking again changes nothing for as long as the page is open.
    is_final: bool,
    again_at: Option<Millis>,
    pause: Millis,
}

impl Default for Read {
    fn default() -> Self {
        Self {
            told: None,
            is_due: true,
            is_away: false,
            has_changed: false,
            is_final: false,
            again_at: None,
            pause: FIRST_PAUSE,
        }
    }
}

impl Read {
    /// The call has changed, or the way to the computer is new.
    fn asks_once_more(&mut self) {
        if self.is_final {
            return;
        }
        self.again_at = None;
        if self.is_away {
            self.has_changed = true;
        } else {
            self.is_due = true;
        }
    }

    fn passes(&mut self, now: Millis) {
        self.again_at = Some(now + self.pause);
        self.pause = (2 * self.pause).min(LONGEST_PAUSE);
    }

    fn came(&mut self, result: Result<&[u8], Option<&Failure>>, now: Millis) {
        self.is_away = false;
        match result.map(value_of) {
            Ok(Some(value)) => {
                self.told = Some(Answer::Ready(Arc::new(value)));
                self.pause = FIRST_PAUSE;
            }
            Ok(None) => self.told = Some(Answer::Failed(UNAVAILABLE.into())),
            Err(failure) => match failure.and_then(asking::code) {
                Some(UNAVAILABLE) if failure.is_some_and(can_pass) => {
                    self.told = None;
                    self.passes(now);
                }
                // Nobody has refused it: the answer was lost.
                None => {
                    self.told = Some(Answer::Failed(UNAVAILABLE.into()));
                    self.passes(now);
                }
                Some(code) => {
                    let known = TOLD.iter().find(|known| **known == code);
                    self.told = Some(Answer::Failed((*known.unwrap_or(&UNAVAILABLE)).into()));
                    // The call can still get what it's about. No other refusal goes away.
                    self.is_final = code != IDS_ABSENT;
                }
            },
        }
        if std::mem::take(&mut self.has_changed) {
            self.asks_once_more();
        }
    }
}

fn can_pass(failure: &Failure) -> bool {
    let Failure::Refused { detail, .. } = failure else {
        return false;
    };
    let can_pass = detail.as_ref().and_then(|detail| detail.get("retryable"));
    can_pass == Some(&Value::Bool(true))
}

/// The answer itself. A `null` is one, too.
fn value_of(body: &[u8]) -> Option<Value> {
    let mut body = serde_json::from_slice::<Value>(body).ok()?;
    match body.get_mut("result") {
        Some(result) => Some(result.take()),
        None => Some(body),
    }
}

/// What the page of one call reads beside it, for as long as it's open.
#[derive(Debug, Default)]
pub(super) struct Beside {
    needs: Needs,
    named: Named,
    pub detail: DetailState,
    /// What the maker has kept.
    pub kept: Option<Arc<Value>>,
    is_due: bool,
    /// An answer was lost already.
    is_second: bool,
    reads: BTreeMap<String, Read>,
    /// Another one whenever the page has to be made anew because of something in here.
    pub version: u64,
    /// When the page was opened, and until when its first showing is held back.
    began: Option<Millis>,
    held_until: Option<Millis>,
    /// The screen has it already, so there's nothing to wait for.
    pub is_shown: bool,
}

impl Beside {
    pub fn begins(&mut self, now: Millis) {
        self.began.get_or_insert(now);
    }

    /// The page reads these.
    pub fn takes(&mut self, needs: Needs) {
        if self.needs == needs {
            return;
        }
        self.reads.retain(|name, _| needs.reads.contains(name));
        for name in &needs.reads {
            self.reads.entry(name.clone()).or_default();
        }
        self.needs = needs;
        self.looks_for_a_detail();
        self.version += 1;
    }

    pub fn needs_live(&self) -> bool {
        self.needs.live && self.kept.is_none()
    }

    /// The chat says this of the call now.
    pub fn look(&mut self, entry: &Entry) {
        if self.named.rev == entry.rev {
            return;
        }
        let named = Named::of(entry);
        let is_other = self.named.message != named.message || self.named.call != named.call;
        self.named = named;
        for read in self.reads.values_mut() {
            // What was final was so for a call by another name.
            read.is_final &= !is_other;
            read.asks_once_more();
        }
        self.looks_for_a_detail();
    }

    fn looks_for_a_detail(&mut self) {
        if self.needs.detail && self.named.has_detail && self.detail == DetailState::None {
            self.is_due = true;
        }
    }

    fn set(&mut self, detail: DetailState) {
        if self.detail != detail {
            self.detail = detail;
            self.version += 1;
        }
    }

    /// Decides whether the first showing waits any longer. The whole call has the output, and `awaits_output` says that it's on its way.
    /// `awaits_page` says that there's no page yet at all.
    pub fn holds(&mut self, awaits_output: bool, awaits_page: bool, now: Millis) {
        let has_output = self.named.output.is_some_and(|bytes| bytes > 0);
        let awaits = awaits_page
            || self.detail == DetailState::Reading
            || awaits_output && self.needs.output && has_output;
        let until = self.began.unwrap_or(now) + HELD_BACK;
        self.held_until = (awaits && !self.is_shown && now < until).then_some(until);
    }

    /// The chat says that the call has given back nothing.
    pub fn has_no_output(&self) -> bool {
        self.named.output == Some(0)
    }

    /// The page isn't given out yet.
    pub fn holds_back(&self) -> bool {
        self.held_until.is_some()
    }

    /// Nobody waits for the first showing any more.
    pub fn lets_go(&mut self) {
        self.held_until = None;
    }

    /// Whether more is to come for the page.
    pub fn rest(&self) -> Rest {
        let awaits = |read: &Read| read.told.is_none() && self.named.has_answered;
        if self.detail == DetailState::Reading || self.reads.values().any(awaits) {
            Rest::Comes
        } else if self.detail == DetailState::Failed {
            Rest::Unread
        } else {
            Rest::Nothing
        }
    }

    /// The answers for the page. One that isn't here is still on its way.
    pub fn answers(&self) -> BTreeMap<String, Answer> {
        let told = self.reads.iter();
        told.filter_map(|(name, read)| Some((name.clone(), read.told.clone()?)))
            .collect()
    }

    /// Asks for what is due.
    pub fn ask(&mut self, asking: &mut Calls<Asks>, at: Option<&Address>, turn: &mut Turn) {
        let (Some(call), Some(place)) = (self.named.call.clone(), at) else {
            return;
        };
        let mut params = Map::new();
        params.insert("harness".into(), json!(place.harness));
        params.insert("session".into(), json!(place.session));
        params.insert("callKey".into(), json!(call));
        if self.is_due && !asking.has(|asks| *asks == Asks::Detail) {
            let what = (Service::Occipital, names::DETAIL);
            let params = Value::Object(params.clone());
            if asking.ask(Asks::Detail, at, what, params, Some(PATIENCE), turn) {
                self.is_due = false;
                self.set(DetailState::Reading);
            } else {
                // It stays due, for when the computer is back.
                self.set(DetailState::Failed);
            }
        }

        let Some(message) = self.named.message.clone() else {
            return;
        };
        if !self.named.has_answered {
            // It would only be refused until then.
            return;
        }
        params.insert("messageId".into(), json!(message));
        let mut away = self.reads.values().filter(|read| read.is_away).count();
        let mut is_new = false;
        for (name, read) in self.reads.iter_mut().filter(|(_, read)| read.is_due) {
            if away >= AT_ONCE {
                break;
            }
            params.insert("read".into(), json!(name));
            let asks = Asks::Read(name.clone());
            let what = (Service::Occipital, names::VIEW_READ);
            let params = Value::Object(params.clone());
            if asking.ask(asks, at, what, params, Some(PATIENCE), turn) {
                (read.is_due, read.is_away) = (false, true);
                away += 1;
            } else if read.told.is_none() {
                read.told = Some(Answer::Failed(UNAVAILABLE.into()));
                is_new = true;
            }
        }
        self.version += u64::from(is_new);
    }

    /// The answer about the detail, or why there's none. `None` in the place of the failure when it took too long.
    pub fn detail_came(&mut self, result: Result<&[u8], Option<&Failure>>) {
        match result {
            Ok(body) => match value_of(body).filter(Value::is_object) {
                Some(mut answer) => {
                    let kept = answer.get_mut("detail").map(Value::take);
                    // One that has none stays so. It never changes, and so it isn't asked for again.
                    self.kept = kept.filter(Value::is_object).map(Arc::new);
                    self.set(DetailState::Here);
                }
                None => self.set(DetailState::Failed),
            },
            Err(failure) => {
                let is_lost = failure.and_then(asking::code).is_none();
                if is_lost && !std::mem::replace(&mut self.is_second, true) {
                    self.is_due = true;
                } else {
                    self.set(DetailState::Failed);
                }
            }
        }
    }

    pub fn read_came(&mut self, name: &str, result: Result<&[u8], Option<&Failure>>, now: Millis) {
        if let Some(read) = self.reads.get_mut(name) {
            let before = read.told.clone();
            read.came(result, now);
            self.version += u64::from(before != read.told);
        }
    }

    /// The person wants the detail read once more.
    pub fn again(&mut self) {
        if self.detail == DetailState::Failed {
            self.is_due = true;
            self.is_second = false;
        }
    }

    /// Everything that was on its way was given up, and the way to the computer is new.
    pub fn starts_over(&mut self) {
        if matches!(self.detail, DetailState::Reading | DetailState::Failed) {
            self.is_due = true;
            self.is_second = false;
        }
        for read in self.reads.values_mut() {
            (read.is_away, read.has_changed) = (false, false);
            read.pause = FIRST_PAUSE;
            read.asks_once_more();
        }
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let again = self.reads.values().filter_map(|read| read.again_at);
        again.chain(self.held_until).min()
    }

    pub fn tick(&mut self, now: Millis) {
        for read in self.reads.values_mut() {
            if read.again_at.take_if(|at| now >= *at).is_some() {
                read.is_due = true;
            }
        }
        self.held_until.take_if(|until| now >= *until);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn beside() -> Beside {
        let mut beside = Beside::default();
        beside.takes(Needs {
            reads: vec!["output".into()],
            ..Needs::default()
        });
        beside
    }

    fn told(beside: &Beside) -> Option<Answer> {
        beside.answers().remove("output")
    }

    fn ready(value: Value) -> Option<Answer> {
        Some(Answer::Ready(Arc::new(value)))
    }

    fn refuses(beside: &mut Beside, code: &str, detail: Option<Value>) {
        let refusal = crate::refused(code, "a word of the module", detail);
        beside.read_came("output", Err(Some(&refusal)), 0);
    }

    #[test]
    fn a_page_is_told_the_answer_as_it_came() {
        let mut beside = beside();
        assert_eq!(told(&beside), None);
        for value in [
            json!({ "result": [1] }),
            json!(["a"]),
            json!(null),
            json!(0),
        ] {
            let body = json!({ "result": value }).to_string();
            beside.read_came("output", Ok(body.as_bytes()), 0);
            assert_eq!(told(&beside), ready(value));
        }
        // A read that the view doesn't declare is nobody's.
        beside.read_came("other", Ok(b"{}"), 0);
        assert_eq!(beside.answers().len(), 1);
    }

    #[test]
    fn a_page_is_told_only_the_known_codes() {
        for (code, shown) in [
            ("read_ids_absent", "read_ids_absent"),
            ("read_not_declared", "read_not_declared"),
            ("read_refused", "read_refused"),
            ("not_found", "not_found"),
            ("read_unavailable", "read_unavailable"),
            ("display_read_denied", "read_unavailable"),
        ] {
            let mut beside = beside();
            refuses(&mut beside, code, Some(json!({ "providerCode": "a" })));
            assert_eq!(told(&beside), Some(Answer::Failed(shown.into())), "{code}");
            assert_eq!(beside.wake_at(), None, "{code} doesn't pass");
        }
    }

    /// What was there gives way to nothing: the page shows what is true now, and nobody knows that at the moment.
    #[test]
    fn a_refusal_that_passes_says_nothing_yet() {
        let mut beside = beside();
        beside.read_came("output", Ok(br#"{"result":1}"#), 0);
        let passes = Some(json!({ "retryable": true }));
        refuses(&mut beside, "read_unavailable", passes);
        assert_eq!(told(&beside), None);
        assert_eq!(beside.wake_at(), Some(FIRST_PAUSE));
    }

    /// The connection was lost, or it took too long. That's said, and it's tried again.
    #[test]
    fn a_lost_answer_is_unavailable_and_tried_again() {
        for lost in [None, Some(&Failure::RouteDead)] {
            let mut beside = beside();
            beside.read_came("output", Err(lost), 0);
            assert_eq!(told(&beside), Some(Answer::Failed(UNAVAILABLE.into())));
            assert_eq!(beside.wake_at(), Some(FIRST_PAUSE));
        }
    }

    #[test]
    fn a_detail_that_the_computer_does_not_have_is_an_answer() {
        let mut beside = Beside::default();
        beside.detail_came(Ok(b"{\"result\":{}}"));
        assert_eq!((beside.detail, &beside.kept), (DetailState::Here, &None));
        // The same for what a maker writes while its call runs: the page has that from its command.
        beside.detail_came(Ok(b"{\"result\":{\"live\":{\"seq\":2}}}"));
        assert_eq!((beside.detail, &beside.kept), (DetailState::Here, &None));
    }
}
