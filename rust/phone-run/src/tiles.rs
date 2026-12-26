//! A grid over the picture that finds what is on the screen without looking at everything.

use std::collections::BTreeMap;

use crate::{
    picture::{Ground, Line},
    places::Rect,
    rows::Card,
};

/// The side of a tile. A phone's screen meets four of them at the size at which the cards are read.
const SIDE: f32 = 1024.0;

/// What stands where, in squares. A square in which nothing stands has no tile.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tiles(BTreeMap<(u32, u32), Seen>);

/// Some of the things in a picture, by their places in its lists, each once and in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// Of the cards.
    pub cards: Vec<u32>,
    /// Of the lines.
    pub lines: Vec<u32>,
    /// Of the grounds.
    pub grounds: Vec<u32>,
}

impl Tiles {
    /// The length of a side of each square.
    pub const SIDE: f32 = SIDE;

    pub(crate) fn of(cards: &[Card], lines: &[Line], grounds: &[Ground]) -> Self {
        let mut tiles = Self::default();
        for (at, card) in (0..).zip(cards) {
            tiles.put(card.place, |tile| tile.cards.push(at));
        }
        for (at, line) in (0..).zip(lines) {
            tiles.put(line.bounds(), |tile| tile.lines.push(at));
        }
        for (at, ground) in (0..).zip(grounds) {
            tiles.put(ground.place, |tile| tile.grounds.push(at));
        }
        tiles
    }

    fn put(&mut self, place: Rect, mut into: impl FnMut(&mut Seen)) {
        let (from, to) = squares(place);
        for row in from.0..=to.0 {
            for column in from.1..=to.1 {
                into(self.0.entry((row, column)).or_default());
            }
        }
    }

    /// Each tile, by its row and its column.
    pub fn iter(&self) -> impl Iterator<Item = (u32, u32, &Seen)> {
        (self.0.iter()).map(|((row, column), seen)| (*row, *column, seen))
    }

    /// What stands in the squares that this part meets, and so all that it shows and a little more.
    pub(crate) fn near(&self, part: Rect) -> Seen {
        let (from, to) = squares(part);
        let mut near = Seen::default();
        let rows = self.0.range((from.0, 0)..=(to.0, u32::MAX));
        for (_, tile) in rows.filter(|((_, column), _)| (from.1..=to.1).contains(column)) {
            near.cards.extend(&tile.cards);
            near.lines.extend(&tile.lines);
            near.grounds.extend(&tile.grounds);
        }
        for all in [&mut near.cards, &mut near.lines, &mut near.grounds] {
            all.sort_unstable();
            all.dedup();
        }
        near
    }
}

/// The squares that a place meets, from and to, each as row and column. What is outside of the picture counts to its edge.
fn squares(place: Rect) -> ((u32, u32), (u32, u32)) {
    let square = |at: f32| (at / SIDE) as u32;
    (
        (square(place.top), square(place.left)),
        (square(place.bottom()), square(place.right())),
    )
}
