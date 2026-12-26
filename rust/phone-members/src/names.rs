//! The Fonsos by their names, and finding one among them.

use std::sync::Arc;

use phone_merge::FonsoId;

use crate::events::Around;

/// Every Fonso with a name, once, by name.
pub(crate) fn named(around: &Around) -> Vec<(FonsoId, Arc<str>)> {
    let named = around.fonsos.iter();
    let named = named.filter_map(|its| Some((its.id.clone(), its.name.clone()?)));
    let mut named: Vec<_> = named.collect();
    named.sort_by_cached_key(|(id, name)| (name.to_lowercase(), id.clone()));
    named.dedup_by(|one, other| one.0 == other.0);
    named
}

pub(crate) fn of(fonso: &FonsoId, around: &Around) -> Option<Arc<str>> {
    let its = around.fonsos.iter().find(|its| its.id == *fonso)?;
    its.name.clone()
}

/// Whether a name has what was typed into the search, in capitals or not.
pub(crate) fn fits(name: &str, search: &str) -> bool {
    let search = search.trim();
    search.is_empty() || name.to_lowercase().contains(&search.to_lowercase())
}
