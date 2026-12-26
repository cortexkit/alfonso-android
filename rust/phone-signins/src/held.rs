//! One sign-in or key as one computer sent it, read once.
//!
//! What a row needs so that nobody is misled has to be there, or the row can't be read: who it is, how it stands, and which
//! versions a change has to name. Everything else may be missing. A word that isn't known never costs the row.

use std::sync::Arc;

use phone_merge::Millis;
use serde_json::value::RawValue;

use crate::{
    json::{Member, Members},
    limits,
    words::{is_member, is_page, readable},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Held {
    pub id: Arc<str>,
    pub incarnation: Arc<str>,
    pub kind: Kind,
    pub name: Arc<str>,
    pub label: Option<Arc<str>>,
    /// The mail address of the account, or the name of its organization.
    pub account: Option<Arc<str>>,
    pub category: Category,
    pub provider: Option<Arc<str>>,
    pub added_at: Option<Millis>,
    pub state: State,
    pub condition: Option<Condition>,
    /// It's a copy of a sign-in that another computer keeps.
    pub copy: Option<Copied>,
    pub moving: Option<Moving>,
    pub this_computer_only: bool,
    pub plan: Option<HeldPlan>,
    pub cost: Option<Basis>,
    /// The person has chosen how it's paid.
    pub cost_is_chosen: bool,
    pub allowance: Option<HeldAllowance>,
    pub permissions: Vec<Permission>,
    /// How many permissions can't be shown, because there is no name for them.
    pub unnamed_permissions: u32,
    /// The versions that a change has to name. `None` if the computers don't share it.
    pub sync: Option<Vec<Version>>,
    /// Two computers have saved different keys under this name.
    pub conflict: Option<Vec<Version>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Account,
    ApiKey,
    /// Also a token key. It's never put together with one of another computer.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Category {
    AiModels,
    Search,
    Cloud,
    Communication,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Ok,
    SignedOut,
    KeyRefused,
    NeedsSignIn,
    Damaged,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Condition {
    pub reason: Reason,
    pub since: Option<Millis>,
    /// The provider's page.
    pub link: Option<Arc<str>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    Verification,
    Ineligible,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Copied {
    /// The vault that keeps the sign-in. `None` if the row says that there is one, and it can't be read which.
    pub home: Option<Arc<str>>,
    pub check: Check,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Moving {
    pub to: Option<Arc<str>>,
    pub since_ms: Option<Millis>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Check {
    Done,
    Problem,
    NotYet,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HeldPlan {
    pub tier: Arc<str>,
    pub name: Option<Arc<str>>,
    /// The person has set it, and the vault hasn't found it.
    pub by_person: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Basis {
    PayPerUse,
    CoveredByPlan,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HeldAllowance {
    pub amount: Arc<str>,
    pub unit: Arc<str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Permission {
    pub id: Arc<str>,
    pub label: Arc<str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Version {
    pub item: Arc<str>,
    pub version: i64,
    /// The 32 digits of the vault that has saved it.
    pub owner: Option<Arc<str>>,
    pub created_at: Option<Millis>,
    pub in_use: bool,
}

impl Held {
    /// `None` if it can't be read.
    pub(crate) fn read(raw: &RawValue) -> Option<Self> {
        let row = Members::of(raw)?;
        let id = row.id("id")?;
        let (permissions, unnamed_permissions) = permissions(&row);
        Some(Self {
            incarnation: row.id("incarnation")?,
            kind: match row.text("kind")?.as_str() {
                "account" => Kind::Account,
                "api_key" => Kind::ApiKey,
                _ => Kind::Other,
            },
            name: match readable(&row.text("name")?, limits::NAME) {
                Some(name) => name.into(),
                None => readable(&id, limits::NAME)?.into(),
            },
            label: words(&row, "label"),
            account: words(&row, "identity"),
            category: match row.text("category").as_deref() {
                Some("ai_models") => Category::AiModels,
                Some("search") => Category::Search,
                Some("infrastructure") => Category::Cloud,
                Some("communication") => Category::Communication,
                _ => Category::Other,
            },
            provider: row.id("fusiform_provider_id"),
            added_at: row.number("added_at_ms"),
            state: match row.object("status")?.text("state")?.as_str() {
                "ok" => State::Ok,
                "needs_sign_in" => State::NeedsSignIn,
                "key_refused" => State::KeyRefused,
                "signed_out" => State::SignedOut,
                "damaged" => State::Damaged,
                _ => State::Other,
            },
            condition: condition(&row),
            copy: copied(&row),
            moving: moving(&row),
            // What can't be read mustn't make one row out of two keys.
            this_computer_only: !matches!(
                row.get("this_computer_only"),
                Member::Absent | Member::Null
            ) && !row.is_false("this_computer_only"),
            plan: plan(&row),
            cost: (row.text("charge_basis")).map(|basis| match basis.as_str() {
                "metered_api" => Basis::PayPerUse,
                "subscription_included" => Basis::CoveredByPlan,
                _ => Basis::Other,
            }),
            cost_is_chosen: row.text("charge_basis_source").as_deref() == Some("override"),
            allowance: allowance(&row),
            permissions,
            unnamed_permissions,
            sync: versions(&row, "sync", "items")?,
            conflict: versions(&row, "sync_conflict", "candidates")?,
            id,
        })
    }

    /// Whether a provider has stopped it although the vault can still use it. In every other state that one says more.
    pub(crate) fn open_condition(&self) -> Option<&Condition> {
        self.condition.as_ref().filter(|_| self.state == State::Ok)
    }

    /// The versions among which a person has to choose.
    pub(crate) fn choices(&self) -> &[Version] {
        let all = self.conflict.as_deref().unwrap_or_default();
        if all.len() > 1 { all } else { &[] }
    }
}

fn moving(row: &Members<'_>) -> Option<Moving> {
    if matches!(row.get("moving"), Member::Absent | Member::Null) {
        return None;
    }
    // An unreadable destination still doesn't make it safe to change the sign-in.
    let moving = row.object("moving");
    Some(Moving {
        to: moving
            .as_ref()
            .and_then(|its| its.id("to"))
            .filter(|id| is_member(id)),
        since_ms: moving.and_then(|its| its.number("since_ms")),
    })
}

fn words(row: &Members<'_>, member: &str) -> Option<Arc<str>> {
    readable(&row.text(member)?, limits::NAME).map(Into::into)
}

fn condition(row: &Members<'_>) -> Option<Condition> {
    if matches!(row.get("condition"), Member::Absent | Member::Null) {
        return None;
    }
    // One that can't be read is still one: without it, a sign-in that nothing can use would look as if it worked.
    let from = row.object("condition");
    let from = from.as_ref();
    let link = from.and_then(|from| from.text("action_url"));
    Some(Condition {
        reason: match from.and_then(|from| from.text("reason")).as_deref() {
            Some("provider_verification_required") => Reason::Verification,
            Some("provider_ineligible") => Reason::Ineligible,
            _ => Reason::Other,
        },
        since: from.and_then(|from| from.number("since_ms")),
        link: link
            .filter(|link| link.len() <= limits::LINK && is_page(link))
            .map(Into::into),
    })
}

fn copied(row: &Members<'_>) -> Option<Copied> {
    if !row.has("home_computer") {
        return None;
    }
    let steps = row.list("setup").unwrap_or_default();
    let mut steps = steps.into_iter().filter_map(Members::of);
    let home = steps.find(|step| step.text("step").as_deref() == Some("home"));
    Some(Copied {
        // Whatever stands there, it isn't this computer's own, and nothing can be changed here.
        home: row.id("home_computer").filter(|home| is_member(home)),
        check: match home.and_then(|step| step.text("state")).as_deref() {
            Some("done") => Check::Done,
            Some("needed") => Check::Problem,
            _ => Check::NotYet,
        },
    })
}

fn plan(row: &Members<'_>) -> Option<HeldPlan> {
    let from = row.object("plan")?;
    Some(HeldPlan {
        tier: from.id("tier")?,
        name: words(&from, "name"),
        by_person: from.text("source").as_deref() == Some("operator"),
    })
}

fn allowance(row: &Members<'_>) -> Option<HeldAllowance> {
    let from = row.object("charge_allowance")?;
    Some(HeldAllowance {
        amount: words(&from, "amount")?,
        unit: words(&from, "unit")?,
    })
}

/// The permissions that have a name, and how many have none. An id is never shown, so without a name there is no row.
fn permissions(row: &Members<'_>) -> (Vec<Permission>, u32) {
    if matches!(row.get("permissions"), Member::Absent | Member::Null) {
        return (Vec::new(), 0);
    }
    let Some(ids) = row.list("permissions") else {
        return (Vec::new(), 1);
    };
    let labels = row.list("permission_labels").unwrap_or_default();
    let labels: Vec<(Arc<str>, Arc<str>)> = (labels.into_iter().take(limits::PERMISSIONS))
        .filter_map(|raw| {
            let one = Members::of(raw)?;
            Some((one.id("id")?, words(&one, "label")?))
        })
        .collect();
    let mut found: Vec<Permission> = Vec::new();
    let mut unnamed = 0;
    for (index, raw) in ids.into_iter().enumerate() {
        let id = serde_json::from_str::<String>(raw.get()).ok();
        let label = id.as_ref().filter(|_| index < limits::PERMISSIONS);
        let label = label.and_then(|id| labels.iter().find(|(its, _)| **its == **id));
        match label {
            Some((id, _)) if found.iter().any(|one| one.id == *id) => {}
            Some((id, label)) => found.push(Permission {
                id: id.clone(),
                label: label.clone(),
            }),
            None => unnamed += 1,
        }
    }
    (found, unnamed)
}

/// `Some(None)` without the member, and `None` if it's there and can't be read. A change has to name exactly these
/// versions, so a guess would name wrong ones.
fn versions(row: &Members<'_>, member: &str, list: &str) -> Option<Option<Vec<Version>>> {
    if !row.has(member) {
        return Some(None);
    }
    let all = row.object(member)?.list(list)?;
    if all.len() > limits::VERSIONS {
        return None;
    }
    let read = |raw| {
        let one = Members::of(raw)?;
        Some(Version {
            item: one.id("item_id")?,
            version: one.number("version")?,
            owner: one.id("owner"),
            created_at: one.number("created_at_ms"),
            in_use: one.is_true("in_use"),
        })
    };
    let all: Option<Vec<Version>> = all.into_iter().map(read).collect();
    all.map(Some)
}

/// What a list says.
#[derive(Debug, Default)]
pub(crate) struct Sent {
    pub rows: Vec<Held>,
    /// How many can't be read. Then a row that isn't there needn't be gone.
    pub unreadable: u32,
    /// The vault's own id.
    pub vault: Option<Arc<str>>,
}

/// Reads an answer to `connectors.list`, or the code of its refusal.
pub(crate) fn read_list(body: &[u8]) -> Result<Result<Sent, String>, crate::json::Unexpected> {
    use crate::json::Unexpected;
    let members = Members::of_answer(body)?;
    if let Some(error) = members.object("error") {
        let code =
            (error.text("code")).ok_or_else(|| Unexpected::new("an error without a code"))?;
        return Ok(Err(code));
    }
    let all =
        (members.list("rows")).ok_or_else(|| Unexpected::new("the list `rows` is missing"))?;
    let mut sent = Sent {
        vault: members.id("computer").filter(|id| is_member(id)),
        ..Sent::default()
    };
    let over = all.len().saturating_sub(limits::ROWS);
    sent.unreadable = u32::try_from(over).unwrap_or(u32::MAX);
    for raw in all.into_iter().take(limits::ROWS) {
        match Held::read(raw) {
            Some(row) => sent.rows.push(row),
            None => sent.unreadable = sent.unreadable.saturating_add(1),
        }
    }
    Ok(Ok(sent))
}
