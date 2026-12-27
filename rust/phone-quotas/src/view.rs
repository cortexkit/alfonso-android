//! From what is held to what the screen shows. Nothing is read here.

use std::collections::HashMap;
use std::sync::Arc;

use phone_causes::{Reasons, Trouble, View};
use phone_merge::ComputerKey;

use crate::join::{Account, Group, shows, together};
use crate::names;
use crate::quotas::Quotas;
use crate::read::Entry;
use crate::rows::{
    AccountKey, AccountPage, AccountRow, Age, Card, Page, PageState, Person, Standing, Tile,
};

/// What was asked for when the computer returned a cause.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CauseOf {
    /// A read that changes nothing.
    Reading,
    /// The use of a saved reset.
    Reset,
    /// A reset whose use the phone couldn't confirm.
    UnconfirmedReset,
}

impl CauseOf {
    /// Apply what the phone knows before putting the cause into words.
    pub fn show(
        self,
        mut view: View<'_>,
        reasons: &Reasons,
        message: Option<&str>,
    ) -> Option<Trouble> {
        view.changes = self != Self::Reading;
        let mut trouble = reasons.show(&view, message)?;
        if self == Self::UnconfirmedReset {
            reasons.mark_in_doubt(&view, &mut trouble);
        }
        Some(trouble)
    }
}

/// Supplies the currently known names when a page draws an account or a saved reset.
pub type SayTrouble<'a> =
    dyn Fn(&ComputerKey, &Reasons, Option<&str>, CauseOf) -> Option<Trouble> + 'a;

fn without_names(
    key: &ComputerKey,
    reasons: &Reasons,
    message: Option<&str>,
    cause_of: CauseOf,
) -> Option<Trouble> {
    cause_of.show(
        View {
            module: "insula",
            computer: "",
            computer_id: Some(key.as_str()),
            clock_ahead: None,
            app_version: "",
            language: Default::default(),
            names: &(),
            fonso: None,
            may_unlock: false,
            may_install: false,
            changes: false,
            same_again: false,
        },
        reasons,
        message,
    )
}

impl Quotas {
    /// The whole page.
    pub fn page(&self) -> Page {
        self.page_with(&without_names)
    }

    /// The whole page, using the current names and language of the app.
    pub fn page_with(&self, say: &SayTrouble<'_>) -> Page {
        let now = self.now.steady;
        let name = |group: &Group| -> Arc<str> { names::of_provider(&group.provider).into() };
        let count = |group: &Group, is_it: fn(&Entry) -> bool| {
            let those = group
                .accounts
                .iter()
                .filter(|account| is_it(&account.entry));
            u32::try_from(those.count()).unwrap_or(u32::MAX)
        };
        Page {
            state: self.state(),
            tiles: (self.groups.iter())
                .map(|group| Tile {
                    provider: group.provider.clone(),
                    name: name(group),
                    shows: shows(group),
                })
                .collect(),
            cards: (self.groups.iter())
                .map(|group| Card {
                    provider: group.provider.clone(),
                    name: name(group),
                    together: together(group),
                    accounts: self.rows(group, say),
                    known: count(group, |entry| entry.account.is_some()),
                    keys: count(group, Entry::is_key),
                })
                .collect(),
            refresh_failed: (self.lanes.iter()).any(|lane| lane.has_failed || lane.is_away(now)),
            unreadable: (self.lanes.iter())
                .filter_map(|lane| lane.reading.as_ref())
                .map(|reading| reading.unreadable)
                .sum(),
        }
    }

    fn state(&self) -> PageState {
        let now = self.now.steady;
        let lanes = &self.lanes;
        if !self.groups.is_empty() {
            PageState::Ready
        } else if lanes.iter().any(|lane| !lane.was_tried(now)) {
            PageState::Loading
        } else if !lanes.is_empty() && lanes.iter().all(|lane| lane.offers_nothing()) {
            let computers = lanes.iter().map(|lane| lane.computer.key.clone());
            PageState::NotOffered {
                computers: computers.collect(),
            }
        } else if (lanes.iter()).any(|lane| {
            (lane.reading.is_none() && !lane.offers_nothing()) || lane.knows_nothing_yet()
        }) {
            PageState::NotRead
        } else {
            PageState::Nothing
        }
    }

    /// The page of the account that is open. `None` if none is, or if its account was never there.
    pub fn account(&self) -> Option<AccountPage> {
        self.account_with(&without_names)
    }

