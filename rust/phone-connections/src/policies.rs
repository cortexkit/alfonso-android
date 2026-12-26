//! Reading `policies.list`: what the Fonsos may do with one connection, and the exceptions.

use std::{collections::HashMap, sync::Arc};

use serde_json::value::RawValue;

use crate::{
    json::{Member, Members, Unexpected},
    limits,
    rows::{Effect, RuleEffect, TargetKind},
    words::TheirWords,
};

/// The action that stands for all others.
pub(crate) const EVERY: &str = "*";

/// What a computer has answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Policies {
    pub entries: Vec<Entry>,
    /// Each id once.
    pub rules: Vec<Rule>,
    pub unreadable_rules: u32,
    pub omitted: u64,
}

/// One row about an action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Entry {
    Policy(Policy),
    /// It can't be read, or its action stands there twice and nobody could say which one counts.
    Unreadable {
        title: Option<TheirWords>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Policy {
    pub action: Arc<str>,
    pub title: TheirWords,
    /// `false` when the service has switched the action off.
    pub is_available: bool,
    pub sends_mail: bool,
    /// It names targets, also ones of a kind that this version doesn't know.
    pub has_targets: bool,
    pub kinds: Vec<TargetKind>,
    /// The words before a target.
    pub to: Option<TheirWords>,
    pub setting: Setting,
    pub in_force: Option<Effect>,
}

impl Policy {
    /// Whether the Fonsos can do more with this setting than with today's. "Ask first" is more than "Block", too. `None` if nobody can
    /// say it: without a word of its own, "Other actions" leaves each action to the service.
    pub(crate) fn is_lifted_by(&self, effect: Effect) -> Option<bool> {
        let today = match self.setting {
            Setting::Own(own) => Some(own),
            Setting::Inherited | Setting::Unknown => self.in_force,
        };
        match effect {
            Effect::Allow => Some(true),
            Effect::AskFirst => today.map(|today| today == Effect::Block),
            Effect::Block => Some(false),
        }
    }
}

/// The setting of the action itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Setting {
    /// It has none.
    Inherited,
    Own(Effect),
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Rule {
    pub id: Arc<str>,
    pub action: Arc<str>,
    pub title: TheirWords,
    pub is_available: bool,
    pub effect: Option<RuleEffect>,
    pub holder: Holder,
    pub subject: Subject,
    pub is_from_a_card: bool,
    pub stopped_by: Option<Stop>,
}

/// A rule that says no and covers everything that this one allows. The service lets no such "yes" through, however exact it is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Stop {
    Rule(Arc<str>),
    /// Which one can't be read.
    Unclear,
}

/// Who a rule or a use is about.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Holder {
    Fonso(Arc<str>),
    AnyFonso,
    Module,
    OtherComputer(Option<TheirWords>),
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Subject {
    WholeAction,
    Target(Target),
    /// There is one, and it can't be read.
    Unreadable,
}

/// The target of a rule, exactly as it's sent and stored.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Target {
    pub kind: TargetKind,
    pub whole_domain: bool,
    pub value: Arc<str>,
}

impl Policies {
    /// The row of this action, if there's exactly one that can be read.
    pub(crate) fn of(&self, action: &str) -> Option<&Policy> {
        self.all().find(|policy| *policy.action == *action)
    }

    /// Those that can be read, in their order.
    pub(crate) fn all(&self) -> impl Iterator<Item = &Policy> {
        self.entries.iter().filter_map(|entry| match entry {
            Entry::Policy(policy) => Some(policy),
            Entry::Unreadable { .. } => None,
        })
    }

    pub(crate) fn rule(&self, id: &str) -> Option<&Rule> {
        self.rules.iter().find(|rule| *rule.id == *id)
    }

    pub(crate) fn has_unreadable(&self) -> bool {
        self.entries.len() != self.all().count()
    }

    /// Whether these are surely all settings and rules.
    pub(crate) fn is_complete(&self) -> bool {
        !self.has_unreadable() && self.unreadable_rules == 0 && self.omitted == 0
    }

    /// See [`Policies::mail_is_apart`](crate::Policies::mail_is_apart).
    pub(crate) fn mail_is_apart(&self) -> bool {
        self.has_unreadable() || self.all().any(|policy| policy.sends_mail)
    }
}

/// Reads an answer to `policies.list`.
pub(crate) fn read(body: &[u8]) -> Result<Policies, Unexpected> {
    let members = Members::of_answer(body)?;
    let mut entries: Vec<Entry> = (members.rows("policies")?.into_iter())
        .map(|raw| match Members::of(raw) {
            Some(row) => policy(&row).map_or_else(
                || Entry::Unreadable {
                    title: words(&row, "title"),
                },
                Entry::Policy,
            ),
            None => Entry::Unreadable { title: None },
        })
        .collect();
    close_doubles(&mut entries);
    let sent = members.rows("rules")?;
    let count = sent.len();
    let mut rules: Vec<Rule> = sent.into_iter().filter_map(rule).collect();
    let mut times: HashMap<Arc<str>, u32> = HashMap::new();
    for rule in &rules {
        *times.entry(rule.id.clone()).or_default() += 1;
    }
    rules.retain(|rule| times.get(&rule.id) == Some(&1));
    let omitted = match members.get("rules_omitted") {
        Member::Absent => 0,
        // Something is missing, and the number isn't what counts.
        _ => members.number("rules_omitted").unwrap_or(1),
    };
    Ok(Policies {
        unreadable_rules: u32::try_from(count - rules.len()).unwrap_or(u32::MAX),
        entries,
        rules,
        omitted,
    })
}

