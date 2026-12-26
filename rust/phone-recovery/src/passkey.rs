//! What Android is asked about passkeys, and what it can say. Both ways of this crate use it.
//!
//! All passkeys here belong to the one name [`PASSKEY_NAME`]. Each question carries an input, and the answer to it is the
//! [`LockingValue`]. The same passkey gives the same value for the same input each time, and that's what opens a file later.

use std::fmt;

use cortexkit_recovery_file::PASSKEY_RP_ID;

use crate::secrets::LockingValue;

/// The name for which every recovery passkey is made: WebAuthn's relying party.
pub const PASSKEY_NAME: &str = PASSKEY_RP_ID;

/// One question to Android, from the action to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PasskeyId(pub u64);

impl PasskeyId {
    /// For the tests of code that carries a question about a passkey. In the app, only this crate gives the numbers.
    #[doc(hidden)]
    pub fn of_a_test(number: u64) -> Self {
        Self(number)
    }
}

/// A question about a passkey.
#[derive(Clone, PartialEq, Eq)]
pub struct AskPasskey {
    /// Its number.
    pub id: PasskeyId,
    /// Which passkey.
    pub which: Which,
    /// The first input for WebAuthn's `prf`, to be passed on unchanged. It isn't a secret.
    pub input: [u8; 32],
}

/// Which passkey is asked for.
#[derive(Clone, PartialEq, Eq)]
pub enum Which {
    /// Any one for [`PASSKEY_NAME`] that is on this phone. Android shows no page when there's none.
    AnyHere,
    /// A new one, beside all that are there. Its user id has to be 32 new random bytes: with an old one Android would replace
    /// that passkey, and the files that it opens would be lost.
    New {
        /// What the password manager shows: "CortexKit recovery 3f9ca1d2".
        shown_as: String,
    },
    /// Exactly this one.
    This {
        /// Its id.
        credential: Vec<u8>,
        /// It has to be on this phone. Otherwise Android may offer another device that is near.
        only_here: bool,
    },
}

/// Without the id of the passkey.
impl fmt::Debug for Which {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AnyHere => f.write_str("AnyHere"),
            Self::New { shown_as } => write!(f, "New({shown_as:?})"),
            Self::This { only_here, .. } => write!(f, "This(only_here: {only_here})"),
        }
    }
}

/// Without the input, which only fills the line.
impl fmt::Debug for AskPasskey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AskPasskey({:?}, {:?})", self.id, self.which)
    }
}

/// How such a question has ended.
pub enum PasskeyEnd {
    /// There is a passkey, found or made.
    Passkey {
        /// Its id, as raw bytes.
        credential: Vec<u8>,
        /// What it has given.
        gave: Gave,
    },
    /// There's none that fits.
    NoneThere,
    /// The person has closed Android's page, or Android has.
    Cancelled,
    /// This phone has no passkeys at all, for example without Google's services.
    NotOnThisPhone,
    /// Anything else.
    Failed,
}

/// Only what kind of end it is.
impl fmt::Debug for PasskeyEnd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Passkey { gave, .. } => write!(f, "Passkey({gave:?})"),
            Self::NoneThere => f.write_str("NoneThere"),
            Self::Cancelled => f.write_str("Cancelled"),
            Self::NotOnThisPhone => f.write_str("NotOnThisPhone"),
            Self::Failed => f.write_str("Failed"),
        }
    }
}

/// What a passkey has given for the input.
#[derive(Debug)]
pub enum Gave {
    /// The first result.
    Value(LockingValue),
    /// No result, and it doesn't say that it can't. A passkey that was just made may only say that `prf` is enabled.
    Nothing,
    /// It says that it can't: `prf` isn't enabled.
    CannotLock,
}

impl Gave {
    /// A value that can't lock a file is none.
    pub(crate) fn checked(self) -> Self {
        match self {
            Self::Value(value) if value.output().is_none() => Self::Nothing,
            other => other,
        }
    }
}
