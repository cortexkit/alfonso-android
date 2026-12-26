//! The page of a tool whose maker has drawn none.
//!
//! What such a page shows is said by a crate that all our apps share, so that a tool's page says the same everywhere. It's asked for
//! the tools that it knows, and only for them: everything else has the app's plain page.

use std::collections::BTreeMap;
use std::iter::once;

use occipital_call_view::tool_name::{unqualified, view_key};
use occipital_call_view::{Head, Media, ModulePage, RawValue, Shown, Zone, choose, tools};
use phone_merge::Millis;
use serde_json::Value;

use crate::built;
use crate::card::{Copies, PageCard, Part, Shows, State};
use crate::facts::{End, PageCall, ToolCall};
use crate::limits::TITLE;
use crate::seen;

/// The tools that have a page of the app's own. A command, a read file and a change can have a very long text that still grows. The
/// app's page takes it line by line and follows its end, and the shared crate would hand over all of it at once.
const OWN: &[&str] = &["bash", "read", "edit", "write", "patch", "apply_patch"];

/// What comes of a call.
#[derive(Debug, PartialEq)]
pub(crate) enum Drawn {
    /// Something that decides it is still on its way.
    Comes,
    /// The tool's page, and what the call itself calls the Fonsos on it.
    Page(PageCard, BTreeMap<String, String>),
    /// The tool is known, but its page can't be made from what is here. These are the arguments and the output as they are.
    Fields(PageCard, BTreeMap<String, String>),
    /// Nothing of the call is here.
    Nothing,
}

/// Whether the page of this call is made here unless the tool's maker has drawn one.
pub(crate) fn is_drawn_here(call: &PageCall) -> bool {
    call.tool.as_deref().is_some_and(|tool| {
        let name = view_key(unqualified(&tool.tool));
        !OWN.contains(&name) && tools().any(|known| known == name)
    })
}

/// Asks the shared crate. `maker_comes` says that nobody knows yet whether the maker has drawn a page.
pub(crate) fn shown(call: &PageCall, tool: &ToolCall, maker_comes: bool, now: Millis) -> Shown {
    let its = &call.call;
    let input = RawValue {
        text: tool.arguments.clone().map(Into::into),
        bytes: None,
        shortened: tool.is_cut,
    };
    // Where the chat says that nothing was given back, that's all of the output. Without it a tool that says nothing would never have
    // its page.
    let gave_nothing = || (its.output_bytes == Some(0)).then(|| "".into());
    let output = RawValue {
        // It's shared and not copied, however long it is.
        text: call.output.clone().map(Into::into).or_else(gave_nothing),
        bytes: None,
        shortened: false,
    };
    let media: Vec<Media> = (call.media.iter())
        .map(|file| Media {
            name: None,
            mime: Some(file.mime.clone()).filter(|mime| !mime.is_empty()),
            bytes: file.bytes,
            sha256: Some(file.id.clone()),
            width: file.size.map(|(width, _)| width),
            height: file.size.map(|(_, height)| height),
        })
        .collect();
    let (status, failed, unanswered) = match &its.end {
        None => (None, None, None),
        Some(End::Unanswered(why)) => (None, None, Some(why.as_str())),
        Some(End::Answered { failed }) => {
            let word = if *failed { "failed" } else { "completed" };
            let status = tool.status.as_deref().unwrap_or(word);
            (Some(status), Some(*failed), None)
        }
    };
    let millis = |at: Option<Millis>| at.and_then(|at| u64::try_from(at).ok());
    let (author_id, author) = &tool.fonso;
    let (now_east, then_east) = tool.minutes_east;
    choose(&occipital_call_view::Call {
        status,
        is_error: failed,
        unanswered,
        started_at_ms: millis(its.began),
        finished_at_ms: millis(its.ended),
        media: &media,
        record: its.record.as_deref().or(its.start.as_deref()),
        completion: its.completion.as_deref(),
        detail: call.detail.as_deref(),
        runs: its.runs,
        author: Some(author.as_str()),
        author_id: Some(author_id.as_str()).filter(|id| !id.is_empty()),
        reading_whole: tool.comes,
        // What a command prints stands on the page of that command.
        shell: None,
        now: millis(Some(now)).unwrap_or_default(),
        zone: Zone::Offsets {
            now: now_east,
            at: then_east,
        },
        name_of: &|id| tool.names.get(id).cloned(),
        page: if maker_comes {
            ModulePage::Reading
        } else {
            ModulePage::None
        },
        ..occipital_call_view::Call::new(&tool.tool, &input, &output)
    })
}

/// Makes the page.
pub(crate) fn page(
    call: &PageCall,
    tool: &ToolCall,
    maker_comes: bool,
    now: Millis,
    before: Option<&PageCard>,
) -> Drawn {
    let mut drawn = raw_page(call, tool, maker_comes, now);
    if let Drawn::Page(card, _) | Drawn::Fields(card, _) = &mut drawn {
        crate::written::finish(&mut card.parts, call.words.as_ref(), before);
    }
    drawn
}

