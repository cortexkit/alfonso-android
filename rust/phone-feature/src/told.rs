//! The few small things that one feature knows and the whole app needs.
//!
//! **Each kind belongs to one feature,** which names it in [`TELLS`](crate::Feature::TELLS). The core keeps the newest of each kind for as
//! long as it lives, puts them into the [facts](crate::Facts::told) of all features, and gives them to the screens with the state of the
//! app. It knows nothing about them.

use std::sync::Arc;

use phone_views::ComputerKey;

/// One such thing. The newest one of a kind takes the place of the last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// How technical the person is. The whole app shows more or less for it. `None` when they haven't said it.
    Technical(Option<Technical>),
    /// The computers that ask just now, over the page that is open, whether it's really the person. A change that has gone to one of them
    /// waits for the person on this phone, and not for the computer.
    Asks(Arc<[ComputerKey]>),
}

/// The kinds of [`Told`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ToldKind {
    /// See [`Told::Technical`].
    Technical,
    /// See [`Told::Asks`].
    Asks,
}

/// How technical the person is, by their own word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Technical {
    /// "Everyday"
    Everyday,
    /// "Computer-savvy"
    ComputerSavvy,
    /// "Hacker"
    Hacker,
}

/// The newest of each kind. Before a feature has said anything, it's what is right when nobody knows better.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AllTold {
    /// See [`Told::Technical`].
    pub technical: Option<Technical>,
    /// See [`Told::Asks`].
    pub asks: Arc<[ComputerKey]>,
}

impl Told {
    /// Its kind.
    pub fn kind(&self) -> ToldKind {
        match self {
            Self::Technical(_) => ToldKind::Technical,
            Self::Asks(_) => ToldKind::Asks,
        }
    }
}

impl AllTold {
    /// Takes the newest of a kind.
    pub fn hears(&mut self, told: Told) {
        match told {
            Told::Technical(level) => self.technical = level,
            Told::Asks(computers) => self.asks = computers,
        }
    }
}
