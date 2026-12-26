//! Where each step stands: a pure function of the steps, so the same steps always give the same picture.
//!
//! **These are the rules of the iPhone's app, step by step and number by number** (`WorkGraphLayout.swift`), because the same run
//! has to look the same on both phones. A change belongs into both. The picture is read like roots: the first steps in the
//! middle on top, and each later one below those that it needed.
//!
//! - The row of a step comes from the longest way from the beginning. A step stands one row below its lowest parent.
//! - Across, a step aims at the middle of its parents. Places are counted in cards with their gap. Steps with the same parents
//!   stand side by side around that middle. Among them, those that lead on to others take the middle, and those that end there
//!   stand to their right, so the slices of a campaign go straight down with each slice's worker beside it. The first steps stand
//!   around 0 in the order in which they began. Such groups go from left to right by the middle of their parents, which keeps most
//!   lines from crossing. A second attempt, whose name ends in "· attempt 2", comes right after the first one.
//! - Then the steps of a row are moved apart until each has the width of a card, and each as little as possible. The leftmost
//!   step of the picture is at 0.
//! - A parent that a step reaches through another parent as well is implied. It gets no line and doesn't count.
//! - A parent that the answer doesn't name is left out.
//! - A circle, which the computers never send, is cut before its earliest step, so this always comes to an end.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::{
    answer::Step,
    grounds::{self, Region},
};

/// Where a step stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spot {
    /// The row, from the top.
    pub row: usize,
    /// How far its left edge is from that of the leftmost step, in cards with their gap. It can lie between two whole numbers.
    pub x: f64,
}

/// A line from a step to one that needed it, by their places among the steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Edge {
    pub parent: usize,
    pub child: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Layout {
    /// The spot of each step.
    pub spots: Vec<Spot>,
    /// The steps of each row, from left to right.
    pub rows: Vec<Vec<usize>>,
    /// The `x` of the rightmost step.
    pub width: f64,
    /// The middle of the first row, in the same measure.
    pub top_middle: f64,
    /// The lines, by the lower step in the order in which they began.
    pub edges: Vec<Edge>,
    /// The lines at which a circle was cut.
    pub cut_edges: Vec<Edge>,
    pub regions: Vec<Region>,
}

impl Layout {
    /// Each id has to be there only once.
    pub(crate) fn of(steps: &[Step]) -> Self {
        let count = steps.len();
        let index_of: HashMap<&str, usize> = (steps.iter().enumerate())
            .map(|(index, step)| (&*step.id, index))
            .collect();

        let mut parents: Vec<Vec<usize>> = vec![Vec::new(); count];
        let mut children: Vec<Vec<usize>> = vec![Vec::new(); count];
        let mut needs_itself = vec![false; count];
        for (child, step) in steps.iter().enumerate() {
            let mut seen = HashSet::new();
            for parent in &step.parents {
                let Some(&parent) = index_of.get(&**parent) else {
                    continue;
                };
                if !seen.insert(parent) {
                    continue;
                }
                if parent == child {
                    needs_itself[child] = true;
                    continue;
                }
                parents[child].push(parent);
                children[parent].push(child);
            }
        }

        let (row_of, cut) = rows(&parents, &children);
        let is_kept = |parent: usize, child: usize| !cut.contains(&Edge { parent, child });
        let kept: Vec<Vec<usize>> = (parents.iter().enumerate())
            .map(|(child, all)| {
                let mut kept = all.clone();
                kept.retain(|parent| is_kept(*parent, child));
                kept
            })
            .collect();
        let direct = without_implied(&kept, &row_of);

        // Each row in the order in which its steps began, with the later attempts beside the earlier ones.
        let mut members = vec![Vec::new(); row_of.iter().max().map_or(0, |last| last + 1)];
        for (step, row) in row_of.iter().enumerate() {
            members[*row].push(step);
        }

        // Across, from the top, so that the parents of each step have their places already.
        let mut x = vec![0.0_f64; count];
        for row in &mut members {
            let ordered = attempts_together(row, steps, &kept);
            let wanted = wishes(&ordered, &direct, &children, &x);
            let wanted = grounds_together(wanted, steps, &index_of);
            let apart = spread_apart(&wanted.iter().map(|(_, x)| *x).collect::<Vec<_>>());
            for ((step, _), place) in wanted.iter().zip(apart) {
                x[*step] = place;
            }
            *row = wanted.into_iter().map(|(step, _)| step).collect();
        }

        let left = x.iter().copied().reduce(f64::min).unwrap_or(0.0);
        let right = x.iter().copied().reduce(f64::max).unwrap_or(0.0);
        let spots: Vec<Spot> = (row_of.iter().zip(&x))
            .map(|(row, x)| Spot {
                row: *row,
                x: x - left,
            })
            .collect();
        let top_middle = match members.first().map(Vec::as_slice) {
            Some([first, .., last]) => (x[*first] + x[*last]) / 2.0 - left,
            Some([only]) => x[*only] - left,
            _ => 0.0,
        };

        let mut edges = Vec::new();
        let mut cut_edges = Vec::new();
        for child in 0..count {
            if needs_itself[child] {
                cut_edges.push(Edge {
                    parent: child,
                    child,
                });
            }
            let direct: HashSet<usize> = direct[child].iter().copied().collect();
            for &parent in &parents[child] {
                let edge = Edge { parent, child };
                if cut.contains(&edge) {
                    cut_edges.push(edge);
                } else if direct.contains(&parent) {
                    edges.push(edge);
                }
            }
        }
        Self {
            regions: grounds::regions(steps, &index_of, &spots, &members),
            spots,
            rows: members,
            width: right - left,
            top_middle,
            edges,
            cut_edges,
        }
    }
}

