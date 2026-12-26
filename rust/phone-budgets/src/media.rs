//! What the rules for generated media mean, and which of them decides for one Fonso.
//!
//! The computer resolves the rules, and nothing of that is worked out here. What doesn't fit together is called unreadable. It
//! never becomes an allowance or "asks every time".

use crate::{
    names::Names,
    rows::{Allowance, Covers, Decides, Kind, Media, MediaRule, Per, Who},
    wire::{Breakdown, Checked, Rule, Rules},
};

/// The five kinds with their words, in the order in which the check lists them.
const KINDS: [(Media, &str); 5] = [
    (Media::Images, "image"),
    (Media::Video, "video"),
    (Media::Speech, "speech"),
    (Media::Transcription, "transcription"),
    (Media::Music, "music"),
];

/// Whether all computers count together under these rules. `None` if they don't agree, or if not all of them can be read.
///
/// One computer in the list is enough: the others may have spent nothing in this period.
pub(crate) fn across_computers(rules: &Rules) -> Option<bool> {
    if rules.is_unreadable || rules.unreadable > 0 {
        return None;
    }
    let mut all = None;
    for rule in rules.rules.iter().filter(|rule| rule.mode == "limit") {
        let together = match rule.breakdown {
            Breakdown::Unreadable => return None,
            Breakdown::Some => true,
            Breakdown::None => false,
        };
        if *all.get_or_insert(together) != together {
            return None;
        }
    }
    all
}

/// A rule for the screen. `belongs` says whether its balance is for the same period as the limit.
pub(crate) fn rule(rule: &Rule, names: &Names, belongs: bool) -> MediaRule {
    MediaRule {
        who: match &*rule.scope {
            "sign_in" => Who::Some,
            scope => names.who(scope, rule.id.as_deref()).unwrap_or(Who::Some),
        },
        covers: match &*rule.covers {
            "media" => Covers::Everything,
            word => {
                let known = KINDS.iter().find(|(_, one)| *one == word);
                known.map_or(Covers::Other, |(media, _)| Covers::Only(*media))
            }
        },
        allowance: allowance(rule, belongs),
    }
}

fn allowance(rule: &Rule, belongs: bool) -> Allowance {
    let per = match rule.period.as_deref() {
        Some("day") => Some(Per::Day),
        Some("month") => Some(Per::Month),
        Some("once") => Some(Per::Once),
        _ => None,
    };
    match (&*rule.mode, rule.limit, per) {
        ("ask", ..) => Allowance::AsksEveryTime,
        ("limit", Some(limit), Some(per)) => {
            // The check says what is left. The status only says what is spent.
            let left = (rule.remaining).or_else(|| Some(limit.saturating_sub(rule.spent?)));
            Allowance::Limit {
                limit: limit.into(),
                per,
                left: left.filter(|_| belongs).map(Into::into),
            }
        }
        _ => Allowance::Unreadable,
    }
}

/// Whether the check and the status speak of the same period of a rule. The check is read later than the status, and a day may
/// have ended in between or the rule been changed. The balance of one period beside the limit of another says something wrong.
fn is_same_period(rule: &Rule, rules: &Rules) -> bool {
    let known =
        (rules.rules.iter()).find(|one| one.rule_id.is_some() && one.rule_id == rule.rule_id);
    let agree = |one: Option<i64>, other: Option<i64>| match (one, other) {
        (Some(one), Some(other)) => one == other,
        _ => true,
    };
    known.is_none_or(|known| {
        known.mode == rule.mode
            && known.period == rule.period
            && agree(known.ends_at, rule.ends_at)
            && agree(known.since, rule.since)
    })
}

/// Whom the check is about.
pub(crate) struct Subject<'a> {
    pub fonso: &'a str,
    pub project: Option<&'a str>,
}

impl Subject<'_> {
    /// Whether a rule can apply to this one at all. A computer names a workspace only through a project.
    fn is_meant_by(&self, rule: &Rule, workspace: Option<&str>) -> bool {
        let id = rule.id.as_deref();
        match &*rule.scope {
            "overall" => true,
            "alfonso" => id == Some(self.fonso),
            "project" => self.project.is_some() && id == self.project,
            "workspace" => self.project.is_some() && workspace.is_some() && id == workspace,
            _ => false,
        }
    }
}

/// What the check says about each kind, and whether a balance was left out because its period isn't that of the status.
pub(crate) fn kinds(
    checked: &Checked,
    rules: Option<&Rules>,
    subject: &Subject<'_>,
    names: &Names,
) -> (Vec<Kind>, bool) {
    let none = Rules::default();
    let rules = rules.unwrap_or(&none);
    let mut has_other_period = false;
    let kinds = (KINDS.iter())
        .map(|(media, word)| {
            let kind = |decides| Kind {
                media: *media,
                decides,
                also: Vec::new(),
                unreadable: 0,
            };
            let Some(Some(decision)) = checked.kinds.get(*word) else {
                return kind(Decides::Unreadable);
            };
            let is_meant = |rule: &&Rule| {
                (rule.covers == *word || rule.covers == "media")
                    && subject.is_meant_by(rule, checked.workspace.as_deref())
            };
            let mut show = |one: &Rule| {
                let belongs = is_same_period(one, rules);
                has_other_period |= !belongs;
                rule(one, names, belongs)
            };
            // A limit of somebody else is never shown, not even as one that applies as well.
            let limits: Vec<&Rule> = (decision.limits.iter())
                .filter(|rule| rule.mode == "limit")
                .filter(is_meant)
                .collect();
            let sent = decision.limits.len() + decision.unreadable as usize;
            let decides = match (&*decision.mode, decision.is_default, &decision.rule_id) {
                ("ask", true, None) if sent == 0 => Decides::Nothing,
                ("limit", false, Some(id)) => {
                    let its = limits.iter().find(|rule| rule.rule_id.as_ref() == Some(id));
                    let its = its.map(|its| show(its));
                    match its.filter(|its| its.allowance != Allowance::Unreadable) {
                        Some(its) => Decides::Rule(its),
                        None => return kind(Decides::Unreadable),
                    }
                }
                ("ask", false, Some(id)) => {
                    // The check has only limits. What a rule that asks is about stands in the status, and only the same rule
                    // may give it its name: it can have been changed since.
                    let its = rules.rules.iter().find(|rule| {
                        rule.rule_id.as_ref() == Some(id) && rule.mode == "ask" && is_meant(rule)
                    });
                    its.map_or(Decides::SomeRuleThatAsks, |its| Decides::Rule(show(its)))
                }
                _ => Decides::Unreadable,
            };
            let decider = decision.rule_id.as_ref();
            let also = (limits.iter())
                .filter(|rule| decider.is_none() || rule.rule_id.as_ref() != decider)
                .map(|rule| show(rule))
                .collect();
            Kind {
                also,
                unreadable: u32::try_from(sent - limits.len()).unwrap_or(u32::MAX),
                ..kind(decides)
            }
        })
        .collect();
    (kinds, has_other_period)
}
