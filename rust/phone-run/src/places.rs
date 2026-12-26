//! From the arrangement to places on the screen, in density-independent pixels at the size at which the cards are read.

use std::collections::BTreeSet;

use crate::layout::{Layout, Spot};

/// A card at the usual size of the text. Two of them and their ground fit side by side on a screen that is 360 wide.
const CARD: (f64, f64) = (164.0, 84.0);

/// Between two cards side by side.
const COLUMN_GAP: f64 = 14.0;

/// Between two rows.
const ROW_GAP: f64 = 40.0;

/// Above the cards of a ground, for its name.
const NAME: f64 = 28.0;

/// The ground above and below its cards.
const AROUND: f64 = 8.0;

/// The ground beside its cards. It's narrower, so that two grounds side by side don't touch.
const BESIDE: f64 = 6.0;

/// The largest text for which the cards grow, in percent. From there on the person zooms.
pub(crate) const LARGEST_TEXT: u16 = 160;

/// A place in the picture. Its left upper corner is 0, 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// From the left.
    pub x: f32,
    /// From the top.
    pub y: f32,
}

/// A rectangle in the picture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    /// Its left edge.
    pub left: f32,
    /// Its upper edge.
    pub top: f32,
    /// Its width.
    pub width: f32,
    /// Its height.
    pub height: f32,
}

impl Rect {
    /// Its right edge.
    pub fn right(&self) -> f32 {
        self.left + self.width
    }

    /// Its lower edge.
    pub fn bottom(&self) -> f32 {
        self.top + self.height
    }

    /// Its middle.
    pub fn middle(&self) -> Point {
        Point {
            x: self.left + self.width / 2.0,
            y: self.top + self.height / 2.0,
        }
    }

    /// Whether this point is in it.
    pub fn has(&self, point: Point) -> bool {
        (self.left..=self.right()).contains(&point.x)
            && (self.top..=self.bottom()).contains(&point.y)
    }

    /// Whether the two have something in common, if only an edge.
    pub fn meets(&self, other: &Self) -> bool {
        self.left <= other.right()
            && other.left <= self.right()
            && self.top <= other.bottom()
            && other.top <= self.bottom()
    }

    /// How far it is from this point, squared. 0 for a point in it.
    pub(crate) fn distance(&self, from: Point) -> f32 {
        let x = (self.left - from.x).max(from.x - self.right()).max(0.0);
        let y = (self.top - from.y).max(from.y - self.bottom()).max(0.0);
        x * x + y * y
    }
}

/// Puts an arrangement on the screen.
pub(crate) struct Places {
    card: (f64, f64),
    name: f64,
    left: f64,
    /// The upper edge of the cards in each row.
    tops: Vec<f64>,
    pub size: (f32, f32),
}

impl Places {
    /// `text` is the size of the person's text in percent.
    pub(crate) fn of(layout: &Layout, text: u16) -> Self {
        let scale = f64::from(text.clamp(100, LARGEST_TEXT)) / 100.0;
        let card = (CARD.0 * scale, CARD.1 * scale);
        let name = NAME * scale;
        let named: BTreeSet<usize> = (layout.regions.iter())
            .map(|region| region.first_row)
            .collect();
        let mut names = 0.0;
        let tops: Vec<f64> = (0..layout.rows.len())
            .map(|row| {
                if named.contains(&row) {
                    names += name;
                }
                row as f64 * (card.1 + ROW_GAP) + names
            })
            .collect();
        let (beside, around) = if layout.regions.is_empty() {
            (0.0, 0.0)
        } else {
            (BESIDE, AROUND)
        };
        let height = tops.last().map_or(0.0, |last| last + card.1 + around);
        let width = if tops.is_empty() {
            0.0
        } else {
            layout.width * (card.0 + COLUMN_GAP) + card.0 + 2.0 * beside
        };
        Self {
            card,
            name,
            left: beside,
            tops,
            size: (width as f32, height as f32),
        }
    }

    fn corner(&self, spot: Spot) -> (f64, f64) {
        let x = spot.x * (self.card.0 + COLUMN_GAP) + self.left;
        (x, self.tops[spot.row])
    }

    pub(crate) fn card(&self, spot: Spot) -> Rect {
        let (x, y) = self.corner(spot);
        rect(x, y, self.card.0, self.card.1)
    }

    /// The middle of what stands at this place of a row.
    pub(crate) fn middle(&self, x: f64) -> f32 {
        (x * (self.card.0 + COLUMN_GAP) + self.left + self.card.0 / 2.0) as f32
    }

    pub(crate) fn ground(&self, region: &crate::grounds::Region) -> Rect {
        let corner = |x, row| self.corner(Spot { row, x });
        let first = corner(region.left, region.first_row);
        let last = corner(region.right, region.last_row);
        rect(
            first.0 - BESIDE,
            first.1 - self.name,
            last.0 - first.0 + self.card.0 + 2.0 * BESIDE,
            last.1 - first.1 + self.card.1 + self.name + AROUND,
        )
    }

    /// A line as the four points of a cubic curve: where it begins, two points towards which it leaves and arrives straight
    /// down, and where it ends.
    pub(crate) fn line(&self, from: Spot, to: Spot) -> [Point; 4] {
        let (from, to) = (self.corner(from), self.corner(to));
        let from = (from.0 + self.card.0 / 2.0, from.1 + self.card.1);
        let to = (to.0 + self.card.0 / 2.0, to.1);
        let bend = ((to.1 - from.1).abs() / 2.0).max(16.0);
        [
            point(from.0, from.1),
            point(from.0, from.1 + bend),
            point(to.0, to.1 - bend),
            point(to.0, to.1),
        ]
    }
}

fn point(x: f64, y: f64) -> Point {
    Point {
        x: x as f32,
        y: y as f32,
    }
}

fn rect(left: f64, top: f64, width: f64, height: f64) -> Rect {
    Rect {
        left: left as f32,
        top: top as f32,
        width: width as f32,
        height: height as f32,
    }
}
