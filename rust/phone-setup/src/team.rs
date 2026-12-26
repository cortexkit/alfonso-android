//! With whom a Fonso works: whom it reports to, who reports to it, and who else is in its project.
//!
//! What its own details say counts more than the list of all Fonsos, because they were asked for. That includes what they leave
//! out: when they name nobody that it reports to, an older name in the list is over.

use std::collections::HashMap;
use std::sync::Arc;

use phone_merge::FonsoId;
use phone_wire::{FleetRow, Seat, Workspace};

use crate::details::Details;
use crate::events::Fonso;
use crate::json::filled;
use crate::quiet::{Quiet, QuietKind};

/// The cards of the tab "Team". A card without anything in it isn't there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Team {
    /// The project's name.
    pub project: Option<Arc<str>>,
    /// The project's id. A tap on its row leads to its page. `None` as long as the computer hasn't said it. It can be there without the name.
    pub project_id: Option<Arc<str>>,
    /// What the Fonso is for, in the words of whoever has hired it.
    pub purpose: Option<Arc<str>>,
    /// Whom it reports to.
    pub reports_to: Option<ReportsTo>,
    /// Who reports to it. Only for the head of a workspace.
    pub reports: Vec<Member>,
    /// The name of the workspace whose memory Magic Context keeps. Only for its head.
    pub workspace_memory: Option<Arc<str>>,
    /// The Fonsos of its project, the head first.
    pub in_project: Vec<Member>,
}

/// Whom a Fonso reports to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportsTo {
    /// The person.
    You,
    /// Another Fonso.
    Fonso(Member),
}

/// One Fonso in a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// Its id. A tap leads to its page, except for the Fonso whose page this is.
    pub fonso: FonsoId,
    /// Its name.
    pub name: Arc<str>,
    /// Its place, if there is a word for it.
    pub role: Option<Role>,
    /// What it's for. Only in the card of the project, and once it was read.
    pub purpose: Option<Arc<str>>,
    /// The small sign at its face.
    pub sign: Option<Sign>,
}

/// The place that a Fonso has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Role {
    /// "Head", in the card of its own project.
    Head,
    /// "Head of Harbour walk".
    HeadOfProject {
        /// The project's name.
        name: Arc<str>,
    },
    /// "Workspace head".
    WorkspaceHead,
    /// "Workspace head of the Harbour workspace".
    HeadOfWorkspace {
        /// The workspace's name.
        name: Arc<str>,
    },
}

/// The small sign at a face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// "Do not disturb".
    DoNotDisturb,
    /// "Asleep".
    Asleep,
}

fn text(text: Option<&str>) -> Option<Arc<str>> {
    filled(text).map(Into::into)
}

fn sign(row: &FleetRow) -> Option<Sign> {
    if Quiet::of(&row.holds, QuietKind::Sleep).is_some() {
        Some(Sign::Asleep)
    } else if Quiet::of(&row.holds, QuietKind::DoNotDisturb).is_some() {
        Some(Sign::DoNotDisturb)
    } else {
        None
    }
}

/// The list of Fonsos, with what the cards want to know of each.
struct List<'a>(HashMap<&'a str, &'a Fonso>);

impl<'a> List<'a> {
    fn row(&self, id: &str) -> Option<&'a FleetRow> {
        self.0.get(id)?.row.as_deref()
    }

    fn name(&self, id: &str) -> Option<Arc<str>> {
        text(self.0.get(id)?.name.as_deref())
    }

    fn member(&self, id: &str, name: Arc<str>, role: Option<Role>) -> Member {
        Member {
            fonso: id.into(),
            name,
            role,
            purpose: None,
            sign: self.row(id).and_then(sign),
        }
    }
}

/// The project that a row names.
fn project_of(row: Option<&FleetRow>) -> Option<(&str, Option<Arc<str>>)> {
    let project = row?.project.as_ref()?;
    Some((&project.id, text(project.name.as_deref())))
}

fn workspace_name(workspace: Option<&Workspace>) -> Option<Arc<str>> {
    text(workspace?.name.as_deref())
}

