//! One closed question and one event of the board's history, as a computer sends them.

use phone_board::{Bead, waited_for};

use crate::{
    json::{Member, Members},
    rows::{ClosedAsk, Event, Happened, ItemChange, Outcome},
};

pub(crate) fn closed_ask(from: &Members<'_>) -> Option<ClosedAsk> {
    let outcome = match from.text("outcome")?.as_str() {
        "answered" => Outcome::Answered,
        "dismissed" => Outcome::Dismissed,
        "expired" => Outcome::Expired,
        other => Outcome::Other(other.into()),
    };
    Some(ClosedAsk {
        id: from.text("askId")?.into(),
        question: from.text("question")?.into(),
        // A question that nobody answered has no answer, whatever stands beside it.
        answer: (!matches!(outcome, Outcome::Dismissed | Outcome::Expired))
            .then(|| from.trimmed("answer").map(Into::into))
            .flatten(),
        outcome,
        closed_at: from.number("closedAtMs"),
    })
}

/// What a computer has sent as an event.
pub(crate) enum Read {
    Event(Event),
    /// It's of a kind that this version of the app doesn't know, and it's whole. The computers want such ones to be left
    /// out without a word.
    New {
        id: String,
        at: Option<i64>,
    },
    Unreadable,
}

pub(crate) fn event(from: &Members<'_>) -> Read {
    let (Some(id), Some(kind)) = (from.text("id"), from.text("kind")) else {
        return Read::Unreadable;
    };
    let at = from.number("atMs");
    let change = from.text("change");
    let what = match (&*kind, change.as_deref()) {
        ("status", _) => match from.trimmed("text") {
            Some(words) => Happened::Said(words.into()),
            None => return Read::Unreadable,
        },
        ("lane", Some("added")) => Happened::LaneAdded {
            title: from.trimmed("laneTitle").map(Into::into),
            items: from.read("itemCount"),
        },
        ("lane", Some("retired")) => Happened::LaneRetired {
            title: from.trimmed("laneTitle").map(Into::into),
        },
        ("item", Some(change @ ("added" | "removed" | "state"))) => {
            let (change, bead) = item(from, change);
            Happened::Item {
                text: from.trimmed("itemText").map(Into::into),
                lane: from.trimmed("laneTitle").map(Into::into),
                change,
                bead,
            }
        }
        ("lane" | "item", None) => return Read::Unreadable,
        _ => return Read::New { id, at },
    };
    match at {
        Some(at) => Read::Event(Event {
            id: id.into(),
            at,
            what,
        }),
        None => Read::Unreadable,
    }
}

fn item(from: &Members<'_>, change: &str) -> (ItemChange, Bead) {
    let to = from.text("to");
    let (state, bead) = match to.as_deref() {
        Some("done") => (ItemChange::Done, Bead::Done),
        Some("active") => (ItemChange::Started, Bead::Active),
        Some("pending") => (ItemChange::PutBack, Bead::Pending),
        Some("blocked") => wait(from),
        Some(other) => (ItemChange::Other(other.into()), Bead::Unknown),
        None => (ItemChange::Changed, Bead::Unknown),
    };
    match change {
        "removed" => (ItemChange::Removed, Bead::Unknown),
        // The event doesn't say whether work on it had begun already.
        "added" => (ItemChange::Added, bead),
        _ if from.text("from").as_deref() == Some("done") && to.is_some_and(|to| to != "done") => {
            (ItemChange::Reopened, bead)
        }
        _ => (state, bead),
    }
}

fn wait(from: &Members<'_>) -> (ItemChange, Bead) {
    let wait = match from.get("wait") {
        Member::Absent => return (ItemChange::Waits(None), Bead::WaitsForOther),
        Member::Unclear => None,
        Member::Value(raw) => Members::of(raw)
            .and_then(|wait| waited_for(wait.text("on").as_deref(), wait.text("ref").as_deref())),
    };
    match wait {
        Some(wait) => (
            ItemChange::Waits(Some(wait.target)),
            if wait.on_person {
                Bead::WaitsForYou
            } else {
                Bead::WaitsForOther
            },
        ),
        // It could be the person, so it must not look like somebody else.
        None => (ItemChange::Waits(None), Bead::Unknown),
    }
}
