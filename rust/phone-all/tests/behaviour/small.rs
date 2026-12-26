//! The example in the toy world.

use std::collections::BTreeMap;

use phone_all::{OnSmall, Small};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{Call, ComputerKey, Facts};
use phone_small::{Order, Page};
use serde_json::{Value, json};

/// What the computers have: their rooms, by their numbers.
#[derive(Default)]
struct Computers {
    rooms: BTreeMap<ComputerKey, Vec<usize>>,
    last: usize,
    /// How often each room was ended. Twice would be a second tap that nobody has made.
    ended: BTreeMap<String, usize>,
}

impl Computers {
    fn of(&mut self, computer: &ComputerKey) -> &mut Vec<usize> {
        self.rooms.entry(computer.clone()).or_default()
    }

    fn list(rooms: &[usize]) -> Value {
        // The titles go in another order than the ids.
        let room =
            |id: &usize| json!({"id": format!("r{id}"), "title": format!("Room {}", 9 - id % 10)});
        json!({"rooms": rooms.iter().map(room).collect::<Vec<_>>()})
    }
}

impl Toy for Computers {
    type Feature = Small;

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<ComputerKey> {
        let its = dice.one_of(&facts.computers)?;
        Some(its.key.clone())
    }

    fn does(&mut self, page: &Page, dice: &mut Dice) -> Option<OnSmall> {
        if dice.once_in(4) {
            let orders = [Order::ByTitle, Order::AsItCame];
            return dice.one_of(&orders).copied().map(OnSmall::Sort);
        }
        // A tap on another room while one is under way does nothing.
        let rooms = page.rooms.as_ref().filter(|_| page.ending.is_none())?;
        Some(OnSmall::End(dice.one_of(rooms)?.id.clone()))
    }

    fn answers(&mut self, computer: &ComputerKey, _: &Call) -> Said {
        let list = Self::list(self.of(computer));
        Said::Body(list.to_string().into())
    }

    fn frame(&mut self, computer: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        let version = json!({ "version": self.of(computer) });
        Some(version.to_string().into())
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let room = params["roomId"]
            .as_str()
            .expect("it names a room")
            .to_owned();
        let rooms = self.of(computer);
        let Some(at) = rooms.iter().position(|id| format!("r{id}") == room) else {
            return Said::Refused("not_found");
        };
        rooms.remove(at);
        *self.ended.entry(room).or_default() += 1;
        Said::Body(b"{}".to_vec())
    }

    fn moves(&mut self, dice: &mut Dice) {
        let at = dice.below(3) + 1;
        self.last += 1;
        let last = self.last;
        self.of(&format!("{at:064x}").into()).push(last);
    }

    fn holds(&self, page: Option<&Page>, _: &Facts) -> Result<(), String> {
        if self.ended.values().any(|times| *times > 1) {
            return Err("a room was ended twice".to_owned());
        }
        let is_sorted = page.is_none_or(|page| {
            let titles = page
                .rooms
                .iter()
                .flat_map(|rooms| rooms.iter())
                .map(|room| &room.title);
            page.order != Order::ByTitle || titles.is_sorted()
        });
        match is_sorted {
            true => Ok(()),
            false => Err("the list isn't in the order that it names".to_owned()),
        }
    }

    fn is_right(&self, computer: &ComputerKey, page: &Page, facts: &Facts) -> Result<(), String> {
        if facts.computer_with_key(computer).is_none() {
            return Ok(());
        }
        let rooms = page.rooms.iter().flat_map(|rooms| rooms.iter());
        let mut shown: Vec<String> = rooms.map(|room| room.id.clone()).collect();
        shown.sort_unstable();
        let there = self.rooms.get(computer).into_iter().flatten();
        let mut there: Vec<String> = there.map(|id| format!("r{id}")).collect();
        there.sort_unstable();
        match page.rooms.is_some() && shown == there {
            true => Ok(()),
            false => Err(format!("{there:?} are there, and the page has {shown:?}")),
        }
    }
}

#[test]
fn the_example_keeps_every_promise() {
    run(|_| Computers::default(), 0..1_000);
}
