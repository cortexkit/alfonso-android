//! One hire from the press to its end: what is sent, how it stands, and the page of it.
//!
//! **"Exists" is only said when the computer has named the Fonso.** The computer answers at the end and not after each step. So
//! until then the page shows the first step at work and claims nothing.

use std::fmt;
use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId};
use phone_wire::services::PREFRONTAL;
use serde_json::Value;

use crate::answer::{Heard, Reason, Step};
use crate::hiring::print;
use crate::json::{text, there};
use crate::key::Standing;
use crate::names::{Named, Names, named};

/// A hire that the person has pressed for. Whoever sends it writes it down first, and never sends anything but these bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct HireRequest {
    /// The key, by which the computer recognizes it. It stands in the parameters, too.
    pub key: String,
    /// The computer that hires. It never becomes another one.
    pub computer: ComputerKey,
    /// The parameters: a JSON object.
    pub params: String,
    /// What is known about earlier sends with this key.
    pub standing: Standing,
    /// The hire that this one takes the place of, by its key. Its line has to go in the same write that brings this one's, so that
    /// the old bytes never go out again by themselves.
    pub instead_of: Option<String>,
}

/// Without the parameters, which hold the person's own words.
impl fmt::Debug for HireRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "HireRequest({} at {}, {} bytes, {:?}, instead of {:?})",
            self.key,
            self.computer,
            self.params.len(),
            self.standing,
            self.instead_of
        )
    }
}

impl HireRequest {
    /// The service on the computer.
    pub const SERVICE: &'static str = PREFRONTAL;
    /// The operation.
    pub const OPERATION: &'static str = "agent.hire";
}

/// What a hire is about, read out of its own parameters. So it's known after a start of the app, too, when only the line on the
/// storage is left.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HireFacts {
    /// The name of the new Fonso.
    pub name: Arc<str>,
    /// Its runner, in the word of the computers.
    pub harness: Arc<str>,
    /// Its model, as `provider/model`.
    pub model: Arc<str>,
    /// The project it's hired into.
    pub project: Option<Arc<str>>,
    /// The workspace it's hired for.
    pub workspace: Option<Arc<str>>,
    /// The Fonso it reports to, if the request names one.
    pub reports_to: Option<Arc<str>>,
    /// A print of everything that it carries beside the key. Two hires with the same one come from the same form.
    pub(crate) print: u64,
}

impl HireFacts {
    /// Reads the parameters of a hire.
    pub fn read(params: &str) -> Self {
        let mut params: Value = serde_json::from_str(params).unwrap_or_default();
        if let Some(members) = params.as_object_mut() {
            members.shift_remove("request_key");
        }
        let print = print(&params.to_string());
        let nothing = Value::Null;
        let placement = there(&params, "placement").unwrap_or(&nothing);
        let model = there(&params, "model").unwrap_or(&nothing);
        let of = |from: &Value, name| text(from, name).map(Arc::from);
        Self {
            name: of(&params, "name").unwrap_or_default(),
            harness: of(&params, "harness").unwrap_or_default(),
            model: match (text(model, "provider"), text(model, "model")) {
                (Some(provider), Some(model)) => format!("{provider}/{model}").into(),
                _ => Arc::default(),
            },
            project: of(placement, "project_id"),
            workspace: of(placement, "workspace_id"),
            reports_to: of(placement, "reports_to"),
            print,
        }
    }
}

/// How a hire stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HireNow {
    /// What is known about its key.
    pub standing: Standing,
    /// How far it is.
    pub stage: Stage,
}

/// How far a hire is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    /// It's on its way, or the next send of it comes by itself.
    Hiring {
        /// There's no session with its computer. It goes when the computer is there.
        waits_for_computer: bool,
    },
    /// Nothing more goes by itself, and this was the last word.
    Rests(Heard),
    /// It couldn't be written down on the phone, so it was never sent.
    NotStored {
        /// The phone's storage is full.
        full: bool,
    },
}

/// The page of a hire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HirePage {
    /// The name of the new Fonso.
    pub name: Arc<str>,
    /// Its runner, for "Start its first chat on Model Runner".
    pub runner: Named,
    /// Its model, for the sentences of some refusals.
    pub model: Named,
    /// The Fonso it reports to, for the sentences of some refusals.
    pub head: Option<Named>,
    /// The four steps. `None` when nothing can be said about them.
    pub steps: Option<[Mark; 4]>,
    /// The line below them.
    pub said: Option<Said>,
    /// The Fonso is there although the hire isn't finished. Only when its computer has named it.
    pub exists: Option<Exists>,
    /// There's no session with its computer: "Waiting for studio. Your phone keeps trying."
    pub waits_for_computer: bool,
    /// The buttons.
    pub offers: Offers,
    /// Nothing more happens by itself: it has ended, or the person decides. Once the page has shown that,
    /// [`Event::Seen`](crate::Event::Seen) is due.
    pub rests: bool,
}

