//! The seven answers that the page stands on: what each says, and when it's read.

pub(crate) mod answers;
mod when;

use std::{collections::BTreeMap, sync::Arc};

use phone_wire::services::{CEREBELLUM, ENTORHINAL, MAGIC_CONTEXT, PLEXUS, PREFRONTAL};
use serde_json::{Value, json};

use crate::{
    events::{Came, Chat, Fonso, InProject, Millis, Read, Tab},
    facts::*,
};
use when::Lanes;
pub use when::{AskId, What};

const SECOND: Millis = 1_000;
/// Nobody waits longer for a list.
pub(crate) const A_LIST: Millis = 20 * SECOND;
/// The service may have to set up the source first, and then to list all of it. Its contract asks for so long.
const CHOICES: Millis = 300 * SECOND;

/// Why the last reading of something has brought nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// There was no answer.
    NoAnswer,
    /// The service has refused it.
    Refused {
        /// The code.
        code: Arc<str>,
        /// The code of a closer reason, if there is one.
        reason: Option<Arc<str>>,
    },
    /// The answer can't be read.
    Unreadable,
}

/// What an answer has brought.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum News {
    Configuration,
    Plugins,
    Abilities,
    Choices(Arc<str>),
    /// Nothing that a draft is about.
    Other,
    /// The reading has failed, see [`Reading::trouble`].
    Trouble(What),
    /// The computer is just handing the Fonso over.
    Moving,
    /// The computer doesn't have the Fonso any more.
    Elsewhere,
}

/// Everything that is known of one Fonso.
#[derive(Debug)]
pub(crate) struct Reading {
    fonso: Fonso,
    lanes: Lanes,
    pub configuration: Option<Configuration>,
    /// When the computer has said that.
    pub read_at: Option<Millis>,
    pub roles: Option<Vec<Role>>,
    pub plugins: Option<Plugins>,
    pub abilities: Option<Abilities>,
    pub choices: BTreeMap<Arc<str>, Choices>,
    pub memory: Option<Memory>,
    troubles: BTreeMap<What, Trouble>,
}

impl Reading {
    pub fn new(fonso: Fonso) -> Self {
        Self {
            fonso,
            lanes: Lanes::default(),
            configuration: None,
            read_at: None,
            roles: None,
            plugins: None,
            abilities: None,
            choices: BTreeMap::new(),
            memory: None,
            troubles: BTreeMap::new(),
        }
    }

    pub fn lanes(&mut self) -> &mut Lanes {
        &mut self.lanes
    }

    /// The Fonso has another project or another chat. The memory pack belonged to the old ones.
    pub fn belongs(&mut self, fonso: &Fonso) {
        self.fonso = fonso.clone();
        self.memory = None;
        for what in [What::Pack, What::PackInUse] {
            self.troubles.remove(&what);
            self.lanes.outdate(what);
        }
    }

    pub fn is_out(&self, what: &What) -> bool {
        self.lanes.is_out(what)
    }

    /// What this reading is about, while it's out.
    pub fn what_is(&self, id: AskId) -> Option<What> {
        self.lanes.what_is(id).cloned()
    }

    /// Why the newest reading of this has brought nothing. `None` while it's fine, or was never asked.
    pub fn trouble(&self, what: &What) -> Option<&Trouble> {
        self.troubles.get(what)
    }

    /// The readings whose last try has failed.
    pub fn failed(&self) -> Vec<What> {
        self.troubles.keys().cloned().collect()
    }

    /// What a tab needs besides the configuration.
    pub fn of_tab(&self, tab: Tab) -> Option<What> {
        match tab {
            Tab::Tools | Tab::Flows | Tab::Skills => None,
            Tab::Workers => Some(What::Roles),
            Tab::Plugins => Some(What::Plugins),
            Tab::Abilities => Some(What::Abilities),
            Tab::Memory => matches!(self.fonso.project, InProject::One(_)).then_some(What::Pack),
        }
    }

    /// The readings that have to go out now.
    pub fn take_reads(&mut self) -> Vec<Read> {
        let asks = self.lanes.take_asks();
        let reads = asks.into_iter().map(|(id, what)| {
            let (service, operation, params, time) = self.call(&what);
            Read {
                id,
                service,
                operation,
                params: params.to_string(),
                time,
            }
        });
        reads.collect()
    }

