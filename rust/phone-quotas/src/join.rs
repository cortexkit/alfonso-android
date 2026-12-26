//! The accounts of all computers as one list, in which one account stands once.
//!
//! Usage Limits has given the rules:
//!
//! - Two rows are one account only if provider, account and person are the same, byte by byte. Names, addresses and sign-ins say
//!   nothing.
//! - A row without an account is joined only by the id of its key, which is the same on every computer that holds it. Without one it
//!   isn't: two computers can use the same name for different keys.
//! - **What rows without an account have left is never added up,** because two keys can belong to one account.
//! - A ChatGPT row without a person is never joined, because it can be several people of a workspace in one.
//! - Of one account the newest reading counts, always whole. **Nothing is put together from two.**

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use phone_merge::ComputerKey;

use crate::limits::STILL_GOOD;
use crate::read::{Entry, Sum};
use crate::rows::{AccountKey, Shows, Together, Tone};

/// The provider whose workspaces have several people.
pub(crate) const CHATGPT: &str = "codex";

/// One account of the page.
#[derive(Clone, Debug)]
pub(crate) struct Account {
    pub key: AccountKey,
    /// The reading that counts.
    pub entry: Arc<Entry>,
    /// The computer that it's from.
    pub from: ComputerKey,
    /// All computers that have the account, in the order of pairing.
    pub on: Vec<ComputerKey>,
    /// What the person calls its key, by the first of them that has a word for it. So it stays the same when another computer has read
    /// the provider last.
    pub label: Option<Arc<str>>,
}

/// One provider with its accounts.
#[derive(Clone, Debug)]
pub(crate) struct Group {
    pub provider: Arc<str>,
    pub accounts: Vec<Account>,
}

/// Names the rows of one computer, each once.
pub(crate) fn keys(computer: &ComputerKey, entries: &[Arc<Entry>]) -> Vec<AccountKey> {
    let mut seen: HashMap<AccountKey, u32> = HashMap::new();
    let key = |entry: &Arc<Entry>| {
        let is_known = entry.provider.as_ref() != CHATGPT || entry.person.is_some();
        if let Some(account) = entry.account.clone().filter(|_| is_known) {
            return AccountKey::Shared {
                provider: entry.provider.clone(),
                account,
                person: entry.person.clone(),
            };
        }
        if let Some(key) = entry.same_key.clone() {
            return AccountKey::SameKey {
                provider: entry.provider.clone(),
                key,
            };
        }
        let own = |number| AccountKey::Own {
            computer: computer.clone(),
            provider: entry.provider.clone(),
            account: entry.account.clone(),
            person: entry.person.clone(),
            sign_in: entry.sign_in.clone(),
            number,
        };
        let count = seen.entry(own(0)).or_default();
        *count += 1;
        own(*count - 1)
    };
    entries.iter().map(key).collect()
}

/// An account as one computer has read it.
type Copy = (ComputerKey, Arc<Entry>);

/// Joins the rows of all computers. They come in the order of pairing, and each in the order of its computer.
pub(crate) fn join<'a>(
    readings: impl Iterator<Item = (&'a ComputerKey, &'a [Arc<Entry>])>,
) -> Vec<Group> {
    let mut places: HashMap<AccountKey, usize> = HashMap::new();
    let mut found: Vec<(AccountKey, Vec<Copy>)> = Vec::new();
    for (computer, entries) in readings {
        for (key, entry) in keys(computer, entries).into_iter().zip(entries) {
            if entry.is_hidden() {
                continue;
            }
            let place = *places.entry(key.clone()).or_insert_with(|| {
                found.push((key, Vec::new()));
                found.len() - 1
            });
            found[place].1.push((computer.clone(), entry.clone()));
        }
    }
    let mut groups: Vec<Group> = Vec::new();
    for (key, copies) in found {
        let (from, entry) = copies[which_counts(&copies)].clone();
        let label = copies.iter().find_map(|(_, entry)| entry.label.clone());
        let mut on: Vec<ComputerKey> = Vec::new();
        for (computer, _) in copies {
            if !on.contains(&computer) {
                on.push(computer);
            }
        }
        let provider = entry.provider.clone();
        let account = Account {
            key,
            entry,
            from,
            on,
            label,
        };
        match groups.iter_mut().find(|group| group.provider == provider) {
            Some(group) => group.accounts.push(account),
            None => groups.push(Group {
                provider,
                accounts: vec![account],
            }),
        }
    }
    // Those without a limit have nothing that could end, and come last. The order of the computers decides between equal ones.
    groups.sort_by(|one, other| {
        let left =
            |group: &Group| closest(group).map_or(f64::INFINITY, |limit| limit.left_of_all());
        left(one).total_cmp(&left(other))
    });
    groups
}

