//! The lists of two other services, from which the rows get their names. The Spending Tracker itself only knows ids.

use std::sync::Arc;

use serde_json::Value;

use crate::{
    events::{Project, SignIn},
    limits,
    rows::{CheckPage, CheckState, Decides, MediaRule, Page, What, Who},
};

/// The projects and workspaces of one computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    /// For [`Event::Projects`](crate::Event::Projects), together with those of the others.
    pub projects: Vec<Project>,
    /// For [`Event::Workspaces`](crate::Event::Workspaces).
    pub workspaces: Vec<(Arc<str>, Arc<str>)>,
}

/// What the vault of one computer calls its sign-ins and keys.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VaultNames {
    /// For [`Event::SignIns`](crate::Event::SignIns).
    pub sign_ins: Vec<SignIn>,
    /// For [`Event::Providers`](crate::Event::Providers).
    pub providers: Vec<(Arc<str>, Arc<str>)>,
}

/// What stands on the page without a name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unnamed {
    /// A project or a workspace.
    pub places: bool,
    /// A sign-in or a key.
    pub sign_ins: bool,
}

/// Reads the answer to `enumerate`. `None` if it isn't one.
pub fn read_places(body: &[u8]) -> Option<Places> {
    let answer = whole(body)?;
    let list = |name| answer.get(name)?.as_array();
    let workspace = |one: &Value| Some((text(one, "workspaceId")?, text(one, "name")?));
    let workspaces: Vec<_> = list("workspaces")?.iter().filter_map(workspace).collect();
    let project = |one: &Value| {
        let its = text(one, "workspaceId");
        let its = workspaces.iter().find(|(id, _)| Some(id) == its.as_ref());
        Some(Project {
            id: text(one, "projectId")?,
            name: text(one, "name")?,
            workspace: its.map(|(_, name)| name.clone()),
        })
    };
    Some(Places {
        projects: list("projects")?.iter().filter_map(project).collect(),
        workspaces,
    })
}

/// Reads the answer to `connectors.list`. `None` if it isn't one.
pub fn read_vault_names(body: &[u8]) -> Option<VaultNames> {
    let answer = whole(body)?;
    let sign_in = |one: &Value| {
        let id = text(one, "id")?;
        // Without a provider of its own, the id has a word for it: `apikey:<provider>` or `oauth:<provider>:<label>`.
        let its = || id.split(':').nth(1).map(Arc::from);
        Some(SignIn {
            provider: text(one, "fusiform_provider_id").or_else(its)?,
            name: text(one, "name")?,
            label: text(one, "label"),
            id,
        })
    };
    let rows = answer.get("rows")?.as_array()?;
    let sign_ins: Vec<SignIn> = rows.iter().filter_map(sign_in).collect();
    let provider = |one: &SignIn| (one.provider.clone(), one.name.clone());
    // A key is called like its provider, an account like the product: "Anthropic" and "Claude".
    let keys = sign_ins.iter().filter(|one| one.id.starts_with("apikey:"));
    Some(VaultNames {
        providers: keys.map(provider).collect(),
        sign_ins,
    })
}

/// The members of an answer, bare or inside `{"result": ...}`.
fn whole(body: &[u8]) -> Option<Value> {
    if body.len() > limits::ANSWER {
        return None;
    }
    let mut answer: Value = serde_json::from_slice(body).ok()?;
    Some(match answer.get_mut("result") {
        Some(result) => result.take(),
        None => answer,
    })
}

fn text(from: &Value, member: &str) -> Option<Arc<str>> {
    let text = from.get(member)?.as_str()?;
    (!text.trim().is_empty()).then(|| text.into())
}

impl Unnamed {
    /// Looks through both pages.
    pub fn on(page: &Page, check: &CheckPage) -> Self {
        let mut unnamed = Self::default();
        for row in page.shown.iter().flat_map(|shown| &shown.rows) {
            match &row.what {
                What::Project { name: None, .. } => unnamed.places = true,
                What::SignIn { name: None, .. } | What::Uncounted { name: None, .. } => {
                    unnamed.sign_ins = true;
                }
                What::Reached { whose, .. } => unnamed.sees(whose),
                What::MediaRule(rule) => unnamed.sees(&rule.who),
                _ => {}
            }
        }
        if let CheckState::Checked { kinds, .. } = &check.state {
            for kind in kinds {
                let decides: Option<&MediaRule> = match &kind.decides {
                    Decides::Rule(rule) => Some(rule),
                    Decides::Nothing | Decides::SomeRuleThatAsks | Decides::Unreadable => None,
                };
                for rule in decides.into_iter().chain(&kind.also) {
                    unnamed.sees(&rule.who);
                }
            }
        }
        unnamed
    }

    fn sees(&mut self, who: &Who) {
        match who {
            Who::Project { name: None } | Who::Workspace { name: None } => self.places = true,
            Who::SignIn { name: None } => self.sign_ins = true,
            _ => {}
        }
    }
}
