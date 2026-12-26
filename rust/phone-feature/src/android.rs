//! Android's own pages for a feature: a passkey, a new file, and a file that the person chooses.

use std::fmt;
use std::sync::Arc;

use phone_recovery::AskPasskey;
use zeroize::Zeroizing;

/// Bytes that overwrite themselves, for what a passkey gives and for whole files.
///
/// All copies share one place in memory, and the last one overwrites it. **Let go of the event as soon as you have used it.** The debug
/// text doesn't even say how many there are.
#[derive(Clone, PartialEq, Eq)]
pub struct WipedBytes(Arc<Zeroizing<Vec<u8>>>);

impl WipedBytes {
    /// Takes these bytes over. No other copy of them may stay behind.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Arc::new(Zeroizing::new(bytes)))
    }

    /// The bytes. Whoever copies them has to wipe the copy.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// Nothing of them.
impl fmt::Debug for WipedBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WipedBytes(..)")
    }
}

/// Which of Android's pages to open.
#[derive(Clone, PartialEq, Eq)]
pub enum AskAndroid {
    /// Ask for a passkey, or have one made, with an input to which it answers with a value. The [number](AskPasskey::id) in it is
    /// the feature's own; the one that counts here is that of the order.
    Passkey(AskPasskey),
    /// Let the person choose where a new file goes, and write it there.
    SaveFile {
        /// The name that the dialog begins with.
        name: String,
        /// All of the file.
        bytes: WipedBytes,
    },
    /// Let the person choose a file, and read it.
    OpenFile {
        /// The most bytes that it can have. **One more is read at most,** and by that one the feature knows that the file is too long.
        most: usize,
    },
}

/// Without the file and its name.
impl fmt::Debug for AskAndroid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Passkey(ask) => write!(f, "Passkey({ask:?})"),
            Self::SaveFile { .. } => f.write_str("SaveFile(..)"),
            Self::OpenFile { most } => write!(f, "OpenFile(up to {most} bytes)"),
        }
    }
}

/// How one of Android's pages has ended.
#[derive(Clone, PartialEq, Eq)]
pub enum AndroidEnd {
    /// There's a passkey, found or made.
    Passkey {
        /// Its id, as raw bytes.
        credential: Vec<u8>,
        /// What it has given for the input.
        gave: PasskeyGave,
    },
    /// There's no passkey that fits.
    NoneThere,
    /// This phone has no passkeys at all, for example without Google's services.
    NotOnThisPhone,
    /// Every byte is written, and the file was closed without an error.
    Saved,
    /// The bytes of the chosen file.
    Opened(WipedBytes),
    /// The person has closed the page, or Android has, or it was never shown.
    Cancelled,
    /// Anything else. A file that was begun is deleted again.
    Failed,
}

/// What a passkey has given for an input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PasskeyGave {
    /// The first result of WebAuthn's `prf`.
    Value(WipedBytes),
    /// No result, and it doesn't say that it can't. A passkey that was just made may only say that `prf` is enabled.
    Nothing,
    /// It says that it can't: `prf` isn't enabled.
    CannotLock,
}

/// Only which end it is.
impl fmt::Debug for AndroidEnd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Passkey { gave, .. } => write!(f, "Passkey({gave:?})"),
            Self::NoneThere => f.write_str("NoneThere"),
            Self::NotOnThisPhone => f.write_str("NotOnThisPhone"),
            Self::Saved => f.write_str("Saved"),
            Self::Opened(_) => f.write_str("Opened(..)"),
            Self::Cancelled => f.write_str("Cancelled"),
            Self::Failed => f.write_str("Failed"),
        }
    }
}

/// The kind of page that was asked for, without what was asked. The core remembers no more than this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(hidden)]
pub enum AndroidKind {
    Passkey,
    SaveFile,
    OpenFile,
}

impl AskAndroid {
    #[doc(hidden)]
    pub fn kind(&self) -> AndroidKind {
        match self {
            Self::Passkey(_) => AndroidKind::Passkey,
            Self::SaveFile { .. } => AndroidKind::SaveFile,
            Self::OpenFile { .. } => AndroidKind::OpenFile,
        }
    }
}

impl AndroidKind {
    /// An end that belongs to another page is a mistake of whoever has answered. A feature must never take a file for saved because of it.
    pub fn checked(self, end: AndroidEnd) -> AndroidEnd {
        let fits = match end {
            AndroidEnd::Passkey { .. } | AndroidEnd::NoneThere | AndroidEnd::NotOnThisPhone => {
                self == Self::Passkey
            }
            AndroidEnd::Saved => self == Self::SaveFile,
            AndroidEnd::Opened(_) => self == Self::OpenFile,
            AndroidEnd::Cancelled | AndroidEnd::Failed => true,
        };
        if fits { end } else { AndroidEnd::Failed }
    }
}
