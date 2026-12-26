//! How far the summary of the open chat's history is: Magic Context's section `summarizer`.
//!
//! The crate [says](phone_commands::Commands::wants_summary) whether it wants to know it, which is only while the person looks at a chat
//! that Magic Context has commands for. Then the section is read at once, and once more each time that `context.watch` names the chat.
//! The notices say only that something has changed. While a summary runs, that's a small question every few seconds.

use phone_changes::Answer;
use phone_chat::Number;
use phone_commands::{Chat, Event};
use phone_documents::Rank;
use phone_link::Millis;
use phone_wire::services::MAGIC_CONTEXT;
use serde::Deserialize;
use serde_json::value::RawValue;

use super::{Commanding, QUESTION, ToDo};
use crate::calls::Call;
use crate::chatting::{ChatOrder, ChatRefusal, ChatReport};
use crate::clock::Time;
use crate::driver::{LookNumber, Order, SessionId};

/// The first pause before a watch that has ended is opened again. It doubles each time, up to the longest one.
const PAUSE: Millis = 1_000;
const LONGEST_PAUSE: Millis = 60_000;

/// What the crate wants to know.
#[derive(Clone, PartialEq)]
struct Wish {
    chat: Chat,
    /// The chat's three names as its computer has given them, as JSON.
    names: String,
    since: Option<Millis>,
}

#[derive(Default)]
pub(super) struct Following {
    wish: Option<Wish>,
    /// The session in which it's followed. In another one everything begins anew.
    session: Option<SessionId>,
    watch: Watch,
    pause: Millis,
    /// Something may have changed since the section was asked for the last time.
    is_due: bool,
    /// The reading that is out, and when it was asked for.
    reads: Option<(LookNumber, Millis)>,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Watch {
    #[default]
    Closed,
    /// It's opened again at this moment.
    Pauses(Millis),
    Open(Number),
    /// The computer doesn't offer it in this session. Then the section is only read when the crate wants something else.
    NotOffered,
}

impl Following {
    pub fn wake_at(&self) -> Option<Millis> {
        match self.watch {
            Watch::Pauses(until) => Some(until),
            _ => None,
        }
    }
}

/// Whether a notice names this chat. One that can't be read may do so.
fn names_it(body: &[u8], chat: &Chat) -> bool {
    #[derive(Deserialize)]
    struct Envelope<'a> {
        #[serde(borrow)]
        result: &'a RawValue,
    }
    #[derive(Deserialize)]
    struct Notice {
        sessions: Vec<One>,
    }
    #[derive(Deserialize)]
    struct One {
        harness: String,
        session: String,
    }
    let bare = serde_json::from_slice::<Envelope>(body).map(|envelope| envelope.result.get());
    let notice = match bare {
        Ok(body) => serde_json::from_str::<Notice>(body),
        Err(_) => serde_json::from_slice(body),
    };
    let is_it = |one: &One| one.harness == chat.harness && one.session == chat.session;
    notice.map_or(true, |notice| notice.sessions.iter().any(is_it))
}

impl Commanding {
    /// Compares what the crate wants with what is under way.
    pub(super) fn summary_follows(&mut self, now: Time) {
        let wish = self.machine.wants_summary().map(|wish| Wish {
            chat: wish.chat.clone(),
            names: wish.names.get().to_owned(),
            since: wish.since,
        });
        let session = wish
            .as_ref()
            .and_then(|wish| self.session_with(&wish.chat.computer));
        let is_about = |wish: &Option<Wish>| {
            (wish.as_ref()).map(|wish| (wish.chat.clone(), wish.names.clone()))
        };
        let is_same = is_about(&wish) == is_about(&self.summary.wish);
        if !is_same || session != self.summary.session {
            self.ends_the_summary(session.is_some() && session == self.summary.session);
            self.summary.session = session;
            self.summary.is_due = true;
        }
        self.summary.is_due |= wish != self.summary.wish;
        self.summary.wish = wish;
        let (Some(wish), Some(session)) = (self.summary.wish.clone(), session) else {
            return;
        };
        let is_open_again = match self.summary.watch {
            Watch::Closed => true,
            Watch::Pauses(until) => until <= now.steady,
            Watch::Open(_) | Watch::NotOffered => false,
        };
        if is_open_again {
            let number = Number(self.next());
            self.summary.watch = Watch::Open(number);
            self.act(ToDo::Order(Order::Chat(ChatOrder::Watch {
                number,
                computer: wish.chat.computer.as_str().into(),
                session,
                call: Call {
                    service: MAGIC_CONTEXT,
                    operation: "context.watch",
                    params: format!(r#"{{"sessions":[{}]}}"#, wish.names),
                },
            })));
        }
        if self.summary.is_due && self.summary.reads.is_none() {
            self.summary.is_due = false;
            let look = LookNumber(self.next());
            self.summary.reads = Some((look, now.steady));
            self.act(ToDo::Order(Order::Fetch {
                look,
                computer: wish.chat.computer.as_str().into(),
                call: Call {
                    service: MAGIC_CONTEXT,
                    operation: "session_data.read",
                    params: format!(r#"{{"section":"summarizer","session":{}}}"#, wish.names),
                },
                time: QUESTION,
                rank: match wish.since {
                    // They have asked for this summary and look at its card.
                    Some(_) => Rank::Opened,
                    None => Rank::Link,
                },
            }));
        }
    }

    /// Nothing of what is under way is of use any more. What was opened in a session that is over has ended with it.
    fn ends_the_summary(&mut self, is_in_its_session: bool) {
        if let Watch::Open(number) = std::mem::take(&mut self.summary.watch)
            && is_in_its_session
        {
            self.act(ToDo::Order(Order::Chat(ChatOrder::Close(number))));
        }
        if let Some((look, _)) = self.summary.reads.take() {
            self.act(ToDo::Order(Order::ForgetLook(look)));
        }
        self.summary.pause = 0;
    }

    pub(super) fn summary_was_read(&mut self, look: LookNumber, answer: Option<Answer>, now: Time) {
        let Some((_, asked)) = self.summary.reads.take_if(|(its, _)| *its == look) else {
            return;
        };
        let chat = self.summary.wish.as_ref().map(|wish| wish.chat.clone());
        match (answer, chat) {
            (Some(Answer::Body(body)), Some(chat)) => {
                self.tell(Event::Summary { chat, asked, body }, now);
            }
            // The next notice or the next session tries it again. What is on the page stays.
            _ => self.summary_follows(now),
        }
    }

    /// Something has come of the watch.
    pub fn watch_says(&mut self, report: ChatReport, now: Time) {
        if self.summary.watch != Watch::Open(report.number()) {
            return;
        }
        match report {
            // What has changed before the watch was there, no notice has told.
            ChatReport::WatchStands(_) => {
                self.summary.pause = 0;
                self.summary.is_due = true;
            }
            ChatReport::Notice(_, body) => {
                let chat = self.summary.wish.as_ref().map(|wish| &wish.chat);
                self.summary.is_due |= chat.is_some_and(|chat| names_it(&body, chat));
            }
            ChatReport::WatchEnded(_, Err(ChatRefusal::Service { .. })) => {
                self.summary.watch = Watch::NotOffered;
            }
            ChatReport::WatchEnded(..) => {
                self.summary.pause = (2 * self.summary.pause).clamp(PAUSE, LONGEST_PAUSE);
                let until = now.steady.saturating_add(self.summary.pause);
                self.summary.watch = Watch::Pauses(until);
            }
            ChatReport::Answered(..) | ChatReport::TooSlow(_) | ChatReport::DidNotRun(_) => {}
        }
        self.summary_follows(now);
    }
}
