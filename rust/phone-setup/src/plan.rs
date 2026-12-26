//! The plan that waits for a Fonso: what it changes, when it begins by itself, and what the person can choose.
//!
//! A Fonso's instructions, tools and model make up its plan. A new one costs the prompt's cache, so it waits for a good moment. A
//! plan is known by its number, and **a tap names the number that was on the screen.**

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_merge::Millis;
use phone_wire::{ApplyMode, PlanApplies, WaitingPlan};
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::diff::{self, Line};
use crate::events::{Model, When};
use crate::json::{Unexpected, answer, filled};

/// What changes with a plan.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanChanges {
    /// The model before and after.
    pub model: Option<(Model, Model)>,
    /// The tools: first the changed ones, then the added and the removed ones.
    pub tools: Vec<ToolChange>,
    /// The instructions.
    pub instructions: Vec<TextChange>,
    /// How notices are written for it.
    pub notices: bool,
}

/// What has become of a tool or a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// It's new.
    Added,
    /// It's another one now.
    Changed,
    /// It's gone.
    Removed,
}

/// A tool that changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolChange {
    /// Its name.
    pub name: Arc<str>,
    /// The service that it belongs to, as the computer calls it.
    pub module: Option<Arc<str>>,
    /// What becomes of it.
    pub change: Change,
    /// Its description before and after, as JSON in lines. Only if the computer has sent both.
    pub words: Option<(Arc<str>, Arc<str>)>,
}

/// A part of the instructions that changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextChange {
    /// Which part it is.
    pub part: TextPart,
    /// The service that it belongs to, as the computer calls it.
    pub module: Option<Arc<str>>,
    /// What becomes of it.
    pub change: Change,
    /// The lines that are different. `None` if the computer didn't send the earlier version.
    pub lines: Option<Vec<Line>>,
    /// "Only part of this change is shown." The computer has cut it.
    pub is_cut: bool,
}

/// Which part of the instructions a text is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextPart {
    /// "Instructions for this Fonso".
    OfThisFonso,
    /// One with a title of its own.
    Titled {
        /// The title.
        title: Arc<str>,
    },
    /// "Instructions".
    Other,
}

/// When a waiting plan begins if nobody does anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Begins {
    /// "… at the next cache rebuild.", and perhaps "After 14:20, it can also start …".
    AtRebuild(Option<Also>),
    /// "… at the next context reduction."
    AtReduction,
    /// "This runner can't wait for a context reduction. … with the next message."
    CannotWait,
    /// "Applies with Juniper's next message." With `after_this_turn` it works just now: "Juniper will finish this turn and use the
    /// new plan with the next message."
    WithNextMessage {
        /// It works just now.
        after_this_turn: bool,
    },
}

/// What else can begin a plan that waits for a rebuild of the cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Also {
    /// From this moment on, in Unix milliseconds. The computer looks only every few minutes, so it's no countdown.
    pub after: Millis,
    /// A context reduction. If not, the next message.
    pub at_reduction: bool,
}

/// A button for a waiting plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApplyButton {
    /// "Apply on next context reduction", the first one.
    AtReduction,
    /// "Apply now".
    Now,
    /// "Apply with next message", when this Fonso can't wait for a reduction. It's the only one then.
    WithNextMessage,
}

impl ApplyButton {
    /// What a tap on it asks for.
    pub fn when(self) -> When {
        match self {
            Self::AtReduction => When::NextReduction,
            Self::Now | Self::WithNextMessage => When::Now,
        }
    }
}

/// An answer to `runner_head.pending_changes`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PlanAnswer {
    /// No plan waits. The number is that of the last one that was taken over.
    Nothing {
        applied: Option<u64>,
    },
    Waits(Arc<Waiting>),
}

/// A plan that waits, as its computer has described it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Waiting {
    pub generation: Option<u64>,
    pub mode: Option<ApplyMode>,
    applies: Option<PlanApplies>,
    next_view_at: Option<Millis>,
    can_wait: Option<bool>,
    pub sees_now: Option<Model>,
    pub changes: Arc<PlanChanges>,
}