/// Of an action that stands there twice, one row stays, and it can't be read.
fn close_doubles(entries: &mut Vec<Entry>) {
    let mut times: HashMap<Arc<str>, u32> = HashMap::new();
    for entry in entries.iter() {
        if let Entry::Policy(policy) = entry {
            *times.entry(policy.action.clone()).or_default() += 1;
        }
    }
    let mut is_told: Vec<Arc<str>> = Vec::new();
    entries.retain_mut(|entry| {
        let Entry::Policy(policy) = entry else {
            return true;
        };
        if times.get(&policy.action) == Some(&1) {
            return true;
        }
        if is_told.contains(&policy.action) {
            return false;
        }
        is_told.push(policy.action.clone());
        *entry = Entry::Unreadable {
            title: Some(policy.title.clone()),
        };
        true
    });
}

fn words(row: &Members<'_>, name: &str) -> Option<TheirWords> {
    TheirWords::of(&row.text(name)?, limits::NAME)
}

fn policy(row: &Members<'_>) -> Option<Policy> {
    // A kind that this version doesn't know is one all the same: a rule without a target would reach further than its
    // person knows.
    let targets = row.texts("targets")?;
    Some(Policy {
        action: row.id("action")?,
        title: words(row, "title")?,
        is_available: is_available(row)?,
        sends_mail: if row.has("email_send") {
            row.flag("email_send")?
        } else {
            false
        },
        has_targets: !targets.is_empty(),
        kinds: targets
            .iter()
            .filter_map(|kind| target_kind(kind))
            .collect(),
        to: row.object("words").and_then(|its| words(&its, "to")),
        setting: match row.get("setting") {
            Member::Null => Setting::Inherited,
            _ => (row.text("setting").as_deref().and_then(effect))
                .map_or(Setting::Unknown, Setting::Own),
        },
        in_force: row.text("in_force").as_deref().and_then(effect),
    })
}

/// Only an action that is switched off says something. A flag that can't be read must not look like "it can run".
fn is_available(row: &Members<'_>) -> Option<bool> {
    if row.has("available") {
        row.flag("available")
    } else {
        Some(true)
    }
}

fn rule(raw: &RawValue) -> Option<Rule> {
    let row = Members::of(raw)?;
    let subject = match row.get("target") {
        Member::Absent => Subject::WholeAction,
        _ => (row.object("target").as_ref().and_then(target))
            .map_or(Subject::Unreadable, Subject::Target),
    };
    Some(Rule {
        id: row.id("id")?,
        action: row.id("action")?,
        title: words(&row, "title")?,
        is_available: is_available(&row)?,
        effect: match row.text("effect").as_deref() {
            Some("allow") => Some(RuleEffect::Allow),
            Some("deny") => Some(RuleEffect::Deny),
            _ => None,
        },
        holder: holder(&row),
        subject,
        stopped_by: match row.get("stopped_by") {
            Member::Absent | Member::Null => None,
            _ => Some(row.id("stopped_by").map_or(Stop::Unclear, Stop::Rule)),
        },
        is_from_a_card: !matches!(row.get("card_ref"), Member::Absent | Member::Null),
    })
}

fn target(from: &Members<'_>) -> Option<Target> {
    Some(Target {
        kind: target_kind(&from.text("kind")?)?,
        whole_domain: match from.text("scope")?.as_str() {
            "exact" => false,
            "domain" => true,
            _ => return None,
        },
        value: from.id("value")?,
    })
}

pub(crate) fn target_kind(word: &str) -> Option<TargetKind> {
    match word {
        "email" => Some(TargetKind::Address),
        "web.host" => Some(TargetKind::Site),
        _ => None,
    }
}

pub(crate) fn effect(word: &str) -> Option<Effect> {
    match word {
        "ask_first" => Some(Effect::AskFirst),
        "allow" => Some(Effect::Allow),
        "block" => Some(Effect::Block),
        _ => None,
    }
}

/// The holder of a rule, or of a use.
pub(crate) fn holder(row: &Members<'_>) -> Holder {
    let Some(from) = row.object("holder") else {
        return Holder::Unknown;
    };
    match from.text("kind").as_deref() {
        Some("agent") => from.id("agent_id").map_or(Holder::Unknown, Holder::Fonso),
        Some("any_local") => Holder::AnyFonso,
        Some("module") => Holder::Module,
        Some("paired") => Holder::OtherComputer(words(&from, "label")),
        _ => Holder::Unknown,
    }
}
