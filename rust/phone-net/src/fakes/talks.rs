//! Chats that can be read on a [`FakeComputer`]. What they are and how they are served is decided in `phone-chat`; here they get
//! a connection. Beside them, `chats` has those that take messages with files.

use phone_chat::Failure;
use phone_chat::fakes::{Computer, Sent};
use serde_json::{Value, json};

use super::computer::{Asked, FakeComputer, Inside, Offer, Reply, State, frame};
use crate::computer::lock;

/// What a computer offers whose chats can be read.
pub const READABLE: [Offer; 5] = [
    Offer::Reads("occipital", "session.chat_read"),
    Offer::Changes("occipital", "session.chat_take_back"),
    Offer::Changes("occipital", "session.stop"),
    Offer::Changes("occipital", "session.enqueue_user_message"),
    Offer::Watches("occipital", "session.chat_watch"),
];

/// What it offers beside [`READABLE`] when a step of the work can be opened there and its messages can be searched.
pub const BEHIND: [Offer; 5] = [
    Offer::Reads("occipital", "session.transcript_page"),
    Offer::Reads("entorhinal", "agent.session_for_harness"),
    Offer::Reads("magic-context", "context.search"),
    Offer::Watches("aft", "shells.watch"),
    Offer::Watches("aft", "shells.output"),
];

/// Watches are counted in each session from the beginning, and the chats want a number for each.
const SESSION: u64 = 1 << 32;

fn is_served(operation: &str) -> bool {
    let name = |offer: &Offer| match offer {
        Offer::Reads(_, name)
        | Offer::Changes(_, name)
        | Offer::Takes(_, name, _)
        | Offer::Watches(_, name) => *name,
    };
    let mut served = READABLE.iter().chain(&BEHIND);
    served.any(|offer| name(offer) == operation)
}

impl FakeComputer {
    /// It has these chats from now on, and serves them. It offers them only when [`READABLE`] are among its offers, and what
    /// is behind them only with [`BEHIND`].
    pub fn serves_chats(&self, chats: Computer) {
        self.state().chats = Some(chats);
    }

    /// Does something to its chats, or looks into them. Whoever watches them hears what is new.
    pub fn in_its_chats<T>(&self, what: impl FnOnce(&mut Computer) -> T) -> T {
        let done = what(self.state().chats.as_mut().expect("it has chats"));
        self.0.chats_say_what_is_new();
        done
    }
}

impl Inside {
    /// What the chats answer to a call. `None` when it isn't for them.
    pub(super) fn asks_the_chats(&self, asked: &Asked) -> Option<Reply> {
        let mut state = lock(&self.state);
        let chats = state
            .chats
            .as_mut()
            .filter(|_| is_served(&asked.operation))?;
        let body: Value = serde_json::from_slice(&asked.body).expect("it's JSON");
        Some(match chats.answers(&asked.operation, &body["params"]) {
            Ok(answer) => Reply::Body(answer),
            Err(Failure::Refused { code, detail, .. }) => {
                // Only a test comes here, and seldom.
                let code = Box::leak(code.into_boxed_str());
                Reply::Refused(code, detail.unwrap_or(Value::Null))
            }
            Err(_) => unreachable!("a service refuses in its own words"),
        })
    }

    pub(super) fn watches_a_chat(&self, session: usize, id: u64, operation: &str, params: &[u8]) {
        {
            let mut state = lock(&self.state);
            // One that was refused isn't open.
            let is_open = state.sessions[session].watches.contains_key(&id);
            let chats = state.chats.as_mut();
            if let Some(chats) = chats.filter(|_| is_open && is_served(operation)) {
                let params = serde_json::from_slice(params).expect("it's JSON");
                chats.watch(session as u64 * SESSION + id, operation, &params);
            }
        }
        self.chats_say_what_is_new();
    }

    pub(super) fn leaves_a_chat(&self, session: usize, id: u64) {
        lock(&self.state).nobody_watches(session, [id]);
    }

    /// Sends what the chats have to say by themselves.
    pub(super) fn chats_say_what_is_new(&self) {
        let mut state = lock(&self.state);
        let Some(chats) = &mut state.chats else {
            return;
        };
        for (number, sent) in std::mem::take(&mut chats.notices) {
            let id = number % SESSION;
            let session = usize::try_from(number / SESSION).expect("a small number");
            let session = &mut state.sessions[session];
            if !session.watches.contains_key(&id) {
                continue;
            }
            if let Sent::End(_) | Sent::Refused(_) = sent {
                session.watches.remove(&id);
            }
            session.send(match sent {
                Sent::Notice(body) => frame(
                    &json!({"type": "notice", "id": id}),
                    body.to_string().into_bytes(),
                ),
                Sent::End(is_lost) => {
                    let reason = if is_lost {
                        "module_restarted"
                    } else {
                        "completed"
                    };
                    frame(
                        &json!({"type": "end", "id": id, "reason": reason}),
                        Vec::new(),
                    )
                }
                Sent::Refused(why) => {
                    let Failure::Refused {
                        code,
                        message,
                        detail,
                    } = why
                    else {
                        unreachable!("a service refuses in its own words");
                    };
                    let body = json!({"code": code, "message": message, "detail": detail});
                    frame(
                        &json!({"type": "end", "id": id, "reason": "module_error"}),
                        body.to_string().into_bytes(),
                    )
                }
            });
        }
    }
}

impl State {
    pub(super) fn nobody_watches(
        &mut self,
        session: usize,
        watches: impl IntoIterator<Item = u64>,
    ) {
        if let Some(chats) = &mut self.chats {
            for id in watches {
                chats.close(session as u64 * SESSION + id);
            }
        }
    }
}
