//! The words for work a spending limit stopped, agreed with the phone: a
//! run paused in its chat, a delegated worker paused the same way, and
//! Voice and Media refusing a voice message or ending dictation, which
//! can't pause.

use crate::clock::Zone;
use crate::money;
use serde::Deserialize;

/// A limit on spending that stopped or paused work.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SpendLimit {
    /// Scope and period are open strings so new values stay distinct.
    pub scope: String,
    /// Unscoped limits do not name a project or agent.
    #[serde(default)]
    pub id: Option<String>,
    pub period: String,
    pub limit_nanos: u64,
    pub spent_nanos: u64,
    pub resets_at_ms: i64,
    /// Why the work may not go on, when it isn't that the limit is reached or
    /// can't hold the next step ([`Stop`]).
    #[serde(default)]
    pub reason: Option<String>,
}

/// Why the Spending Tracker stopped work at a limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    /// The limit is reached, or the next step doesn't fit into what is left.
    Limit,
    /// What the person's other computers spent can't be read, and the person
    /// chose that paid work stops then. The limit may not be reached at all.
    TotalsUnseen,
    /// A reason this app doesn't know, so it claims nothing about the limit.
    Unknown,
}

fn stop(reason: Option<&str>) -> Stop {
    match reason {
        None | Some("limit_reached") => Stop::Limit,
        Some("totals_unsynced") => Stop::TotalsUnseen,
        Some(_) => Stop::Unknown,
    }
}

const TOTALS_UNSEEN: &str = "Paused: CortexKit can\u{2019}t see what your other computers have \
                             spent. You chose to stop paid work until they\u{2019}re connected \
                             again. It goes on by itself then";
const HELD: &str = "Paused: a spending limit holds this work for now. It goes on by itself";

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// What a delegated worker's row says while a spending limit holds it.
pub const WORKER_STATE: &str = "Paused: spending limit";

/// A voice message Voice and Media wouldn't turn into text.
pub const VOICE_MESSAGE: &str = "Not turned into text: a spending limit was reached.";

/// The same, while an approval card for the limit is open.
pub const VOICE_MESSAGE_CARD: &str =
    "Not turned into text: a spending limit was reached. Approve the card, then try again.";

/// The same, held back while no limit may be reached at all: `reason` is the
/// Spending Tracker's, as Voice and Media passes it on. None when a limit is
/// the reason.
pub fn voice_message_held(reason: Option<&str>) -> Option<&'static str> {
    match stop(reason) {
        Stop::Limit => None,
        Stop::TotalsUnseen => Some(
            "Not turned into text: what your other computers have spent can\u{2019}t be checked \
             right now.",
        ),
        Stop::Unknown => Some("Not turned into text: a spending limit holds it back for now."),
    }
}

/// Dictation Voice and Media ended at a limit; what was heard stays.
pub const DICTATION: &str = "Dictation stopped: a spending limit was reached.";

/// What dictation that Voice and Media ended says, from its ending's failure
/// code and the Spending Tracker's reason in it: none for any failure but a
/// spending limit. An ending without a reason comes from a Voice and Media
/// that leaves it out, so it doesn't say that the limit was reached.
pub fn dictation_ended(code: &str, reason: Option<&str>) -> Option<&'static str> {
    (code == "spend_limit_reached").then(|| match reason.map(|reason| stop(Some(reason))) {
        Some(Stop::Limit) => DICTATION,
        Some(Stop::TotalsUnseen) => {
            "Dictation stopped: what your other computers have spent can\u{2019}t be checked right now."
        }
        Some(Stop::Unknown) | None => "Dictation stopped: a spending limit holds it back for now.",
    })
}

/// What any limit this app can't name says.
const UNNAMED: &str = "Paused: a spending limit was reached.";

fn period(limit: &SpendLimit) -> Option<(&'static str, &'static str)> {
    match limit.period.as_str() {
        "day" => Some(("daily", "today")),
        "month" => Some(("monthly", "this month")),
        _ => None,
    }
}

/// Whether the limit still has money left, in whole cents. The most that the
/// next step can cost is held back before it starts, so work also pauses when
/// that doesn't fit into what is left.
fn has_room(limit: &SpendLimit) -> bool {
    money::cents(limit.spent_nanos) < money::cents(limit.limit_nanos)
}

/// Who reached which limit, or whose next step doesn't fit into what is left.
fn reached(limit: &SpendLimit) -> String {
    let Some((adjective, _)) = period(limit) else {
        return UNNAMED.into();
    };
    let limits = format!(
        "{} {adjective} spending limit",
        money::of_nanos(limit.limit_nanos)
    );
    if has_room(limit) {
        let (step, whose) = match limit.scope.as_str() {
            "alfonso" => ("the Fonso\u{2019}s next step", format!("its {limits}")),
            "project" => ("the next step", format!("the project\u{2019}s {limits}")),
            "sign_in" => (
                "the next step",
                format!("the {limits} of the Fonso\u{2019}s sign-in"),
            ),
            "overall" => ("the next step", format!("your {limits}")),
            _ => return UNNAMED.into(),
        };
        return format!("Paused: {step} could cost more than {whose} has left.");
    }
    match limit.scope.as_str() {
        "alfonso" => format!("Paused: the Fonso reached its {limits}."),
        "project" => format!("Paused: the project reached its {limits}."),
        "sign_in" => format!("Paused: the Fonso\u{2019}s sign-in reached its {limits}."),
        "overall" => format!("Paused: your {limits} is reached."),
        _ => UNNAMED.into(),
    }
}