/// Whether a plan begins with the next message anyway. Then there's nothing left to choose. The exact word counts more than the
/// rough one: a plan that has given up waiting still says "rebuild" there.
fn begins_with_next_message(mode: Option<&ApplyMode>, applies: Option<&PlanApplies>) -> bool {
    match mode {
        Some(ApplyMode::Now | ApplyMode::NextRun) => true,
        Some(ApplyMode::FreePoints | ApplyMode::NextView) => false,
        Some(ApplyMode::Other(_)) | None => applies == Some(&PlanApplies::NextRun),
    }
}

/// The value of the row "New plan".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanRow {
    /// "Waiting".
    Waits,
    /// "Internal changes".
    Internal,
}

impl PlanRow {
    fn new(is_internal: bool) -> Self {
        if is_internal {
            Self::Internal
        } else {
            Self::Waits
        }
    }

    pub(crate) fn of_the_list(plan: &WaitingPlan) -> Option<Self> {
        let is_there = plan.pending > 0
            && !begins_with_next_message(plan.apply_mode.as_ref(), plan.applies.as_ref());
        is_there.then(|| Self::new(plan.internal_only == Some(true)))
    }

    pub(crate) fn of_the_answer(answer: &PlanAnswer) -> Option<Self> {
        let PlanAnswer::Waits(plan) = answer else {
            return None;
        };
        let is_there = !begins_with_next_message(plan.mode.as_ref(), plan.applies.as_ref());
        is_there.then(|| Self::new(plan.changes.is_internal()))
    }
}

impl PlanChanges {
    /// "Internal plan details changed.": the Fonso sees nothing of it.
    pub fn is_internal(&self) -> bool {
        *self == Self::default()
    }
}

impl Waiting {
    pub(crate) fn begins(&self, is_working: bool) -> Option<Begins> {
        let after_this_turn = is_working;
        Some(match &self.mode {
            Some(ApplyMode::FreePoints) => {
                let also = |(after, at_reduction)| Also {
                    after,
                    at_reduction,
                };
                Begins::AtRebuild(self.next_view_at.zip(self.can_wait).map(also))
            }
            Some(ApplyMode::NextView) => Begins::AtReduction,
            Some(ApplyMode::NextRun) => Begins::CannotWait,
            Some(ApplyMode::Now) => Begins::WithNextMessage { after_this_turn },
            Some(ApplyMode::Other(_)) | None => match self.applies.as_ref()? {
                PlanApplies::Rebuild => Begins::AtRebuild(None),
                PlanApplies::NextRun => Begins::WithNextMessage {
                    after_this_turn: false,
                },
                PlanApplies::Other(_) => return None,
            },
        })
    }

    /// The buttons that make sense for it. None without its number, because then a tap couldn't say what it's about.
    pub(crate) fn buttons(&self) -> &'static [ApplyButton] {
        use ApplyButton::{AtReduction, Now, WithNextMessage};
        if self.generation.is_none() {
            return &[];
        }
        match (&self.mode, self.can_wait) {
            (Some(ApplyMode::FreePoints), Some(true)) => &[AtReduction, Now],
            (Some(ApplyMode::FreePoints), Some(false)) => &[WithNextMessage],
            (Some(ApplyMode::FreePoints), None) | (Some(ApplyMode::NextView), _) => &[Now],
            (Some(ApplyMode::NextRun | ApplyMode::Now), _) => &[],
            (Some(ApplyMode::Other(_)) | None, _) => match self.applies {
                Some(PlanApplies::Rebuild) => &[Now],
                _ => &[],
            },
        }
    }

    /// "Juniper may lose earlier thinking." Models of Anthropic do when their tools change.
    pub(crate) fn may_lose_thinking(&self) -> bool {
        let after = self.changes.model.as_ref().map(|(_, after)| after);
        let model = self.sees_now.as_ref().or(after);
        !self.changes.tools.is_empty() && model.is_some_and(|its| &*its.provider == "anthropic")
    }
}

