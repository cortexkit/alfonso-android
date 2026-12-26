//! A request that changes tools, flows and skills.

use std::{collections::BTreeMap, sync::Arc};

use serde_json::{Value, json};

use crate::{
    draft::{Change, Item},
    facts::SkillWish,
};

/// One request of `agent.configure`. Its bytes are made once. Under its key the computer does it once, so the same bytes can go
/// again whenever nobody knows what became of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Request {
    pub revision: i64,
    pub items: BTreeMap<Item, Change>,
    pub skills_from: Option<Arc<str>>,
    pub params: String,
    /// It turns on a flow that the persona doesn't list, and nothing else. The computer sets it up first, and its row can say that
    /// it's on before that is through. So only the answer to this request says that it's saved.
    pub goes_alone: bool,
}

impl Request {
    pub fn new(
        fonso: &str,
        revision: i64,
        items: BTreeMap<Item, Change>,
        skills_from: Option<Arc<str>>,
        key: &str,
    ) -> Self {
        let has_skills = items.keys().any(|item| matches!(item, Item::Skill(_)));
        let skills_from = skills_from.filter(|_| has_skills);
        let changes: Vec<Value> = items
            .iter()
            .map(|(item, change)| one(item, change))
            .collect();
        let mut params = json!({
            "agentId": fonso,
            "expectedRevision": revision,
            "requestKey": key,
            "changes": changes,
        });
        if let Some(revision) = &skills_from {
            params["skillInventoryRevision"] = (**revision).into();
        }
        Self {
            revision,
            items,
            skills_from,
            params: params.to_string(),
            goes_alone: false,
        }
    }

    pub fn has_skills(&self) -> bool {
        self.skills_from.is_some()
    }
}

fn one(item: &Item, change: &Change) -> Value {
    let (kind, id) = match item {
        Item::Tool(tag) => ("capability", tag),
        Item::Flow(package) => ("flow", package),
        Item::Skill(id) => ("skill", id),
    };
    let mut sent = json!({ "kind": kind, "id": **id });
    match change {
        Change::Tool(change) => {
            if let Some(checked) = change.checked {
                sent["checked"] = checked.into();
            }
            if let Some(way) = change.way {
                sent["delivery"] = way.word().into();
            }
            if let Some(service) = &change.served_by {
                sent["served_by"] = (**service).into();
            }
            // With a new service, the computer looks for these names among the tools of that one.
            if let Some(names) = &change.unticked {
                let names: Vec<&str> = names.iter().map(|name| &**name).collect();
                sent["unticked_tools"] = names.into();
            }
        }
        Change::Flow(on) => sent["checked"] = (*on).into(),
        Change::Skill(wish) => {
            let word = match wish {
                SkillWish::Default => "default",
                SkillWish::To(one) => one.word(),
            };
            sent["delivery"] = word.into();
        }
    }
    sent
}
