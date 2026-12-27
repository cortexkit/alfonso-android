//! The filter of the dock: which Fonsos stand in it, and what there is to choose from.
//!
//! Values of one sort are alternatives, and the sorts narrow each other: "the ones in this workspace *or* that one, *and* on this
//! computer". A sort of which nothing is chosen lets everybody through.
//!
//! The dock follows the filter, and nothing else does. A question is never hidden by it.

use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    sync::Arc,
};

use phone_merge::{ComputerKey, FonsoId, FonsoRow, Keyed, Location};

use crate::{
    computers::{Computers, mark},
    facts::Facts,
    page::{ListChange, Row},
};

/// Something that Fonsos can have in common, and that the person can choose. Each is known by what never changes, so that two workspaces
/// of the same name are two values.
///
/// Values are sorted by their kind first, in the order of the page: projects come last, because there is about one for each Fonso.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FilterValue {
    /// The workspace with this id.
    Workspace(Arc<str>),
    /// The program that its chat runs in, by the computers' word for it. The same words are in
    /// [`Standing::SwitchingTo`](crate::Standing::SwitchingTo), and the screen has a name for each.
    Program(Arc<str>),
    /// A label, as it's written.
    Label(Arc<str>),
    /// A paired computer.
    Computer(ComputerKey),
    /// The project with this id.
    Project(Arc<str>),
}

impl FilterValue {
    const KINDS: usize = 5;

    fn place(&self) -> usize {
        match self {
            Self::Workspace(_) => 0,
            Self::Program(_) => 1,
            Self::Label(_) => 2,
            Self::Computer(_) => 3,
            Self::Project(_) => 4,
        }
    }

    /// The two words by which the storage knows it: its kind, and which one it is.
    pub fn as_words(&self) -> (&'static str, &str) {
        match self {
            Self::Workspace(id) => ("workspace", id),
            Self::Program(name) => ("program", name),
            Self::Label(label) => ("label", label),
            Self::Computer(key) => ("computer", key.as_str()),
            Self::Project(id) => ("project", id),
        }
    }

    /// The value with these [words](Self::as_words). `None` for a kind that this version doesn't know.
    pub fn from_words(kind: &str, which: &str) -> Option<Self> {
        Some(match kind {
            "workspace" => Self::Workspace(which.into()),
            "program" => Self::Program(which.into()),
            "label" => Self::Label(which.into()),
            "computer" => Self::Computer(which.into()),
            "project" => Self::Project(which.into()),
            _ => return None,
        })
    }
}

/// Whether the dock shows all Fonsos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DockFilter {
    /// It does.
    #[default]
    Off,
    /// The person has chosen something, and the dock shows those that it fits.
    On,
    /// The same, and it fits nobody, although there are Fonsos. The page says so and offers to take the filter away
    /// ([`DockCommand::ClearFilter`](crate::DockCommand::ClearFilter)).
    FitsNobody,
}

/// What is new on the page of the filter.
#[derive(Clone, Debug, PartialEq)]
pub struct FilterNews {
    /// Everything that can be chosen: each kind by itself, and in each the names in their order. A kind without a row has nothing
    /// to choose.
    pub rows: ListChange<FilterRow>,
    /// What stands beside them.
    pub facts: FilterFacts,
}

/// Something that can be chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterRow {
    /// What it is, for [`DockCommand::Filter`](crate::DockCommand::Filter). Never to be shown itself, except for a program, which has
    /// its name in the app.
    pub value: FilterValue,
    /// What to call it. `None` when no computer has a name for it, and when it's a [`Program`](FilterValue::Program).
    pub name: Option<Arc<str>>,
    /// A few characters that tell it from another one of the same kind with the same name. Only there when there is one.
    pub mark: Option<Arc<str>>,
    /// The person has chosen it.
    pub is_chosen: bool,
    /// How many Fonsos have it, whatever else is chosen.
    pub fonsos: u32,
}

impl Keyed for FilterRow {
    type Key = FilterValue;
    fn key(&self) -> &FilterValue {
        &self.value
    }
}

impl Row for FilterRow {
    fn for_a_tap(&self) -> Self {
        self.clone()
    }
}

/// What stands beside the rows of the filter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FilterFacts {
    /// How many Fonsos fit. All of them when nothing is chosen.
    pub fits: u32,
    /// How many there are.
    pub of: u32,
}

