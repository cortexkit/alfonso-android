//! A new creature, for a Fonso that is hired from this phone.
//!
//! What a creature is drawn from is 16 KB of chance: every byte means something, and every value is allowed. That's too much for
//! what Android keeps of a page that it has ended. So 32 random bytes are kept, and the same 16 KB are made out of them each time.

use std::fmt::Write as _;
use std::sync::Arc;

use crate::events::{Fingerprint, Genome};

/// The length of a genome of each kind that is given to new Fonsos.
const LENGTH: usize = 16_384;

/// A creature that no computer knows yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Creature {
    /// Its kind, as the drawing library calls it.
    pub kind: Arc<str>,
    /// The version that the library gives to new ones of this kind.
    pub version: u32,
    /// 32 random bytes. They come from outside, because this crate has no chance of its own.
    pub seed: [u8; 32],
}

impl Creature {
    /// What it's drawn from. The same seed always gives the same bytes, in every version of the app: a hire that is sent once more
    /// has to carry the same picture.
    pub fn genome(&self) -> Genome {
        let mut chance = Chance::from(self.seed);
        let mut genome = Vec::with_capacity(LENGTH);
        while genome.len() < LENGTH {
            genome.extend(chance.next().to_le_bytes());
        }
        genome.into()
    }

    /// What its pictures are known by on this phone. The computer finds another one for the same genome, so the Fonso's picture is
    /// fetched and drawn once more when it's hired.
    pub fn fingerprint(&self) -> Fingerprint {
        let mut text = String::with_capacity(64);
        for byte in self.seed {
            // Writing into a text can't fail.
            let _ = write!(text, "{byte:02x}");
        }
        text.into()
    }
}

/// The generator xoshiro256++, with splitmix64 before it as its makers advise, so that a seed of zeros gives chance, too. It's
/// written out here because its numbers may never change. It protects nothing.
struct Chance([u64; 4]);

impl From<[u8; 32]> for Chance {
    fn from(seed: [u8; 32]) -> Self {
        let (words, _) = seed.as_chunks::<8>();
        let mut mixed = 0_u64;
        let mut state = [0; 4];
        for word in words {
            mixed ^= u64::from_le_bytes(*word);
            for part in &mut state {
                *part ^= split_mix(&mut mixed);
            }
        }
        Self(state)
    }
}

fn split_mix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut mixed = *state;
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    mixed ^ (mixed >> 31)
}

impl Chance {
    fn next(&mut self) -> u64 {
        let [a, b, c, d] = &mut self.0;
        let number = a.wrapping_add(*d).rotate_left(23).wrapping_add(*a);
        let shifted = *b << 17;
        *c ^= *a;
        *d ^= *b;
        *b ^= *c;
        *a ^= *d;
        *c ^= shifted;
        *d = d.rotate_left(45);
        number
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn creature(seed: [u8; 32]) -> Creature {
        Creature {
            kind: "creature.wild".into(),
            version: 5,
            seed,
        }
    }

    /// The first numbers were worked out apart from this code, from the description of the two generators. If they change, a hire
    /// that goes out once more after an update of the app would be another one.
    #[test]
    fn a_seed_gives_the_same_genome_for_ever() {
        let mut seed = [0; 32];
        for (place, byte) in seed.iter_mut().enumerate() {
            *byte = u8::try_from(place).expect("below 32");
        }
        let genome = creature(seed).genome();
        assert_eq!(genome.len(), LENGTH);
        assert_eq!(genome[..16], FIRST);
    }

    const FIRST: [u8; 16] = [
        0x9d, 0x7f, 0xce, 0xde, 0x08, 0x0b, 0xf6, 0x21, 0x5f, 0x1e, 0x5c, 0x9e, 0x17, 0x86, 0x62,
        0xca,
    ];

    #[test]
    fn every_bit_of_the_seed_makes_another_creature() {
        let mut seen = std::collections::HashSet::new();
        seen.insert(creature([0; 32]).genome().to_vec());
        for bit in 0..256 {
            let mut seed = [0; 32];
            seed[bit / 8] = 1 << (bit % 8);
            assert!(seen.insert(creature(seed).genome().to_vec()), "{bit}");
        }
    }

    #[test]
    fn its_bytes_are_chance_and_its_fingerprint_can_name_a_file() {
        let one = creature([0; 32]);
        let mut counts = [0_usize; 256];
        for byte in one.genome().iter() {
            counts[usize::from(*byte)] += 1;
        }
        // 64 of each are expected.
        assert!(counts.iter().all(|count| (20..130).contains(count)));
        assert!(crate::names::is_fingerprint(&one.fingerprint()));
    }
}
