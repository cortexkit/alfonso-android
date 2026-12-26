//! The few small things that one feature knows and the whole app needs.
//!
//! **Each kind belongs to one feature,** which names it in [`TELLS`](crate::Feature::TELLS). The core keeps the newest of each kind for as
//! long as it lives, puts them into the [facts](crate::Facts::told) of all features, and gives them to the screens with the state of the
//! app. It knows nothing about them.

use std::sync::Arc;

use phone_views::{ComputerKey, FonsoId};
use phone_wire::PersonaIdentity;

/// Persona titles from a details reply that Setup already read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonaDetails {
    /// Whose details were read.
    pub fonso: FonsoId,
    /// The computer that answered.
    pub computer: ComputerKey,
    /// What was running at the time of the reply.
    pub active: Option<PersonaIdentity>,
    /// What was waiting at the time of the reply.
    pub pending: Option<PersonaIdentity>,
}

/// One such thing. The newest one of a kind takes the place of the last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// How technical the person is. The whole app shows more or less for it. `None` when they haven't said it.
    Technical(Option<Technical>),
    /// The computers that ask just now, over the page that is open, whether it's really the person. A change that has gone to one of them
    /// waits for the person on this phone, and not for the computer.
    Asks(Arc<[ComputerKey]>),
    /// The details replies still held by Setup, to supply titles without another read.
    Personas(Arc<[PersonaDetails]>),
}

/// The kinds of [`Told`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ToldKind {
    /// See [`Told::Technical`].
    Technical,
    /// See [`Told::Asks`].
    Asks,
    /// See [`Told::Personas`].
    Personas,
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
    /// See [`Told::Personas`].
    pub personas: Arc<[PersonaDetails]>,
}

impl Told {
    /// Its kind.
    pub fn kind(&self) -> ToldKind {
        match self {
            Self::Technical(_) => ToldKind::Technical,
            Self::Asks(_) => ToldKind::Asks,
            Self::Personas(_) => ToldKind::Personas,
        }
    }
}

impl AllTold {
    /// Takes the newest of a kind.
    pub fn hears(&mut self, told: Told) {
        match told {
            Told::Technical(level) => self.technical = level,
            Told::Asks(computers) => self.asks = computers,
            Told::Personas(personas) => self.personas = personas,
        }
    }
}
