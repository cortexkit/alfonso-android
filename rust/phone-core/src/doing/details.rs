//! What a computer says about a chat beside its messages: `session.details`.
//!
//! Two want something of it, the files of messages and the commands with "/", and one question brings both. So it's asked once in a
//! session for each chat, by whoever needs it first, and the other one gets the same answer.

use std::collections::BTreeMap;

use chat_outbox::Address;
use phone_changes::Answer;
use phone_documents::Rank;
use phone_views::{ComputerKey, Millis, Now};
use phone_wire::services::OCCIPITAL;
use serde_json::json;

use super::{Do, Doing};
use crate::calls::Call;
use crate::driver::LookNumber;

/// How long it may take. Without the answer the files go all the same, and a chat has no commands.
const DETAILS: Millis = 20_000;

#[derive(Default)]
pub(super) struct Details {
    /// How it stands with each chat in the present session of its computer.
    chats: BTreeMap<Address, Stands>,
    /// The questions that are out, and whether the commands wait for the answer. One of a session that is over ends by itself.
    asked: BTreeMap<LookNumber, bool>,
}

enum Stands {
    Asked(LookNumber),
    /// The answer as it has come.
    Known(Vec<u8>),
}

impl Doing {
    /// Files have to come to this chat, and they have to know what it takes.
    pub(super) fn files_want_the_details(&mut self, chat: Address) {
        if !self.details.chats.contains_key(&chat) {
            // Somebody waits for the message.
            self.asks_for_the_details(chat, None, false);
        }
    }

    pub fn commands_want_the_details(&mut self, chat: Address) {
        match self.details.chats.get(&chat) {
            Some(Stands::Known(body)) => {
                let answer = Answer::Body(body.clone());
                self.act(Do::DetailsCame(chat, Some(answer)));
            }
            Some(Stands::Asked(look)) => {
                if let Some(waits) = self.details.asked.get_mut(look) {
                    *waits = true;
                }
            }
            // It waits for its turn behind the calls of the chat itself.
            None => self.asks_for_the_details(chat, Some(Rank::Opened), true),
        }
    }

    fn asks_for_the_details(&mut self, chat: Address, rank: Option<Rank>, for_commands: bool) {
        let params = json!({
            "session": chat.session,
            "harness": chat.harness,
            "attachmentLimits": true,
            "commandSubject": true,
        });
        let call = Call {
            service: OCCIPITAL,
            operation: "session.details",
            params: params.to_string(),
        };
        let look = self.look_for_the_details(chat.clone(), rank, call, DETAILS);
        self.details.asked.insert(look, for_commands);
        self.details.chats.insert(chat, Stands::Asked(look));
    }

    /// The answer to such a question, or that there is none.
    pub(super) fn details_were_read(
        &mut self,
        look: LookNumber,
        chat: Address,
        answer: Option<Answer>,
        now: Now,
    ) {
        let commands_wait = self.details.asked.remove(&look).unwrap_or_default();
        if matches!(self.details.chats.get(&chat), Some(Stands::Asked(its)) if *its == look) {
            match &answer {
                Some(Answer::Body(body)) => {
                    let known = Stands::Known(body.clone());
                    self.details.chats.insert(chat.clone(), known);
                }
                // Whoever asks next asks the computer.
                _ => drop(self.details.chats.remove(&chat)),
            }
        }
        self.limits_were_read(chat.clone(), answer.as_ref(), now);
        if commands_wait {
            self.act(Do::DetailsCame(chat, answer));
        }
    }

    /// A new session has begun with this computer. The Fonso may have got another model since the last one.
    pub(super) fn details_are_old(&mut self, computer: &ComputerKey) {
        let is_there = |chat: &Address| chat.computer.as_str() == computer.as_str();
        self.details.chats.retain(|chat, _| !is_there(chat));
    }
}