/// What was spent, only when it differs from the limit in whole cents. The
/// amount also holds what is held back for running work.
fn spent(limit: &SpendLimit) -> Option<String> {
    let (_, when) = period(limit)?;
    matches!(
        limit.scope.as_str(),
        "alfonso" | "project" | "sign_in" | "overall"
    )
    .then_some(())?;
    let amount = money::of_nanos(limit.spent_nanos);
    if has_room(limit) {
        return Some(format!("{amount} is spent or held back {when}."));
    }
    (money::cents(limit.spent_nanos) != money::cents(limit.limit_nanos))
        .then(|| format!("{amount} spent {when}."))
}

/// When the limit resets, as the usage-limit line says it: "in 2 h 14 min,
/// at 00:00", "in 3 days, on Fri at 00:00".
fn resets_in(resets_at: i64, now: i64, zone: Zone) -> Option<Result<String, String>> {
    let at = zone.at(resets_at)?;
    let left = resets_at.saturating_sub(now);
    let clock = || crate::clock::clock(resets_at, zone);
    let day = || at.format("%a");
    Some(match left {
        ..=0 if zone.at(now)?.date_naive() == at.date_naive() => Err(format!("at {}", clock())),
        ..=0 => Err(format!("on {} at {}", day(), clock())),
        1..MINUTE => Ok("in under a minute".into()),
        MINUTE..HOUR => Ok(format!("in {} min", left / MINUTE)),
        HOUR..DAY => {
            let hours = left / HOUR;
            let minutes = left % HOUR / MINUTE;
            if minutes == 0 {
                Ok(format!("in {hours} h, at {}", clock()))
            } else {
                Ok(format!("in {hours} h {minutes} min, at {}", clock()))
            }
        }
        _ => {
            let days = left / DAY;
            let unit = if days == 1 { "day" } else { "days" };
            Ok(format!("in {days} {unit}, on {} at {}", day(), clock()))
        }
    })
}

/// When the work goes on: when the limit resets, or when the person approves
/// the card that is open for it. With money left it also goes on by itself,
/// since the runner asks again every minute: once other work gives back what is
/// held for it, or the person raises the limit.
fn goes_on(limit: &SpendLimit, card: bool, now: i64, zone: Zone) -> Option<String> {
    let span = match resets_in(limit.resets_at_ms, now, zone)? {
        Ok(span) => span,
        Err(at) => return Some(format!("The limit reset {at}.")),
    };
    let when = match has_room(limit) {
        true => format!(
            "by itself when there is room: after other work has finished, after you raise the \
             limit, or when it resets {span}"
        ),
        false => format!("when the limit resets {span}"),
    };
    Some(match card {
        true => format!("It goes on when you approve the card, or {when}."),
        false => format!("It goes on {when}."),
    })
}

/// The sentences for work paused at `limit`: who reached which limit or whose
/// next step doesn't fit, what was spent when it differs, and when it goes on. `card` says an approval
/// card for it is open.
pub fn paused(limit: &SpendLimit, card: bool, now: i64, zone: Zone) -> String {
    let goes_on_by_itself = match stop(limit.reason.as_deref()) {
        Stop::Limit => None,
        Stop::TotalsUnseen => Some(TOTALS_UNSEEN),
        Stop::Unknown => Some(HELD),
    };
    if let Some(words) = goes_on_by_itself {
        let or_card = if card {
            ", or when you approve the card"
        } else {
            ""
        };
        return format!("{words}{or_card}.");
    }
    let mut words = reached(limit);
    for sentence in [spent(limit), goes_on(limit, card, now, zone)]
        .into_iter()
        .flatten()
    {
        words.push(' ');
        words.push_str(&sentence);
    }
    words
}

/// When the words of [`paused`] next change: at the next whole minute of
/// the countdown, or at the reset itself in its last minute.
pub fn next_change(limit: &SpendLimit, now: i64, zone: Zone) -> Option<i64> {
    // The words for any other reason name no time.
    if stop(limit.reason.as_deref()) != Stop::Limit {
        return None;
    }
    zone.at(limit.resets_at_ms)?;
    let left = limit.resets_at_ms.saturating_sub(now);
    match left {
        ..=0 => None,
        1..MINUTE => Some(limit.resets_at_ms),
        // Whole minutes round down, so the shown span drops just after the
        // remaining time crosses a whole minute.
        _ => Some(now.saturating_add(left % MINUTE + 1)),
    }
}
