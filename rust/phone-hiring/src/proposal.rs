//! A Fonso proposes to hire another one, or to retire one: what of it the page shows, whether a yes can be given, and how it ended.
//!
//! **Nobody can say yes to something that isn't on the page.** A proposal comes from a program that a Fonso has filled in, and a
//! later version can put things into it that this one has never heard of. So each member is known by heart here. One that isn't takes
//! the "Hire" away, however harmless its name sounds.

use std::fmt;
use std::sync::Arc;

use phone_merge::FonsoId;
use phone_signed::is_hidden;
use phone_views::{Asker, Face};
use phone_wire::paths::is_absolute;
use phone_words::{Alone, Growing, Tags, Written as Finished};
use serde_json::{Map, Value};

use crate::hire::Exists;
use crate::json::{has_only, list, text, there};
use crate::names::{AtWork, Named, Names, named};
use crate::words::Words;

/// The label of a yes, which is the answer, too.
pub const YES: &str = "Approve";
/// The label of a no.
pub const NO: &str = "Decline";
/// What stands where the answer would, when the person has changed something first.
const CHANGED: &str = "approved_with_changes";

/// All members of a proposal.
const MEMBERS: [&str; 15] = [
    "action",
    "name",
    "tag",
    "placement",
    "persona",
    "persona_digest",
    "configuration",
    "purpose",
    "harness",
    "model",
    "start_folder",
    "agentId",
    "resultAgentId",
    "reply",
    "picks",
];

/// A proposal, read as far as this version knows it.
#[derive(Clone, PartialEq)]
pub struct Proposal {
    /// The computer's own words, because the ones of the persona and of the place go back as they are when the person changes
    /// something first.
    decision: Arc<Value>,
    kind: Kind,
    reason: Option<Arc<Finished>>,
    /// The places of the Markdown files among the question's attachments.
    files: Vec<usize>,
    ended: Option<Ended>,
    takes_yes: bool,
    takes_no: bool,
}

/// Without the texts.
impl fmt::Debug for Proposal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match &self.kind {
            Kind::Hire(_) => "hire",
            Kind::Retire(_) => "retire",
        };
        write!(f, "Proposal({kind}, ended: {:?})", self.ended)
    }
}

#[derive(Clone, PartialEq)]
enum Kind {
    Hire(Box<Hire>),
    /// The Fonso, if the proposal names one.
    Retire(Option<FonsoId>),
}

#[derive(Clone, PartialEq)]
struct Hire {
    placement: Option<Placement>,
    persona: Option<Persona>,
    changes: Vec<Change>,
    /// So many changes can't be shown.
    hidden: usize,
    starts_in: Option<Arc<str>>,
    harness: Option<Arc<str>>,
    model: Option<Model>,
    has_picks: bool,
    /// Every member is known, and nothing in it can't be seen.
    is_whole: bool,
}

/// Where the new Fonso belongs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Placement {
    pub is_workspace: bool,
    /// The id of the project or of the workspace.
    pub id: String,
    pub reports_to: Option<String>,
    /// It's hired under the head of the project, and isn't the head itself.
    pub under_the_head: bool,
}

/// A model, and who offers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Model {
    pub provider: String,
    pub model: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Persona {
    Reference(String),
    Package {
        package: String,
        version: Option<String>,
    },
    Written(Written),
}

/// A persona that a Fonso has written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    /// Its title.
    pub title: Arc<str>,
    /// What it's for.
    pub summary: Option<Words>,
    /// The persona that it's built on.
    pub based_on: Option<Arc<str>>,
    /// What it brings along beside its text: each of them is on the page.
    pub parts: Vec<Part>,
    /// Its text: the places of these files among the attachments of the question. Each opens on its own page.
    pub files: Vec<usize>,
}

/// Something that a written persona brings along.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// What it is.
    pub kind: PartKind,
    /// Its title, or its id if the computer has given none.
    pub title: Arc<str>,
}

