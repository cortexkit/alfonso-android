//! The folder of documents, and the thread that alone changes anything in it.
//!
//! It's `documents` in Android's cache folder, with the finished files, the unfinished ones (`<number>.part`), and nothing
//! else. What is known of each finished one stands in its note in `cache.db`. Both are changed only here, one order after the
//! other, so neither can get ahead of the other.
//!
//! # What an end of the app leaves behind
//!
//! | It ends | At the next start |
//! |---|---|
//! | while pieces are being written | an unfinished file, which has no note and is deleted |
//! | between the name and the note | a whole file without a note, which is deleted, too |
//! | while files are being deleted | a file without a note or a note without its file. Both go |
//!
//! A file gets its name only after its bytes were given to the storage for good (`fsync`), so no name ever stands for half a
//! document, not even after an empty battery. A page hears of a file when it has its name and its note.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use phone_documents::{
    Bytes as _, Confirmed, Contents, FileName, FoundFile, Note, Order, Seen, Stored, Write, WriteId,
};
use phone_store::Cache;

use super::is_a_name;
use super::reading::Bytes;
use crate::storage_page::Round;
use crate::storing::bytes_in;

/// The longest file that is read into memory as a whole. The rules ask only for lists of pages in this way and refuse longer ones
/// before.
const READ_AT_ONCE: u64 = 1024 * 1024;

/// The folder below Android's cache folder for the app.
pub(crate) const FOLDER: &str = "documents";

/// Where the notes are. The thread of the storage opens and closes `cache.db`, and here it's only lent.
///
/// While it's closed, nothing can be changed in the folder. So whoever closes it can empty the folder afterwards, and nothing
/// comes back.
#[derive(Clone, Default)]
pub(crate) struct Shelf(Arc<Mutex<Option<Arc<Cache>>>>);

impl Shelf {
    pub fn opens(&self, notes: Arc<Cache>) {
        *self.lock() = Some(notes);
    }

    /// Waits until the order that is being done is done. Nobody has `cache.db` from here any more then.
    pub fn closes(&self) {
        *self.lock() = None;
    }

    fn lock(&self) -> MutexGuard<'_, Option<Arc<Cache>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Something for the thread of the folder. Each gets one [`Done`].
pub(crate) enum Job {
    /// Say what is there. It comes before everything else.
    Look,
    /// Do this order of the rules, which is about files.
    Do(Box<Order>),
    /// Say how many bytes are free on the phone.
    Free,
    /// Somebody couldn't read this file. If that's so, the rules have to hear of it.
    Check(FileName),
    /// Say how much room the folder takes, in this round.
    Count(Round),
}

/// What became of a [`Job`].
pub(crate) enum Done {
    /// All files, all notes, and which pages may run fully.
    Found(Vec<FoundFile>, Vec<(String, Note)>, Confirmed),
    /// The answer to a write.
    Stored(WriteId, bool),
    /// The answer to an [`Order::Read`]. The other orders have none.
    Read(WriteId, Option<Contents>),
    /// `None` when the system doesn't say it.
    Free(Option<u64>),
    /// The answer to a [`Job::Check`]: whether this file isn't there, or isn't what it was.
    Checked {
        name: FileName,
        is_gone: bool,
    },
    /// The answer to a [`Job::Count`]. `None` when nobody could look.
    Counted(Round, Option<u64>),
    Nothing,
}

impl Job {
    /// What it comes to when the phone has no thread for it.
    pub fn is_not_done(&self) -> Done {
        match self {
            // What lies there is found again at the next start.
            Self::Look => Done::Found(Vec::new(), Vec::new(), Confirmed::default()),
            Self::Free => Done::Free(None),
            Self::Count(round) => Done::Counted(*round, None),
            Self::Check(name) => Done::Checked {
                name: Arc::clone(name),
                is_gone: false,
            },
            Self::Do(order) => match (&**order, number_of(order)) {
                (Order::Read(number, _), _) => Done::Read(*number, None),
                (_, Some(number)) => Done::Stored(number, false),
                (_, None) => Done::Nothing,
            },
        }
    }
}

fn number_of(order: &Order) -> Option<WriteId> {
    match order {
        Order::Write(write) => Some(write.number),
        Order::Keep { number, .. } => Some(*number),
        _ => None,
    }
}

/// Does the jobs. There is one for each core, whichever thread it has just now.
pub(crate) struct Folder {
    path: PathBuf,
    shelf: Shelf,
    /// The unfinished files. Their writes come one after the other, so each stays open until it has its name or goes.
    unfinished: HashMap<FileName, File>,
    /// For tests: the storage takes nothing.
    pub is_full: bool,
    /// For tests: `cache.db` takes no note.
    pub takes_no_notes: bool,
    /// For tests: so many bytes are free.
    pub free: Option<u64>,
}

impl Folder {
    pub fn below(cache_folder: &Path, shelf: Shelf) -> Self {
        Self {
            path: cache_folder.join(FOLDER),
            shelf,
            unfinished: HashMap::new(),
            is_full: false,
            takes_no_notes: false,
            free: None,
        }
    }

