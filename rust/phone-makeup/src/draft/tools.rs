//! What the draft holds of tools, flows and skills: for each only what differs from what the computer has.

use std::{collections::BTreeSet, sync::Arc};

use crate::facts::*;

/// One tool, flow or skill.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Item {
    /// A tool, by its tag.
    Tool(Arc<str>),
    /// A flow, by its package.
    Flow(Arc<str>),
    /// A skill, by its id.
    Skill(Arc<str>),
}

/// What is to be different at a tool.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolChange {
    /// Whether the Fonso has it.
    pub checked: Option<bool>,
    /// How it gets it.
    pub way: Option<Way>,
    /// Which service has it.
    pub served_by: Option<Arc<str>>,
    /// The single tools that are unchecked, all of them. They are those of the new service, if there's one.
    pub unticked: Option<BTreeSet<Arc<str>>>,
}

impl ToolChange {
    pub(crate) fn is_empty(&self) -> bool {
        self.checked.is_none() && !self.has_details()
    }

    pub(crate) fn has_details(&self) -> bool {
        self.way.is_some() || self.served_by.is_some() || self.unticked.is_some()
    }
}

/// What is to be different at one item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// At a tool.
    Tool(ToolChange),
    /// A flow is turned on or off.
    Flow(bool),
    /// A skill gets another choice.
    Skill(SkillWish),
}

pub(crate) fn unticked_of(tools: &[Single]) -> BTreeSet<Arc<str>> {
    let unticked = tools.iter().filter(|tool| tool.unticked);
    unticked.map(|tool| tool.name.clone()).collect()
}

/// What is left of a change to a tool when everything falls out of it that is so already.
pub(crate) fn tool_left(tool: &Tool, change: &ToolChange) -> ToolChange {
    let mut left = change.clone();
    if left.checked == Some(tool.checked) {
        left.checked = None;
    }
    if left.way.is_some_and(|way| way.word() == &*tool.delivery) {
        left.way = None;
    }
    if left.served_by.is_some() && left.served_by == tool.served_by {
        left.served_by = None;
    }
    let tools = tool.tools_of(left.served_by.as_ref()).unwrap_or_default();
    if left.unticked.as_ref() == Some(&unticked_of(tools)) {
        left.unticked = None;
    }
    left
}

/// Whether a change to a tool can be made as it stands.
pub(crate) fn tool_permits(tool: &Tool, change: &ToolChange) -> bool {
    if !tool.can_be_switched() {
        return false;
    }
    if !tool.can_be_changed() {
        return !change.has_details();
    }
    let has_way = |way: Way| tool.deliveries.iter().any(|word| **word == *way.word());
    let has_all = |names: &BTreeSet<Arc<str>>| {
        (tool.tools_of(change.served_by.as_ref())).is_some_and(|tools| {
            (names.iter()).all(|name| tools.iter().any(|tool| tool.name == *name))
        })
    };
    change.way.is_none_or(has_way)
        && (change.served_by.as_ref()).is_none_or(|service| tool.candidates.contains(service))
        && change.unticked.as_ref().is_none_or(has_all)
}

/// Two different tools with one name, both in the list of tools. The Fonso couldn't tell them apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clash {
    /// The name.
    pub name: Arc<str>,
    /// The tags of the two groups that have it.
    pub tags: [Arc<str>; 2],
    /// The services that have it.
    pub services: [Arc<str>; 2],
    /// The names of the two groups.
    pub titles: [Arc<str>; 2],
}
