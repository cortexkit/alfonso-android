//! Reading `connections.tools`: what the server of a connection lists.

use std::{collections::HashMap, sync::Arc};

use serde_json::value::RawValue;

use crate::{
    json::{Members, Unexpected},
    limits,
    rows::{Listing, NotOffered, ToolKey, ToolLabel, WaitsBecause},
    words::TheirWords,
};

/// What a computer has answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ToolList {
    pub listing: Listing,
    /// Each name once.
    pub tools: Vec<Tool>,
    pub unreadable: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Tool {
    pub name: Arc<str>,
    pub revision: Option<Arc<str>>,
    pub title: TheirWords,
    pub description: Option<TheirWords>,
    pub label: ToolLabel,
    pub status: Status,
    pub not_offered: Option<NotOffered>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Active,
    Off,
    Held(WaitsBecause),
    Unknown,
}

impl Tool {
    pub(crate) fn key(&self) -> Option<ToolKey> {
        Some(ToolKey {
            name: self.name.clone(),
            revision: self.revision.clone()?,
        })
    }

    /// Its key, if an approval lets it through. The list has a say in it, too: [`ToolList::approvable`].
    fn approvable(&self) -> Option<ToolKey> {
        let is_clear = matches!(
            self.status,
            Status::Held(WaitsBecause::New | WaitsBecause::Changed)
        );
        self.key().filter(|_| is_clear)
    }
}

impl ToolList {
    /// The key of a tool that the person can approve. While the server's own list isn't here, its tools are those from before, and they
    /// wait only for that list: after somebody has accepted a changed program, those that are the same become usable by themselves.
    pub(crate) fn approvable(&self, tool: &Tool) -> Option<ToolKey> {
        let is_awaited = matches!(self.listing, Listing::Pending | Listing::Failed);
        tool.approvable().filter(|_| !is_awaited)
    }

    pub(crate) fn find(&self, key: &ToolKey) -> Option<&Tool> {
        let is_it =
            |tool: &&Tool| tool.name == key.name && tool.revision.as_ref() == Some(&key.revision);
        self.tools.iter().find(is_it)
    }
}

/// Reads an answer to `connections.tools`.
pub(crate) fn read(body: &[u8]) -> Result<ToolList, Unexpected> {
    let members = Members::of_answer(body)?;
    let sent = members.rows("tools")?;
    let count = sent.len();
    let mut tools: Vec<Tool> = sent.into_iter().filter_map(tool).collect();
    // A change names a tool by its name, so of two with one name nobody could say which one is meant.
    let mut times: HashMap<Arc<str>, u32> = HashMap::new();
    for tool in &tools {
        *times.entry(tool.name.clone()).or_default() += 1;
    }
    tools.retain(|tool| times.get(&tool.name) == Some(&1));
    Ok(ToolList {
        listing: match members.text("listing").as_deref() {
            Some("pending") => Listing::Pending,
            Some("failed") => Listing::Failed,
            Some("listed") => Listing::Listed,
            _ => Listing::Unknown,
        },
        unreadable: u32::try_from(count - tools.len()).unwrap_or(u32::MAX),
        tools,
    })
}

fn tool(raw: &RawValue) -> Option<Tool> {
    let row = Members::of(raw)?;
    let name = row.id("name")?;
    let words = |member: &str, most| TheirWords::of(&row.text(member)?, most);
    Some(Tool {
        title: words("title", limits::NAME).or_else(|| TheirWords::of(&name, limits::NAME))?,
        description: words("description", limits::DESCRIPTION),
        label: match row.text("label").as_deref() {
            Some("read") => ToolLabel::Reads,
            Some("destructive") => ToolLabel::Changes { destroys: true },
            _ => ToolLabel::Changes { destroys: false },
        },
        status: match row.text("status").as_deref() {
            Some("active") => Status::Active,
            Some("off") => Status::Off,
            Some("held") => Status::Held(match row.text("held_reason").as_deref() {
                Some("new_tool_requires_approval") => WaitsBecause::New,
                Some("tool_changed_requires_approval") => WaitsBecause::Changed,
                Some("credential_returning_tool") => WaitsBecause::GivesOutKeys,
                Some("recipient_schema_requires_review") => WaitsBecause::RecipientsUnclear,
                _ => WaitsBecause::Other,
            }),
            _ => Status::Unknown,
        },
        not_offered: row
            .has("not_offered")
            .then(|| match row.text("not_offered").as_deref() {
                Some("name_taken") => NotOffered::NameTaken,
                Some("invalid_name") => NotOffered::BadName,
                Some("invalid_schema") => NotOffered::BadArguments,
                Some("too_large") => NotOffered::TooLarge,
                _ => NotOffered::Other,
            }),
        revision: row.id("revision"),
        name,
    })
}