/// Reads an answer to `runner_head.pending_changes` about this Fonso.
pub(crate) fn read(body: &[u8], fonso: &str) -> Result<PlanAnswer, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        agent_id: String,
        pending: bool,
        generation: Option<u64>,
        pending_generation: Option<u64>,
        #[serde(borrow)]
        applied_generation: Option<&'a RawValue>,
        apply_mode: Option<ApplyMode>,
        applies: Option<PlanApplies>,
        next_view_at_ms: Option<Millis>,
        next_view_supported: Option<bool>,
        model_before: Option<Model>,
        model_after: Option<Model>,
        notice_templates_changed: Option<bool>,
        schemas: Option<String>,
        tool_modules: Option<BTreeMap<String, String>>,
        #[serde(borrow)]
        tools_changed: Option<Vec<ToolWire<'a>>>,
        tools_added: Option<Vec<String>>,
        tools_removed: Option<Vec<String>>,
        system_text: Option<Vec<TextWire>>,
    }
    #[derive(Deserialize)]
    struct ToolWire<'a> {
        name: String,
        module: Option<String>,
        #[serde(borrow)]
        before_schema: Option<&'a RawValue>,
        #[serde(borrow)]
        after_schema: Option<&'a RawValue>,
    }
    #[derive(Deserialize)]
    struct TextWire {
        item: Option<Item>,
        module: Option<String>,
        change: Option<String>,
        diff: Option<String>,
        truncated: Option<bool>,
    }
    #[derive(Deserialize)]
    struct Item {
        preset: Option<String>,
        title: Option<String>,
    }

    let wire: Wire<'_> = answer(body)?;
    if wire.agent_id != fonso {
        return Err(Unexpected::new("it's about another Fonso"));
    }
    if !wire.pending {
        // It's only a proof, so one that can't be read is none.
        let applied = wire.applied_generation;
        return Ok(PlanAnswer::Nothing {
            applied: applied.and_then(|raw| serde_json::from_str(raw.get()).ok()),
        });
    }
    if let (Some(one), Some(other)) = (wire.generation, wire.pending_generation)
        && one != other
    {
        return Err(Unexpected::new("the plan has two numbers"));
    }

    let modules = wire.tool_modules.unwrap_or_default();
    let has_schemas = wire.schemas.as_deref() != Some("unavailable");
    let mut tools = Vec::new();
    for tool in wire.tools_changed.unwrap_or_default() {
        let words = (tool.before_schema.zip(tool.after_schema)).filter(|_| has_schemas);
        let words =
            words.map(|(before, after)| Ok::<_, Unexpected>((lines(before)?, lines(after)?)));
        tools.push(ToolChange {
            module: (tool.module.as_ref().or(modules.get(&tool.name))).map(|id| id.as_str().into()),
            name: tool.name.into(),
            change: Change::Changed,
            words: words.transpose()?,
        });
    }
    for (names, change) in [
        (wire.tools_added, Change::Added),
        (wire.tools_removed, Change::Removed),
    ] {
        tools.extend(names.into_iter().flatten().map(|name| ToolChange {
            module: modules.get(&name).map(|id| id.as_str().into()),
            name: name.into(),
            change,
            words: None,
        }));
    }
    let instructions = (wire.system_text.into_iter().flatten())
        .map(|text| {
            let title = text
                .item
                .as_ref()
                .and_then(|item| filled(item.title.as_deref()));
            let preset = text.item.as_ref().and_then(|item| item.preset.as_deref());
            TextChange {
                part: match (preset, title) {
                    (Some("head"), _) => TextPart::OfThisFonso,
                    (_, Some(title)) => TextPart::Titled {
                        title: title.into(),
                    },
                    _ => TextPart::Other,
                },
                module: text.module.map(Into::into),
                change: match text.change.as_deref() {
                    Some("added") => Change::Added,
                    Some("removed") => Change::Removed,
                    _ => Change::Changed,
                },
                is_cut: text.diff.is_some() && text.truncated == Some(true),
                lines: text.diff.as_deref().map(diff::lines),
            }
        })
        .collect();
    let model =
        (wire.model_before.clone().zip(wire.model_after)).filter(|(before, after)| before != after);
    Ok(PlanAnswer::Waits(Arc::new(Waiting {
        generation: wire.generation,
        mode: wire.apply_mode,
        applies: wire.applies,
        next_view_at: wire.next_view_at_ms,
        can_wait: wire.next_view_supported,
        sees_now: wire.model_before,
        changes: Arc::new(PlanChanges {
            model,
            tools,
            instructions,
            notices: wire.notice_templates_changed == Some(true),
        }),
    })))
}

/// JSON as a person reads it: each member on a line of its own.
fn lines(raw: &RawValue) -> Result<Arc<str>, Unexpected> {
    let value: serde_json::Value = serde_json::from_str(raw.get())?;
    Ok(serde_json::to_string_pretty(&value)?.into())
}