/// What a persona is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    /// Something that it can do.
    Capability,
    /// Something that runs for it.
    Flow,
    /// Something that it has read how to do.
    Skill,
    /// Something that can be chosen about it.
    Option,
}

/// One change from the persona's defaults: "Code reading: off".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// What it's about.
    pub kind: PartKind,
    /// Its title as the computer names it, or its id if the computer has given none.
    pub title: Arc<str>,
    /// Whether it's on.
    pub on: bool,
    /// How the thing is given, when the computer names a way.
    pub delivery: Option<Delivery>,
}

/// How something from the persona is made available to the Fonso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// It is there to use directly.
    Direct,
    /// A shortcut to it is pinned.
    Pinned,
    /// The Fonso finds it with search when needed.
    Search,
}

/// The page of a proposal.
#[derive(Clone, Debug, PartialEq)]
pub struct ProposalPage {
    /// What is proposed.
    pub proposed: Proposed,
    /// Why, in the words of the Fonso that proposes it.
    pub reason: Option<Arc<Finished>>,
    /// How it has ended. `None` while it waits for the person.
    pub ended: Option<Ended>,
    /// The computer takes a "Decline".
    pub can_decline: bool,
}

/// What is proposed.
#[derive(Clone, Debug, PartialEq)]
pub enum Proposed {
    /// To hire a Fonso.
    Hire(Box<ToHire>),
    /// To retire one.
    Retire(ToRetire),
}

impl ProposalPage {
    /// Whether a yes to this page is also one to the other. A face changes with every mood and a Fonso works or rests many times in an
    /// hour, so these two don't count.
    pub fn proposes_the_same(&self, other: &Self) -> bool {
        self.without_moods() == other.without_moods()
    }

    fn without_moods(&self) -> Self {
        let mut page = self.clone();
        if let Proposed::Retire(retire) = &mut page.proposed {
            retire.at_work.is_busy = None;
            if let Some(fonso) = &mut retire.fonso {
                fonso.face = Face::default();
            }
        }
        page
    }
}

/// The facts about a Fonso that would be hired.
#[derive(Clone, Debug, PartialEq)]
pub struct ToHire {
    /// Its name.
    pub name: Arc<str>,
    /// "Known as @issue-triage": only when it's another word than the name.
    pub known_as: Option<Arc<str>>,
    /// The project or the workspace.
    pub place: Option<Named>,
    /// The place is a workspace.
    pub is_workspace: bool,
    /// Whom it reports to.
    pub reports_to: Option<Named>,
    /// The folder that its chat starts in, exactly as the computer writes it.
    pub starts_in: Option<Arc<str>>,
    /// What it's in charge of.
    pub purpose: Option<Words>,
    /// Its persona.
    pub persona: Option<PersonaShown>,
    /// The changes from the persona's defaults that can be shown. Without any, and with none hidden, it has "The persona's defaults".
    pub changes: Vec<Change>,
    /// "2 more changes this phone can't show yet."
    pub hidden: usize,
    /// Its runner.
    pub runner: Option<Named>,
    /// Its model.
    pub model: Option<Named>,
    /// Whether "Hire" and "Change first…" are there, or why not.
    pub can_hire: Result<(), CannotHire>,
}

/// The persona of a proposal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PersonaShown {
    /// One that the computer has, or that comes from the catalog.
    Known {
        /// Its id, with its title if the app knows it.
        persona: Named,
        /// The version that is meant, if the proposal names one.
        version: Option<Arc<str>>,
    },
    /// "New persona, written by Juniper. Saved in the Harbour workspace if you hire."
    Written(Written),
}

/// Why there's no "Hire".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CannotHire {
    /// "This persona asks you to choose options when it's installed. Install it from the Catalog first, then hire it."
    HasChoices,
    /// "Checking…" Names on the page are still being read. Afterwards there is a "Hire", or another reason stands here.
    StillReading,
    /// "You can't approve a hire until you can review every change."
    NotAllShown,
    /// The computer doesn't take a yes.
    NotOffered,
}

