//! What the app knows everybody by. The ids lead here and never to the screen.

use std::{collections::BTreeMap, sync::Arc};

use phone_merge::FonsoId;

use crate::{
    events::{Project, SignIn},
    rows::{SignInName, Who},
    words,
};

#[derive(Debug, Default)]
pub(crate) struct Names {
    pub fonsos: BTreeMap<Arc<str>, Arc<str>>,
    pub projects: BTreeMap<Arc<str>, Project>,
    pub workspaces: BTreeMap<Arc<str>, Arc<str>>,
    pub sign_ins: BTreeMap<Arc<str>, SignInName>,
    pub providers: BTreeMap<Arc<str>, Arc<str>>,
}

type ById = BTreeMap<Arc<str>, Arc<str>>;

/// Only names that say something.
pub(crate) fn by_id(all: impl IntoIterator<Item = (Arc<str>, Arc<str>)>) -> ById {
    let named = |(id, name): (Arc<str>, Arc<str>)| Some((id.clone(), words::name(&name, &id)?));
    all.into_iter().filter_map(named).collect()
}

pub(crate) fn projects(all: Vec<Project>) -> BTreeMap<Arc<str>, Project> {
    let named = |project: Project| {
        let project = Project {
            name: words::name(&project.name, &project.id)?,
            workspace: project.workspace.and_then(|name| words::readable(&name)),
            id: project.id,
        };
        Some((project.id.clone(), project))
    };
    all.into_iter().filter_map(named).collect()
}

pub(crate) fn sign_ins(all: Vec<SignIn>) -> BTreeMap<Arc<str>, SignInName> {
    let named = |one: SignIn| {
        let name = SignInName {
            name: words::name(&one.name, &one.id)?,
            label: one.label.and_then(|label| words::name(&label, &one.id)),
            provider: one.provider,
        };
        Some((one.id, name))
    };
    all.into_iter().filter_map(named).collect()
}

impl Names {
    pub(crate) fn fonso(&self, id: &str) -> Option<Arc<str>> {
        self.fonsos.get(id).cloned()
    }

    pub(crate) fn project(&self, id: &str) -> Option<Arc<str>> {
        self.projects.get(id).map(|project| project.name.clone())
    }

    pub(crate) fn sign_in(&self, id: &str) -> Option<SignInName> {
        self.sign_ins.get(id).cloned()
    }

    /// The name of a key. One that the vault doesn't list is called by its provider, whose id stands in the key's own:
    /// `apikey:<provider>` or `apikey:<provider>:<label>`. The label isn't shown, because only the vault says whether it's one.
    pub(crate) fn key(&self, id: &str) -> Option<SignInName> {
        self.sign_in(id).or_else(|| {
            let mut parts = id.strip_prefix("apikey:")?.splitn(2, ':');
            let (provider, name) = self.providers.get_key_value(parts.next()?)?;
            Some(SignInName {
                provider: provider.clone(),
                name: name.clone(),
                label: None,
            })
        })
    }

    /// `None` for a scope that this version doesn't know.
    pub(crate) fn who(&self, scope: &str, id: Option<&str>) -> Option<Who> {
        Some(match scope {
            "overall" => Who::Everyone,
            "alfonso" => Who::Fonso {
                id: id.map(FonsoId::from),
                name: id.and_then(|id| self.fonso(id)),
            },
            "project" => Who::Project {
                name: id.and_then(|id| self.project(id)),
            },
            "workspace" => Who::Workspace {
                name: id.and_then(|id| self.workspaces.get(id).cloned()),
            },
            "sign_in" => Who::SignIn {
                name: id.and_then(|id| self.sign_in(id)),
            },
            _ => return None,
        })
    }
}
