//! The ten changes: what each one sends, what its answer says, and what a list has to show when it has happened.

use std::sync::Arc;

use phone_merge::Millis;
use serde_json::{Map, Value, json};

use crate::{
    held::{Basis, Held, Kind, State, Version},
    json::{Member, Members, Unexpected},
    rows::{Cost, NotDone},
    words::{is_code, is_member},
};

/// Which of the ten changes it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ChangeKind {
    /// Sign out.
    SignOut,
    /// Delete the sign-in or key.
    Delete,
    /// Turn a signed-out one back on.
    TurnBackOn,
    /// Set a plan, or let the vault find it.
    SetPlan,
    /// Set how it's paid.
    SetCost,
    /// Say that a problem of the provider is over.
    ClearCondition,
    /// Take a permission back.
    RemoveAccess,
    /// Keep one of several versions.
    KeepVersion,
    /// Keep a key on this computer only. The others delete their copies.
    KeepOnlyHere,
    /// Share a key with all computers again that was kept on this one only.
    ShareAgain,
}

const MINUTE: Millis = 60_000;

impl ChangeKind {
    /// All of them.
    pub const ALL: [Self; 10] = [
        Self::SignOut,
        Self::Delete,
        Self::TurnBackOn,
        Self::SetPlan,
        Self::SetCost,
        Self::ClearCondition,
        Self::RemoveAccess,
        Self::KeepVersion,
        Self::KeepOnlyHere,
        Self::ShareAgain,
    ];

    /// The operation of the vault. The last two are one operation in both directions.
    pub fn operation(self) -> &'static str {
        match self {
            Self::SignOut => "manage.logout",
            Self::Delete => "manage.remove",
            Self::TurnBackOn => "manage.reactivate",
            Self::SetPlan => "manage.set_plan",
            Self::SetCost => "manage.set_charge_basis",
            Self::ClearCondition => "manage.clear_condition",
            Self::RemoveAccess => "manage.revoke_grant",
            Self::KeepVersion => "manage.sync_resolve",
            Self::KeepOnlyHere | Self::ShareAgain => "manage.set_this_computer_only",
        }
    }

    /// Whether the computer can ask on this phone who is there before it answers. For [`SetCost`](Self::SetCost) it depends
    /// on how careful the person wants the computer to be, which is a setting there.
    pub fn can_ask(self) -> bool {
        self != Self::SetPlan
    }

    /// How long one send may take until its answer. A computer that asks who is there gives the person nearly five minutes.
    pub fn waits(self) -> Millis {
        if self.can_ask() {
            5 * MINUTE
        } else {
            MINUTE / 2
        }
    }
}

/// A change with everything that it needs beside the row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    SignOut,
    Delete,
    TurnBackOn,
    /// `None` lets the vault find it.
    SetPlan(Option<Arc<str>>),
    SetCost(Cost),
    ClearCondition,
    RemoveAccess(Arc<str>),
    KeepVersion(Arc<str>),
    /// `true` keeps it on its computer only, and `false` shares it again.
    OnlyHere(bool),
}

/// What a list says about a change whose answer was lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Happened,
    DidNotHappen,
    /// The row has become another one, and nobody can say through whom.
    Neither,
    /// The list doesn't show the row, and can't say that it's gone.
    NotKnown,
}

/// The row in a list, as far as it says so.
pub(crate) enum Now<'a> {
    There(&'a Held),
    Gone,
    NotReadable,
}

fn basis(cost: Cost) -> Option<Basis> {
    match cost {
        Cost::Default => None,
        Cost::PayPerUse => Some(Basis::PayPerUse),
        Cost::CoveredByPlan => Some(Basis::CoveredByPlan),
    }
}

fn basis_word(cost: Cost) -> Value {
    match cost {
        Cost::Default => Value::Null,
        Cost::PayPerUse => "metered_api".into(),
        Cost::CoveredByPlan => "subscription_included".into(),
    }
}