/// The facts about a Fonso that would be retired.
#[derive(Clone, Debug, PartialEq)]
pub struct ToRetire {
    /// Its name as the app knows it. The one in the proposal's own text only as long as the app has none.
    pub name: Arc<str>,
    /// The Fonso as the app knows it.
    pub fonso: Option<Asker>,
    /// What it does and where, as far as the app knows it.
    pub at_work: AtWork,
    /// Whether it can be retired from here. Never before the app knows its name.
    pub can_retire: bool,
    /// "Checking…" Something about it is still being read, and until then it can't be retired.
    pub is_reading: bool,
}

/// How a proposal has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    /// The person has said yes, and the computer is at it.
    UnderWay,
    /// "Harbour-signs is hired."
    Hired {
        /// The new Fonso.
        fonso: Option<FonsoId>,
    },
    /// "Declined."
    Declined {
        /// What the person has said about it.
        reply: Option<Words>,
    },
    /// "The hire stopped: …"
    Stopped {
        /// The computer's code for the reason.
        code: Arc<str>,
        /// The Fonso that is there all the same, and how much of it. Only when the computer has named it.
        there: Option<(FonsoId, Exists)>,
    },
    /// "Harbour-signs is retired."
    Retired,
    /// "Harbour-signs had been merged into another Fonso, so there was nothing to retire."
    WasMerged,
    /// "Harbour-signs still has heads reporting to it: Juniper, Wren. Move or retire them first."
    HasReports {
        /// Their names, as far as the computer has said them.
        names: Vec<Arc<str>>,
    },
    /// "Harbour-signs wasn't retired."
    NotRetired,
    /// "This ask is no longer open."
    Closed,
}

/// The codes for a hire that has stopped before the first chat of its Fonso ran.
const WITHOUT_A_CHAT: [&str; 3] = [
    "runner_unsupported",
    "rootless_workspace_unavailable",
    "start_failed",
];

/// The codes for one that has stopped after that.
const WITH_ITS_CHAT: [&str; 2] = ["note_failed", "notice_failed"];

impl Proposal {
    /// The purpose of a question that is a proposal.
    pub const PURPOSE: &'static str = "hire_decision";

    /// Reads the proposal out of the whole record of its question. `None` if it proposes something that this version doesn't know.
    pub fn read(record: &Value) -> Option<Self> {
        let decision = record.get("hireDecision")?;
        let takes = |label: &str| {
            let mut options = list(record, "options").iter();
            options.any(|option| option.get("label").and_then(Value::as_str) == Some(label))
        };
        let is_text = |file: &Value| {
            file.get("mime").and_then(Value::as_str) == Some("text/markdown")
                && file.get("kind").and_then(Value::as_str) == Some("file")
        };
        let files = list(record, "attachments").iter().enumerate();
        let files = files.filter_map(|(place, file)| is_text(file).then_some(place));
        let mut proposal = Self {
            reason: text(record, "whyItMatters")
                .map(|text| Arc::new(Growing::stored(&text, Tags::None, &Alone).into_written())),
            files: files.collect(),
            takes_yes: takes(YES),
            takes_no: takes(NO),
            ..Self::of(decision.clone())?
        };
        proposal.ended = Ended::read(record, decision, &proposal.kind);
        Some(proposal)
    }

    /// The proposal alone, as the form for "Change first…" needs it.
    pub(crate) fn of(decision: Value) -> Option<Self> {
        text(&decision, "name")?;
        let kind = match decision.get("action").and_then(Value::as_str)? {
            "hire" => Kind::Hire(Box::new(Hire::read(decision.as_object()?, &decision))),
            "retire" => Kind::Retire(text(&decision, "agentId").map(FonsoId::from)),
            _ => return None,
        };
        Some(Self {
            decision: Arc::new(decision),
            kind,
            reason: None,
            files: Vec::new(),
            ended: None,
            takes_yes: false,
            takes_no: false,
        })
    }

    /// The finished reason is shared with the question so its block numbers open the same words.
    pub fn reason(&self) -> Option<&Arc<Finished>> {
        self.reason.as_ref()
    }

