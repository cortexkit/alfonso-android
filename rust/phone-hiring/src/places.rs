//! Where a new Fonso can belong: into a project that has a head, or for a workspace, and on which computer.
//!
//! **A project stands at the computer that has its head,** because only that one can hire into it. A workspace stands at each
//! computer on which the person has allowed its folder. The computer is chosen together with the place, and stays the same until
//! the hire has ended.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId};
use phone_views::{Asker, ComputerName};

use crate::names::Names;
use crate::proposal::Proposal;
use crate::wire::{Elsewhere, Inventory, Machine, Member};

/// Everything that is known about where Fonsos can be hired.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Around {
    /// The paired computers, in the order of pairing.
    pub computers: Vec<ComputerThere>,
    /// Which computer each Fonso is on. One that is moving, or of which nobody knows it, is missing.
    pub holders: BTreeMap<FonsoId, ComputerKey>,
    /// The Fonsos with their names and pictures.
    pub fonsos: BTreeMap<FonsoId, Asker>,
}

/// One paired computer, and what it has said.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputerThere {
    /// Its key.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// What the computers call it among each other, if that is known.
    pub machine: Option<String>,
    /// It answers. What one has said that doesn't answer any more leads to no place.
    pub answers: bool,
    /// It lets this phone hire (`agent.hire`).
    pub can_hire: bool,
    /// Its Fonsos.
    pub members: Vec<Member>,
    /// Its workspaces and projects.
    pub inventory: Option<Inventory>,
    /// What it knows about the other computers.
    pub elsewhere: Option<Elsewhere>,
}

/// A row of the list.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceRow {
    /// The place.
    pub place: Place,
    /// The computer that would hire.
    pub computer: ComputerKey,
    /// Its name.
    pub computer_name: Arc<ComputerName>,
    /// Whether it can be chosen. If not, it's a workspace without an allowed folder: "Set this workspace's folder on its computer
    /// first."
    pub can_be_chosen: bool,
    /// "Also on attic (away)". None of these can be chosen here.
    pub also_on: Vec<AlsoOn>,
}

/// Another computer that has the place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlsoOn {
    /// Its name. `None` if it has none: "Unnamed computer".
    pub name: Option<Arc<str>>,
    /// It's paired and doesn't answer.
    pub is_away: bool,
}

/// Where a new Fonso belongs.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// The project or the workspace.
    pub kind: PlaceKind,
    /// Its name.
    pub name: Arc<str>,
    /// The folders that the new Fonso works in, only to look at.
    pub folders: Vec<Arc<str>>,
}

/// What a place is.
#[derive(Clone, Debug, PartialEq)]
pub enum PlaceKind {
    /// "Into Harbour walk · reports to Juniper"
    Project {
        /// The project's id.
        id: String,
        /// Its head.
        head: Asker,
    },
    /// "A workspace head for the Harbour workspace"
    Workspace {
        /// The workspace's id.
        id: String,
        /// The heads that it has already, by their names.
        heads: Vec<Asker>,
    },
}

/// A place at one computer.
struct Offer {
    place: Place,
    computer: usize,
    is_allowed: bool,
}

type PlaceId = (bool, String);

impl Place {
    /// Whether it's a workspace.
    pub fn is_workspace(&self) -> bool {
        matches!(self.kind, PlaceKind::Workspace { .. })
    }

    fn id(&self) -> PlaceId {
        match &self.kind {
            PlaceKind::Project { id, .. } => (false, id.clone()),
            PlaceKind::Workspace { id, .. } => (true, id.clone()),
        }
    }

    /// The place of a proposal, for "Change first…". The computer that has the proposal hires, whatever the list of places says.
    /// `None` as long as a name in it isn't known.
    pub fn of_proposal(proposal: &Proposal, names: &Names) -> Option<Self> {
        let placement = proposal.placement()?;
        let folders = proposal.starts_in().cloned().into_iter().collect();
        let asker = |id: &FonsoId| names.fonsos.get(id).cloned();
        if placement.is_workspace {
            let head = placement.reports_to.as_deref().map(FonsoId::from);
            return Some(Self {
                name: names.workspaces.get(&placement.id)?.clone(),
                kind: PlaceKind::Workspace {
                    id: placement.id.clone(),
                    heads: head.iter().filter_map(asker).collect(),
                },
                folders,
            });
        }
        let head = names.heads.get(&placement.id)?;
        Some(Self {
            name: names.projects.get(&placement.id)?.clone(),
            kind: PlaceKind::Project {
                id: placement.id.clone(),
                head: asker(head)?,
            },
            folders,
        })
    }
}

/// The list of places: the projects first, and then the workspaces, each by their names.
pub fn places(around: &Around) -> Vec<PlaceRow> {
    let mut offers = Vec::new();
    for (computer, there) in around.computers.iter().enumerate() {
        if there.answers && there.can_hire {
            offers.extend(projects(around, computer));
            offers.extend(workspaces(around, computer));
        }
    }
    let mut kept: Vec<Offer> = Vec::new();
    let mut by_place: BTreeMap<PlaceId, Vec<Offer>> = BTreeMap::new();
    for offer in offers {
        by_place.entry(offer.place.id()).or_default().push(offer);
    }
    for ((is_workspace, _), its) in by_place {
        if !is_workspace {
            // Two computers can both list a Fonso for a while after it has moved.
            kept.extend(its.into_iter().find(|offer| around.has_its_head(offer)));
        } else if its.iter().any(|offer| offer.is_allowed) {
            kept.extend(its.into_iter().filter(|offer| offer.is_allowed));
        } else {
            kept.extend(its.into_iter().next());
        }
    }
    let name = |offer: &Offer| &around.computers[offer.computer].name;
    kept.sort_by(|one, other| {
        let order = |offer: &Offer| {
            (
                offer.place.is_workspace(),
                offer.place.name.clone(),
                name(offer).name.clone(),
                offer.computer,
            )
        };
        order(one).cmp(&order(other))
    });
    let facts = Facts::of(around);
    let rows = kept.iter().map(|offer| PlaceRow {
        place: offer.place.clone(),
        computer: around.computers[offer.computer].key.clone(),
        computer_name: name(offer).clone(),
        can_be_chosen: offer.is_allowed,
        also_on: facts.also_on(around, offer, &kept),
    });
    rows.collect()
}