/// The versions in the order of their ids. The vault refuses any other one with `invalid_params`, although its own list can have them
/// by their age.
fn named(versions: &[Version]) -> Value {
    let mut versions: Vec<&Version> = versions.iter().collect();
    versions.sort_by(|one, other| one.item.cmp(&other.item));
    let one = |one: &Version| json!({"item_id": &*one.item, "version": one.version});
    versions.into_iter().map(one).collect()
}

impl Change {
    pub(crate) fn kind(&self) -> ChangeKind {
        match self {
            Self::SignOut => ChangeKind::SignOut,
            Self::Delete => ChangeKind::Delete,
            Self::TurnBackOn => ChangeKind::TurnBackOn,
            Self::SetPlan(_) => ChangeKind::SetPlan,
            Self::SetCost(_) => ChangeKind::SetCost,
            Self::ClearCondition => ChangeKind::ClearCondition,
            Self::RemoveAccess(_) => ChangeKind::RemoveAccess,
            Self::KeepVersion(_) => ChangeKind::KeepVersion,
            Self::OnlyHere(true) => ChangeKind::KeepOnlyHere,
            Self::OnlyHere(false) => ChangeKind::ShareAgain,
        }
    }

    /// Whether the call names versions that the person has seen.
    pub(crate) fn names_versions(&self, row: &Held) -> bool {
        match self {
            Self::Delete | Self::SetPlan(_) | Self::SetCost(_) | Self::OnlyHere(true) => {
                row.sync.is_some()
            }
            Self::KeepVersion(_) => true,
            Self::SignOut
            | Self::TurnBackOn
            | Self::ClearCondition
            | Self::RemoveAccess(_)
            | Self::OnlyHere(false) => false,
        }
    }

    /// The parameters, made of the row that was on the screen. The vault takes exactly these members and refuses any other.
    pub(crate) fn params(&self, row: &Held) -> String {
        let mut params = Map::new();
        let mut put = |name: &str, value: Value| params.insert(name.into(), value);
        let id: Value = (*row.id).into();
        // Half of the calls name the row in another way than the other half.
        match self {
            Self::SignOut | Self::TurnBackOn | Self::Delete => _ = put("id", id),
            Self::SetPlan(_) | Self::SetCost(_) | Self::ClearCondition | Self::OnlyHere(_) => {
                put("credential_id", id);
            }
            Self::RemoveAccess(grant) => {
                put("grant_id", (**grant).into());
            }
            Self::KeepVersion(keep) => {
                put("id", format!("credential:{}", row.id).into());
                put("keep", (**keep).into());
                put("candidates", named(row.choices()));
            }
        }
        if !matches!(self, Self::RemoveAccess(_) | Self::KeepVersion(_)) {
            put("incarnation", (*row.incarnation).into());
        }
        match self {
            // The member has to be there, also when a plan is taken away.
            Self::SetPlan(tier) => _ = put("plan_tier", tier.as_deref().into()),
            Self::SetCost(cost) => _ = put("charge_basis", basis_word(*cost)),
            Self::OnlyHere(only) => _ = put("this_computer_only", (*only).into()),
            _ => {}
        }
        // These count on every computer that shares the key. So they name the versions that the person has seen, and only
        // if the row has some: the vault refuses both one that is missing and one that is too much.
        if !matches!(self, Self::KeepVersion(_))
            && self.names_versions(row)
            && let Some(versions) = &row.sync
        {
            put("items", named(versions));
        }
        Value::Object(params).to_string()
    }

    /// Whether the row, as it was on the screen, offers this at all.
    pub(crate) fn fits(&self, row: &Held) -> bool {
        if row.copy.is_some() || row.moving.is_some() {
            return false;
        }
        match self {
            Self::SignOut => row.state != State::SignedOut,
            Self::TurnBackOn => row.state == State::SignedOut,
            Self::ClearCondition => row.open_condition().is_some(),
            Self::RemoveAccess(grant) => {
                is_removable(grant) && row.permissions.iter().any(|one| one.id == *grant)
            }
            Self::KeepVersion(keep) => row.choices().iter().any(|one| one.item == *keep),
            // The computers never share a sign-in that was made in the browser.
            Self::OnlyHere(_) if row.kind == Kind::Account => false,
            Self::OnlyHere(false) => row.this_computer_only,
            // The others delete their copies, so this one has to be good. And of two different keys, the person chooses one
            // first.
            Self::OnlyHere(true) => {
                !row.this_computer_only && row.conflict.is_none() && row.state != State::Damaged
            }
            Self::Delete | Self::SetPlan(_) | Self::SetCost(_) => true,
        }
    }