    /// The page of it.
    pub fn page(&self, names: &Names) -> ProposalPage {
        let name: Arc<str> = self.name().into();
        let proposed = match &self.kind {
            Kind::Hire(hire) => Proposed::Hire(Box::new(self.to_hire(hire, name, names))),
            Kind::Retire(id) => {
                let fonso = id.as_ref().and_then(|id| names.fonsos.get(id).cloned());
                let own_name = fonso.as_ref().and_then(|its| its.name.clone());
                Proposed::Retire(ToRetire {
                    can_retire: self.takes_yes
                        && own_name.is_some()
                        && self.has_known_members()
                        && !names.is_reading,
                    is_reading: names.is_reading,
                    // The id decides who goes. A proposal could call it by the name of another Fonso.
                    name: own_name.unwrap_or(name),
                    fonso,
                    at_work: (id.as_ref().and_then(|id| names.working.get(id).cloned()))
                        .unwrap_or_default(),
                })
            }
        };
        ProposalPage {
            proposed,
            reason: self.reason.clone(),
            ended: self.ended.clone(),
            can_decline: self.takes_no,
        }
    }

    fn to_hire(&self, hire: &Hire, name: Arc<str>, names: &Names) -> ToHire {
        let placement = hire.placement.as_ref();
        let place = placement.map(|place| {
            let list = match place.is_workspace {
                true => &names.workspaces,
                false => &names.projects,
            };
            named(list, &place.id)
        });
        let head = placement.and_then(|place| {
            let head = || {
                let head = names.heads.get(&place.id).filter(|_| place.under_the_head);
                head.map(|head| head.as_str().to_owned())
            };
            place.reports_to.clone().or_else(head)
        });
        let reports_to = head.map(|head| names.fonso(&head));
        let persona = hire.persona.as_ref().map(|persona| match persona {
            Persona::Reference(id) => PersonaShown::Known {
                persona: named(&names.personas, id),
                version: None,
            },
            Persona::Package { package, version } => PersonaShown::Known {
                persona: named(&names.personas, package),
                version: version.as_deref().map(Into::into),
            },
            Persona::Written(written) => PersonaShown::Written(Written {
                files: self.files.clone(),
                ..written.clone()
            }),
        });

        let has_a_name = |named: &Option<Named>| named.as_ref().is_some_and(|it| it.name.is_some());
        let needs_a_head = placement.is_some_and(|place| place.under_the_head);
        // Without its file nobody can read what the new persona says.
        let can_be_read = match &hire.persona {
            Some(Persona::Written(_)) => !self.files.is_empty(),
            Some(_) => true,
            None => false,
        };
        let is_whole = self.has_known_members()
            && hire.is_whole
            && hire.hidden == 0
            && can_be_read
            && placement.is_some()
            && hire.harness.is_some()
            && hire.model.is_some();
        // The id of a place or of a Fonso tells the person nothing. That of a model is exact, and they can read it.
        let is_named = has_a_name(&place)
            && (has_a_name(&reports_to) || (reports_to.is_none() && !needs_a_head));
        let model = (hire.model.as_ref()).map(|model| named(&names.models, &model.id()));
        let waits = names.is_reading && !(is_named && has_a_name(&model));
        ToHire {
            known_as: self.tag().filter(|tag| **tag != *name).map(Into::into),
            name,
            place,
            is_workspace: placement.is_some_and(|place| place.is_workspace),
            reports_to,
            starts_in: hire.starts_in.clone(),
            purpose: self.purpose().map(Into::into),
            persona,
            changes: hire.changes.clone(),
            hidden: hire.hidden,
            runner: hire.harness.as_ref().map(|id| names.runner(id)),
            model,
            can_hire: if hire.has_picks {
                Err(CannotHire::HasChoices)
            } else if !is_whole || !(is_named || waits) {
                Err(CannotHire::NotAllShown)
            } else if !self.takes_yes {
                Err(CannotHire::NotOffered)
            } else if waits {
                Err(CannotHire::StillReading)
            } else {
                Ok(())
            },
        }
    }

