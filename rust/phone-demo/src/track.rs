//! When things happen: as the script says, or by chance.

use phone_core::Millis;

use crate::player::Way;
use crate::world::World;

/// The longest silence that chance adds, and the longest time between two of them.
const SILENT: Millis = 40_000;
const BETWEEN: Millis = 120_000;

/// One thing that happens to a computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    /// The step with this number.
    Step(usize),
    /// It can't be reached for a while, or it can again. Only by chance; the script has steps for it.
    Cut(bool),
}

/// The times of one computer. The steps of one computer always keep their order, because each reply was made after the last
/// one. Those of two computers have nothing to do with each other.
#[derive(Debug)]
pub(crate) struct Track {
    /// The steps that haven't happened, each with its time after the one before.
    steps: std::vec::IntoIter<(usize, Millis)>,
    next_step: Option<(usize, Millis)>,
    /// Chance, and the next time that it cuts or mends the connection.
    chance: Option<(Random, Millis, bool)>,
}

impl Track {
    pub fn new(world: &World, computer: usize, way: Way) -> Self {
        let mut chance = match way {
            Way::Chance(seed) => Some(Random::new(seed.wrapping_add(computer as u64 * 7_919))),
            Way::Story | Way::Still | Way::Empty => None,
        };
        let mut last = (0, 0);
        let its = world.steps.iter().enumerate();
        let its = its.filter(|(_, step)| step.computer == computer);
        let steps: Vec<(usize, Millis)> = its
            .map(|(number, step)| {
                let gap = step.at - last.0;
                let gap = match &mut chance {
                    // From a quarter of the time to twice as much.
                    Some(random) => gap * random.between(25, 200) / 100,
                    None => gap,
                };
                last = (step.at, last.1 + gap);
                (number, last.1)
            })
            .collect();
        let mut steps = steps.into_iter();
        Self {
            next_step: steps.next(),
            steps,
            chance: chance.map(|mut random| {
                let first = random.between(1_000, BETWEEN);
                (random, first, false)
            }),
        }
    }

    /// When the next thing happens. `None` when nothing ever will.
    pub fn due(&self) -> Option<Millis> {
        let step = self.next_step.map(|(_, at)| at);
        let cut = self.chance.as_ref().map(|(_, at, _)| *at);
        step.into_iter().chain(cut).min()
    }

    /// The place of the next step in the index, or a higher number when it isn't a step. Of two things at the same moment, the lower
    /// one goes first.
    pub fn number(&self) -> usize {
        let step = self.next_step.filter(|(_, at)| Some(*at) == self.due());
        step.map_or(usize::MAX, |(number, _)| number)
    }

    /// The next thing, if it has happened by now.
    pub fn next(&mut self, now: Millis) -> Option<Event> {
        let due = self.due().filter(|due| *due <= now)?;
        if let Some((number, at)) = self.next_step
            && at == due
        {
            self.next_step = self.steps.next();
            return Some(Event::Step(number));
        }
        let (random, at, is_cut) = self.chance.as_mut()?;
        *is_cut = !*is_cut;
        *at = due + random.between(1_000, if *is_cut { SILENT } else { BETWEEN });
        Some(Event::Cut(*is_cut))
    }
}

/// Random numbers that are the same for the same seed (SplitMix64).
#[derive(Debug)]
struct Random(u64);

impl Random {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }

    fn between(&mut self, least: Millis, most: Millis) -> Millis {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^= mixed >> 31;
        least + (mixed % (most - least + 1) as u64) as Millis
    }
}