    /// What a list says that was asked for after the end of this change. `old` is the row that was on the screen.
    pub(crate) fn verdict(&self, old: &Held, now: &Now<'_>) -> Verdict {
        let did = |it_did| {
            if it_did {
                Verdict::Happened
            } else {
                Verdict::DidNotHappen
            }
        };
        let row = match now {
            Now::NotReadable => return Verdict::NotKnown,
            Now::Gone => {
                let is_over = matches!(self, Self::Delete | Self::RemoveAccess(_));
                return if is_over {
                    Verdict::Happened
                } else {
                    Verdict::Neither
                };
            }
            Now::There(row) => row,
        };
        if let Self::RemoveAccess(grant) = self {
            // The permission can have gone to the part of the list that can't be shown.
            return if row.permissions.iter().any(|one| one.id == *grant) {
                Verdict::DidNotHappen
            } else if row.unnamed_permissions > 0 {
                Verdict::NotKnown
            } else {
                Verdict::Happened
            };
        }
        if row.incarnation != old.incarnation || row.copy.is_some() {
            // The old one is gone, and this is another one under its name.
            return if *self == Self::Delete {
                Verdict::Happened
            } else {
                Verdict::Neither
            };
        }
        match self {
            Self::Delete => Verdict::DidNotHappen,
            Self::SignOut => did(row.state == State::SignedOut),
            Self::TurnBackOn => did(row.state != State::SignedOut),
            Self::SetPlan(Some(tier)) => {
                did((row.plan.as_ref()).is_some_and(|plan| plan.by_person && plan.tier == *tier))
            }
            Self::SetPlan(None) => did(row.plan.as_ref().is_none_or(|plan| !plan.by_person)),
            Self::SetCost(cost) => did(match basis(*cost) {
                None => !row.cost_is_chosen,
                basis => row.cost_is_chosen && row.cost == basis,
            }),
            Self::ClearCondition => match &row.condition {
                None => Verdict::Happened,
                now if *now == old.condition => Verdict::DidNotHappen,
                Some(_) => Verdict::Neither,
            },
            Self::KeepVersion(keep) => match &row.conflict {
                // The vault writes a version that came from another computer as a new one of its own. So `keep` may be nowhere,
                // and only one of those that weren't chosen says that somebody else has decided otherwise.
                None => {
                    let was_not_chosen = |one: &Version| {
                        let is_it = |choice: &Version| choice.item == one.item;
                        one.item != *keep && old.choices().iter().any(is_it)
                    };
                    let left = row.sync.as_deref().unwrap_or_default();
                    if left.is_empty() || left.iter().any(was_not_chosen) {
                        Verdict::Neither
                    } else {
                        Verdict::Happened
                    }
                }
                now if *now == old.conflict => Verdict::DidNotHappen,
                Some(_) => Verdict::Neither,
            },
            Self::OnlyHere(only) => did(row.this_computer_only == *only),
            Self::RemoveAccess(_) => unreachable!("it was answered above"),
        }
    }
}

/// The vault takes only its own permissions back here. Others have another page.
pub(crate) fn is_removable(grant: &str) -> bool {
    grant.starts_with("cg_")
}

/// What a computer has said about a change.
pub(crate) enum Said {
    /// It has done this, and nothing else.
    Done,
    No(NotDone),
}