    /// The yes has been recorded, and nothing has come of it yet.
    pub fn is_under_way(&self) -> bool {
        self.ended == Some(Ended::UnderWay)
    }

    fn has_known_members(&self) -> bool {
        let members = self.decision.as_object();
        members.is_some_and(|members| has_only(members, &MEMBERS))
    }

    /// The name of the Fonso that it's about.
    pub fn name(&self) -> &str {
        (self.decision.get("name").and_then(Value::as_str)).unwrap_or_default()
    }

    /// The Fonso that would be retired.
    pub fn retires(&self) -> Option<&FonsoId> {
        match &self.kind {
            Kind::Hire(_) => None,
            Kind::Retire(fonso) => fonso.as_ref(),
        }
    }

    // For the form of "Change first…".

    fn hire(&self) -> Option<&Hire> {
        match &self.kind {
            Kind::Hire(hire) => Some(hire),
            Kind::Retire(_) => None,
        }
    }

    pub(crate) fn decision(&self) -> &Value {
        &self.decision
    }

    pub(crate) fn tag(&self) -> Option<&str> {
        let tag = self.decision.get("tag").and_then(Value::as_str);
        tag.filter(|tag| !tag.trim().is_empty())
    }

    pub(crate) fn purpose(&self) -> Option<&str> {
        let purpose = self.decision.get("purpose").and_then(Value::as_str);
        purpose.filter(|purpose| !purpose.trim().is_empty())
    }

    pub(crate) fn placement(&self) -> Option<&Placement> {
        self.hire()?.placement.as_ref()
    }

    pub(crate) fn persona(&self) -> Option<&Persona> {
        self.hire()?.persona.as_ref()
    }

    pub(crate) fn harness(&self) -> Option<&str> {
        self.hire()?.harness.as_deref()
    }

    pub(crate) fn model(&self) -> Option<&Model> {
        self.hire()?.model.as_ref()
    }

    pub(crate) fn changes(&self) -> &[Change] {
        self.hire().map_or(&[], |hire| &hire.changes)
    }

    pub(crate) fn starts_in(&self) -> Option<&Arc<str>> {
        self.hire()?.starts_in.as_ref()
    }

    /// The changes as a request has them. A title is only for the eye, and no recorded request has one.
    pub(crate) fn configuration(&self) -> Option<Value> {
        let mut rows = there(&self.decision, "configuration")?.clone();
        for row in rows.as_array_mut()? {
            // It keeps the order of the others.
            row.as_object_mut()?.shift_remove("title");
        }
        Some(rows)
    }
}

impl Model {
    pub fn id(&self) -> String {
        format!("{}/{}", self.provider, self.model)
    }
}

impl Hire {
    fn read(members: &Map<String, Value>, decision: &Value) -> Self {
        let mut hidden = 0;
        let mut changes = Vec::new();
        match there(decision, "configuration") {
            None => {}
            Some(Value::Array(rows)) => {
                for row in rows {
                    match Change::read(row) {
                        Some(change) => changes.push(change),
                        None => hidden += 1,
                    }
                }
            }
            Some(_) => hidden += 1,
        }
        let starts_in = there(decision, "start_folder");
        let folder = (starts_in.and_then(Value::as_str))
            .filter(|path| is_absolute(path) && !path.chars().any(is_hidden));
        if starts_in.is_some() && folder.is_none() {
            // Somebody would start in a folder that the page can't name.
            hidden += 1;
        }
        let is_text = |name| there(decision, name).is_none_or(Value::is_string);
        Self {
            placement: there(decision, "placement").and_then(Placement::read),
            persona: there(decision, "persona").and_then(Persona::read),
            changes,
            hidden,
            starts_in: folder.map(Into::into),
            harness: text(decision, "harness")
                .filter(|word| is_faithful(word))
                .map(Into::into),
            model: there(decision, "model").and_then(Model::read),
            has_picks: members.get("picks").is_some_and(|picks| !picks.is_null()),
            is_whole: ["tag", "purpose", "persona_digest"]
                .into_iter()
                .all(is_text)
                && text(decision, "tag").is_none_or(|tag| is_faithful(&tag)),
        }
    }
}

