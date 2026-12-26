//! What an item waits for, as the computer sends it, and what that means.
//!
//! A wait has a `ref`, which names a thing exactly, such as `ask:…` or `item:<Fonso>/<item>`, and `on`, a short label
//! that the computer makes out of it. Either can be missing on a board from another version.

use std::sync::Arc;

use phone_merge::{FonsoId, Millis, QuestionId};

use crate::{
    json::Members,
    rows::{ChainEnd, ChainTarget, Meta, Parked, Target, WhichFonso},
};

/// What the phone knows and no board says.
#[derive(Clone, Copy)]
pub(crate) struct Phone<'a> {
    /// Its name for a Fonso.
    pub name: &'a dyn Fn(&FonsoId) -> Option<Arc<str>>,
    /// Whether the person has put a question off.
    pub parked: &'a dyn Fn(&QuestionId) -> Option<Parked>,
}

/// A wait, read once. Only what the [`Phone`] knows can still change in it.
#[derive(Clone, Debug)]
pub(crate) struct Wait {
    target: Held,
    since: Option<Millis>,
    end: Option<End>,
    /// `on` names the person.
    on_person: bool,
    chain_end: Option<(HeldEnd, Option<Millis>)>,
}

#[derive(Clone, Debug)]
struct End {
    since: Option<Millis>,
    removed: bool,
}

#[derive(Clone, Debug)]
enum Held {
    Settled(Target),
    YourAnswer(Option<QuestionId>),
    Fonso(HeldFonso),
}

#[derive(Clone, Debug)]
enum HeldEnd {
    Question(QuestionId),
    Fonso(HeldFonso),
}

/// A Fonso with the names that the board has for it.
#[derive(Clone, Debug)]
struct HeldFonso {
    id: Option<FonsoId>,
    /// The name that the board gives it.
    display_name: Option<Arc<str>>,
    /// The label of the wait. It can be a name, too, and counts less than the one that the phone knows.
    label: Option<Arc<str>>,
}

impl Held {
    fn target(&self, parked: Option<Parked>, phone: Phone<'_>) -> Target {
        match self {
            Self::Settled(target) => target.clone(),
            Self::YourAnswer(question) => Target::YourAnswer {
                question: question.clone(),
                parked,
            },
            Self::Fonso(fonso) => Target::Fonso(fonso.named(phone)),
        }
    }
}

impl Wait {
    /// `None` if nothing in it says what it's for.
    pub(crate) fn read(from: &Members<'_>) -> Option<Self> {
        let on = from.text("on");
        let reference = from.text("ref");
        let (target, on_person) = target(from, on.as_deref(), reference.as_deref())?;
        let state = from.text("ref_state");
        // The computer marks a wait as rotten when it ended a while ago and its Fonso hasn't noticed. That it's over is
        // all that matters here.
        let is_over = state.as_deref() == Some("terminal") || from.is_true("rotten");
        let chain_end = (!is_over && state.as_deref() == Some("pending"))
            .then(|| chain_end(from, reference.as_deref()))
            .flatten();
        Some(Self {
            target,
            since: from.number("since_ms"),
            end: is_over.then(|| End {
                since: from.number("ref_terminal_at_ms"),
                removed: from.text("ref_end").as_deref() == Some("removed"),
            }),
            on_person,
            chain_end,
        })
    }

    pub(crate) fn has_ended(&self) -> bool {
        self.end.is_some()
    }

    /// Whether the person can still do something about it, and hasn't put that off.
    pub(crate) fn needs_person(&self, phone: Phone<'_>) -> bool {
        self.on_person && !self.has_ended() && self.parked(phone).is_none()
    }

    /// A wait that has ended is over, whatever the person had in mind with its question.
    fn parked(&self, phone: Phone<'_>) -> Option<Parked> {
        match &self.target {
            Held::YourAnswer(Some(question)) if !self.has_ended() => (phone.parked)(question),
            _ => None,
        }
    }

    pub(crate) fn meta(&self, phone: Phone<'_>) -> Meta {
        let target = self.target.target(self.parked(phone), phone);
        match &self.end {
            Some(end) => Meta::WaitEnded {
                target,
                since: end.since,
                removed: end.removed,
            },
            None => Meta::Waits {
                target,
                since: self.since,
            },
        }
    }

    pub(crate) fn chain_end(&self, phone: Phone<'_>) -> Option<ChainEnd> {
        let (target, since) = self.chain_end.as_ref()?;
        Some(ChainEnd {
            target: match target {
                HeldEnd::Question(question) => ChainTarget::Question {
                    question: question.clone(),
                    parked: (phone.parked)(question),
                },
                HeldEnd::Fonso(fonso) => ChainTarget::Fonso(fonso.named(phone)),
            },
            since: *since,
        })
    }
}

/// For whom or what something waits, as far as the two words of a wait say it. See [`waited_for`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitedFor {
    /// For whom or what. The names in it are only those of the wait: a Fonso without one has its id, and whoever shows it
    /// can look its name up. Whether the person has put a question off isn't said either.
    pub target: Target,
    /// Only the person can bring it on. That can hold beside a [`Target::Described`]: the words say what is to be done, and
    /// this says by whom.
    pub on_person: bool,
}

