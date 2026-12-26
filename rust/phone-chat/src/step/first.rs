//! What the page of a step shows first: what the call was asked to do, by the tool's name.

use std::collections::BTreeMap;

use alfonso_chat::rows::tools::{Input, home};
use alfonso_chat::tool_label::{unqualified, view_key};
use serde_json::Value;

use super::change;
use phone_shells::{Body, Text, TextId, without_escapes};

/// What the call was asked to do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum First {
    /// Nothing is known of it, or it has no arguments.
    #[default]
    Nothing,
    /// A command.
    Command {
        /// The command itself.
        command: Text,
        /// The folder in which it runs.
        folder: Option<String>,
        /// What the Fonso says that it's for.
        about: Option<Text>,
    },
    /// Files were changed.
    Change(Change),
    /// A file was read.
    Read {
        /// The file.
        path: String,
        /// From which line to which one, if not all of it. Without an end, up to the file's end.
        lines: Option<(u64, Option<u64>)>,
    },
    /// The arguments of a tool that the app knows, in the order in which a person looks for them.
    Fields(Vec<Field>),
    /// The arguments as they were written, because the app doesn't know the tool or can't read them.
    Arguments(Text),
}

/// What was changed. The lines themselves are a text like any other, in which each says what it is
/// ([`What`](crate::What)).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The file, if there's only one.
    pub path: Option<String>,
    /// How many files.
    pub files: u32,
    /// How many places in them.
    pub changes: u32,
    /// So many lines are new.
    pub added: u32,
    /// So many lines went.
    pub removed: u32,
    /// The lines, with a [`What::Head`](crate::What::Head) before each place.
    pub lines: Text,
}

/// An argument of a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// What it's called, in words that a person understands.
    pub name: String,
    /// Its value.
    pub value: Text,
}

/// The arguments of a call, as far as they are held.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Arguments<'a> {
    pub json: Option<&'a str>,
    /// They end somewhere in the middle.
    pub is_cut: bool,
    /// The object supplied with the call. It can already be usable while the arguments are still being written.
    pub input: Option<&'a Input>,
    /// A call that is still being written or executed may not have final arguments yet.
    pub runs: bool,
}

/// What was made of the arguments.
#[derive(Debug, Default)]
pub(crate) struct Asked {
    pub first: First,
    /// Something of them is missing.
    pub is_cut: bool,
}

/// A tool by the name with which the rules for it are found.
pub(crate) fn bare(tool: &str) -> &str {
    view_key(unqualified(tool))
}

pub(crate) fn is_command(tool: &str) -> bool {
    bare(tool) == "bash"
}

pub(crate) fn changes_files(tool: &str) -> bool {
    matches!(bare(tool), "edit" | "write" | "patch" | "apply_patch")
}

/// Makes the first part, and puts its texts in the place of those that it had. `last_name` is the last number that a text has got.
pub(crate) fn of(
    tool: &str,
    arguments: Arguments,
    folder: Option<&str>,
    texts: &mut BTreeMap<TextId, Body>,
    last_name: &mut u64,
) -> Asked {
    let mut before = std::mem::take(texts);
    if let Some(output) = before.remove(&TextId::Output) {
        texts.insert(TextId::Output, output);
    }
    let mut put = |id: TextId, mut body: Body| {
        let same = |old: &&Body| old.text == body.text && old.whats == body.whats;
        body.name = match before.get(&id).filter(same) {
            // The screen has its lines already.
            Some(old) => old.name,
            None => {
                *last_name += 1;
                *last_name
            }
        };
        let facts = body.facts(id);
        texts.insert(id, body);
        facts
    };
    let raw = arguments.json.unwrap_or_default();
    let input = arguments.input.cloned().or_else(|| {
        (!arguments.is_cut)
            .then(|| serde_json::from_str::<Input>(raw).ok())
            .flatten()
    });
    let Some(input) = input else {
        let is_nothing = arguments.runs || raw.trim().is_empty();
        return Asked {
            first: if is_nothing {
                First::Nothing
            } else {
                First::Arguments(put(TextId::Arguments, Body::new(raw.to_owned())))
            },
            is_cut: !is_nothing && arguments.is_cut,
        };
    };
    let word = |key: &str| input.get(key).and_then(Value::as_str);
    let word = |keys: &[&str]| {
        let mut words = keys.iter().filter_map(|key| word(key));
        words.find(|word| !word.is_empty())
    };
    let tool = bare(tool);
    let first = match tool {
        "bash" => word(&["command"]).map(|command| First::Command {
            command: put(
                TextId::Command,
                Body::new(without_escapes(command).into_owned()),
            ),
            folder: word(&["workdir", "cwd"]).or(folder).map(home),
            about: word(&["description"])
                .map(|about| put(TextId::About, Body::new(about.to_owned()))),
        }),
        "edit" | "write" | "patch" | "apply_patch" => change::of(tool, &input).map(|change| {
            First::Change(Change {
                path: change.path,
                files: change.files,
                changes: change.changes,
                added: change.added,
                removed: change.removed,
                lines: put(TextId::Change, change.body),
            })
        }),
        "read" => word(&["filePath", "path", "file_path"]).map(|path| First::Read {
            path: home(path),
            lines: read_lines(&input),
        }),
        _ => None,
    };
    let first = first.unwrap_or_else(|| {
        let known = order(tool)
            .iter()
            .filter_map(|key| Some((*key, value(input.get(*key)?)?)));
        let fields = known.zip(0..).map(|((key, value), nth)| Field {
            name: name(key),
            value: put(TextId::Field(nth), Body::new(value)),
        });
        let fields: Vec<Field> = fields.collect();
        if !fields.is_empty() {
            First::Fields(fields)
        } else if input.is_empty() {
            First::Nothing
        } else {
            let text = if arguments.input.is_some() {
                Value::Object(input.clone()).to_string()
            } else {
                raw.to_owned()
            };
            First::Arguments(put(TextId::Arguments, Body::new(text)))
        }
    });
    Asked {
        first,
        is_cut: arguments.is_cut,
    }
}

