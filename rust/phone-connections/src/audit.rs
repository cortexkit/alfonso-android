//! Reading `audit.list`: what was done in the person's name.

use std::{collections::HashSet, sync::Arc};

use phone_merge::Millis;
use serde_json::value::RawValue;

use crate::{
    json::{Member, Members, Unexpected},
    limits,
    overview::millis,
    policies::{Holder, holder, target_kind},
    rows::{Ending, Reached, RefusedBecause, TargetKind, UseId, Verdict},
    words::TheirWords,
};

/// One page of the history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Uses {
    /// The newest first, each once.
    pub uses: Vec<Use>,
    /// From where the next page goes on. `None` if this was the last one.
    pub next: Option<u64>,
    /// Some rows can't be read.
    pub some_unreadable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Use {
    pub id: UseId,
    pub at: Millis,
    pub action: TheirWords,
    pub holder: Holder,
    pub targets: Vec<Reach>,
    pub rule: Option<Arc<str>>,
    pub verdict: Verdict,
    pub code: Option<Arc<str>>,
    pub reason: Option<TheirWords>,
    pub ending: Ending,
}

/// One target of a use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reach {
    pub kind: Option<TargetKind>,
    pub value: Option<TheirWords>,
    pub rule: Option<Arc<str>>,
}

impl Use {
    pub(crate) fn because(&self) -> Option<RefusedBecause> {
        (self.verdict == Verdict::Refused).then_some(match self.code.as_deref() {
            Some("target_denied") => RefusedBecause::Rule,
            Some("policy_blocked") => RefusedBecause::Setting,
            Some("consent_denied") => RefusedBecause::Person,
            Some("consent_expired") => RefusedBecause::ConsentExpired,
            Some("consent_withdrawn") => RefusedBecause::ConsentWithdrawn,
            _ => RefusedBecause::Other,
        })
    }

    pub(crate) fn reached(&self) -> Reached {
        let count = self.targets.len();
        let all = |kind| (self.targets.iter()).all(|target| target.kind == Some(kind));
        match &self.targets[..] {
            [] => Reached::Nothing,
            [one] => Reached::One {
                name: one.value.clone(),
            },
            _ if all(TargetKind::Address) => Reached::Addresses { count },
            _ if all(TargetKind::Site) => Reached::Sites { count },
            _ => Reached::Several { count },
        }
    }
}

/// Reads an answer to `audit.list`. The computer sends sentences beside its codes, and only the codes are read: a
/// sentence can say more than the page shows.
pub(crate) fn read(body: &[u8]) -> Result<Uses, Unexpected> {
    let members = Members::of_answer(body)?;
    let rows = members.rows("entries")?;
    let next = match members.get("next_cursor") {
        Member::Null => None,
        // Without it nobody could say whether there's more.
        _ => Some(
            (members.number("next_cursor"))
                .ok_or_else(|| Unexpected::new("`next_cursor` is missing or not a number"))?,
        ),
    };
    let count = rows.len();
    let mut uses: Vec<Use> = rows.into_iter().filter_map(one_use).collect();
    let mut seen = HashSet::new();
    uses.retain(|one| seen.insert(one.id));
    let some_unreadable = uses.len() != count;
    uses.sort_by_key(|one| std::cmp::Reverse(one.id));
    Ok(Uses {
        uses,
        next,
        some_unreadable,
    })
}

fn one_use(raw: &RawValue) -> Option<Use> {
    let row = Members::of(raw)?;
    let verdict = match row.text("verdict_code").as_deref() {
        Some("allowed") => Verdict::Allowed,
        Some("held") => Verdict::Waits,
        Some("refused") => Verdict::Refused,
        _ => Verdict::Unknown,
    };
    let code = row.id("reason_code");
    let reason = (verdict == Verdict::Refused
        && matches!(
            code.as_deref(),
            Some("consent_expired" | "consent_withdrawn")
        ))
    .then(|| TheirWords::of(&row.text("reason")?, limits::NAME))
    .flatten();
    Some(Use {
        id: UseId(row.number("journal_id")?),
        at: millis(&row, "ts")?,
        action: TheirWords::of(&row.text("title")?, limits::NAME)?,
        holder: match holder(&row) {
            // "Any Fonso" can hold a rule, and never does something.
            Holder::AnyFonso => Holder::Unknown,
            // Only the page of a rule needs to know which computer it is.
            Holder::OtherComputer(_) => Holder::OtherComputer(None),
            other => other,
        },
        targets: row.list("targets")?.into_iter().map(reach).collect(),
        rule: row.id("rule_id"),
        verdict,
        code,
        reason,
        ending: match row.get("outcome_code") {
            Member::Absent | Member::Null => Ending::NotRecorded,
            _ => match row.text("outcome_code").as_deref() {
                // Something that wasn't let through can't have been done.
                Some("completed") if verdict == Verdict::Allowed => Ending::Completed,
                Some("failed") => Ending::Failed,
                Some("not_sent") => Ending::NotSent,
                _ => Ending::Unknown,
            },
        },
    })
}

fn reach(raw: &RawValue) -> Reach {
    let row = Members::of(raw);
    let of = |name: &str| row.as_ref().and_then(|row| row.text(name));
    let kind = of("kind").and_then(|kind| target_kind(&kind));
    Reach {
        kind,
        // What a value of an unknown kind is, nobody could say.
        value: kind
            .and(of("value"))
            .and_then(|value| TheirWords::of(&value, limits::NAME)),
        rule: row.as_ref().and_then(|row| row.id("rule_id")),
    }
}