/// The row of each step, and the lines at which circles are cut.
///
/// It's always the earliest step whose parents all have their rows that comes next. So the order is fixed, and with it where a
/// circle is cut: at the lines into the earliest step that is left.
fn rows(parents: &[Vec<usize>], children: &[Vec<usize>]) -> (Vec<usize>, HashSet<Edge>) {
    let count = parents.len();
    let mut waits_for: Vec<usize> = parents.iter().map(Vec::len).collect();
    let mut row_of: Vec<Option<usize>> = vec![None; count];
    let mut cut = HashSet::new();
    let mut ready: BTreeSet<usize> = (0..count).filter(|step| waits_for[*step] == 0).collect();
    let mut earliest_left = 0;
    for _ in 0..count {
        let step = ready.pop_first().unwrap_or_else(|| {
            while row_of[earliest_left].is_some() {
                earliest_left += 1;
            }
            let child = earliest_left;
            let missing = (parents[child].iter()).filter(|parent| row_of[**parent].is_none());
            cut.extend(missing.map(|&parent| Edge { parent, child }));
            child
        });
        // The lines that were cut lead from steps without a row.
        let above = parents[step].iter().filter_map(|parent| row_of[*parent]);
        row_of[step] = Some(above.max().map_or(0, |lowest| lowest + 1));
        for &child in &children[step] {
            waits_for[child] -= 1;
            if waits_for[child] == 0 && row_of[child].is_none() {
                ready.insert(child);
            }
        }
    }
    (row_of.into_iter().flatten().collect(), cut)
}

/// The steps of a row from left to right, each with the place that it aims at.
fn wishes(
    row: &[usize],
    direct: &[Vec<usize>],
    children: &[Vec<usize>],
    x: &[f64],
) -> Vec<(usize, f64)> {
    struct Siblings {
        steps: Vec<usize>,
        middle: f64,
    }
    let mut place_of: HashMap<Vec<usize>, usize> = HashMap::new();
    let mut groups: Vec<Siblings> = Vec::new();
    for &step in row {
        let mut key = direct[step].clone();
        key.sort_unstable();
        let place = *place_of.entry(key).or_insert_with(|| {
            let parents = &direct[step];
            let sum = parents.iter().fold(0.0, |sum, parent| sum + x[*parent]);
            groups.push(Siblings {
                steps: Vec::new(),
                middle: if parents.is_empty() {
                    0.0
                } else {
                    sum / parents.len() as f64
                },
            });
            groups.len() - 1
        });
        groups[place].steps.push(step);
    }
    // Two with the same middle stay in their order. All middles are numbers, so any two can be compared.
    groups.sort_by(|one, other| one.middle.partial_cmp(&other.middle).expect("a number"));

    let mut wanted = Vec::with_capacity(row.len());
    for group in groups {
        let (lead_on, end): (Vec<usize>, Vec<usize>) =
            (group.steps.iter()).partition(|step| !children[**step].is_empty());
        let is_first_row = direct[group.steps[0]].is_empty();
        let is_split = !is_first_row && !lead_on.is_empty() && !end.is_empty();
        let in_the_middle = if is_split {
            lead_on.len()
        } else {
            group.steps.len()
        };
        let first = group.middle - (in_the_middle - 1) as f64 / 2.0;
        let ordered = if is_split {
            [lead_on, end].concat()
        } else {
            group.steps
        };
        let places = ordered.into_iter().enumerate();
        wanted.extend(places.map(|(offset, step)| (step, first + offset as f64)));
    }
    wanted
}

/// The same with the steps of each ground side by side, at the place of its first one. This changes only the order from left
/// to right.
fn grounds_together(
    wanted: Vec<(usize, f64)>,
    steps: &[Step],
    index_of: &HashMap<&str, usize>,
) -> Vec<(usize, f64)> {
    #[derive(PartialEq, Eq, Hash)]
    enum Of {
        Ground(usize),
        Itself(usize),
    }
    let mut place_of: HashMap<Of, usize> = HashMap::new();
    let mut together: Vec<Vec<(usize, f64)>> = Vec::new();
    for one in wanted {
        let ground = steps[one.0].group.as_deref();
        let ground = ground.and_then(|id| index_of.get(id));
        let of = ground.map_or(Of::Itself(one.0), |header| Of::Ground(*header));
        let place = *place_of.entry(of).or_insert_with(|| {
            together.push(Vec::new());
            together.len() - 1
        });
        together[place].push(one);
    }
    together.concat()
}

