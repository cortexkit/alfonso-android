//! Why something couldn't be done.

use std::fmt;
use std::io;

use cortexkit_store::StoreError;
use rusqlite::ErrorCode;

/// Why something couldn't be done. After any of these, nothing of the attempted change is in the file.
///
/// None of them carries a value from the files, so all of them may be written into a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// Another store has this folder open, in this process or in another. The system takes the lock away from a process
    /// that ends, so after the end of an old process it's worth trying again.
    InUse,
    /// The phone's storage is full. What could be freed here was freed already: `cache.db` is gone by now.
    Full,
    /// The file is damaged. Close the store and [`open`](crate::open) it again, which looks at the whole file and puts it
    /// aside if it has to.
    Damaged,
    /// `sent.db` was written by a newer version of the app than this one. It's left as it is. Android never installs an
    /// older version over a newer one, so this only happens to a developer.
    NewerApp,
    /// Secrets can't be read or written yet, because [`Sent::unlock`](crate::Sent::unlock) or
    /// [`Sent::keep_key`](crate::Sent::keep_key) hasn't been called. Everything else works.
    Locked,
    /// This isn't the key that the secrets of this file were sealed with.
    WrongKey,
    /// The file has a key already, and it's never replaced: everything sealed with it would be lost.
    KeyExists,
    /// This one secret can't be opened. It is damaged, or it was sealed for another place than the one it's in. The rest
    /// of the file isn't touched by it.
    SealBroken,
    /// The words were written over an older [edition](crate::Draft::edition) of the draft than the one that is there. What the
    /// app itself has put into the field since then would be lost.
    OldEdition,
    /// The system or SQLite refused for another reason, for example a read error. It says nothing about the file being
    /// good or bad, so nothing is put aside because of it.
    System(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InUse => "another store has the folder open",
            Self::Full => "the storage is full",
            Self::Damaged => "the file is damaged",
            Self::NewerApp => "the file is from a newer version of the app",
            Self::Locked => "the key for the secrets isn't there yet",
            Self::WrongKey => "not the key of this file",
            Self::KeyExists => "the file has a key already",
            Self::SealBroken => "a sealed value can't be opened",
            Self::OldEdition => "the draft has a newer edition",
            Self::System(said) => return write!(f, "the system refused: {said}"),
        })
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        use rusqlite::Error as Sql;
        match error {
            Sql::SqliteFailure(error, _) | Sql::SqlInputError { error, .. } => match error.code {
                ErrorCode::DiskFull => Self::Full,
                ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase => Self::Damaged,
                // Without SQLite's own message, which may quote what it stumbled over.
                _ => Self::System(error.to_string()),
            },
            // Every value was written by this crate in the type it's read in.
            Sql::FromSqlConversionFailure(..)
            | Sql::IntegralValueOutOfRange(..)
            | Sql::InvalidColumnType(..)
            | Sql::Utf8Error(..)
            | Sql::QueryReturnedNoRows => Self::Damaged,
            _ => Self::System("a statement doesn't fit the database".into()),
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        if is_full(&error) {
            Self::Full
        } else {
            Self::System(error.to_string())
        }
    }
}

pub(crate) fn is_full(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded
    )
}

/// What a file is after it couldn't be opened.
///
/// An [`Error`] from our own statements has a code of SQLite behind it, so [`Error::Damaged`] is a proof and becomes
/// [`Unusable`](Self::Unusable). An error of `cortexkit-store` has no code and proves nothing; see
/// [`Refusal`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NotOpened {
    /// It can't be used, now or later.
    Unusable(Unusable),
    /// It may be fine.
    Error(Error),
}

/// Why a file can't be used at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unusable {
    Damaged,
    Foreign,
}

impl From<Error> for NotOpened {
    fn from(error: Error) -> Self {
        match error {
            Error::Damaged => Self::Unusable(Unusable::Damaged),
            error => Self::Error(error),
        }
    }
}

/// What an error of `cortexkit-store` says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// It's the fault of the phone or of another store, and says nothing about the file.
    Clear(Error),
    /// Something else, in the words of the library. **It proves nothing about the file.** A new version of the library or
    /// of SQLite can bring words that nobody here has seen.
    Unclear(String),
}

impl Refusal {
    /// The error for a caller who only wants to know that it didn't work.
    pub fn into_error(self) -> Error {
        match self {
            Self::Clear(error) => error,
            Self::Unclear(text) => Error::System(text),
        }
    }
}

/// Reads an error of `cortexkit-store`.
///
/// It hands on only the text of most errors, so those of the phone are known by the words of SQLite. When one of them
/// isn't known, the message to the person is less exact, and nothing worse happens.
impl From<StoreError> for Refusal {
    fn from(error: StoreError) -> Self {
        const OF_THE_PHONE: [&str; 6] = [
            "disk I/O error",
            "unable to open database file",
            "database is locked",
            "database table is locked",
            "out of memory",
            "interrupted",
        ];
        let text = error.to_string();
        match error {
            StoreError::Lease(_) if text.contains("lease io") => Self::Clear(Error::System(text)),
            StoreError::Lease(_) => Self::Clear(Error::InUse),
            StoreError::Io(error) => Self::Clear(error.into()),
            StoreError::StorageFull(_) => Self::Clear(Error::Full),
            _ if text.contains("database or disk is full") => Self::Clear(Error::Full),
            _ if OF_THE_PHONE.iter().any(|known| text.contains(known)) => {
                Self::Clear(Error::System(text))
            }
            _ => Self::Unclear(text),
        }
    }
}

/// Reads an error of our own statements while a file is opened. The statements are right for a file of this version, so
/// one that SQLite doesn't understand there shows that the description of the tables is damaged.
pub(crate) fn while_checking(error: rusqlite::Error) -> Error {
    use rusqlite::Error as Sql;
    let code = match &error {
        Sql::SqliteFailure(error, _) | Sql::SqlInputError { error, .. } => error.extended_code,
        _ => return error.into(),
    };
    if code & 0xff == rusqlite::ffi::SQLITE_ERROR {
        Error::Damaged
    } else {
        error.into()
    }
}