/// What a wait is for, from its label `on` and its exact `ref`. `None` if nothing in them says it.
///
/// This is the rule that the items of a board follow, for the places that tell of waits without a board, such as a Fonso's
/// history. There is only this one, so that a wait never means one thing on the board and another in its history.
pub fn waited_for(on: Option<&str>, reference: Option<&str>) -> Option<WaitedFor> {
    let (held, on_person) = target(&Members::none(), on, reference)?;
    let phone = Phone {
        name: &|_| None,
        parked: &|_| None,
    };
    Some(WaitedFor {
        target: held.target(None, phone),
        on_person,
    })
}

/// For what the wait is, and whether that is the person.
fn target(from: &Members<'_>, on: Option<&str>, reference: Option<&str>) -> Option<(Held, bool)> {
    let (kind, named) = reference
        .and_then(|reference| reference.split_once(':'))
        .map_or((None, ""), |(kind, named)| (Some(kind), named.trim()));
    let on_person = match on {
        Some(on) => on == "user",
        // Every question that a wait can name is one to the person.
        None => kind == Some("ask"),
    };
    let settled = |target| Some((Held::Settled(target), on_person));
    // The Fonso's own words say more than any label. This also holds when the label names the person: the screen shows
    // what to do, and the bead shows who has to do it.
    if kind == Some("external") && !named.is_empty() {
        return settled(Target::Described(named.to_owned().into()));
    }
    if on_person {
        let question = (kind == Some("ask") && !named.is_empty()).then(|| named.into());
        return Some((Held::YourAnswer(question), true));
    }
    let by_label = |on| {
        Some(match on {
            "ci" => Target::Ci,
            "external" => Target::Outside,
            "worker" => Target::Worker,
            "athena" => Target::Consult,
            "timer" => Target::Timer,
            "github" => Target::GitHub,
            "git" => Target::Git,
            "file" => Target::File,
            "flow" => Target::Watcher,
            _ => return None,
        })
    };
    match kind {
        Some("external") => settled(Target::Outside),
        Some("work") => settled(Target::Worker),
        Some("consult") => settled(Target::Consult),
        Some("flow") => settled(on.and_then(by_label).unwrap_or(Target::Watcher)),
        // A Fonso can be called like one of the labels.
        Some("item" | "peer") => Some((
            Held::Fonso(HeldFonso::of(from, on, fonso_in(reference))),
            false,
        )),
        _ => match by_label(on?) {
            Some(target) => settled(target),
            None => Some((Held::Fonso(HeldFonso::of(from, on, None)), false)),
        },
    }
}

/// What the item waits for in the end, as the computer has found it. It names the wait itself as the end when nothing
/// stands behind it, and that would only say the same thing twice.
fn chain_end(wait: &Members<'_>, reference: Option<&str>) -> Option<(HeldEnd, Option<Millis>)> {
    let root = wait.object("root")?;
    let end = root.text("ref")?;
    if Some(end.as_str()) == reference {
        return None;
    }
    let target = match root.text("kind")?.as_str() {
        "ask" => {
            let id = root.object("ask").and_then(|ask| ask.text("id"));
            HeldEnd::Question(id?.into())
        }
        "peer" => {
            let fonso = HeldFonso::of(&root, None, fonso_in(Some(&end)));
            fonso.id.as_ref()?;
            HeldEnd::Fonso(fonso)
        }
        _ => return None,
    };
    Some((target, root.number("since_ms")))
}

/// The Fonso's id inside `peer:<id>` or `item:<id>/<item>`.
fn fonso_in(reference: Option<&str>) -> Option<FonsoId> {
    let named = reference?
        .strip_prefix("peer:")
        .or_else(|| reference?.strip_prefix("item:"))?;
    let id = named.split('/').next()?.trim();
    (!id.is_empty()).then(|| id.into())
}

impl HeldFonso {
    fn of(from: &Members<'_>, label: Option<&str>, in_reference: Option<FonsoId>) -> Self {
        Self {
            id: from.text("agent_id").map(FonsoId::from).or(in_reference),
            display_name: from.text("display_name").map(Into::into),
            label: label.map(Into::into),
        }
    }

    fn named(&self, phone: Phone<'_>) -> WhichFonso {
        let is_name = |name: &Arc<str>| {
            !name.trim().is_empty()
                && self.id.as_ref().is_none_or(|id| id.as_str() != &**name)
                // When a computer has no name for a Fonso, it sends the id in its place.
                && !name.starts_with("ag_")
                && !name.starts_with("agent_")
        };
        let name = self.display_name.clone().filter(is_name);
        let name = name.or_else(|| (phone.name)(self.id.as_ref()?).filter(is_name));
        WhichFonso {
            id: self.id.clone(),
            name: name.or_else(|| self.label.clone().filter(is_name)),
        }
    }
}
