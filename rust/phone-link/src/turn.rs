//! What every rule needs while one event is handled: the time, chance, new numbers, and the list of actions.

use crate::events::{Action, Millis};

pub(crate) const SECOND: Millis = 1_000;
pub(crate) const MINUTE: Millis = 60 * SECOND;

/// One call of the keeper.
#[derive(Clone, Debug)]
pub(crate) struct Turn {
    pub now: Millis,
    pub wake: Option<Millis>,
    pub actions: Vec<Action>,
    chance: u64,
    last_number: u64,
}

impl Turn {
    pub fn new(seed: u64) -> Self {
        Self {
            now: Millis::MIN,
            wake: None,
            actions: Vec::new(),
            chance: seed,
            last_number: 0,
        }
    }

    /// Whether this moment has come. If it hasn't, the keeper wants to be woken then.
    ///
    /// Every rule with a wait asks here. So the keeper can't wait for something without being woken for it, and is
    /// never woken for something that no rule waits for.
    pub fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    pub fn act(&mut self, action: Action) {
        self.actions.push(action);
    }

    /// A number that was never used before.
    pub fn number(&mut self) -> u64 {
        self.last_number += 1;
        self.last_number
    }

    /// The wait after so many tries that led to nothing: a second, then twice as long each time, up to `longest`.
    ///
    /// Chance makes it up to a tenth shorter or longer, so that the phones of a computer that has just come back don't
    /// all knock at the same moment. It's never longer than `longest`, because that is how old something may get.
    pub fn wait(&mut self, tries: u32, longest: Millis) -> Millis {
        let doubled = SECOND << tries.saturating_sub(1).min(16);
        let percent = 90 + (self.random() % 21) as Millis;
        (doubled.min(longest) * percent / 100).min(longest)
    }

    /// SplitMix64. It needs to be neither secret nor good, only different from phone to phone.
    fn random(&mut self) -> u64 {
        self.chance = self.chance.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.chance;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }
}
