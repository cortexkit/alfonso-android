//! The draft of a rule: what is chosen, what can be chosen, and the rule that it makes.

use std::{collections::HashSet, sync::Arc};

use crate::{
    limits,
    policies::{EVERY, Policies, Policy, Target},
    rows::{Missing, RuleEffect, TargetKind},
};

/// A change of the draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    /// Whether it allows.
    Effect(RuleEffect),
    /// It's for every Fonso.
    AnyFonso,
    /// It's for this one.
    Fonso {
        /// Its id.
        id: Arc<str>,
    },
    /// What it's about, by the id of an [`ActionChoice`](crate::ActionChoice).
    Action {
        /// Its id.
        id: Arc<str>,
    },
    /// Whether it's about an address or a site.
    Kind(TargetKind),
    /// What stands in the field.
    Text(String),
    /// Whether it's for the whole domain.
    WholeDomain(bool),
}

/// For whom a rule can be made.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum For {
    AnyFonso,
    Fonso(Arc<str>),
}

/// A rule as it goes to the computer.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct NewRule {
    pub action: Arc<str>,
    pub who: For,
    pub effect: RuleEffect,
    /// `None` for each use of the action.
    pub target: Option<Target>,
}

#[derive(Debug)]
pub(crate) struct Draft {
    /// Which draft it is, for the end of a change.
    pub id: u64,
    pub effect: RuleEffect,
    pub who: Option<For>,
    pub action: Option<Arc<str>>,
    pub kind: Option<TargetKind>,
    pub text: String,
    pub whole_domain: bool,
    /// What was chosen isn't there any more, or means another thing now. The person has to choose again.
    must_choose_action: bool,
    must_choose_kind: bool,
    pub clear_first: Option<TargetKind>,
    /// For these pairs of an action and an effect, the computer has said that a rule has to name the sending account. No address
    /// that the person types can heal that.
    needs_account: HashSet<(Arc<str>, RuleEffect)>,
}

/// Whether a rule can be made for this action. One that sends mail needs a rule with the sending account, and those stand on the page
/// of the permissions. One whose targets this version doesn't know would make a rule that reaches further than it says.
pub(crate) fn is_for_a_rule(policy: &Policy) -> bool {
    policy.is_available
        && !policy.sends_mail
        && (*policy.action == *EVERY || !policy.has_targets || !policy.kinds.is_empty())
}

impl Draft {
    pub(crate) fn new(id: u64, policies: &Policies) -> Self {
        let actions =
            || (policies.all()).filter(|policy| is_for_a_rule(policy) && *policy.action != *EVERY);
        // Most rules are about somebody, so an action with an address comes first. "Every action" is never chosen by itself.
        let first = actions()
            .find(|policy| !policy.kinds.is_empty())
            .or_else(|| actions().next());
        Self {
            id,
            effect: RuleEffect::Allow,
            who: None,
            action: first.map(|policy| policy.action.clone()),
            kind: first.and_then(|policy| policy.kinds.first().copied()),
            text: String::new(),
            whole_domain: false,
            must_choose_action: false,
            must_choose_kind: false,
            clear_first: None,
            needs_account: HashSet::new(),
        }
    }

    /// What the field holds, without the blanks around it.
    pub(crate) fn typed(&self) -> &str {
        self.text.trim()
    }

    pub(crate) fn can_be_whole_domain(&self) -> bool {
        let is_clear = !self.must_choose_action && !self.must_choose_kind;
        self.kind.is_some() && is_clear && !self.typed().is_empty()
    }

    /// Whether a rule for this action would have to name the sending account.
    pub(crate) fn needs_account(&self) -> bool {
        let action = self.action.clone().filter(|_| !self.must_choose_action);
        action.is_some_and(|action| self.needs_account.contains(&(action, self.effect)))
    }

    pub(crate) fn was_refused_for_the_account(&mut self, rule: &NewRule) {
        self.needs_account
            .insert((rule.action.clone(), rule.effect));
    }

