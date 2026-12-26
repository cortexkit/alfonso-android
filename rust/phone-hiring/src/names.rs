//! The names behind the ids of a hire. The app knows them from its lists, and the computer's answers have only the ids.
//!
//! Each name stands under its id. So when a proposal names another project from one moment to the next, the name of the old one
//! never stands there for the new one.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_merge::FonsoId;
use phone_views::Asker;

use crate::words::Words;

/// Names by their ids.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Names {
    /// The projects.
    pub projects: BTreeMap<String, Arc<str>>,
    /// The workspaces.
    pub workspaces: BTreeMap<String, Arc<str>>,
    /// The Fonsos.
    pub fonsos: BTreeMap<FonsoId, Asker>,
    /// The head of each project.
    pub heads: BTreeMap<String, FonsoId>,
    /// The runners, by the word that a hire has for them, such as `opencode2`.
    pub runners: BTreeMap<String, Arc<str>>,
    /// The models, as `provider/model`.
    pub models: BTreeMap<String, Arc<str>>,
    /// The personas.
    pub personas: BTreeMap<String, Arc<str>>,
    /// What the page of a proposal to retire a Fonso says about it.
    pub working: BTreeMap<FonsoId, AtWork>,
    /// Somebody is still being asked for names that a page lacks. Then nothing is offered yet.
    pub is_reading: bool,
}

/// What a Fonso does and where.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AtWork {
    /// What it's in charge of.
    pub purpose: Option<Words>,
    /// The project or the workspace.
    pub place: Option<Arc<str>>,
    /// Whether that's a workspace.
    pub is_workspace: bool,
    /// Whom it reports to.
    pub reports_to: Option<Arc<str>>,
    /// Whether it's at work right now. `None` when nobody can tell.
    pub is_busy: Option<bool>,
}

/// Something with an id, and its name if the app knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// The id.
    pub id: Arc<str>,
    /// The name.
    pub name: Option<Arc<str>>,
}

impl Names {
    pub(crate) fn fonso(&self, id: &str) -> Named {
        let known = self.fonsos.get(&FonsoId::from(id));
        Named {
            id: id.into(),
            name: known.and_then(|asker| asker.name.clone()),
        }
    }
}

/// The id with its name out of one of the lists.
pub(crate) fn named(list: &BTreeMap<String, Arc<str>>, id: &str) -> Named {
    Named {
        id: id.into(),
        name: list.get(id).cloned(),
    }
}