pub(crate) fn team(
    me: &FonsoId,
    details: Option<&Details>,
    fonsos: &[Fonso],
    purposes: &HashMap<FonsoId, Option<Arc<str>>>,
) -> Team {
    let list = List(fonsos.iter().map(|its| (its.id.as_str(), its)).collect());
    let row = list.row(me.as_str());
    let seat =
        (details.and_then(|its| its.seat.as_ref())).or(row.and_then(|row| row.seat.as_ref()));
    let leads_a_workspace = seat == Some(&Seat::WorkspaceHead);
    let (listed, listed_name) = project_of(row).unzip();
    let told = details.and_then(|its| its.project.as_ref());
    let project = told.map(|project| project.id.as_str()).or(listed);
    let project_name = (told.and_then(|project| text(project.name.as_deref())))
        // The name of another project says nothing about this one.
        .or_else(|| listed_name.flatten().filter(|_| project == listed));
    let supervisor = (details.and_then(|its| its.supervisor.as_deref()))
        .or(row.and_then(|row| row.supervisor_agent_id.as_deref()));

    let mut team = Team {
        project: project_name.clone(),
        project_id: project.map(Into::into),
        purpose: details.and_then(|its| its.purpose.clone()),
        ..Team::default()
    };

    let link = match details {
        Some(details) => details.reports_to.as_ref(),
        None => row.and_then(|row| row.reports_to.as_ref()),
    };
    team.reports_to = if let Some(link) = link {
        let id = link.agent_id.as_str();
        let name = text(Some(&link.name)).or_else(|| list.name(id));
        let its_workspace = list
            .row(id)
            .and_then(|row| workspace_name(row.workspace.as_ref()));
        let role = its_workspace
            .filter(|_| !leads_a_workspace)
            .map(|name| Role::HeadOfWorkspace { name });
        name.map(|name| ReportsTo::Fonso(list.member(id, name, role)))
    } else if let Some(id) = supervisor {
        let its_project = project_of(list.row(id)).and_then(|(_, name)| name);
        let role = its_project
            .or(project_name)
            .map(|name| Role::HeadOfProject { name });
        (list.name(id)).map(|name| ReportsTo::Fonso(list.member(id, name, role)))
    } else {
        let is_a_head = leads_a_workspace || seat.is_none() && project.is_some();
        (details.is_some() && is_a_head).then_some(ReportsTo::You)
    };

    if leads_a_workspace {
        let listed = row.and_then(|row| row.workspace.as_ref());
        let workspace = details.and_then(|its| its.workspace.as_ref()).or(listed);
        let is_the_same = workspace.map(|its| &its.id) == listed.map(|its| &its.id);
        team.workspace_memory =
            workspace_name(workspace).or_else(|| workspace_name(listed.filter(|_| is_the_same)));
        let member = |id: &str, name: Option<Arc<str>>| {
            let its = list.row(id);
            let role = match its {
                Some(row) if row.seat == Some(Seat::WorkspaceHead) => Some(Role::WorkspaceHead),
                Some(row) if row.seat.is_none() => project_of(its)
                    .and_then(|(_, name)| name)
                    .map(|name| Role::HeadOfProject { name }),
                _ => None,
            };
            Some(list.member(id, name?, role))
        };
        team.reports = match details.and_then(|its| its.reports.as_ref()) {
            Some(links) => (links.iter())
                .filter_map(|link| member(&link.agent_id, text(Some(&link.name))))
                .collect(),
            None => (fonsos.iter())
                .filter(|its| {
                    let link = its.row.as_ref().and_then(|row| row.reports_to.as_ref());
                    link.is_some_and(|link| link.agent_id == me.as_str())
                })
                .filter_map(|its| member(its.id.as_str(), text(its.name.as_deref())))
                .collect(),
        };
    } else if let (None, Some(project)) = (seat, project) {
        let head = supervisor.unwrap_or(me.as_str());
        let with_purpose = |id: &FonsoId, name| {
            let purpose = match id == me {
                true => team.purpose.clone(),
                false => purposes.get(id).cloned().flatten(),
            };
            Member {
                purpose,
                ..list.member(id.as_str(), name, None)
            }
        };
        let is_in_it = |its: &&Fonso| {
            let Some(row) = its.row.as_deref() else {
                return false;
            };
            let its_head = match its.id == *me {
                true => supervisor,
                false => row.supervisor_agent_id.as_deref(),
            };
            let its_project = match its.id == *me {
                true => Some(project),
                false => project_of(Some(row)).map(|(id, _)| id),
            };
            its.id.as_str() != head
                && row.seat.is_none()
                && its_project == Some(project)
                && its_head == Some(head)
        };
        let the_head = (list.name(head)).map(|name| list.member(head, name, Some(Role::Head)));
        let others = (fonsos.iter().filter(is_in_it))
            .filter_map(|its| Some(with_purpose(&its.id, text(its.name.as_deref())?)));
        team.in_project = the_head.into_iter().chain(others).collect();
        let is_there = team.in_project.iter().any(|member| member.fonso == *me);
        if let (false, Some(name)) = (is_there, list.name(me.as_str())) {
            let member = with_purpose(me, name);
            team.in_project.push(member);
        }
    }
    team
}

impl Team {
    /// The Fonsos whose purposes the page wants to know.
    pub(crate) fn strangers(&self, me: &FonsoId) -> impl Iterator<Item = &FonsoId> {
        (self.in_project.iter())
            .filter(move |member| member.fonso != *me && member.role != Some(Role::Head))
            .map(|member| &member.fonso)
    }
}
