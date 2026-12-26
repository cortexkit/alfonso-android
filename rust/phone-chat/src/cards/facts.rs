//! What a card is made from: a call of a tool, or a message of a module, as an entry of the chat's list says it.

use std::sync::Arc;

use alfonso_chat::list::shared::{Entry, Kind, State};
use alfonso_chat::notices::{Location, NoticeRecord, card_belongs_to_row};
use alfonso_chat::transcript::Message;
use alfonso_chat::wake::WakeRecord;
use phone_display::{Call, End, Pin};
use serde_json::{Value, json};

/// The version of the maker's card, and what it's made from.
#[derive(Clone, Debug)]
pub(crate) struct Known {
    pub pin: Option<Pin>,
    pub call: Arc<Call>,
}

/// Whether an entry of this kind can have a card at all.
pub(crate) fn can_have_one(kind: Kind) -> bool {
    matches!(kind, Kind::Call | Kind::Arrival)
}

/// What is known of this entry. `None` for a message without a view, and for everything that never has one. `below` says how many
/// lines the plain form of its row has below the first one.
pub(crate) fn of(entry: &Entry, below: u8) -> Option<Known> {
    match entry.kind {
        Kind::Call => Some(Known {
            pin: word(entry, "schemaPin").map(Pin::from),
            call: Arc::new(call(entry, below)),
        }),
        Kind::Arrival => {
            let record = record_of(entry)?;
            Some(Known {
                pin: Some(record.pin()?.into()),
                call: Arc::new(Call {
                    is_notice: true,
                    input: Some(Arc::new(record.data)),
                    plain_below: below,
                    ..Call::default()
                }),
            })
        }
        _ => None,
    }
}

/// The version of the card alone, for a chat that is about to be opened.
pub(crate) fn pin_of(entry: &Entry) -> Option<Pin> {
    match entry.kind {
        Kind::Call => word(entry, "schemaPin").map(Pin::from),
        Kind::Arrival => record_of(entry)?.pin().map(Pin::from),
        _ => None,
    }
}

fn word<'a>(entry: &'a Entry, name: &str) -> Option<&'a str> {
    let word = entry.content.get(name).and_then(Value::as_str);
    word.filter(|word| !word.is_empty())
}

fn object(entry: &Entry, name: &str) -> Option<Arc<Value>> {
    let value = entry.content.get(name);
    let value = value.filter(|value| value.is_object());
    value.map(|value| Arc::new(value.clone()))
}

fn call(entry: &Entry, below: u8) -> Call {
    let content = &entry.content;
    let is_cut = content.get("argumentsTruncated") == Some(&Value::Bool(true));
    let whole = || {
        let arguments = word(entry, "arguments").filter(|_| !is_cut)?;
        let arguments: Value = serde_json::from_str(arguments).ok()?;
        arguments.is_object().then(|| Arc::new(arguments))
    };
    let cut = content
        .get("inputTruncatedFields")
        .and_then(Value::as_array);
    let cut = cut.into_iter().flatten().filter_map(Value::as_str);
    let millis = |name: &str| content.get(name).and_then(Value::as_i64);
    Call {
        is_notice: false,
        input: object(entry, "input").or_else(whole),
        shortened: cut.map(str::to_owned).collect(),
        runs: entry.state == State::Running,
        end: end_of(entry),
        began: millis("startedAtMs"),
        ended: millis("finishedAtMs"),
        output_bytes: content.get("outputBytes").and_then(Value::as_u64),
        start: object(entry, "start"),
        record: object(entry, "record"),
        completion: object(entry, "completion"),
        plain_below: below,
    }
}

/// The arguments of a call as they were written, and whether something of them is missing. `None` if there are none.
pub(crate) fn arguments_of(entry: &Entry) -> Option<(Arc<str>, bool)> {
    let is_true = |name: &str| entry.content.get(name) == Some(&Value::Bool(true));
    let is_cut = is_true("argumentsTruncated");
    let written = word(entry, "arguments").map(Arc::from);
    if let Some(whole) = written.clone().filter(|_| !is_cut) {
        return Some((whole, false));
    }
    // The object that comes along for the row. It says itself what it has shortened.
    let cut = entry.content.get("inputTruncatedFields");
    let has_cut = cut
        .and_then(Value::as_array)
        .is_some_and(|cut| !cut.is_empty());
    let input = object(entry, "input").map(|input| Arc::from(input.to_string()));
    let input = input.map(|input| (input, is_cut || has_cut));
    input.or_else(|| written.map(|written| (written, true)))
}

/// Only what the list says for sure ends a call. A state that this version doesn't know is no end.
fn end_of(entry: &Entry) -> Option<End> {
    match entry.state {
        State::Settled => Some(End::Answered { failed: false }),
        State::Failed => Some(End::Answered { failed: true }),
        State::Unanswered => {
            let why = word(entry, "unanswered").or_else(|| word(entry, "reason"));
            Some(End::Unanswered(why.unwrap_or_default().to_owned()))
        }
        _ => None,
    }
}

/// The record that a module has written for its message. It's only that module's own, or one that the message itself points to: the shared
/// rules decide it, by the same facts as for the plain form of the row.
fn record_of(entry: &Entry) -> Option<NoticeRecord> {
    let read = |name: &str| entry.content.get(name).cloned().unwrap_or_default();
    entry.content.get("noticeRecord")?;
    let record: NoticeRecord = serde_json::from_value(read("noticeRecord")).ok()?;
    let mut stored = json!({ "messageId": entry.id, "role": "assistant", "parts": [] });
    for mark in ["notice", "sentBy"] {
        if let Some(value) = entry.content.get(mark) {
            stored[mark] = value.clone();
        }
    }
    let marks = serde_json::from_value::<Message>(stored).ok()?.marks;
    let sender = match (&marks.notice, &marks.sent_by) {
        (Some(notice), _) => notice.sender.as_str(),
        (None, Some(sent)) => sent.module.as_str(),
        (None, None) => "",
    };
    let wake: Option<WakeRecord> = serde_json::from_value(read("wake")).ok();
    let at = Location::Message(entry.message.as_deref().unwrap_or(&entry.id));
    card_belongs_to_row(at, sender, wake.as_ref(), &record).then_some(record)
}
