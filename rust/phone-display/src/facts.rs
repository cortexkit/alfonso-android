//! What is known of a call, and what of it a template gets to see.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use occipital_lang::Profile;
use phone_merge::Millis;
use serde_json::{Value, json};

use crate::events::{CallName, Pin};
use crate::opens::CanOpen;

/// A call of a tool, as an entry of the chat's list says it.
///
/// It's the same call as long as nothing in it changes, so an equal one costs no work.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Call {
    /// It isn't a call but a message that a module has sent to the chat, and its data are the arguments. Only a record whose
    /// writer is the one that its pin names may be drawn: `NoticeRecord::pin` of the shared rules looks at that.
    pub is_notice: bool,
    /// Its arguments, shortened as they came. `None` if the entry has none that are an object.
    pub input: Option<Arc<Value>>,
    /// Which of them are shortened, by their JSON pointers.
    pub shortened: Vec<String>,
    /// The list says that it runs (`running`). Having a place in the list doesn't count: a chat can end while a call has no
    /// result, and then nothing runs.
    pub runs: bool,
    /// How it ended. `None` as long as there is no result.
    pub end: Option<End>,
    /// When it began, in Unix milliseconds.
    pub began: Option<Millis>,
    /// When it ended.
    pub ended: Option<Millis>,
    /// How many bytes it has given back.
    pub output_bytes: Option<u64>,
    /// What the tool's maker has recorded at its beginning.
    pub start: Option<Arc<Value>>,
    /// What the maker has recorded at its end.
    pub record: Option<Arc<Value>>,
    /// What the maker has recorded after that, for a call that went on or that waited for the person.
    pub completion: Option<Arc<Value>>,
    /// How many lines the plain row of the call has below its first one: the question that it asked, or the post that it
    /// wrote.
    pub plain_below: u8,
}

/// How a call has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// It has a result.
    Answered {
        /// The result says that it failed.
        failed: bool,
    },
    /// Its turn has ended without one, for this reason, in the runner's own word.
    Unanswered(String),
}

/// A call whose page is open. More of it is known than its row says.
#[derive(Clone, Debug, PartialEq)]
pub struct PageCall {
    /// Its name. While it's the same one, the page keeps the card that it has begun with.
    pub name: CallName,
    /// The tool's pin.
    pub pin: Option<Pin>,
    /// The call. Its arguments are the whole ones, once they are here.
    pub call: Arc<Call>,
    /// All of what it has given back, as lines: without what colors a terminal. `None` while it isn't here, or if nothing is
    /// kept.
    pub output: Option<Arc<str>>,
    /// What the maker has kept for the page.
    pub detail: Option<Arc<Value>>,
    /// What the maker tells while the call runs, with its number.
    pub live: Option<Arc<Value>>,
    /// The pictures and files that it has given back.
    pub media: Vec<Media>,
    /// The answers to what the view declares to be read for its page, by their names there. One that isn't here is still on its
    /// way.
    pub reads: BTreeMap<String, Answer>,
    /// What the head of the page is called. A fact that only says the same is left out.
    pub title: Option<String>,
    /// The time zone of the person, such as `Europe/Madrid`.
    pub zone: String,
    /// What the app can open.
    pub can_open: Arc<CanOpen>,
    /// What names and project links mean in the chat's replies, if known to the caller.
    pub words: Option<crate::WordContext>,
    /// How everything stands that isn't in here.
    pub rest: Rest,
    /// What the page needs beside that if the tool's maker has drawn none. `None` for a message of a module, which is no call of a tool.
    pub tool: Option<Arc<ToolCall>>,
}

/// What is known of a call for the page of a tool whose maker has drawn none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolCall {
    /// The tool's name, as it was recorded.
    pub tool: String,
    /// The arguments as they were written, a JSON object. The order of what is in them counts.
    pub arguments: Option<Arc<str>>,
    /// Something of them is missing.
    pub is_cut: bool,
    /// The whole call is on its way. Without it, what is here is all that there will be.
    pub comes: bool,
    /// How the call has ended, in the word of its runner.
    pub status: Option<String>,
    /// The title and the quieter second part in the head of the page. What stands there isn't said once more below.
    pub head: (String, String),
    /// The Fonso whose call it is: its id, and what it's called.
    pub fonso: (String, String),
    /// What the phone calls all Fonsos that it knows, by their ids.
    pub names: Arc<HashMap<String, String>>,
    /// How many minutes the person's clock is ahead of UTC: now, and when the call began.
    pub minutes_east: (i32, i32),
}

/// Whether more is to come for the page of a call. It decides what an empty place on the page says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rest {
    /// There's nothing more.
    #[default]
    Nothing,
    /// Something is on its way.
    Comes,
    /// Something couldn't be read.
    Unread,
}

/// What the maker's page of a call reads beside the call itself. Each but the first is a question to the computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Needs {
    /// [`PageCall::output`]. It comes with the whole call, which every page reads, so it's no question of its own.
    pub output: bool,
    /// [`PageCall::detail`].
    pub detail: bool,
    /// [`PageCall::live`].
    pub live: bool,
    /// [`PageCall::reads`], by the names that the view declares, each once.
    pub reads: Vec<String>,
}

/// A picture or a file that a call has given back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Media {
    /// Its name.
    pub id: String,
    /// Its type.
    pub mime: String,
    /// Its size.
    pub bytes: Option<u64>,
    /// How wide and how high it is.
    pub size: Option<(u32, u32)>,
}

