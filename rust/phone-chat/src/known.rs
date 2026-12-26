//! What other services know and a chat's rows name: names of Fonsos, and how questions stand.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use alfonso_chat::ask_calls::Standing;
use alfonso_chat::context::MessageState;
use alfonso_chat::list::thing::Outside;
use alfonso_chat::rows::tools::AskTo;
use serde_json::Value;

use crate::events::{OfAWork, Unknown};
use crate::facts::NamedFonso;
use crate::questions::Questions;

/// Everything that was told so far, and what the rows have asked for in vain. It belongs to all chats.
#[derive(Debug, Default)]
pub(crate) struct Known {
    /// It's shared with the page of a step, which names the Fonsos that its call is about.
    names: Arc<HashMap<String, String>>,
    pub questions: Questions,
    missing: RefCell<BTreeSet<Unknown>>,
}

impl Known {
    /// Takes a name, and says whether it's another one than before.
    pub fn is_called(&mut self, fonso: String, name: Option<String>) -> bool {
        match name {
            Some(name) if self.names.get(&fonso) == Some(&name) => false,
            Some(name) => {
                Arc::make_mut(&mut self.names).insert(fonso, name);
                true
            }
            None if self.names.contains_key(&fonso) => {
                Arc::make_mut(&mut self.names).remove(&fonso);
                true
            }
            None => false,
        }
    }

    /// These Fonsos with their names. Those that nobody has named are asked for.
    pub fn named(&self, fonsos: impl IntoIterator<Item = String>) -> Arc<[NamedFonso]> {
        let named = fonsos.into_iter().map(|id| NamedFonso {
            name: self.name(&id),
            id,
        });
        named.collect()
    }

    /// All names that the phone knows, by the ids.
    pub fn names(&self) -> &Arc<HashMap<String, String>> {
        &self.names
    }

    pub fn is_missing_one(&self) -> bool {
        !self.missing.borrow().is_empty()
    }

    /// What to call the Fonso whose page it is.
    pub fn speaker(&self, page: &str) -> &str {
        self.names.get(page).map_or("Fonso", String::as_str)
    }

    /// Whom the questions of a chat go to. A Fonso asks the person, and somebody who works for it asks the Fonso.
    pub fn ask_to(&self, work: Option<&OfAWork>) -> AskTo {
        let Some(work) = work else {
            return AskTo::Person;
        };
        let name = self.names.get(&work.fonso);
        name.map_or(AskTo::UnknownFonso, |name| AskTo::Fonso(name.clone()))
    }

    /// What the rows have named since the last call and nobody has told.
    pub fn take_missing(&self) -> BTreeSet<Unknown> {
        self.missing.take()
    }

    fn miss(&self, unknown: Unknown) {
        self.missing.borrow_mut().insert(unknown);
    }
}

impl Outside for Known {
    fn name(&self, agent: &str) -> Option<String> {
        let name = self.names.get(agent).cloned();
        if name.is_none() {
            self.miss(Unknown::Name(agent.to_owned()));
        }
        name
    }

    fn standing(&self, ask: &str) -> Standing {
        self.questions.standing(ask).unwrap_or_else(|| {
            self.miss(Unknown::Ask(ask.to_owned()));
            Standing::Checking
        })
    }

    fn over(&self, ask: &str) {
        self.questions.is_over(ask);
    }

    fn mark(&self, _message: &str) -> Option<&MessageState> {
        // Which messages have left what the Fonso keeps in mind is known by a service that the phone doesn't ask yet.
        None
    }

    fn summary(&self, _pin: &str) -> Option<&Value> {
        // Nor does it ask for the words that a tool's maker has for its calls. The shared rules have some of their own.
        None
    }
}