/// Whether it can be seen for what it is. Only for words of programs: a text of a person can have a sign that joins two
/// pictures.
fn is_faithful(word: &str) -> bool {
    !word.chars().any(is_hidden)
}

/// A word of a program.
fn word(from: &Value, name: &str) -> Option<String> {
    text(from, name).filter(|word| is_faithful(word))
}

impl Placement {
    fn read(from: &Value) -> Option<Self> {
        let members = ["role", "project_id", "workspace_id", "reports_to", "hire"];
        if !has_only(from.as_object()?, &members) {
            return None;
        }
        let project = there(from, "project_id");
        let workspace = there(from, "workspace_id");
        let reports_to = match there(from, "reports_to") {
            None => None,
            Some(_) => Some(word(from, "reports_to")?),
        };
        let hire = there(from, "hire").map_or(Some(false), Value::as_bool)?;
        let (is_workspace, id) = match (there(from, "role"), project, workspace) {
            (None, Some(_), None) => (false, word(from, "project_id")?),
            (Some(role), None, Some(_)) if role.as_str() == Some("workspace_head") && !hire => {
                (true, word(from, "workspace_id")?)
            }
            _ => return None,
        };
        Some(Self {
            is_workspace,
            id,
            reports_to,
            under_the_head: hire,
        })
    }
}

impl Model {
    fn read(from: &Value) -> Option<Self> {
        if !has_only(from.as_object()?, &["provider", "model"]) {
            return None;
        }
        Some(Self {
            provider: word(from, "provider")?,
            model: word(from, "model")?,
        })
    }
}

impl Persona {
    fn read(from: &Value) -> Option<Self> {
        if let Some(id) = from.as_str() {
            let is_one = !id.trim().is_empty() && is_faithful(id);
            return is_one.then(|| Self::Reference(id.to_owned()));
        }
        let members = from.as_object()?;
        if let Some(compose) = there(from, "compose") {
            let is_alone = has_only(members, &["compose"]);
            return is_alone.then(|| Written::read(compose))?.map(Self::Written);
        }
        if !has_only(members, &["package", "version"]) {
            return None;
        }
        let version = match there(from, "version") {
            None => None,
            Some(_) => Some(word(from, "version")?),
        };
        Some(Self::Package {
            package: word(from, "package")?,
            version,
        })
    }

    /// The id under which the choice of personas has it.
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Reference(id) | Self::Package { package: id, .. } => Some(id),
            Self::Written(_) => None,
        }
    }
}

impl Written {
    fn read(from: &Value) -> Option<Self> {
        let parts = [
            ("capabilities", PartKind::Capability),
            ("flows", PartKind::Flow),
            ("skills", PartKind::Skill),
            ("options", PartKind::Option),
        ];
        let members = [
            "name",
            "title",
            "summary",
            "prompt",
            "extends",
            "capabilities",
            "flows",
            "skills",
            "options",
        ];
        if !has_only(from.as_object()?, &members) {
            return None;
        }
        // Its text is on the page as a file, and in the request as this member.
        from.get("prompt")?.as_str()?;
        let mut found = Vec::new();
        for (name, kind) in parts {
            match there(from, name) {
                None => {}
                Some(Value::Array(rows)) => {
                    for row in rows {
                        let title = part(row)?;
                        found.push(Part { kind, title });
                    }
                }
                Some(_) => return None,
            }
        }
        let based_on = match there(from, "extends") {
            None => None,
            Some(_) => Some(word(from, "extends")?.into()),
        };
        Some(Self {
            title: text(from, "title")?.into(),
            summary: text(from, "summary").map(Into::into),
            based_on,
            parts: found,
            files: Vec::new(),
        })
    }
}