/// The place of the reading that counts: the newest, or a sound one that is only a little older if the newest has a trouble.
fn which_counts(copies: &[Copy]) -> usize {
    let newest = |may: &dyn Fn(&Entry) -> bool| {
        let mut best: Option<usize> = None;
        for (place, (_, entry)) in copies.iter().enumerate() {
            let rank = |entry: &Entry| (entry.fetched_at, entry.is_sound());
            if may(entry) && best.is_none_or(|best| rank(entry) > rank(&copies[best].1)) {
                best = Some(place);
            }
        }
        best
    };
    let first = newest(&|_| true).unwrap_or_default();
    let oldest = copies[first].1.fetched_at.map(|at| at - STILL_GOOD);
    newest(&|entry| entry.is_sound() && entry.fetched_at >= oldest).unwrap_or(first)
}

impl Together {
    /// How much of all of them is left, from 0 to 1.
    pub(crate) fn left_of_all(&self) -> f64 {
        self.left / f64::from(self.accounts)
    }

    fn of(name: crate::LimitName, mut used: Vec<f64>) -> Self {
        used.sort_by(|one, other| other.total_cmp(one));
        let accounts = u32::try_from(used.len()).unwrap_or(u32::MAX);
        let left = (f64::from(accounts) - used.iter().sum::<f64>()).max(0.0);
        // Not by the sum, whose last digit isn't exact: "used up" stands there only if each computer has said so.
        let tone = if used.iter().all(|used| *used >= 1.0) {
            Tone::UsedUp
        } else if left / f64::from(accounts) <= 0.25 {
            Tone::Tight
        } else {
            Tone::Plenty
        };
        Self {
            name,
            accounts,
            left,
            used,
            tone,
        }
    }
}

/// Each limit that at least two accounts report, in the order in which they first come. An account counts once in each, with the fuller
/// one if it has two of the same length. A key whose account nobody knows doesn't count.
pub(crate) fn together(group: &Group) -> Vec<Together> {
    let mut sums: Vec<(&Sum, crate::LimitName, Vec<f64>)> = Vec::new();
    for account in (group.accounts.iter()).filter(|account| account.entry.account.is_some()) {
        let mut mine: HashSet<&Sum> = HashSet::new();
        for held in &account.entry.limits {
            let used = used_part(held.limit.used_percent);
            let known = sums.iter().position(|(sum, ..)| *sum == &held.sum);
            let place = known.unwrap_or_else(|| {
                sums.push((&held.sum, held.limit.name.clone(), Vec::new()));
                sums.len() - 1
            });
            let all = &mut sums[place].2;
            match all.last_mut() {
                Some(last) if !mine.insert(&held.sum) => *last = last.max(used),
                _ => {
                    mine.insert(&held.sum);
                    all.push(used);
                }
            }
        }
    }
    let shared = sums.into_iter().filter(|(.., used)| used.len() >= 2);
    shared
        .map(|(_, name, used)| Together::of(name, used))
        .collect()
}

fn used_part(percent: f64) -> f64 {
    (percent / 100.0).clamp(0.0, 1.0)
}

/// The limit that is closest to its end: of those that several accounts have together, or else of all.
fn closest(group: &Group) -> Option<Together> {
    let together = together(group);
    let first = |one: Together, other: Together| {
        if other.left_of_all() < one.left_of_all() {
            other
        } else {
            one
        }
    };
    let limits = group.accounts.iter().flat_map(|it| &it.entry.limits);
    let alone = limits.map(|held| {
        let used = vec![used_part(held.limit.used_percent)];
        Together::of(held.limit.name.clone(), used)
    });
    together
        .into_iter()
        .reduce(first)
        .or_else(|| alone.reduce(first))
}

/// What a provider's tile shows.
pub(crate) fn shows(group: &Group) -> Shows {
    if let Some(limit) = closest(group) {
        return Shows::Limit {
            left: limit.left_of_all(),
            name: limit.name,
            tone: limit.tone,
        };
    }
    let entries = || group.accounts.iter().map(|account| &account.entry);
    if entries().any(|entry| !entry.credit.is_empty()) {
        return Shows::Credit;
    }
    let mut pools = entries().flat_map(|entry| &entry.unmetered).peekable();
    if pools.peek().is_none() {
        return Shows::NoReading;
    }
    match pools.any(|pool| pool.charge == crate::Charge::Included) {
        true => Shows::QuotaUnknown,
        false => Shows::PayAsYouGo,
    }
}