/// The answer to something that is read for a page.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// The maker's module has said this.
    Ready(Arc<Value>),
    /// It couldn't be read. This is the code.
    Failed(String),
}

/// How a call stands, as a template sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Running,
    Answered,
    Unanswered,
}

impl Phase {
    fn name(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Answered => "answered",
            Self::Unanswered => "unanswered",
        }
    }
}

impl Call {
    /// Only a result ends a call, and only the word of its runner or of its maker says that it runs. That it's stored says
    /// nothing. `None` if nobody knows.
    fn phase(&self) -> Option<Phase> {
        match &self.end {
            // It has arrived. That's all that can happen to it, and the makers' templates are checked with this word.
            _ if self.is_notice => Some(Phase::Answered),
            Some(End::Answered { .. }) => Some(Phase::Answered),
            Some(End::Unanswered(_)) => Some(Phase::Unanswered),
            None if self.runs || self.start.is_some() && self.record.is_none() => {
                Some(Phase::Running)
            }
            None => None,
        }
    }

    /// Nothing more happens to it, as far as anybody has said.
    pub(crate) fn is_over(&self) -> bool {
        self.is_notice || self.end.is_some()
    }

    pub(crate) fn has_failed(&self) -> bool {
        self.end == Some(End::Answered { failed: true })
    }

    fn has_result(&self) -> bool {
        matches!(self.end, Some(End::Answered { .. }))
    }

    /// It waits for something, such as the person's word.
    fn is_held(&self) -> bool {
        let outcome = self
            .record
            .as_ref()
            .and_then(|record| record.get("outcome"));
        outcome.and_then(Value::as_str) == Some("held")
    }

    /// Whether the maker's card may say how the call stands.
    ///
    /// A record can be here before the result, and most templates say "Done" as soon as there's a record. So without a
    /// result only a record counts that says that the call waits.
    pub(crate) fn can_say_how_it_stands(&self) -> bool {
        self.is_notice || self.has_result() || self.is_held()
    }

    /// What a template sees of it, as `view`. `None` if nobody knows how the call stands.
    ///
    /// `start` is what was recorded at the call's beginning, if the entry doesn't have it any more: a computer takes it away
    /// when the record is there, and for a moment that record doesn't count yet.
    fn view(&self, start: Option<&Value>) -> Option<Value> {
        let phase = self.phase()?;
        let (failed, unanswered) = match &self.end {
            Some(End::Answered { failed }) => (Some(failed), None),
            Some(End::Unanswered(why)) => (None, Some(why.as_str()).filter(|why| !why.is_empty())),
            None => (None, None),
        };
        let counts = self.can_say_how_it_stands();
        let record = self.record.as_ref().filter(|_| counts);
        let completion = self.completion.as_ref().filter(|_| self.has_result());
        let start = self.start.as_deref().or(start);
        Some(json!({
            "call": {
                "phase": phase.name(),
                "startedAtMs": self.began,
                "finishedAtMs": self.ended,
                "isError": failed,
                "outputBytes": self.output_bytes,
                "unanswered": unanswered,
            },
            "record": record,
            "completion": completion,
            "start": start.filter(|_| record.is_none()),
        }))
    }
}

/// Everything that a template sees of one call.
#[derive(Debug)]
pub(crate) struct Seen {
    pub is_notice: bool,
    pub input: Value,
    pub shortened: Vec<String>,
    pub view: Value,
    pub zone: String,
    pub now: Millis,
    pub profile: Profile,
}

impl Seen {
    /// For a row. `None` if the call can only have the plain one.
    pub fn of_row(call: &Call, start: Option<&Value>) -> Option<Self> {
        Some(Self {
            is_notice: call.is_notice,
            input: object(call.input.as_deref())?,
            shortened: call.shortened.clone(),
            view: call.view(start)?,
            // A row can't say a time, so it doesn't matter which one it is, and no row changes with it.
            zone: "UTC".into(),
            now: 0,
            profile: Profile::ToolRow,
        })
    }

    /// For a page. `reads` are the names that the view declares.
    pub fn of_page(page: &PageCall, reads: &[String], now: Millis) -> Option<Self> {
        let mut view = page.call.view(None)?;
        let media = page.media.iter().map(|media| {
            json!({
                "id": media.id,
                "mime": media.mime,
                "bytes": media.bytes,
                "width": media.size.map(|(width, _)| width),
                "height": media.size.map(|(_, height)| height),
            })
        });
        let answers = reads.iter().map(|name| {
            let answer = match page.reads.get(name) {
                None => Value::Null,
                Some(Answer::Ready(value)) => json!({ "status": "ready", "value": value }),
                Some(Answer::Failed(code)) => json!({ "status": "failed", "code": code }),
            };
            (name.clone(), answer)
        });
        view["output"] = json!(page.output);
        view["detail"] = object(page.detail.as_deref()).unwrap_or_default();
        view["live"] = object(page.live.as_deref()).unwrap_or_default();
        view["media"] = media.collect();
        view["reads"] = Value::Object(answers.collect());
        Some(Self {
            is_notice: page.call.is_notice,
            input: object(page.call.input.as_deref())?,
            shortened: page.call.shortened.clone(),
            view,
            zone: page.zone.clone(),
            now,
            profile: Profile::ToolPage,
        })
    }
}

fn object(value: Option<&Value>) -> Option<Value> {
    value.filter(|value| value.is_object()).cloned()
}
