//! The words of a notification: those that are always the same, and those that are made from a sealed text.
//!
//! They are the same as on the iPhone. A change here is a change there.

use phone_merge::FonsoId;
use serde_json::Value;

use crate::Group;
use crate::clean::{self, LINE, NAME, cut, line, lines, words};
use crate::inside::{Kind, sender_fonso, whole};
use crate::markdown::without_marks;
use crate::open::Text;

/// The title when no Fonso is known.
pub(crate) const APP: &str = "Alfonso";
pub(crate) const SECURITY: &str = "A security action is waiting for review";
const DECISION: &str = "A decision needs you";
const UPDATE: &str = "An ask has an update";
const MENTION: &str = "You were mentioned in a room";
pub(crate) const NOTICE: &str = "You have a new notice";
const NOTICES: &str = "You have new notices";
pub(crate) const CONFIRMATION: &str = "A confirmation is waiting";
const SOMETHING: &str = "Something new in Alfonso";
/// Until approvals can be answered in this app. Without this line, the person would look for the button. When it goes, the
/// kind `consent` gets the iPhone's words, "Approve on this phone", which would contradict it.
const ELSEWHERE: &str = "Answer this on another device";

/// The most characters of the line that says who asks, counted as the computer counts them.
const SUBJECT: usize = 200;
/// The most characters of a Fonso's message.
const EXCERPT: usize = 200;

/// The text and the group for something that can't be opened. All that is known is what stands outside.
pub(crate) fn from_outside(kind: Option<&str>) -> (&'static str, Group) {
    match kind {
        Some("delivery") => (DECISION, Group::Asks),
        Some("thread_update") => (UPDATE, Group::Asks),
        Some("confirmation_waiting") => (CONFIRMATION, Group::Approvals),
        Some("room_mention") => (MENTION, Group::Notices),
        Some("notice_summary") => (NOTICES, Group::Notices),
        _ => (NOTICE, Group::Notices),
    }
}

/// The text without anything private and the group for something that was opened.
pub(crate) fn from_inside(kind: Kind) -> (&'static str, Group) {
    match kind {
        Kind::Question => (DECISION, Group::Asks),
        Kind::Clarification => (UPDATE, Group::Asks),
        Kind::Approval => (DECISION, Group::Approvals),
        Kind::Confirmation => (CONFIRMATION, Group::Approvals),
        Kind::RoomMention => (MENTION, Group::Notices),
        Kind::NoticeSummary => (NOTICES, Group::Notices),
        Kind::Notice | Kind::ReviewReply | Kind::Message | Kind::Withdrawal | Kind::Unknown => {
            (NOTICE, Group::Notices)
        }
    }
}

/// What a notification says when the phone shows everything.
pub(crate) struct Words {
    pub title: String,
    pub text: String,
    pub fonso: Option<FonsoId>,
}

/// Makes the words from a sealed text. Where a part of it is missing, the fixed words stand in.
pub(crate) fn words_for(kind: Kind, text: &Text) -> Words {
    let title = match kind {
        Kind::Notice | Kind::Message => sender_name(text),
        Kind::RoomMention => room_title(text),
        Kind::NoticeSummary | Kind::Confirmation | Kind::Unknown | Kind::Withdrawal => None,
        Kind::Approval if card_kind(text) == Some("sandbox_escape") => {
            asker(text).as_deref().and_then(|name| line(name, NAME))
        }
        _ => name(text),
    };
    let said = match kind {
        Kind::Question => question(text),
        Kind::Clarification => clarification(text),
        Kind::Approval => approval(text),
        Kind::ReviewReply => review_reply(text),
        Kind::RoomMention => member(text, "excerpt").and_then(|it| line(it, LINE)),
        // Without its sender, nobody could tell whose words these are.
        Kind::Notice => title.as_ref().and_then(|_| notice(text)),
        Kind::NoticeSummary => summary(text),
        Kind::Message => message(text),
        Kind::Unknown => Some(SOMETHING.into()),
        Kind::Confirmation | Kind::Withdrawal => None,
    };
    let is_whole = said.is_some() || kind != Kind::Notice;
    let mut said = said.unwrap_or_else(|| from_inside(kind).0.into());
    if kind == Kind::Approval {
        said = format!("{said}\n{ELSEWHERE}");
    }
    let fonso = match kind {
        Kind::Notice | Kind::Message => sender_fonso(text),
        Kind::Confirmation | Kind::NoticeSummary | Kind::Unknown | Kind::Withdrawal => None,
        _ => member(text, "agentId"),
    };
    Words {
        title: title.filter(|_| is_whole).unwrap_or_else(|| APP.into()),
        text: said,
        // A longer one is no id of a Fonso. Cut, it could be the id of another one.
        fonso: fonso
            .filter(|id| (1..=64).contains(&id.len()))
            .map(FonsoId::from),
    }
}

fn member<'a>(text: &'a Text, name: &str) -> Option<&'a str> {
    text.get(name)?.as_str()
}

fn name(text: &Text) -> Option<String> {
    line(member(text, "agentName")?, NAME)
}