/// What a part of a written persona is called.
fn part(row: &Value) -> Option<Arc<str>> {
    if let Some(id) = row.as_str() {
        return (!id.trim().is_empty() && is_faithful(id)).then(|| id.into());
    }
    let id = ["capability", "package", "id", "name"];
    let id = id.into_iter().find_map(|name| word(row, name))?;
    Some(text(row, "title").unwrap_or(id).into())
}

impl Change {
    /// `None` if it can't be shown whole: a kind or a member that this version doesn't know, or no id.
    fn read(row: &Value) -> Option<Self> {
        if !has_only(
            row.as_object()?,
            &["kind", "id", "checked", "title", "delivery"],
        ) {
            return None;
        }
        let kind = match row.get("kind").and_then(Value::as_str)? {
            "capability" => PartKind::Capability,
            "flow" => PartKind::Flow,
            "skill" => PartKind::Skill,
            _ => return None,
        };
        let id = word(row, "id")?;
        let delivery = match row.get("delivery") {
            None => None,
            Some(word) => Some(match word.as_str()? {
                "direct" => Delivery::Direct,
                "pinned" => Delivery::Pinned,
                "search" => Delivery::Search,
                _ => return None,
            }),
        };
        let on = match row.get("checked") {
            Some(checked) => checked.as_bool()?,
            None => delivery.is_some().then_some(true)?,
        };
        let title = match there(row, "title") {
            None => id,
            Some(title) => title.as_str()?.to_owned(),
        };
        Some(Self {
            kind,
            title: match title.trim().is_empty() {
                true => word(row, "id")?.into(),
                false => title.into(),
            },
            on,
            delivery,
        })
    }
}

impl Ended {
    fn read(record: &Value, decision: &Value, kind: &Kind) -> Option<Self> {
        let resolution = text(record, "resolution");
        let is_hire = matches!(kind, Kind::Hire(_));
        if !is_hire && resolution.as_deref() == Some("has_reports") {
            // The question can be open again after that, and then the page says why it wasn't done.
            return Some(Self::HasReports {
                names: reports(record),
            });
        }
        let answer = text(record, "answer");
        let answer = answer.as_deref();
        if answer == Some(NO) {
            return Some(Self::Declined {
                reply: text(decision, "reply").map(Into::into),
            });
        }
        let ends = [
            "answeredAt",
            "answeredAtMs",
            "canceledAt",
            "autoProceededAt",
        ];
        if !ends.iter().any(|name| there(record, name).is_some()) {
            return None;
        }
        let is_yes = matches!(answer, Some(YES | CHANGED));
        let Some(code) = resolution else {
            return Some(match is_yes && there(record, "canceledAt").is_none() {
                true => Self::UnderWay,
                false => Self::Closed,
            });
        };
        let fonso = text(decision, "resultAgentId").map(FonsoId::from);
        Some(match (is_hire, code.as_str()) {
            (true, "started" | CHANGED) => Self::Hired { fonso },
            (false, "retired") => Self::Retired,
            (false, "retire_target_merged") => Self::WasMerged,
            (false, _) if is_yes => Self::NotRetired,
            (true, _) if is_yes => {
                let how = if WITHOUT_A_CHAT.contains(&code.as_str()) {
                    Exists::WithoutAChat
                } else if WITH_ITS_CHAT.contains(&code.as_str()) {
                    Exists::WithItsChat
                } else {
                    Exists::Somehow
                };
                Self::Stopped {
                    code: code.into(),
                    there: fonso.map(|fonso| (fonso, how)),
                }
            }
            _ => Self::Closed,
        })
    }
}

/// The names of the Fonsos that report to one that was to be retired.
fn reports(record: &Value) -> Vec<Arc<str>> {
    let detail = record.get("detail").unwrap_or(&Value::Null);
    let names = list(detail, "reports").iter().filter_map(|report| {
        let name = report.as_str().or_else(|| report.get("name")?.as_str())?;
        (!name.is_empty()).then(|| name.into())
    });
    names.collect()
}
