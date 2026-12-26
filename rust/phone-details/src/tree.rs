//! Puts each piece of work below the one that has started it.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use phone_board::OwnWords;

use crate::{rows::WorkKey, work::Work};

/// The furthest that a row is moved in. A narrow screen has no room for more.
const DEEPEST: u8 = 2;

pub(crate) struct Placed {
    pub work: Arc<Work>,
    pub below: u8,
    /// The title of the work that has started it, if that one isn't drawn above it.
    pub of: Option<OwnWords>,
    /// Which one of the listed works has brought its tree to this place.
    pub brought_by: usize,
}

/// Draws `listed` as trees. `find` gives the work that has started another one, if it may be drawn here.
///
/// A tree stands where its first work stands in the list, and so do the branches within it: what began last is on top, and
/// the work that has started it comes with it. Everything that is drawn is drawn once.
pub(crate) fn trees(
    listed: &[Arc<Work>],
    find: impl Fn(&WorkKey) -> Option<Arc<Work>>,
) -> Vec<Placed> {
    let mut placed: HashSet<WorkKey> = HashSet::new();
    let mut children: HashMap<WorkKey, Vec<Arc<Work>>> = HashMap::new();
    let mut roots = Vec::new();
    for (index, first) in listed.iter().enumerate() {
        let mut work = first.clone();
        let mut way = HashSet::new();
        while placed.insert(work.key.clone()) {
            way.insert(work.key.clone());
            // Two that have started each other can't be right, and still both have to be seen.
            let parent = (work.parent.as_ref())
                .filter(|(key, _)| !way.contains(key))
                .and_then(|(key, _)| find(key));
            let Some(parent) = parent else {
                roots.push((index, work));
                break;
            };
            let beside = children.entry(parent.key.clone()).or_default();
            beside.push(std::mem::replace(&mut work, parent));
        }
    }
    let mut all = Vec::with_capacity(placed.len());
    // The next one to draw is the last one here.
    let mut waiting: Vec<(usize, u8, Arc<Work>)> = Vec::new();
    for (index, root) in roots {
        waiting.push((index, 0, root));
        while let Some((brought_by, below, work)) = waiting.pop() {
            let its = children.remove(&work.key).unwrap_or_default();
            let next = (below + 1).min(DEEPEST);
            waiting.extend(its.into_iter().rev().map(|one| (brought_by, next, one)));
            let is_root = below == 0;
            all.push(Placed {
                of: (work.parent.as_ref())
                    .filter(|_| is_root)
                    .and_then(|(_, title)| title.clone()),
                work,
                below,
                brought_by,
            });
        }
    }
    all
}
