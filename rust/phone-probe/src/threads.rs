//! Opens a thread through the app feature and scrolls until both edges are known.

use phone_all::{
    Input, OnThread, Open, OpenThread, Page, ThreadPhase, ThreadSide, ThreadUrgency, Threads,
    ThreadsPage,
};
use phone_core::phone_chat::Says;
use phone_core::phone_feature::{Feature, PageNumber};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::deeds::Showing;
use crate::lines::{End, PageName, Refusal};
use crate::phone::Phone;

#[derive(Deserialize)]
pub struct ThreadOf {
    fonso: String,
    #[serde(flatten)]
    target: Target,
    words: Option<usize>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Target {
    Card {
        row: String,
    },
    Pair {
        other: String,
        message: Option<String>,
    },
}

pub struct Reading {
    of: ThreadOf,
    chat: Showing,
    page: Option<PageNumber>,
    scrolled_at: Option<u64>,
}

impl Reading {
    pub fn new(of: ThreadOf) -> Self {
        let chat = Showing::new(PageName::Chat {
            fonso: of.fonso.clone(),
            level: None,
            words: None,
        });
        Self {
            of,
            chat,
            page: None,
            scrolled_at: None,
        }
    }

    fn target(&self, phone: &Phone) -> Option<Result<OpenThread, Refusal>> {
        let chat = phone.pages.chat_of(&self.of.fonso)?;
        let fonso = phone.pages.fonso_named(chat.fonso.as_str())?;
        let Some(computer) = fonso.on.clone() else {
            return Some(Err(Refusal::new(
                "no_computer",
                "the chat has no known computer",
            )));
        };
        let (other, message) = match &self.of.target {
            Target::Card { row } => {
                let Some(row) = chat
                    .rows
                    .iter()
                    .find(|one| one.key.as_ref() == row.as_str())
                else {
                    return chat
                        .is_settled()
                        .then(|| Err(Refusal::new("no_such_row", "the chat has no such card")));
                };
                let letter = match &row.says {
                    Says::BetweenFonsos(letter) => Some(letter.as_ref()),
                    Says::Arrivals { rows, .. } if rows.len() == 1 => rows.first(),
                    Says::Notice(notice) => Some(&notice.letter),
                    _ => None,
                };
                let Some(peer) = letter.and_then(|letter| letter.peer.as_ref()) else {
                    return Some(Err(Refusal::new(
                        "no_thread",
                        "the card does not name a conversation",
                    )));
                };
                (peer.other.as_str().into(), peer.message.clone())
            }
            Target::Pair { other, message } => {
                let other = phone
                    .pages
                    .fonso_named(other)
                    .map_or_else(|| other.as_str().into(), |one| one.fonso.clone());
                (other, message.clone())
            }
        };
        Some(Ok(OpenThread {
            fonso: fonso.fonso.clone(),
            other,
            computer,
            message,
        }))
    }

    pub fn goes_on(&mut self, phone: &mut Phone) -> Option<End> {
        let Some(page) = self.page else {
            if phone.open_page_of(Threads::NAME).is_some() {
                return Some(Err(Refusal::new(
                    "busy",
                    "another thread read is still open",
                )));
            }
            if let Err(why) = self.chat.is_there(phone)? {
                return Some(Err(why));
            }
            let open = match self.target(phone)? {
                Ok(open) => open,
                Err(why) => return Some(Err(why)),
            };
            self.page = Some(phone.opens_a_feature(Open::Threads(open)));
            return None;
        };
        if phone.open_page_of(Threads::NAME) != Some(page) {
            return Some(Err(Refusal::new("closed", "the thread is no longer open")));
        }
        if let Some(why) = phone.was_refused(page) {
            return Some(Err(Refusal::new(why, "the app did not open the thread")));
        }
        let revision = phone.pages.features.revision_of(page)?;
        let Page::Threads(shown) = phone.pages.features.with(page)? else {
            return None;
        };
        let thread = &shown.thread;
        if thread.reading.is_some() || thread.phase == ThreadPhase::Loading {
            return None;
        }
        let error = if thread.phase == ThreadPhase::Refused {
            Some(Refusal::new(
                "refused",
                "this computer did not allow the thread",
            ))
        } else if thread.phase == ThreadPhase::Failed || thread.older_failed {
            Some(Refusal::new("failed", "the conversation could not be read"))
        } else {
            None
        };
        if let Some(error) = error {
            return Some(Err(error));
        }
        let scroll = if thread.more_older {
            OnThread::Older
        } else if thread.more_newer {
            OnThread::Newer
        } else {
            return Some(Ok(page_json(shown, self.of.words)));
        };
        if self.scrolled_at != Some(revision) {
            self.scrolled_at = Some(revision);
            phone.does_at_a_feature(page, Input::Threads(scroll));
        }
        None
    }

    pub fn close(&self, phone: &mut Phone) {
        if let Some(page) = self.page {
            phone.closes_a_feature(page);
        }
    }
}

fn page_json(shown: &ThreadsPage, words: Option<usize>) -> Value {
    let rows = shown.thread.groups.iter().flat_map(|group| {
        group.messages.iter().map(move |message| {
            let side = match group.side { ThreadSide::Chat => "chat", ThreadSide::Other => "other" };
            let urgency = message.urgency.map(|one| match one { ThreadUrgency::High => "high", ThreadUrgency::Low => "low" });
            let mut row = json!({ "id": &*message.id, "side": side, "sent_at": message.sent_at, "urgency": urgency });
            if let Some(words) = words {
                row["words"] = Value::String(message.words.plain().chars().take(words).collect());
            }
            row
        })
    }).collect::<Vec<_>>();
    json!({
        "page": "thread",
        "fonso": shown.open.fonso.as_str(),
        "other": shown.open.other.as_str(),
        "anchor": shown.thread.anchor.as_deref(),
        "from_alternate": shown.from_alternate,
        "messages": rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lines::{Op, read};

    #[test]
    fn probe_thread_names_a_card_or_an_explicit_pair() {
        let line = r#"{"id":1,"op":"thread","fonso":"Ada","row":"m5#ccall_6000"}"#;
        let Op::Thread(card) = read(line).unwrap_or_else(|_| panic!("card command")).op else {
            panic!("wrong operation");
        };
        assert!(matches!(card.target, Target::Card { row } if row == "m5#ccall_6000"));
        assert!(card.words.is_none());

        let line = r#"{"id":2,"op":"thread","fonso":"Ada","other":"agent_moss","message":"pm_01","words":80}"#;
        let Op::Thread(pair) = read(line).unwrap_or_else(|_| panic!("pair command")).op else {
            panic!("wrong operation");
        };
        assert!(
            matches!(pair.target, Target::Pair { other, message: Some(id) } if other == "agent_moss" && id == "pm_01")
        );
        assert_eq!(pair.words, Some(80));
    }
}