fn read_lines(input: &Input) -> Option<(u64, Option<u64>)> {
    let number = |key: &str| input.get(key).and_then(Value::as_u64);
    if let Some(from) = number("startLine") {
        return Some((from, number("endLine")));
    }
    if let Some(to) = number("endLine") {
        return Some((1, Some(to)));
    }
    let (offset, limit) = (number("offset"), number("limit"));
    (offset.is_some() || limit.is_some()).then(|| {
        let from = offset.unwrap_or(1).max(1);
        let to = limit.map(|limit| (from + limit).saturating_sub(1));
        (from, to)
    })
}

/// Which arguments to show of a tool, and in which order, so that the first line says what it did. The keys are those that
/// the tools really send. A tool that isn't here shows its arguments as they are.
fn order(tool: &str) -> &'static [&'static str] {
    match tool {
        "bash" => &["command", "workdir", "description", "timeout"],
        "read" => &[
            "filePath",
            "path",
            "startLine",
            "endLine",
            "offset",
            "limit",
        ],
        "edit" => &["filePath", "path", "symbol", "edits"],
        "write" => &["filePath", "path", "content"],
        "aft_move" => &["path", "destination"],
        "bash_status" | "bash_watch" => &["taskId"],
        "ask" => &["question"],
        "sidekick" => &["title", "request"],
        "aft_inspect" => &["scope", "sections"],
        "grep" => &["pattern", "path", "include"],
        "glob" => &["pattern", "path"],
        "aft_search" => &["query", "path", "topK", "includeTests"],
        "aft_zoom" => &["path", "symbols", "targets", "contextLines"],
        "aft_outline" => &["target", "files", "includeTests"],
        "aft_callgraph" => &["op", "symbol", "path", "toSymbol"],
        "webfetch" => &["url", "format"],
        "todowrite" => &["todos"],
        "peer_send" => &[
            "agent",
            "agent_id",
            "reply_to_pmid",
            "peer_name",
            "session_id",
            "urgency",
            "message",
        ],
        "task" => &["subagent_type", "description", "prompt"],
        _ => &[],
    }
}

/// What a person calls an argument.
fn name(key: &str) -> String {
    let known = match key {
        "filePath" => "File",
        "startLine" => "From line",
        "endLine" => "To line",
        "workdir" => "Working directory",
        "include" => "Include",
        "topK" => "Results",
        "includeTests" => "Include tests",
        "subagent_type" => "Worker",
        "session_id" => "Chat",
        "peer_name" => "Peer",
        "agent" | "agent_id" => "To",
        "reply_to_pmid" => "Replying to",
        "contextLines" => "Context lines",
        _ => "",
    };
    if !known.is_empty() {
        return known.to_owned();
    }
    let mut letters = key.chars();
    let first = letters.next().map(|first| first.to_uppercase());
    first.into_iter().flatten().chain(letters).collect()
}

/// A value as text. An empty one says nothing.
fn value(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(text) => (!text.is_empty()).then(|| text.clone()),
        Value::Number(_) | Value::Bool(_) => Some(value.to_string()),
        Value::Array(_) | Value::Object(_) => serde_json::to_string_pretty(value).ok(),
    }
}
