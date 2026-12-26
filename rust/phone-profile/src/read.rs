//! Reads what a computer says about the person, and which workspaces and projects it has.

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};

use crate::{
    fields::{Change, ReplyLength, Scope, ScopeKind, Technical},
    page::Value,
};

/// A whole answer in bytes. A computer that sends more is broken, and the phone has little memory.
const ANSWER: usize = 8 * 1024 * 1024;

/// The profile as a computer has said it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Held {
    pub token: Arc<str>,
    pub name: Kept<Arc<str>>,
    pub called: Kept<Arc<str>>,
    pub pronouns: Kept<Arc<str>>,
    pub technical: Kept<Technical>,
    pub reply_length: Kept<ReplyLength>,
    pub time_zone: Kept<Arc<str>>,
    pub knows: Vec<(Scope, Arc<str>)>,
}

/// A value on the disk. It has the same cases as [`Value`], which doesn't promise how it's written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Kept<T> {
    NotSet,
    Is(T),
    NotKnown,
}

impl<T: Clone> Kept<T> {
    pub fn value(&self) -> Value<T> {
        match self {
            Self::NotSet => Value::NotSet,
            Self::Is(value) => Value::Is {
                value: value.clone(),
            },
            Self::NotKnown => Value::NotKnown,
        }
    }
}

/// An answer to `user.get` or `user.set`.
pub(crate) enum Said {
    Whole(Box<Held>),
    /// The profile is still the one with this token.
    Unchanged(Arc<str>),
}

/// `None` if it isn't a profile.
pub(crate) fn profile(body: &[u8]) -> Option<Said> {
    let answer = members(body)?;
    let token: Arc<str> = answer.get("token")?.as_str()?.into();
    if answer.get("unchanged") == Some(&Json::Bool(true)) {
        return Some(Said::Unchanged(token));
    }
    let user = answer.get("user")?.as_object()?;
    let text = |name: &str| kept(user.get(name), |value| Some(value.as_str()?.into()));
    let mut knows: Vec<(Scope, Arc<str>)> = Vec::new();
    for entry in answer.get("expertise")?.as_array()? {
        // One about something that isn't a workspace or a project has no place on the page of this version.
        let Some((scope, text)) = knowledge(entry) else {
            continue;
        };
        if knows.iter().all(|(known, _)| *known != scope) {
            knows.push((scope, text));
        }
    }
    Some(Said::Whole(Box::new(Held {
        token,
        name: text("name"),
        called: text("address_as"),
        pronouns: text("pronouns"),
        technical: kept(user.get("computer_savviness"), Technical::of),
        reply_length: kept(user.get("verbosity"), ReplyLength::of),
        time_zone: text("time_zone"),
        knows,
    })))
}

fn kept<T>(value: Option<&Json>, read: impl Fn(&Json) -> Option<T>) -> Kept<T> {
    match value {
        None | Some(Json::Null) => Kept::NotSet,
        Some(value) => read(value).map_or(Kept::NotKnown, Kept::Is),
    }
}

fn knowledge(entry: &Json) -> Option<(Scope, Arc<str>)> {
    let scope = entry.get("scope")?;
    let kinds = [ScopeKind::Workspace, ScopeKind::Project];
    let word = scope.get("kind")?.as_str()?;
    let scope = Scope {
        kind: kinds.into_iter().find(|kind| kind.word() == word)?,
        id: scope.get("id")?.as_str()?.into(),
    };
    Some((scope, entry.get("text")?.as_str()?.into()))
}

impl Held {
    /// Whether the line says what the person wanted.
    pub fn holds(&self, change: &Change) -> bool {
        let is = |kept: &Kept<Arc<str>>| match kept {
            Kept::Is(text) => Some(&**text) == change.text(),
            Kept::NotSet => change.text().is_none(),
            Kept::NotKnown => false,
        };
        match change {
            Change::Name(_) => is(&self.name),
            Change::Called(_) => is(&self.called),
            Change::Pronouns(_) => is(&self.pronouns),
            Change::Technical(level) => self.technical == Kept::Is(*level),
            Change::ReplyLength(length) => self.reply_length == Kept::Is(*length),
            Change::TimeZone(_) => is(&self.time_zone),
            Change::Knows(scope, _) => self.known_in(scope).as_deref() == change.text(),
        }
    }

    pub fn known_in(&self, scope: &Scope) -> Option<Arc<str>> {
        let found = self.knows.iter().find(|(known, _)| known == scope);
        found.map(|(_, text)| text.clone())
    }
}

/// A workspace or a project of one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Listed {
    pub scope: Scope,
    pub name: Option<Arc<str>>,
    /// The computer would refuse to save something about it: it's a folder in which somebody has worked, and no project that was set up.
    pub is_implicit: bool,
}

/// `None` if it isn't a list of workspaces and projects. An entry without an id is left out: nothing could be saved about it.
pub(crate) fn places(body: &[u8]) -> Option<Vec<Listed>> {
    let answer = members(body)?;
    let read = |list: &str, kind: ScopeKind, id: &str| {
        let list = answer.get(list)?.as_array()?;
        let one = |entry: &Json| {
            let filled = |name: &str| {
                let text = entry.get(name)?.as_str()?;
                (!text.trim().is_empty()).then(|| text.into())
            };
            Some(Listed {
                scope: Scope {
                    kind,
                    id: filled(id)?,
                },
                name: filled("name"),
                is_implicit: entry.get("implicit") == Some(&Json::Bool(true)),
            })
        };
        Some(list.iter().filter_map(one).collect::<Vec<_>>())
    };
    let mut all = read("workspaces", ScopeKind::Workspace, "workspaceId")?;
    all.extend(read("projects", ScopeKind::Project, "projectId")?);
    Some(all)
}

/// The members of an answer, bare or inside `{"result": ...}`.
fn members(body: &[u8]) -> Option<Map<String, Json>> {
    if body.len() > ANSWER {
        return None;
    }
    let Ok(Json::Object(mut answer)) = serde_json::from_slice(body) else {
        return None;
    };
    match answer.get_mut("result") {
        Some(Json::Object(result)) => Some(std::mem::take(result)),
        Some(_) => None,
        None => Some(answer),
    }
}

/// What stays on the disk.
#[derive(Serialize, Deserialize)]
struct OnDisk<H> {
    format: u32,
    reader: u32,
    profile: H,
}

/// How the bytes are laid out. Those of another layout are as good as none.
const FORMAT: u32 = 1;

/// Which reader has made the profile from its answer. Raise it whenever the same answer gives another [`Held`] than before.
const READER: u32 = 1;

pub(crate) fn to_disk(held: &Held) -> Vec<u8> {
    let on_disk = OnDisk {
        format: FORMAT,
        reader: READER,
        profile: held,
    };
    serde_json::to_vec(&on_disk).unwrap_or_default()
}

/// The profile, and whether its token still stands for all that this version of the app would read. If not, the computer would say that
/// nothing has changed, and what the new reader understands would never come.
pub(crate) fn from_disk(bytes: &[u8]) -> Option<(Held, bool)> {
    let on_disk: OnDisk<Held> = serde_json::from_slice(bytes).ok()?;
    let is_same = on_disk.reader == READER;
    (on_disk.format == FORMAT).then_some((on_disk.profile, is_same))
}