    pub(crate) fn edit(
        &mut self,
        edit: Edit,
        policies: &Policies,
        lives_here: impl Fn(&str) -> bool,
    ) {
        self.clear_first = None;
        match edit {
            Edit::Effect(effect) => self.effect = effect,
            Edit::AnyFonso => self.who = Some(For::AnyFonso),
            Edit::Fonso { id } if lives_here(&id) => self.who = Some(For::Fonso(id)),
            Edit::Fonso { .. } => {}
            Edit::Action { id: action } => self.choose_action(&action, policies),
            Edit::Kind(kind) => self.choose_kind(kind, policies),
            Edit::Text(text) => {
                self.text = text.chars().take(limits::TYPED).collect();
                self.whole_domain &= self.can_be_whole_domain();
            }
            Edit::WholeDomain(whole) => self.whole_domain = whole && self.can_be_whole_domain(),
        }
    }

    fn choose_action(&mut self, action: &str, policies: &Policies) {
        let Some(policy) = policies.of(action).filter(|policy| is_for_a_rule(policy)) else {
            return;
        };
        if self.action.as_deref() == Some(action) && !self.must_choose_action {
            return;
        }
        if !self.text.is_empty() {
            self.clear_first = Some(self.kind.unwrap_or(TargetKind::Address));
            return;
        }
        self.action = Some(policy.action.clone());
        self.kind = policy.kinds.first().copied();
        self.whole_domain = false;
        self.must_choose_action = false;
        self.must_choose_kind = false;
    }

    fn choose_kind(&mut self, kind: TargetKind, policies: &Policies) {
        let action = self.action.clone().filter(|_| !self.must_choose_action);
        let policy = action.and_then(|action| policies.of(&action));
        if policy.is_none_or(|policy| !policy.kinds.contains(&kind)) {
            return;
        }
        if self.kind == Some(kind) && !self.must_choose_kind {
            return;
        }
        if !self.text.is_empty() {
            self.clear_first = Some(self.kind.unwrap_or(kind));
            return;
        }
        self.kind = Some(kind);
        self.whole_domain = false;
        self.must_choose_kind = false;
    }

    /// The settings are other ones now, or a Fonso has left the computer. What the person has typed stays, and never silently
    /// becomes a part of another rule.
    pub(crate) fn look_again(
        &mut self,
        policies: Option<&Policies>,
        lives_here: impl Fn(&str) -> bool,
    ) {
        if let Some(For::Fonso(id)) = &self.who
            && !lives_here(id)
        {
            self.who = None;
        }
        let (Some(policies), Some(action)) = (policies, &self.action) else {
            return;
        };
        match policies.of(action).filter(|policy| is_for_a_rule(policy)) {
            None => self.must_choose_action = true,
            Some(policy) => {
                let is_still_there = self.kind.is_none_or(|kind| policy.kinds.contains(&kind));
                if !is_still_there && policy.kinds.is_empty() {
                    self.must_choose_action = true;
                } else if !is_still_there || self.kind.is_none() && !policy.kinds.is_empty() {
                    self.must_choose_kind = true;
                }
            }
        }
        self.whole_domain &= self.can_be_whole_domain();
    }

    /// The chosen action, if it can still be meant.
    pub(crate) fn policy<'a>(&self, policies: &'a Policies) -> Option<&'a Policy> {
        let action = self
            .action
            .as_deref()
            .filter(|_| !self.must_choose_action)?;
        policies.of(action).filter(|policy| is_for_a_rule(policy))
    }

    pub(crate) fn missing(&self, policies: &Policies) -> Option<Missing> {
        if self.who.is_none() {
            Some(Missing::Who)
        } else if self.policy(policies).is_none() {
            Some(Missing::Action)
        } else if self.must_choose_kind {
            Some(Missing::TargetKind)
        } else {
            None
        }
    }

    /// The rule that it makes. An empty field means each use of the action, as the sentence below it says.
    pub(crate) fn rule(&self, policies: &Policies) -> Option<NewRule> {
        if self.missing(policies).is_some() {
            return None;
        }
        let policy = self.policy(policies)?;
        let target = match (self.kind, self.typed()) {
            (_, "") => None,
            (Some(kind), typed) => Some(Target {
                kind,
                whole_domain: self.whole_domain,
                value: typed.into(),
            }),
            // Something typed that the rule wouldn't say.
            (None, _) => return None,
        };
        Some(NewRule {
            action: policy.action.clone(),
            who: self.who.clone()?,
            effect: self.effect,
            target,
        })
    }
}