    pub fn work(&mut self, job: Job) -> Done {
        let shelf = self.shelf.clone();
        let notes = shelf.lock();
        let Some(notes) = &*notes else {
            return job.is_not_done();
        };
        match job {
            Job::Look => {
                // Without it, the person is asked again.
                let run_fully = Confirmed::new(notes.run_fully().unwrap_or_default());
                Done::Found(self.list(), read(notes), run_fully)
            }
            Job::Do(order) => self.does(*order, notes),
            Job::Count(round) => Done::Counted(round, Some(bytes_in(&self.path))),
            Job::Free => Done::Free(self.free.or_else(|| free_at(&self.path))),
            Job::Check(name) => Done::Checked {
                is_gone: is_a_name(&name) && !self.is_good(&name),
                name,
            },
        }
    }

    /// Everything that is in the folder. Only the names and the lengths are looked at.
    fn list(&self) -> Vec<FoundFile> {
        let Ok(entries) = fs::read_dir(&self.path) else {
            return Vec::new();
        };
        let found = entries.flatten().filter_map(|entry| {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                // Nothing here writes such a name, and nobody could ask to have it deleted.
                let _ = fs::remove_file(entry.path());
                return None;
            };
            let bytes = entry.metadata().map_or(0, |about| about.len());
            Some(FoundFile { name, bytes })
        });
        found.collect()
    }

    fn does(&mut self, order: Order, notes: &Cache) -> Done {
        let number = number_of(&order);
        let done = match order {
            Order::Read(number, file) => return Done::Read(number, self.contents(&file).ok()),
            // If it can't be stored, the page runs fully until the app ends, and the person is asked again after that.
            Order::RunFully(list) => notes.keep_run_fully(list.bytes()).map_err(refused),
            Order::Write(write) => self.write(write, notes),
            Order::Lengthen(file, length) => (self.file(&file)).and_then(|its| its.set_len(length)),
            Order::Keep {
                file, name, note, ..
            } => self.keep(&file, &name, &note, notes),
            // The order in which files go is all that a lost note costs here.
            Order::Note(name, note) => put(notes, &name, &note),
            Order::Delete(names) => {
                self.delete(&names);
                notes.delete_document_notes(&names).map_err(refused)
            }
            Order::DeleteEverything => {
                self.unfinished.clear();
                clear(&self.path);
                notes.delete_all_document_notes().map_err(refused)
            }
            // The rest is for others.
            _ => Ok(()),
        };
        match number {
            Some(number) => Done::Stored(number, done.is_ok()),
            None => Done::Nothing,
        }
    }

    fn write(&mut self, write: Write, notes: &Cache) -> io::Result<()> {
        if self.is_full {
            return Err(ErrorKind::StorageFull.into());
        }
        let mut file = self.file(&write.file)?;
        file.seek(SeekFrom::Start(write.at))?;
        file.write_all(&write.bytes)?;
        match write.keep {
            Some((name, note)) => self.keep(&write.file, &name, &note, notes),
            None => Ok(()),
        }
    }