/// What one Fonso has of everything that can be chosen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Traits {
    workspace: Option<Arc<str>>,
    program: Option<Arc<str>>,
    labels: Arc<[Arc<str>]>,
    computer: Option<ComputerKey>,
    project: Option<Arc<str>>,
}

impl Traits {
    fn values(&self) -> impl Iterator<Item = FilterValue> {
        let labels = self.labels.iter().cloned().map(FilterValue::Label);
        (self.workspace.iter().cloned().map(FilterValue::Workspace))
            .chain(self.program.iter().cloned().map(FilterValue::Program))
            .chain(labels)
            .chain(self.computer.iter().cloned().map(FilterValue::Computer))
            .chain(self.project.iter().cloned().map(FilterValue::Project))
    }

    fn has(&self, value: &FilterValue) -> bool {
        match value {
            FilterValue::Workspace(id) => self.workspace.as_ref() == Some(id),
            FilterValue::Program(name) => self.program.as_ref() == Some(name),
            FilterValue::Label(label) => self.labels.contains(label),
            FilterValue::Computer(key) => self.computer.as_ref() == Some(key),
            FilterValue::Project(id) => self.project.as_ref() == Some(id),
        }
    }
}

/// OpenCode 2 has two words, and the person knows one program. A chat mostly has the one that the screens have a name for.
fn program(name: &str) -> &str {
    match name {
        "opencode" => "opencode2",
        name => name,
    }
}

/// Where a program stands among the others. The screen has the names, and only this one begins with another letter than its word:
/// it's called Model Runner.
fn sorted_as(program: &str) -> &str {
    match program {
        "broca" => "model runner",
        name => name,
    }
}

fn traits(row: &FonsoRow<Facts>) -> Traits {
    let who = &row.name.who;
    let run = row.run.as_ref().map(|run| &*run.carry);
    let in_run = run.and_then(|run| run.project_id.clone());
    Traits {
        workspace: run
            .and_then(|run| run.workspace.as_ref())
            .map(|its| its.id.clone()),
        program: run
            .and_then(|run| run.harness.as_deref())
            .map(|name| program(name).into()),
        labels: who.labels.clone(),
        computer: match &row.location {
            Location::On(computer) => Some(computer.clone()),
            _ => None,
        },
        project: who.project_id.clone().or(in_run),
    }
}

/// The filter, and what is known of each Fonso for it.
#[derive(Default)]
pub(crate) struct Filter {
    chosen: BTreeSet<FilterValue>,
    /// What each Fonso has. Its program and its workspace come with its running session, and its computer with the answer where it is.
    /// All three are missing for a moment when the program is restarted or the Fonso moves. A Fonso that left the dock for that
    /// moment would pull the page away under whoever reads it. So the last that was known counts while there's nothing newer.
    known: BTreeMap<FonsoId, Traits>,
    names: Names,
    /// The Fonso that the person wants to see although it doesn't fit. It stands in the dock as long as it's chosen.
    pub guest: Option<FonsoId>,
}

/// What the workspaces and projects are called.
#[derive(Default)]
struct Names(BTreeMap<FilterValue, Arc<str>>);

impl Names {
    fn of(fonsos: &[FonsoRow<Facts>]) -> Self {
        let mut names = BTreeMap::new();
        let mut add = |value: Option<FilterValue>, name: Option<&Arc<str>>| {
            if let Some((value, name)) = value.zip(name) {
                names.entry(value).or_insert_with(|| name.clone());
            }
        };
        for row in fonsos {
            let who = &row.name.who;
            let project = who.project_id.clone().map(FilterValue::Project);
            add(project, who.project.as_ref());
            let Some(run) = row.run.as_ref().map(|run| &*run.carry) else {
                continue;
            };
            let project = run.project_id.clone().map(FilterValue::Project);
            add(project, run.project.as_ref());
            if let Some(workspace) = &run.workspace {
                let value = FilterValue::Workspace(workspace.id.clone());
                add(Some(value), workspace.name.as_ref());
            }
        }
        Self(names)
    }
}

/// Whether a Fonso can stand in the dock at all.
fn belongs_in_the_dock(row: &FonsoRow<Facts>) -> bool {
    row.location != Location::Archived
}

