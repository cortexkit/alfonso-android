//! Numbers that nobody can guess and that never come twice.

use std::fmt;

/// Gives a feature its numbers by chance. Each feature has its own, from the start on.
///
/// **A count won't do in its place.** It begins anew with each start of the app, and a computer remembers for days under which key it
/// was asked for something.
pub struct Random(From);

enum From {
    System,
    #[cfg(feature = "world")]
    Dice(crate::world::Dice),
}

impl Random {
    /// From the system.
    pub fn system() -> Self {
        Self(From::System)
    }

    /// The same numbers for the same seed, so that a life in the toy world can be lived again.
    #[cfg(feature = "world")]
    pub(crate) fn of_a_life(seed: u64) -> Self {
        Self(From::Dice(crate::world::Dice::new(seed)))
    }

    /// New bytes, good enough for a seal.
    ///
    /// # Panics
    ///
    /// When the system has none. Nothing could be sealed then, and no change could be told from another one.
    pub fn bytes<const N: usize>(&mut self) -> [u8; N] {
        let mut bytes = [0; N];
        match &mut self.0 {
            From::System => getrandom::fill(&mut bytes).expect("the system has random numbers"),
            #[cfg(feature = "world")]
            From::Dice(dice) => {
                for eight in bytes.chunks_mut(8) {
                    let number = dice.number().to_le_bytes();
                    eight.copy_from_slice(&number[..eight.len()]);
                }
            }
        }
        bytes
    }

    /// A key that never comes twice, on no phone: 32 hex digits. For the `request_key` of a change, by which a computer knows that it's
    /// asked for the same thing again.
    pub fn key(&mut self) -> String {
        format!("{:032x}", u128::from_be_bytes(self.bytes()))
    }
}

/// Without a number.
impl fmt::Debug for Random {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Random")
    }
}