/// Makes the page before any source Markdown is laid out.
pub(crate) fn raw_page(call: &PageCall, tool: &ToolCall, maker_comes: bool, now: Millis) -> Drawn {
    match shown(call, tool, maker_comes, now) {
        Shown::Reading => Drawn::Comes,
        Shown::Built { mut view } => {
            let head = view.head.take();
            let is_a_room = view_key(unqualified(&tool.tool)) == "room";
            let made = built::card(view, &call.can_open, &tool.fonso.0, is_a_room);
            match (head, made) {
                (Some(head), made) => {
                    let (mut card, names) = made.unwrap_or_default();
                    let above = above(&head, call, tool, &card);
                    card.parts.splice(..0, above);
                    if card.parts.is_empty() {
                        return Drawn::Nothing;
                    }
                    Drawn::Page(card, names)
                }
                // Only the page of a tool has a head. Without one it's the crate's list of the plain fields.
                (None, Some((card, names))) => Drawn::Fields(card, names),
                (None, None) => Drawn::Nothing,
            }
        }
        // It wasn't told of a page of the maker.
        Shown::Page | Shown::Nothing => Drawn::Nothing,
    }
}

/// What the crate says only in its own head, and our page would lose with it: the head of our page is that of the call's row, and the
/// crate's parts leave out what its head says already.
///
/// Only words of the call come back. Those that the crate has for a tool ("Read the inbox") say what the row says, too.
fn above(head: &Head, call: &PageCall, tool: &ToolCall, card: &PageCard) -> Vec<Part> {
    let mut above = Vec::new();
    let (title, detail) = &tool.head;
    let is_new = |word: &str| {
        !word.is_empty() && !title.contains(word) && !detail.contains(word) && !says(card, word)
    };
    let its = &call.call;
    let is_a_value = |word: &str| {
        let arguments = tool.arguments.as_deref();
        let arguments = arguments.and_then(|text| serde_json::from_str::<Value>(text).ok());
        let kept = [&its.record, &its.start, &its.completion, &call.detail];
        let mut kept = kept.into_iter().flatten().map(|value| &**value);
        arguments.is_some_and(|value| has(&value, word)) || kept.any(|value| has(value, word))
    };
    // An answer names what it's about in its first line: a room, or a lane of the board.
    let first = call.output.as_deref().and_then(|text| text.lines().next());
    let is_named = |word: &str| first.is_some_and(|first| first.contains(word));

    let title = Some(head.title.trim());
    let title = title.filter(|word| is_new(word) && (is_named(word) || is_a_value(word)));
    let beside = head.beside.as_deref().map(str::trim);
    let beside = beside.filter(|word| is_new(word) && is_a_value(word));
    let words: Vec<String> = (title.into_iter().chain(beside))
        .map(|word| seen::line(word, TITLE))
        .collect();
    if !words.is_empty() {
        above.push(built::part_of(Shows::Hint(words.join(" · "))));
    }
    // How the work has ended that a call hands in is no word about the call, so the row can't say it.
    let submits = view_key(unqualified(&tool.tool)) == "submit_result";
    let has_a_state =
        matches!(card.parts.first(), Some(part) if matches!(part.shows, Shows::State(_)));
    if let Some(outcome) = head.outcome.as_ref().filter(|_| submits && !has_a_state) {
        above.push(built::part_of(Shows::State(State {
            kind: built::kind_of(outcome.tone, outcome.running),
            text: seen::line(&outcome.label, TITLE),
            delivery: false,
        })));
    }
    above
}

/// Whether a value is this word, or has it somewhere in it as a whole text.
fn has(value: &Value, word: &str) -> bool {
    match value {
        Value::String(text) => text.trim() == word,
        Value::Array(list) => list.iter().any(|value| has(value, word)),
        Value::Object(members) => members.values().any(|value| has(value, word)),
        _ => false,
    }
}

/// Whether a page says this word. In a long text it has to be a line of its own: that an output has it somewhere says nothing about
/// the call.
fn says(card: &PageCard, word: &str) -> bool {
    let has = |text: &String| text.contains(word);
    card.parts.iter().any(|part| match &part.shows {
        Shows::Caption {
            label,
            facts,
            copies,
        } => {
            let copies = match copies {
                Some(Copies::Text(text)) => Some(text),
                _ => None,
            };
            once(label).chain(facts).chain(copies).any(has)
        }
        Shows::Hint(text) => has(text),
        Shows::State(state) => has(&state.text),
        Shows::Callout { title, text, .. } => has(title) || has(text),
        Shows::Facts { facts } => (facts.iter()).any(|fact| has(&fact.text) || has(&fact.detail)),
        Shows::Rows { rows, .. } => rows.iter().any(|row| has(&row.label)),
        Shows::Lines(lines) => has(&lines.path),
        Shows::Matches(matches) => matches.groups.iter().any(|group| has(&group.title)),
        Shows::Changes(changes) => changes.files.iter().any(|file| has(&file.path)),
        Shows::Parties { room, .. } => has(room),
        Shows::Source(source) => source.text.lines().any(|line| line.trim() == word),
        _ => false,
    })
}
