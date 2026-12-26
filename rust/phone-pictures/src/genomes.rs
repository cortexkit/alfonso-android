//! What the pictures are drawn from: what the store has, what is in memory for the moment, and the colors.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::events::{Action, Color, Fingerprint, Genome};
use crate::limits::GENOMES;
use crate::turn::Turn;

#[derive(Debug, Default)]
pub(crate) struct Genomes {
    /// What the store surely has, and when it was needed last, counted in uses and not in time.
    stored: HashMap<Fingerprint, u64>,
    uses: u64,
    /// The store is writing these.
    being_kept: HashSet<Fingerprint>,
    /// Only what is drawn in a moment, or what isn't in the store yet.
    in_memory: HashMap<Fingerprint, Genome>,
    /// It stays when the genome is deleted: it's three bytes, and finding it out again would mean fetching the genome.
    pub colors: HashMap<Fingerprint, Color>,
}

impl Genomes {
    /// It's in the store already.
    pub fn found(&mut self, fingerprint: Fingerprint, color: Option<Color>) {
        if let Some(color) = color {
            self.colors.insert(Arc::clone(&fingerprint), color);
        }
        self.uses += 1;
        self.stored.insert(fingerprint, self.uses);
    }

    /// Whether it needn't be fetched.
    pub fn has(&self, fingerprint: &str) -> bool {
        self.in_memory.contains_key(fingerprint) || self.stored.contains_key(fingerprint)
    }

    pub fn in_memory(&self, fingerprint: &str) -> Option<&Genome> {
        self.in_memory.get(fingerprint)
    }

    /// A computer has sent it.
    pub fn fetched(&mut self, fingerprint: Fingerprint, genome: Genome, turn: &mut Turn) {
        if self.stored.contains_key(&fingerprint) || self.being_kept.contains(&fingerprint) {
            return;
        }
        turn.act(Action::KeepGenome(Arc::clone(&fingerprint), genome.clone()));
        if let Some(color) = self.colors.get(&fingerprint) {
            turn.act(Action::KeepColor(Arc::clone(&fingerprint), *color));
        }
        self.being_kept.insert(Arc::clone(&fingerprint));
        self.in_memory.insert(fingerprint, genome);
    }

    pub fn kept(&mut self, fingerprint: Fingerprint, is_there: bool) {
        if self.being_kept.remove(&fingerprint) && is_there {
            self.uses += 1;
            self.stored.insert(fingerprint, self.uses);
        }
    }

    /// The store has read it, or it doesn't have it after all.
    pub fn read(&mut self, fingerprint: Fingerprint, genome: Option<Genome>) {
        match genome {
            Some(genome) => {
                self.in_memory.insert(fingerprint, genome);
            }
            None => {
                self.stored.remove(&fingerprint);
            }
        }
    }

    /// Whether the color is new.
    pub fn colored(&mut self, fingerprint: &Fingerprint, color: Color, turn: &mut Turn) -> bool {
        if self.colors.get(fingerprint) == Some(&color) {
            return false;
        }
        self.colors.insert(Arc::clone(fingerprint), color);
        if self.stored.contains_key(fingerprint) || self.being_kept.contains(fingerprint) {
            turn.act(Action::KeepColor(Arc::clone(fingerprint), color));
        }
        true
    }

    /// Somebody wants a picture of it.
    pub fn touch(&mut self, fingerprint: &str) {
        if let Some(used) = self.stored.get_mut(fingerprint) {
            self.uses += 1;
            *used = self.uses;
        }
    }

    /// Deletes from the store what is too much: the longest unused, and of those that are wanted the last ones.
    pub fn tidy<'a>(&mut self, wanted: impl Iterator<Item = &'a Fingerprint>, turn: &mut Turn) {
        if self.stored.len() <= GENOMES {
            return;
        }
        let mut places: HashMap<&str, usize> = HashMap::new();
        for (place, fingerprint) in wanted.enumerate() {
            places.entry(fingerprint).or_insert(place);
        }
        let mut order: Vec<_> = (self.stored.iter())
            .map(|(fingerprint, used)| {
                let from_the_end = places.get(&**fingerprint).map(|place| usize::MAX - place);
                (from_the_end, *used, Arc::clone(fingerprint))
            })
            .collect();
        order.sort_unstable();
        for (_, _, fingerprint) in order.drain(..order.len() - GENOMES) {
            self.stored.remove(&fingerprint);
            turn.act(Action::DeleteGenome(fingerprint));
        }
    }

    /// The store has none any more.
    pub fn clear(&mut self) {
        self.stored.clear();
    }

    /// Lets go of what nothing is drawn from soon.
    pub fn let_go(&mut self, needed: &HashSet<&str>) {
        let being_kept = &self.being_kept;
        self.in_memory.retain(|fingerprint, _| {
            needed.contains(&**fingerprint) || being_kept.contains(fingerprint)
        });
    }
}