impl Around {
    fn has_its_head(&self, offer: &Offer) -> bool {
        match &offer.place.kind {
            PlaceKind::Project { head, .. } => {
                self.holders.get(&head.fonso) == Some(&self.computers[offer.computer].key)
            }
            PlaceKind::Workspace { .. } => true,
        }
    }
}

/// The projects of one computer: each has a head that no other Fonso has hired and that doesn't lead a workspace.
fn projects(around: &Around, computer: usize) -> Vec<Offer> {
    let there = &around.computers[computer];
    let named = there.inventory.iter().flat_map(|its| &its.projects);
    let names: BTreeMap<&String, &Arc<str>> = named.map(|(id, name)| (id, name)).collect();
    let its = there.members.iter().filter_map(|member| {
        let id = member.project.clone()?;
        if member.is_under_another || member.has_a_seat {
            return None;
        }
        let name = names.get(&id).copied().or(member.project_name.as_ref())?;
        Some(Offer {
            place: Place {
                name: name.clone(),
                kind: PlaceKind::Project {
                    id,
                    head: around.fonsos.get(&member.fonso)?.clone(),
                },
                folders: member.folders.clone(),
            },
            computer,
            is_allowed: true,
        })
    });
    its.collect()
}

fn workspaces(around: &Around, computer: usize) -> Vec<Offer> {
    let there = &around.computers[computer];
    let all = there.inventory.iter().flat_map(|its| &its.workspaces);
    let its = all.filter_map(|workspace| {
        let heads = (there.members.iter())
            .filter(|member| member.leads.as_ref() == Some(&workspace.id))
            .collect::<Vec<_>>();
        let said = || heads.iter().find_map(|head| head.workspace_name.as_ref());
        let name = workspace.name.as_ref().or_else(said)?.clone();
        let mut heads: Vec<_> = (heads.iter())
            .filter_map(|head| around.fonsos.get(&head.fonso).cloned())
            .collect();
        heads.sort_by(|one, other| one.name.cmp(&other.name));
        Some(Offer {
            place: Place {
                name,
                kind: PlaceKind::Workspace {
                    id: workspace.id.clone(),
                    heads,
                },
                folders: workspace.folder.clone().into_iter().collect(),
            },
            computer,
            is_allowed: workspace.is_allowed && workspace.folder.is_some(),
        })
    });
    its.collect()
}

/// Which computers have which place, by what all of them say.
struct Facts {
    /// The paired computers by the name that the computers have for them.
    paired: BTreeMap<String, Vec<usize>>,
    places: BTreeMap<PlaceId, BTreeMap<String, Option<Arc<str>>>>,
}

impl Facts {
    fn of(around: &Around) -> Self {
        let mut facts = Self {
            paired: BTreeMap::new(),
            places: BTreeMap::new(),
        };
        for (place, computer) in around.computers.iter().enumerate() {
            if let Some(machine) = &computer.machine {
                let its = facts.paired.entry(machine.clone()).or_default();
                its.push(place);
            }
        }
        for said in (around.computers.iter()).filter_map(|computer| computer.elsewhere.as_ref()) {
            for (id, machines) in &said.projects {
                facts.takes((false, id.clone()), machines);
            }
            for (id, machines) in &said.workspaces {
                facts.takes((true, id.clone()), machines);
            }
        }
        facts
    }

    fn takes(&mut self, place: PlaceId, machines: &[Machine]) {
        for machine in machines {
            // After a restore from a backup, two computers can have the same one, and nobody can say which of them is meant.
            if (self.paired.get(&machine.id)).is_some_and(|paired| paired.len() > 1) {
                continue;
            }
            let its = self.places.entry(place.clone()).or_default();
            let name = its.entry(machine.id.clone()).or_default();
            if name.is_none() {
                name.clone_from(&machine.name);
            }
        }
    }

    /// The other computers that have the place of this row.
    fn also_on(&self, around: &Around, offer: &Offer, all: &[Offer]) -> Vec<AlsoOn> {
        let id = offer.place.id();
        let Some(machines) = self.places.get(&id) else {
            return Vec::new();
        };
        // They have rows of their own.
        let has_a_row = |computer: usize| {
            computer == offer.computer
                || (all.iter()).any(|other| {
                    other.is_allowed && other.computer == computer && other.place.id() == id
                })
        };
        // As long as one of these can't be told apart, a computer that isn't known here could be that one.
        let is_clear = (around.computers.iter().enumerate())
            .all(|(place, computer)| !has_a_row(place) || computer.machine.is_some());
        let mut others: Vec<_> = (machines.iter())
            .filter_map(|(machine, name)| {
                let paired = self.paired.get(machine).and_then(|its| its.first());
                let Some(&computer) = paired else {
                    return is_clear.then(|| AlsoOn {
                        name: name.clone(),
                        is_away: false,
                    });
                };
                (!has_a_row(computer)).then(|| AlsoOn {
                    name: Some(around.computers[computer].name.name.clone()),
                    is_away: !around.computers[computer].answers,
                })
            })
            .collect();
        others.sort_by(|one, other| one.name.cmp(&other.name));
        others
    }
}
