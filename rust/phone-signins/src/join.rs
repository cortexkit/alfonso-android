//! From the lists of the computers to the rows of the page: which of them are the same sign-in. It's done once for each
//! change of a list or a name, and not for each look at the page or each letter of a search.

use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

use phone_merge::ComputerKey;

use crate::{
    held::{Category, Held, Kind},
    rows::{ComputerName, GroupKind},
    signins::Lane,
    words::{folded, is_member},
    work::Counter,
};

/// One row of the page.
#[derive(Debug)]
pub(crate) struct Entry {
    /// The computer's place in the order of pairing, and the row's in its list. At most one for each computer.
    pub members: Vec<(usize, usize)>,
    pub kind: GroupKind,
    /// Everything that a search looks through.
    pub search: String,
}

/// What makes the rows of two computers one.
#[derive(PartialEq, Eq, Hash)]
enum Identity<'a> {
    /// The vault that keeps the account, and the id there.
    Account(&'a str, &'a str),
    /// The id of a key, and the versions of it that there are.
    Key(&'a str, BTreeSet<(&'a str, i64)>),
}

/// `None` if nobody can say that it's the same as another one. Then it stays a row of its own.
fn identity<'a>(lane: &'a Lane, row: &'a Held) -> Option<Identity<'a>> {
    match row.kind {
        Kind::Account => {
            let vault = match &row.copy {
                Some(copy) => copy.home.as_deref()?,
                None => lane.vault()?,
            };
            is_member(vault).then_some(Identity::Account(vault, &row.id))
        }
        Kind::ApiKey => {
            let versions = row.sync.as_deref()?;
            if row.this_computer_only || row.conflict.is_some() || versions.is_empty() {
                return None;
            }
            let set: BTreeSet<_> = (versions.iter())
                .map(|one| (&*one.item, one.version))
                .collect();
            let items: BTreeSet<&str> = versions.iter().map(|one| &*one.item).collect();
            let is_clear =
                items.len() == versions.len() && versions.iter().all(|one| one.version > 0);
            is_clear.then_some(Identity::Key(&row.id, set))
        }
        Kind::Other => None,
    }
}

/// In the order of the computers and of their lists.
pub(crate) fn arrange(lanes: &[Lane], work: &Counter) -> Vec<Entry> {
    let mut all: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut known: HashMap<Identity<'_>, usize> = HashMap::new();
    for (index, lane) in lanes.iter().enumerate() {
        for (at, row) in lane.rows().iter().enumerate() {
            work.count(|work| work.joined += 1);
            let same = (!row.is_doubled)
                .then(|| identity(lane, &row.held))
                .flatten();
            let Some(same) = same else {
                all.push(vec![(index, at)]);
                continue;
            };
            match known.get(&same) {
                // Two rows of one computer are two, whatever they say.
                Some(&found) if all[found].iter().all(|(other, _)| *other != index) => {
                    all[found].push((index, at));
                }
                Some(_) => all.push(vec![(index, at)]),
                None => {
                    known.insert(same, all.len());
                    all.push(vec![(index, at)]);
                }
            }
        }
    }
    let entry = |members: Vec<(usize, usize)>| Entry {
        kind: kind(lanes, &members),
        search: search(lanes, &members),
        members,
    };
    all.into_iter().map(entry).collect()
}

fn kind(lanes: &[Lane], members: &[(usize, usize)]) -> GroupKind {
    let category = |&(lane, row): &(usize, usize)| lanes[lane].rows()[row].held.category;
    let first = category(&members[0]);
    if members.iter().any(|one| category(one) != first) {
        return GroupKind::Other;
    }
    match first {
        Category::AiModels => GroupKind::AiModels,
        Category::Search => GroupKind::Search,
        Category::Cloud => GroupKind::Cloud,
        Category::Communication => GroupKind::Communication,
        Category::Other => GroupKind::Other,
    }
}

fn search(lanes: &[Lane], members: &[(usize, usize)]) -> String {
    let mut text = String::new();
    let mut add = |more: &str| {
        text.push_str(&folded(more));
        // So that no word is found that begins in one text and ends in the next.
        text.push('\n');
    };
    for &(lane, row) in members {
        let lane = &lanes[lane];
        let row = &lane.rows()[row].held;
        add(&row.name);
        add(&lane.name.name);
        let plan = row.plan.as_ref();
        let more = [
            row.label.as_ref(),
            row.account.as_ref(),
            row.provider.as_ref(),
            plan.map(|plan| plan.name.as_ref().unwrap_or(&plan.tier)),
        ];
        more.into_iter().flatten().for_each(|more| add(more));
        let home = row.copy.as_ref().and_then(|copy| copy.home.as_deref());
        let home = lanes
            .iter()
            .find(|one| home.is_some() && one.vault() == home);
        if let Some(home) = home {
            add(&home.name.name);
        }
    }
    text
}

/// The names of the paired computers, in their order. Two with the same name get the first characters of their keys, as many
/// as are needed to tell them apart.
pub(crate) fn names<'a>(
    paired: impl Iterator<Item = (&'a ComputerKey, &'a Arc<str>)> + Clone,
) -> Vec<Arc<ComputerName>> {
    let name = |(key, name): (&ComputerKey, &Arc<str>)| {
        let others: Vec<&str> = (paired.clone())
            .filter(|(other, theirs)| *other != key && *theirs == name)
            .map(|(other, _)| other.as_str())
            .collect();
        Arc::new(ComputerName {
            key: key.clone(),
            name: name.clone(),
            mark: (!others.is_empty()).then(|| mark(key.as_str(), &others)),
        })
    };
    paired.clone().map(name).collect()
}

/// How many characters of a key a mark has, unless more are needed.
const MARK: usize = 4;

fn mark(key: &str, others: &[&str]) -> Arc<str> {
    let start = |key: &str, length: usize| key.chars().take(length).collect::<String>();
    let mut length = MARK;
    while length < key.len() && (others.iter()).any(|one| start(one, length) == start(key, length))
    {
        length += 1;
    }
    start(key, length).into()
}