impl Filter {
    pub(crate) fn approval_places(&self) -> crate::ApprovalPlaces {
        let mut places = crate::ApprovalPlaces::default();
        for (value, name) in &self.names.0 {
            match value {
                FilterValue::Project(id) => places.projects.insert(id.clone(), name.clone()),
                FilterValue::Workspace(id) => places.workspaces.insert(id.clone(), name.clone()),
                _ => continue,
            };
        }
        places
    }

    /// The filter after a start. The Fonso that was chosen last stands in the dock in any case: the person comes back to it.
    pub(crate) fn new(chosen: BTreeSet<FilterValue>, shown_last: Option<FonsoId>) -> Self {
        Self {
            guest: shown_last.filter(|_| !chosen.is_empty()),
            chosen,
            ..Self::default()
        }
    }

    pub(crate) fn chosen(&self) -> &BTreeSet<FilterValue> {
        &self.chosen
    }

    /// Says whether that has changed anything.
    pub(crate) fn switch(&mut self, value: FilterValue, is_chosen: bool) -> bool {
        if is_chosen {
            self.chosen.insert(value)
        } else {
            self.chosen.remove(&value)
        }
    }

    pub(crate) fn clear(&mut self) -> bool {
        !std::mem::take(&mut self.chosen).is_empty()
    }

    /// Takes in what is known of the Fonsos now.
    pub(crate) fn follow(&mut self, fonsos: &[FonsoRow<Facts>], computers: &[ComputerKey]) {
        let mut before = std::mem::take(&mut self.known);
        for row in fonsos {
            let mut its = traits(row);
            if let Some(last) = before.remove(&row.fonso) {
                its.workspace = its.workspace.or(last.workspace);
                its.program = its.program.or(last.program);
                its.project = its.project.or(last.project);
                // Where it isn't is known as well.
                if let Location::Unknown | Location::NotRunning = row.location {
                    its.computer = its.computer.or(last.computer);
                }
            }
            its.computer = its.computer.filter(|key| computers.contains(key));
            self.known.insert(row.fonso.clone(), its);
        }
        let known: BTreeSet<FilterValue> = self.known.values().flat_map(Traits::values).collect();
        let mut names = Names::of(fonsos);
        for (value, name) in std::mem::take(&mut self.names.0) {
            if known.contains(&value) {
                names.0.entry(value).or_insert(name);
            }
        }
        self.names = names;
    }

    /// Lets go of what no Fonso has any more: nothing on the screen could take it out. To be called only when everything about the
    /// Fonsos has been read. Says whether there was anything.
    pub(crate) fn drop_what_is_gone(
        &mut self,
        fonsos: &[FonsoRow<Facts>],
        computers: &[ComputerKey],
    ) -> bool {
        if self.chosen.is_empty() {
            return false;
        }
        let there: BTreeSet<FilterValue> =
            self.of_the_dock(fonsos).flat_map(Traits::values).collect();
        let before = self.chosen.len();
        self.chosen.retain(|value| match value {
            // With one computer there's nothing to tell apart.
            FilterValue::Computer(_) => computers.len() > 1 && there.contains(value),
            _ => there.contains(value),
        });
        self.chosen.len() != before
    }