    /// The unfinished file of this name. The first one who asks for it makes it, and whatever lay there is gone.
    fn file(&mut self, name: &FileName) -> io::Result<&File> {
        if !self.unfinished.contains_key(name) {
            let path = self.path.join(&**name);
            let open = || {
                let mut options = OpenOptions::new();
                options.write(true).create(true).truncate(true).open(&path)
            };
            let file = open().or_else(|error| match error.kind() {
                // It's the first document, or Android has deleted the folder along with everything in it.
                ErrorKind::NotFound => fs::create_dir_all(&self.path).and_then(|()| open()),
                _ => Err(error),
            })?;
            self.unfinished.insert(Arc::clone(name), file);
        }
        Ok(&self.unfinished[name])
    }

    /// Gives a whole file its name, and stores its note.
    fn keep(
        &mut self,
        file: &FileName,
        name: &FileName,
        note: &Note,
        notes: &Cache,
    ) -> io::Result<()> {
        let open = self.unfinished.get(file).ok_or(ErrorKind::NotFound)?;
        open.sync_all()?;
        let path = self.path.join(&**name);
        let was_there = path.exists();
        fs::rename(self.path.join(&**file), &path)?;
        self.unfinished.remove(file);
        let is_stored = match self.takes_no_notes {
            true => Err(ErrorKind::StorageFull.into()),
            false => put(notes, name, note),
        };
        is_stored.inspect_err(|_| {
            // One that was there before has its own note, and somebody may be looking at it.
            if !was_there {
                let _ = fs::remove_file(&path);
            }
        })
    }

    fn contents(&self, file: &Stored) -> io::Result<Contents> {
        let mut bytes = match file {
            Stored::Folder(name) => Bytes::open(&self.path.join(&**name)),
            Stored::Own(path) => Bytes::open(Path::new(&**path)),
            Stored::Memory => Err(ErrorKind::NotFound.into()),
        }?;
        let length = bytes.len();
        if length > READ_AT_ONCE {
            return Err(ErrorKind::FileTooLarge.into());
        }
        let mut contents = vec![0; length as usize];
        bytes.read(0, &mut contents)?;
        Ok(Contents(contents))
    }

    fn delete(&mut self, names: &[FileName]) {
        for name in names {
            self.unfinished.remove(name);
            let path = self.path.join(&**name);
            // One that can't be deleted now is found at the next start.
            if fs::remove_file(&path).is_err() && path.is_dir() {
                let _ = fs::remove_dir_all(&path);
            }
        }
    }

    /// Whether this file can be read from its beginning to its end, and is the document that its name says. Two views can say
    /// that they couldn't read it, and by the time of the second word it may be there again.
    fn is_good(&self, name: &str) -> bool {
        let seen = Bytes::open(&self.path.join(name)).and_then(|mut bytes| Seen::read(&mut bytes));
        // The name of a small picture says nothing about its bytes.
        seen.is_ok_and(|seen| name.contains(['-', '.']) || seen.sha256() == name)
    }
}

fn read(notes: &Cache) -> Vec<(String, Note)> {
    // Without them, all files are loaded again when somebody wants them.
    let notes = notes.document_notes().unwrap_or_default().into_iter();
    notes.map(|(name, note)| (name, Note::new(note))).collect()
}

fn put(notes: &Cache, name: &str, note: &Note) -> io::Result<()> {
    (notes.keep_document_note(name, note.bytes())).map_err(refused)
}

fn refused(error: phone_store::Error) -> io::Error {
    io::Error::other(error.to_string())
}

/// Empties a folder. What can't be deleted now goes at the next start.
pub(crate) fn clear(path: &Path) {
    let _ = fs::remove_dir_all(path);
}

/// How many bytes an app can still write there.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn free_at(path: &Path) -> Option<u64> {
    // Before the first document there's only the folder above.
    let about = rustix::fs::statvfs(path)
        .or_else(|error| path.parent().map_or(Err(error), rustix::fs::statvfs))
        .ok()?;
    about.f_bavail.checked_mul(about.f_frsize)
}

/// Only tests run here.
#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn free_at(_path: &Path) -> Option<u64> {
    None
}