/// The home that a refusal names is given as an id. Who that is, is known by the caller.
pub(crate) fn read_answer(
    body: &[u8],
    change: &Change,
    row: &Held,
    home: impl Fn(Option<&str>) -> crate::rows::Home,
) -> Result<Said, Unexpected> {
    let members = Members::of_answer(body)?;
    if members.has("error") {
        let error =
            (members.object("error")).ok_or_else(|| Unexpected::new("`error` isn't an object"))?;
        let code =
            (error.text("code")).ok_or_else(|| Unexpected::new("an error without a code"))?;
        if phone_wire::vault_sync_is_off(
            &code,
            error.text("class").as_deref(),
            error.text("reason").as_deref(),
        ) {
            let message = error
                .text("message")
                .as_deref()
                .and_then(phone_wire::vault_sentence);
            return Ok(Said::No(NotDone::SyncDisabled {
                message: message.map(Into::into),
            }));
        }
        let detail = error.object("detail");
        let member = detail.and_then(|detail| detail.id("home_computer"));
        let member = member.as_deref().filter(|member| is_member(member));
        return Ok(Said::No(refusal(&code, change.names_versions(row), || {
            home(member)
        })));
    }
    // "Done" needs the word for exactly this change. Anything else leaves it to the next list.
    let is_done = match change {
        Change::SignOut | Change::TurnBackOn => is_bool(&members, "state_changed"),
        Change::Delete => members.is_true("removed"),
        Change::SetPlan(tier) => is_text_or_null(&members, "plan_tier", tier.as_deref()),
        Change::SetCost(cost) => {
            is_text_or_null(&members, "charge_basis", basis_word(*cost).as_str())
        }
        Change::ClearCondition => is_bool(&members, "cleared"),
        Change::RemoveAccess(_) => members.text("outcome").as_deref() == Some("revoked"),
        Change::KeepVersion(_) => members.text("status").as_deref() == Some("resolved"),
        Change::OnlyHere(true) => members.is_true("this_computer_only"),
        Change::OnlyHere(false) => members.is_false("this_computer_only"),
    };
    if is_done {
        Ok(Said::Done)
    } else {
        let operation = change.kind().operation();
        Err(Unexpected::new(format!("not what {operation} answers")))
    }
}

fn is_bool(members: &Members<'_>, name: &str) -> bool {
    members.is_true(name) || members.is_false(name)
}

fn is_text_or_null(members: &Members<'_>, name: &str, wanted: Option<&str>) -> bool {
    match wanted {
        None => matches!(members.get(name), Member::Null),
        Some(wanted) => members.text(name).as_deref() == Some(wanted),
    }
}

/// What a refusal means. Nothing has happened after any of them.
pub(crate) fn refusal(
    code: &str,
    names_versions: bool,
    home: impl FnOnce() -> crate::rows::Home,
) -> NotDone {
    match code {
        "approval_declined" => NotDone::Declined,
        "approval_unavailable" => NotDone::NotAnswered,
        // "Outdated" means: the computers have begun to share the row since the person has seen it.
        "row_changed" | "statement_outdated" => NotDone::RowChanged,
        // The vault answers this, too, if the versions that were named aren't the newest any more.
        "not_found" if names_versions => NotDone::RowChanged,
        "not_found" => NotDone::Gone,
        "manage_home_elsewhere" => NotDone::HomeElsewhere(home()),
        // The words of the desktop's calls for the same.
        "condition_home_owned" | "remote_record_home_watch" | "credential_id_is_remote" => {
            NotDone::HomeElsewhere(home())
        }
        "sync_conflict_unresolved" => NotDone::ChooseVersionFirst,
        "sync_not_ready" => NotDone::SyncNotReady,
        "sync_update_needed" => NotDone::ComputerTooOld,
        "this_computer_only_not_applicable" => NotDone::NeverShared,
        "pairing_unavailable" => NotDone::PairingNotRead,
        "phone_not_registered" => NotDone::PhoneNotListed,
        "phone_not_attested" => NotDone::PhoneNotAccepted,
        "phone_access_off" => NotDone::PhoneAccessOff,
        "invalid_params" => NotDone::NotAccepted,
        "store_error" => NotDone::StoreFailed,
        "needs_reauth" => NotDone::SignInFirst,
        other => NotDone::Refused {
            code: is_code(other).then(|| other.into()),
        },
    }
}