    fn call(&self, what: &What) -> (&'static str, &'static str, Value, Millis) {
        let id = &*self.fonso.id;
        match what {
            What::Configuration => {
                let params = json!({ "agentId": id });
                (PREFRONTAL, "agent.configuration", params, A_LIST)
            }
            What::Roles => (
                PREFRONTAL,
                "worker.roles",
                json!({ "agent_id": id }),
                A_LIST,
            ),
            What::Plugins => {
                let params = json!({ "agent_id": id });
                (PLEXUS, "plugin_access.list", params, A_LIST)
            }
            What::Abilities => {
                let params = json!({ "agent_id": id });
                (CEREBELLUM, "ability_access.list", params, A_LIST)
            }
            What::Choices(ability) => {
                let params = json!({ "agent_id": id, "ability": **ability });
                (CEREBELLUM, "ability_access.choices", params, CHOICES)
            }
            What::Pack => {
                let project = match &self.fonso.project {
                    InProject::One(id) => id.as_ref(),
                    InProject::None | InProject::NotKnown => "",
                };
                let params = json!({ "project_id": project });
                (ENTORHINAL, "project.get_pack", params, A_LIST)
            }
            What::PackInUse => {
                let session = self.fonso.chat.as_ref().map(|chat| {
                    let Chat {
                        runner,
                        harness,
                        session,
                    } = chat;
                    json!({ "runner": **runner, "harness": **harness, "session": **session })
                });
                let params = json!({ "section": "meta", "session": session });
                (MAGIC_CONTEXT, "session_data.read", params, A_LIST)
            }
        }
    }

    /// A reading has ended.
    pub fn heard(&mut self, id: AskId, came: &Came<'_>, now: Millis) -> Option<News> {
        let (what, counts) = self.lanes.heard(id)?;
        if !counts {
            return None;
        }
        let news = match came {
            Came::Answer(body) => match refusal_in(body) {
                Some((code, reason)) => Err(Trouble::Refused { code, reason }),
                None => self.takes(&what, body, now).ok_or(Trouble::Unreadable),
            },
            Came::Refused { code, detail } => Err(Trouble::Refused {
                code: (*code).into(),
                reason: detail.and_then(reason_in),
            }),
            Came::NoAnswer => Err(Trouble::NoAnswer),
        };
        let news = match news {
            Ok(news) => {
                self.troubles.remove(&what);
                news
            }
            Err(trouble) => {
                let code = match &trouble {
                    Trouble::Refused { code, .. } => &**code,
                    _ => "",
                };
                let news = match code {
                    "agent_moving" => News::Moving,
                    "agent_held_elsewhere" => News::Elsewhere,
                    _ => News::Trouble(what.clone()),
                };
                self.troubles.insert(what, trouble);
                news
            }
        };
        Some(news)
    }

    fn takes(&mut self, what: &What, body: &[u8], now: Millis) -> Option<News> {
        Some(match what {
            What::Configuration => {
                self.configuration = Some(answers::configuration(body)?);
                self.read_at = Some(now);
                News::Configuration
            }
            What::Roles => {
                self.roles = Some(answers::roles(body)?);
                News::Other
            }
            What::Plugins => {
                self.plugins = Some(answers::plugins(body)?);
                News::Plugins
            }
            What::Abilities => {
                self.abilities = Some(answers::abilities(body)?);
                News::Abilities
            }
            What::Choices(ability) => {
                let choices = answers::choices(body)?;
                self.choices.insert(ability.clone(), choices);
                News::Choices(ability.clone())
            }
            What::Pack => {
                match answers::project_pack(body)? {
                    answers::ProjectPack::Set(memory) => self.memory = Some(memory),
                    answers::ProjectPack::Unset if self.fonso.chat.is_some() => {
                        self.lanes.renew(What::PackInUse);
                    }
                    answers::ProjectPack::Unset => self.memory = Some(Memory::NotSaid),
                }
                News::Other
            }
            What::PackInUse => {
                self.memory = Some(answers::pack_in_use(body)?);
                News::Other
            }
        })
    }
}

/// A refusal in the body of an answer: `{"outcome": …}` without a result, or `{"error": …}`.
pub(crate) fn refusal_in(body: &[u8]) -> Option<(Arc<str>, Option<Arc<str>>)> {
    let answer: Value = serde_json::from_slice(body).ok()?;
    if answer.get("result").is_some() {
        return None;
    }
    let error = &answer["error"];
    let (code, detail) = match (answer["outcome"].as_str(), error["code"].as_str()) {
        (Some(code), _) => (code, &answer["detail"]),
        (None, Some(code)) => (code, &error["detail"]),
        (None, None) => return None,
    };
    Some((code.into(), detail["reason"].as_str().map(Into::into)))
}

pub(crate) fn reason_in(detail: &[u8]) -> Option<Arc<str>> {
    let detail: Value = serde_json::from_slice(detail).ok()?;
    detail["reason"].as_str().map(Into::into)
}