fn sender_name(text: &Text) -> Option<String> {
    line(text.get("sender")?.get("name")?.as_str()?, NAME)
}

fn room_title(text: &Text) -> Option<String> {
    let room = line(member(text, "roomTitle")?, NAME)?;
    Some(format!("{} in {room}", name(text)?))
}

fn is_form(text: &Text) -> bool {
    member(text, "answerKind") == Some("form")
}

fn question(text: &Text) -> Option<String> {
    if !is_form(text) {
        return line(member(text, "question")?, LINE);
    }
    let title = line(member(text, "title")?, LINE)?;
    let count = whole(text.get("questionCount")?)?;
    let is_later = text.get("round").and_then(whole).is_some_and(|it| it > 1);
    let new = if is_later { "new " } else { "" };
    let questions = if count == 1 { "question" } else { "questions" };
    Some(format!("{title} · {count} {new}{questions}"))
}

fn clarification(text: &Text) -> Option<String> {
    let question = line(member(text, "question")?, usize::MAX)?;
    let excerpt = line(member(text, "excerpt")?, LINE)?;
    let question = if cut(&question, LINE) == question {
        question
    } else {
        format!("{}…", cut(&question, LINE - 1))
    };
    Some(format!("On “{question}”: {excerpt}"))
}

fn card_kind(text: &Text) -> Option<&str> {
    member(text, "cardKind")
}

/// What kind of thing is asked, and for some kinds who asks.
///
/// A locked phone shows this to everybody. So for three kinds the second line is left out, whatever it says: a settings
/// change, a command that wants out of its sandbox and a repository are named only on the page of the approval.
fn approval(text: &Text) -> Option<String> {
    let first = match card_kind(text)? {
        "manifest_binding" => {
            return Some(match asker(text) {
                Some(name) => format!("Approve a repository for {name}"),
                None => "Approve a repository".into(),
            });
        }
        "config_plan" => return Some("Approve a settings change".into()),
        "sandbox_escape" => {
            let is_worker = text.get("viaWorker") == Some(&Value::Bool(true));
            let who = match (asker(text), is_worker) {
                (Some(name), true) => format!("A worker of {name}"),
                (None, true) => "A worker".into(),
                (Some(name), false) => name,
                (None, false) => "A Fonso".into(),
            };
            return Some(format!("{who} asks to run a command outside its sandbox"));
        }
        "secret_use" => "Approve secret use",
        "flow_install" => "Approve a flow install",
        "rich_ui" => "Approve a view",
        _ => "Approval needed",
    };
    Some(match subject(text) {
        Some(subject) => format!("{first}\n{subject}"),
        None => first.into(),
    })
}

/// The Fonso's name where it stands in the middle of a sentence. Next to a command that wants out of its sandbox, it may
/// have nothing in it that can't be seen.
fn asker(text: &Text) -> Option<String> {
    let name = member(text, "agentName")?;
    if card_kind(text) == Some("sandbox_escape") {
        let visible: String = name.chars().filter(|c| !clean::is_format(*c)).collect();
        line(&words(&visible), NAME)
    } else {
        line(&words(name), NAME)
    }
}

fn subject(text: &Text) -> Option<String> {
    let spaced: String = member(text, "subject")?
        .chars()
        .map(|c| {
            if c.is_control() || clean::is_line_break(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let subject = line(&spaced, usize::MAX)?;
    if subject.chars().count() <= SUBJECT {
        return Some(subject);
    }
    let kept: String = subject.chars().take(SUBJECT - 1).collect();
    Some(format!("{kept}…"))
}

fn review_reply(text: &Text) -> Option<String> {
    let file = line(member(text, "fileName")?, LINE)?;
    Some(match whole(text.get("repliedNotes")?)? {
        1 => format!("Replied to your note on {file}"),
        notes => format!("Replied to {notes} notes on {file}"),
    })
}

/// The computer has cut both already, so that they fit into an alert.
fn notice(text: &Text) -> Option<String> {
    let title = line(member(text, "title")?, usize::MAX)?;
    Some(match member(text, "body").and_then(lines) {
        Some(body) => format!("{title}\n{body}"),
        None => title,
    })
}

fn summary(text: &Text) -> Option<String> {
    let count = whole(text.get("count")?)?;
    let names = text.get("senderNames").and_then(Value::as_array);
    let names: Vec<String> = (names.into_iter().flatten())
        .filter_map(|name| line(name.as_str()?, NAME))
        .collect();
    let notices = if count == 1 { "notice" } else { "notices" };
    // The list of names may have been cut, so with three of them there may be more.
    let from = match &names[..] {
        [] => String::new(),
        [one] => format!(" from {one}"),
        [one, two] => format!(" from {one} and {two}"),
        [one, two, ..] => format!(" from {one}, {two} and others"),
    };
    Some(format!("{count} {notices}{from}."))
}

fn message(text: &Text) -> Option<String> {
    let excerpt = line(member(text, "excerpt")?, usize::MAX)?;
    line(&without_marks(&excerpt), EXCERPT)
}
