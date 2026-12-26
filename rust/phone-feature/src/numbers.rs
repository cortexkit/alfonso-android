//! Between the ids of a crate and the numbers of its orders.

use std::collections::BTreeMap;

use crate::events::Number;

/// Gives each thing that a crate has ordered a [`Number`], and knows afterwards which one it was.
///
/// The crates have ids that nobody else can read, and some have several rows of them. So the file that joins such a crate doesn't pass
/// the ids on. It keeps one of these, over an enum with one variant for each kind of id.
///
/// ```
/// use phone_feature::Numbers;
///
/// #[derive(Clone, Debug, PartialEq)]
/// enum Its { List(u8), Details(u8) }
///
/// let mut numbers = Numbers::default();
/// let (list, details) = (numbers.give(Its::List(1)), numbers.give(Its::Details(1)));
/// assert_ne!(list, details);
/// // A watch goes on, so its number stays.
/// assert_eq!(numbers.get(list), Some(&Its::List(1)));
/// // The answer to a question ends it.
/// assert_eq!(numbers.take(details), Some(Its::Details(1)));
/// assert_eq!(numbers.take(details), None);
/// // The crate gives something up that it knows only by its own id.
/// assert_eq!(numbers.take_its(&Its::List(1)), Some(list));
/// ```
#[derive(Clone, Debug)]
pub struct Numbers<T> {
    last: u64,
    open: BTreeMap<Number, T>,
}

impl<T> Default for Numbers<T> {
    fn default() -> Self {
        let (last, open) = (0, BTreeMap::new());
        Self { last, open }
    }
}

impl<T: PartialEq> Numbers<T> {
    /// A new number for this.
    pub fn give(&mut self, its: T) -> Number {
        self.last += 1;
        let number = Number(self.last);
        self.open.insert(number, its);
        number
    }

    /// What this number is for. `None` when it's over.
    pub fn get(&self, number: Number) -> Option<&T> {
        self.open.get(&number)
    }

    /// The same, and it's over with that.
    pub fn take(&mut self, number: Number) -> Option<T> {
        self.open.remove(&number)
    }

    /// The number of this thing, which goes on. For an [`Android`](crate::Order::Android) that is forgotten: its end still comes.
    pub fn number_of(&self, its: &T) -> Option<Number> {
        let (number, _) = self.open.iter().find(|(_, one)| *one == its)?;
        Some(*number)
    }

    /// The number of this thing, which is over with that.
    pub fn take_its(&mut self, its: &T) -> Option<Number> {
        let (number, _) = self.open.iter().find(|(_, one)| *one == its)?;
        let number = *number;
        self.open.remove(&number);
        Some(number)
    }
}