    fn of_the_dock<'a>(
        &'a self,
        fonsos: &'a [FonsoRow<Facts>],
    ) -> impl Iterator<Item = &'a Traits> {
        let rows = fonsos.iter().filter(|row| belongs_in_the_dock(row));
        rows.filter_map(|row| self.known.get(&row.fonso))
    }

    fn fits(&self, its: &Traits) -> bool {
        let mut is_narrowed = [false; FilterValue::KINDS];
        let mut is_met = [false; FilterValue::KINDS];
        for value in &self.chosen {
            is_narrowed[value.place()] = true;
            is_met[value.place()] |= its.has(value);
        }
        is_narrowed == is_met
    }

    /// Whether this Fonso stands in the dock. `is_known` says that everything which decides it has been read; until then one that
    /// stands there stays.
    pub(crate) fn lets_through(
        &self,
        fonso: &FonsoId,
        is_known: bool,
        standing: &HashSet<&FonsoId>,
    ) -> bool {
        self.chosen.is_empty()
            || self.guest.as_ref() == Some(fonso)
            || self.known.get(fonso).is_some_and(|its| self.fits(its))
            || (!is_known && standing.contains(fonso))
    }

    /// Whether this Fonso fits by itself.
    pub(crate) fn has_room_for(&self, fonso: &FonsoId) -> bool {
        self.known.get(fonso).is_some_and(|its| self.fits(its))
    }

    /// How the home page says it. `is_empty` is about the dock.
    pub(crate) fn is(&self, fonsos: &[FonsoRow<Facts>], is_empty: bool) -> DockFilter {
        if self.chosen.is_empty() {
            DockFilter::Off
        } else if is_empty && fonsos.iter().any(belongs_in_the_dock) {
            DockFilter::FitsNobody
        } else {
            DockFilter::On
        }
    }

    /// The page as it is now.
    pub(crate) fn page(
        &self,
        fonsos: &[FonsoRow<Facts>],
        computers: &Computers<'_>,
    ) -> (Vec<FilterRow>, FilterFacts) {
        let mut facts = FilterFacts::default();
        let mut counts: BTreeMap<FilterValue, u32> = BTreeMap::new();
        for its in self.of_the_dock(fonsos) {
            facts.of += 1;
            facts.fits += u32::from(self.fits(its));
            // A label that is written twice is one.
            for value in its.values().collect::<BTreeSet<_>>() {
                *counts.entry(value).or_default() += 1;
            }
        }
        // One that is chosen has to be there in any case, so that it can be taken out.
        for value in &self.chosen {
            counts.entry(value.clone()).or_default();
        }
        let is_offered = |value: &FilterValue| match value {
            FilterValue::Computer(_) => computers.are_several() || self.chosen.contains(value),
            _ => true,
        };
        let row = |(value, fonsos): (FilterValue, u32)| {
            let (name, mark) = match &value {
                FilterValue::Computer(key) => match computers.find(key) {
                    Some(its) => (Some(its.name.name.clone()), its.name.mark.clone()),
                    None => (None, None),
                },
                FilterValue::Label(label) => (Some(label.clone()), None),
                FilterValue::Program(_) => (None, None),
                FilterValue::Workspace(_) | FilterValue::Project(_) => {
                    (self.names.0.get(&value).cloned(), None)
                }
            };
            FilterRow {
                is_chosen: self.chosen.contains(&value),
                value,
                name,
                mark,
                fonsos,
            }
        };
        let offered = counts.into_iter().filter(|(value, _)| is_offered(value));
        let mut rows: Vec<FilterRow> = offered.map(row).collect();
        mark_the_same(&mut rows);
        rows.sort_by_cached_key(|row| {
            let name = row.name.as_deref().or(match &row.value {
                FilterValue::Program(name) => Some(sorted_as(name)),
                _ => None,
            });
            let small = name.map(str::to_lowercase);
            // Those without a name come last.
            (row.value.place(), small.is_none(), small, row.value.clone())
        });
        (rows, facts)
    }
}

/// Gives a mark to each workspace and project that has the same name as another one of its kind.
fn mark_the_same(rows: &mut [FilterRow]) {
    let mut same: BTreeMap<(usize, Option<Arc<str>>), Vec<usize>> = BTreeMap::new();
    for (at, row) in rows.iter().enumerate() {
        if let FilterValue::Workspace(_) | FilterValue::Project(_) = row.value {
            let its = same.entry((row.value.place(), row.name.clone()));
            its.or_default().push(at);
        }
    }
    for places in same.into_values().filter(|places| places.len() > 1) {
        let ids: Vec<Arc<str>> = places
            .iter()
            .map(|at| rows[*at].value.as_words().1.into())
            .collect();
        // What stands before the first line of an id is its kind, and says nothing.
        let short = |id: &Arc<str>| -> Arc<str> {
            let rest = id.split_once(['_', '-']).map(|(_, rest)| rest);
            rest.filter(|rest| !rest.is_empty()).unwrap_or(id).into()
        };
        let shorts: Vec<Arc<str>> = ids.iter().map(short).collect();
        let are_apart = shorts.iter().collect::<BTreeSet<_>>().len() == shorts.len();
        let ids = if are_apart { shorts } else { ids };
        for (nth, at) in places.iter().enumerate() {
            let others = ids.iter().enumerate().filter(|(other, _)| *other != nth);
            let others: Vec<&str> = others.map(|(_, id)| &**id).collect();
            rows[*at].mark = Some(mark(&ids[nth], &others));
        }
    }
}
