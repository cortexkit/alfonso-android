//! Folders, short words for values, and random numbers. All names and texts are invented.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use phone_store::{Draft, Error, Field, KeyState, OpenKey, Opened, Opening, Sent, Zeroizing, open};
use phone_voice::Spoken;
use rusqlite::Connection;

pub const APP: &str = "1.0";

/// A folder of its own for one test, deleted at the end.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("phone-store-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    pub fn try_open(&self) -> Result<Opened, Error> {
        open_at(&self.0)
    }

    pub fn open(&self) -> Opened {
        self.try_open().unwrap()
    }

    /// Opens a file with SQLite alone, as somebody who tampers with it would.
    pub fn sqlite(&self, name: &str) -> Connection {
        Connection::open(self.file(name)).unwrap()
    }

    /// The names of all files in it that begin so.
    pub fn names(&self, beginning: &str) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| name.starts_with(beginning))
            .collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn open_at(folder: &Path) -> Result<Opened, Error> {
    open(Opening {
        folder,
        app_version: APP,
        fresh_cache: false,
    })
}

/// A key that every test knows.
pub fn known_key() -> OpenKey {
    OpenKey::from_unwrapped(Zeroizing::new((100..132).collect())).unwrap()
}

/// What Android would make of [`known_key`]. For these tests, any bytes will do.
pub const WRAPPED: &[u8] = b"wrapped by the phone";

/// Makes the secrets usable, as the app does after a start.
pub fn unlock(sent: &Sent) {
    match sent.key_state() {
        KeyState::None => sent.keep_key(known_key(), WRAPPED).unwrap(),
        KeyState::Wrapped(wrapped) => {
            assert_eq!(wrapped, WRAPPED);
            sent.unlock(known_key()).unwrap();
        }
        KeyState::Open => {}
    }
}

pub fn field(fonso: &str) -> Field {
    Field::Fonso(fonso.into())
}

pub fn draft(text: &str) -> Draft {
    Draft {
        text: text.into(),
        at: 1_000,
        edition: 0,
        cursor: None,
        spoken: Spoken::default(),
        answers: None,
        urgent: false,
    }
}

/// Random numbers that are the same in each run.
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }
}