/// How a step stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// It hasn't begun, as far as anybody knows.
    Waits,
    /// It's at work.
    Runs,
    /// It's done.
    Done,
    /// It didn't work. The reason is in [`HirePage::said`].
    Failed,
}

/// What the page says about how it stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// "Closing this doesn't stop the hire."
    ClosingIsFine,
    /// The sentence for this reason. For a code that the screen doesn't know it's "The hire couldn't be made."
    Reason(Reason),
    /// "The phone lost the answer. Try again; it won't hire twice."
    Lost,
    /// "The hire couldn't be made."
    Unreadable,
    /// The phone couldn't write it down.
    NotStored {
        /// The phone's storage is full.
        full: bool,
    },
}

/// What there is of a Fonso whose hire isn't finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exists {
    /// "Juniper-2 exists, with no chat yet."
    WithoutAChat,
    /// "Juniper-2 exists, and its chat has started."
    WithItsChat,
    /// "Juniper-2 exists."
    Somehow,
}

/// What can be done on the page of a hire.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offers {
    /// "Try again": the same request once more.
    pub try_again: bool,
    /// "Back" to the form, with everything in it.
    pub back: bool,
    /// "Open Juniper-2".
    pub open: Option<FonsoId>,
}

impl HirePage {
    /// The page of a hire.
    pub fn of(facts: &HireFacts, now: &HireNow, names: &Names) -> Self {
        let head = facts.reports_to.clone().or_else(|| {
            let head = facts.project.as_ref().and_then(|id| names.heads.get(&**id));
            head.map(|head| head.as_str().into())
        });
        let mut page = Self {
            name: facts.name.clone(),
            runner: named(&names.runners, &facts.harness),
            model: named(&names.models, &facts.model),
            head: head.map(|head| names.fonso(&head)),
            steps: None,
            said: None,
            exists: None,
            waits_for_computer: false,
            offers: Offers::default(),
            rests: now.rests(),
        };
        match &now.stage {
            Stage::Hiring { waits_for_computer } => {
                page.steps = Some([Mark::Runs, Mark::Waits, Mark::Waits, Mark::Waits]);
                page.said = Some(Said::ClosingIsFine);
                page.waits_for_computer = *waits_for_computer;
            }
            Stage::NotStored { full } => {
                page.said = Some(Said::NotStored { full: *full });
                page.offers.back = true;
            }
            Stage::Rests(heard) => page.rests(heard, &now.standing),
        }
        page
    }

    fn rests(&mut self, heard: &Heard, standing: &Standing) {
        let is_there = matches!(standing, Standing::Exists(_)) || heard.fonso().is_some();
        let exists = |how| is_there.then_some(how);
        match heard {
            Heard::Started { fonso } => {
                self.steps = Some([Mark::Done; 4]);
                self.offers.open.clone_from(fonso);
            }
            Heard::Failed { step, why, .. } => {
                self.steps = step.map(|failed| {
                    let steps = [Step::Make, Step::Persona, Step::Start, Step::Tell];
                    steps.map(|step| match step.cmp(&failed) {
                        std::cmp::Ordering::Less => Mark::Done,
                        std::cmp::Ordering::Equal => Mark::Failed,
                        std::cmp::Ordering::Greater => Mark::Waits,
                    })
                });
                self.said = Some(Said::Reason(why.clone()));
                self.exists = exists(match step {
                    Some(Step::Make | Step::Persona | Step::Start) => Exists::WithoutAChat,
                    Some(Step::Tell) => Exists::WithItsChat,
                    None => Exists::Somehow,
                });
                self.offers.try_again = true;
            }
            Heard::Refused { why, .. } | Heard::Error { why } => {
                self.said = Some(Said::Reason(why.clone()));
                self.exists = exists(Exists::Somehow);
                self.offers.back = true;
            }
            Heard::Abandoned { why, .. } => {
                self.said = Some(Said::Reason(why.clone()));
                self.exists = exists(Exists::Somehow);
            }
            Heard::NoAnswer | Heard::DidNotRun => {
                self.said = Some(Said::Lost);
                self.exists = exists(Exists::Somehow);
                self.offers.try_again = true;
            }
            Heard::Unreadable { .. } => {
                self.said = Some(Said::Unreadable);
                self.exists = exists(Exists::Somehow);
                self.offers.try_again = true;
            }
        }
    }
}

impl HireNow {
    /// The computer has kept its no, and repeats it to everybody who comes with this key.
    pub(crate) fn is_refused_for_good(&self) -> bool {
        let is_refused = matches!(self.stage, Stage::Rests(Heard::Refused { .. }));
        is_refused && self.standing.needs_another_key()
    }

    /// Whether the person has to do something, or can only read it. Until then the hire goes on by itself.
    pub fn rests(&self) -> bool {
        !matches!(self.stage, Stage::Hiring { .. })
    }
}