/// Moves steps apart that aim at these places, in this order, until each is at least 1 to the right of the one before. All of
/// them together move as little as possible (least squares): steps that crowd each other move as one block, whose middle is
/// where they aim, so a crowded row stays below its parents.
///
/// Without its place in the line, "at least 1 apart" becomes "never smaller than the one before". Joining neighbours whose
/// means are in the wrong order gives the closest such numbers.
pub(crate) fn spread_apart(wanted: &[f64]) -> Vec<f64> {
    let mut blocks: Vec<(f64, usize)> = Vec::new();
    for (index, place) in wanted.iter().enumerate() {
        blocks.push((place - index as f64, 1));
        while let [.., before, last] = blocks[..] {
            if before.0 / before.1 as f64 <= last.0 / last.1 as f64 {
                break;
            }
            blocks.truncate(blocks.len() - 2);
            blocks.push((before.0 + last.0, before.1 + last.1));
        }
    }
    let mut placed = Vec::with_capacity(wanted.len());
    for (sum, count) in blocks {
        let mean = sum / count as f64;
        for _ in 0..count {
            placed.push(mean + placed.len() as f64);
        }
    }
    placed
}

/// The parents of each step without those that it also reaches through another one.
///
/// Each slice of a campaign names all slices before it. With a line for each, the picture would be a fan, and the middle of all of
/// them would push it one card to the right with every slice. The rows stay the same, because a step stands below its lowest
/// parent either way.
fn without_implied(parents: &[Vec<usize>], row_of: &[usize]) -> Vec<Vec<usize>> {
    // One bit for each step above, so 125 KB for a thousand steps.
    let words = parents.len().div_ceil(64);
    let mut above = vec![0_u64; parents.len() * words];
    let has = |bits: &[u64], step: usize| bits[step / 64] & (1 << (step % 64)) != 0;
    let mut order: Vec<usize> = (0..parents.len()).collect();
    order.sort_by_key(|step| row_of[*step]);
    let mut direct = vec![Vec::new(); parents.len()];
    for step in order {
        // What stands above any of its parents.
        let mut bits = vec![0_u64; words];
        for parent in &parents[step] {
            for (word, more) in bits.iter_mut().zip(&above[parent * words..]) {
                *word |= more;
            }
        }
        let all = parents[step].iter().copied();
        direct[step] = all.filter(|parent| !has(&bits, *parent)).collect();
        for parent in &parents[step] {
            bits[parent / 64] |= 1 << (parent % 64);
        }
        above[step * words..][..words].copy_from_slice(&bits);
    }
    direct
}

/// What a name says about the attempt: "Seat 3 · attempt 2" is attempt 2 of "Seat 3", and any other name is attempt 1.
pub(crate) fn attempt(name: &str) -> (&str, i64) {
    let parts = name.rsplit_once(" · attempt ");
    let parts = parts.and_then(|(base, number)| Some((base, number.parse().ok()?)));
    (parts.filter(|(_, number)| *number >= 2)).unwrap_or((name, 1))
}

/// The steps of a row with each later attempt right after the one before: the step with the same parents and the same name, and
/// the highest attempt below its own. One without such a step stays where it is.
fn attempts_together(row: &[usize], steps: &[Step], parents: &[Vec<usize>]) -> Vec<usize> {
    /// The name without the attempt, and the parents.
    type Family<'a> = (&'a str, Vec<usize>);
    let mut families: HashMap<Family<'_>, Vec<(i64, usize)>> = HashMap::new();
    for &step in row {
        let (base, number) = attempt(steps[step].name.as_str());
        let mut parents = parents[step].clone();
        parents.sort_unstable();
        let family = families.entry((base, parents)).or_default();
        family.push((number, step));
    }
    // Lower attempts first, so that the third one follows the second one after that has moved.
    let mut moves: Vec<(i64, usize, usize)> = Vec::new();
    for family in families.values_mut() {
        family.sort_unstable();
        for &(number, step) in family.iter().filter(|(number, _)| *number >= 2) {
            let earlier = family.iter().filter(|(other, _)| *other < number);
            if let Some(best) = earlier.clone().map(|(other, _)| *other).max() {
                let mut same = earlier.filter(|(other, _)| *other == best);
                let target = same.next().map(|(_, step)| *step);
                moves.extend(target.map(|target| (number, step, target)));
            }
        }
    }
    moves.sort_unstable();
    let mut order = row.to_vec();
    for (_, step, target) in moves {
        order.retain(|other| *other != step);
        let at = order.iter().position(|other| *other == target);
        let at = at.expect("both are in this row");
        order.insert(at + 1, step);
    }
    order
}

#[cfg(test)]
mod tests;