    /// The page of the open account, using the current names and language of the app.
    pub fn account_with(&self, say: &SayTrouble<'_>) -> Option<AccountPage> {
        let (key, account) = self.open.as_ref()?;
        let account = account.as_ref()?;
        let entry = &account.entry;
        let standing = self.standing(key, account);
        let group = self.groups.iter().find(|it| it.provider == entry.provider);
        let row = group.and_then(|group| {
            let mut rows = self.rows(group, say).into_iter();
            rows.find(|row| row.key == *key)
        });
        let organisation = entry.organisation.clone();
        Some(AccountPage {
            standing,
            provider: entry.provider.clone(),
            provider_name: names::of_provider(&entry.provider).into(),
            row: row.unwrap_or_else(|| self.row(account, None, say)),
            organisation: organisation.filter(|name| Some(name) != entry.name.as_ref()),
            read_by: account.from.clone(),
            read_at: entry.fetched_at,
            computers: (account.on.iter())
                .filter(|key| self.lane(key).is_some())
                .cloned()
                .collect(),
            resets: match standing {
                Standing::Gone => None,
                Standing::Here => self.resets_of(account, true, say),
                Standing::ChooseAgain => self.resets_of(account, false, say),
            },
        })
    }

    fn standing(&self, key: &AccountKey, account: &Account) -> Standing {
        let mut accounts = self.groups.iter().flat_map(|group| &group.accounts);
        let is_there = accounts.clone().any(|other| other.key == *key);
        let entry = &account.entry;
        let is_of_it = |other: &Account| {
            other.entry.provider == entry.provider
                && other.entry.account == entry.account
                && entry.account.is_some()
        };
        if is_there && !self.is_out_of_date(account) {
            Standing::Here
        } else if is_there || accounts.any(is_of_it) {
            Standing::ChooseAgain
        } else {
            Standing::Gone
        }
    }

    fn rows(&self, group: &Group, say: &SayTrouble<'_>) -> Vec<AccountRow> {
        let name = |account: &Account| account.entry.name.as_ref().map(|it| it.to_lowercase());
        let mut counts: HashMap<String, u32> = HashMap::new();
        for name in group.accounts.iter().filter_map(name) {
            *counts.entry(name).or_default() += 1;
        }
        let row = |account| {
            let is_named_twice = name(account).is_some_and(|name| counts[&name] > 1);
            let person = is_named_twice.then(|| match &account.entry.person {
                Some(person) => Person::Known(person.clone()),
                None => Person::NotKnown,
            });
            self.row(account, person, say)
        };
        group.accounts.iter().map(row).collect()
    }

    fn row(&self, account: &Account, person: Option<Person>, say: &SayTrouble<'_>) -> AccountRow {
        let entry = &account.entry;
        AccountRow {
            trouble: entry.reasons.as_ref().and_then(|reasons| {
                if entry.stale.is_none() && entry.has_numbers() {
                    return None;
                }
                say(
                    &account.from,
                    reasons,
                    entry.message.as_deref(),
                    CauseOf::Reading,
                )
            }),
            key: account.key.clone(),
            name: entry.name.clone().or_else(|| {
                let label = account.label.as_deref()?;
                Some(format!("{} · {label}", names::of_provider(&entry.provider)).into())
            }),
            person,
            plan: entry.plan.clone(),
            point: entry.is_connected.then(|| entry.tone()),
            saved_resets: entry.saved.as_ref().map_or(0, |saved| saved.available),
            age: self.age(account),
            limits: entry.limits.iter().map(|held| held.limit.clone()).collect(),
            unmetered: entry.unmetered.clone(),
            credit: entry.credit.clone(),
        }
    }

    fn age(&self, account: &Account) -> Age {
        let entry = &account.entry;
        let read_at = entry.fetched_at;
        if let Some(stale) = &entry.stale {
            return Age::Stale {
                read_at,
                since: stale.since,
                why: stale.why.clone(),
            };
        }
        if let Some(why) = entry.error.clone().filter(|_| !entry.has_numbers()) {
            return Age::NoReading(why);
        }
        let now = self.now.steady;
        let is_read = (self.lane(&account.from)).is_some_and(|lane| {
            !lane.has_failed && !lane.is_away(now) && !lane.has_kept(&account.key)
        });
        match is_read {
            true => Age::Fresh,
            false => Age::Old { read_at },
        }
    }
}
