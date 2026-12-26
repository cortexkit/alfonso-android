//! The common ground on which the steps of one round or of one slice stand.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::{answer::Step, layout::Spot};

/// A piece of ground, measured like the steps on it. A round has one piece if no other step would stand on it, and otherwise one
/// for each row and each stretch without other steps.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Region {
    /// The step that gives it its name. It doesn't stand on it.
    pub header: usize,
    pub members: Vec<usize>,
    pub left: f64,
    pub right: f64,
    pub first_row: usize,
    pub last_row: usize,
}

impl Region {
    fn of(header: usize, members: Vec<usize>, spots: &[Spot]) -> Self {
        let first = spots[members[0]];
        let mut region = Self {
            header,
            left: first.x,
            right: first.x,
            first_row: first.row,
            last_row: first.row,
            members: Vec::new(),
        };
        for spot in members.iter().map(|step| spots[*step]) {
            region.left = region.left.min(spot.x);
            region.right = region.right.max(spot.x);
            region.first_row = region.first_row.min(spot.row);
            region.last_row = region.last_row.max(spot.row);
        }
        region.members = members;
        region
    }
}

/// `rows` has the steps of each row from left to right. A step whose round isn't in the answer stands on no ground.
pub(crate) fn regions(
    steps: &[Step],
    index_of: &HashMap<&str, usize>,
    spots: &[Spot],
    rows: &[Vec<usize>],
) -> Vec<Region> {
    let mut place_of: HashMap<usize, usize> = HashMap::new();
    let mut grouped: Vec<(usize, Vec<usize>)> = Vec::new();
    for (index, step) in steps.iter().enumerate() {
        let header = step.group.as_deref().and_then(|id| index_of.get(id));
        let Some(&header) = header.filter(|header| **header != index) else {
            continue;
        };
        let place = *place_of.entry(header).or_insert_with(|| {
            grouped.push((header, Vec::new()));
            grouped.len() - 1
        });
        grouped[place].1.push(index);
    }
    let mut regions = Vec::new();
    for (header, members) in grouped {
        let on_it: HashSet<usize> = members.iter().copied().collect();
        let whole = Region::of(header, members, spots);
        let has_others = rows[whole.first_row..=whole.last_row]
            .iter()
            .flatten()
            .any(|step| {
                let x = spots[*step].x;
                !on_it.contains(step) && x > whole.left - 1.0 && x < whole.right + 1.0
            });
        if !has_others {
            regions.push(whole);
            continue;
        }
        let its_rows: BTreeSet<usize> = on_it.iter().map(|step| spots[*step].row).collect();
        for row in its_rows {
            let stretches = rows[row].split(|step| !on_it.contains(step));
            let stretches = stretches.filter(|stretch| !stretch.is_empty());
            regions.extend(stretches.map(|one| Region::of(header, one.to_vec(), spots)));
        }
    }
    regions
}
