//! The thread that reads documents and works on their texts: the version that is on the screen, and earlier ones.
//!
//! A document can have eight megabytes. To check it, to lay it out and to compare two of them takes a slow phone seconds, and
//! neither the work loop nor the storage may wait so long. There is at most one such thread, and only as long as it has
//! something to do.

use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use phone_documents::{LaidOut, Markdown, Plain, Seen};
use phone_notes::{CannotShow, Changes, LineRows, Sheet, Text, VersionNote, changes_since};

use crate::notes::{ShownText, VersionShows};
use crate::pages::PageNumber;
use crate::work::Message;

/// The folder of finished documents in Android's cache folder for the app.
const FOLDER: &str = "documents";
/// The app doesn't show longer texts, so nobody writes a note on one.
const LONGEST: u64 = 8 * 1024 * 1024;

/// A document as it's drawn, for more than one thread.
pub(crate) type Laid = Arc<dyn LaidOut + Send + Sync>;

/// Something for the reader. Each gets one [`Done`].
pub(crate) enum Job {
    /// Read the version that is on the screen, and lay it out.
    Open(PageNumber, ShownText),
    /// Make the rows of an earlier version.
    Version(Box<VersionJob>),
}

pub(crate) struct VersionJob {
    pub page: PageNumber,
    pub sheet: Sheet,
    pub from: From,
    pub shows: VersionShows,
    /// The version that is on the screen, to compare with.
    pub now: Option<Text>,
    /// Nobody waits for it any more.
    pub is_over: Arc<AtomicBool>,
}

/// Where an earlier version comes from.
pub(crate) enum From {
    /// These bytes were loaded, and nobody has looked at them yet.
    Loaded(Vec<u8>),
    Checked(Text),
}

/// What became of a [`Job`].
pub(crate) enum Done {
    Opened(PageNumber, ShownText, Option<(Text, Laid)>),
    Version(Box<VersionDone>),
}

pub(crate) struct VersionDone {
    pub page: PageNumber,
    pub is_over: Arc<AtomicBool>,
    /// The checked text, so that it's loaded only once.
    pub text: Option<Text>,
    pub made: Result<Made, CannotShow>,
}

/// The rows of an earlier version.
pub(crate) enum Made {
    AsItWas(Option<LineRows>, Vec<VersionNote>),
    Changes(Changes),
}

/// Does the jobs. It belongs to the thread.
#[derive(Clone)]
pub(crate) struct Reader {
    folder: PathBuf,
}

impl Reader {
    pub fn below(cache_folder: &Path) -> Self {
        Self {
            folder: cache_folder.join(FOLDER),
        }
    }

    pub fn work(&self, job: Job) -> Done {
        match job {
            Job::Open(page, shown) => {
                let opened = catch_unwind(AssertUnwindSafe(|| self.open(&shown)));
                // The library that lays out can have a mistake. It costs the notes on this one document.
                Done::Opened(page, shown, opened.unwrap_or(None))
            }
            Job::Version(job) => {
                let VersionJob { page, is_over, .. } = &*job;
                let (page, is_over) = (*page, is_over.clone());
                let (text, made) = make(*job);
                Done::Version(Box::new(VersionDone {
                    page,
                    is_over,
                    text,
                    made,
                }))
            }
        }
    }

    fn open(&self, shown: &ShownText) -> Option<(Text, Laid)> {
        // Whoever names a file can't lead out of the folder.
        let is_a_name = !shown.file.is_empty()
            && Path::new(&*shown.file).file_name() == Some(shown.file.as_ref().as_ref());
        let path = self.folder.join(&*shown.file);
        if !is_a_name || fs::metadata(&path).ok()?.len() > LONGEST {
            return None;
        }
        let bytes = fs::read(path).ok()?;
        let seen = Seen::read(&mut &*bytes).ok()?;
        if *seen.sha256() != *shown.version {
            return None;
        }
        let text: Arc<str> = String::from_utf8(bytes).ok()?.into();
        let laid: Laid = match shown.is_markdown {
            true => Arc::new(Markdown::new(text.clone())),
            false => Arc::new(Plain::new(text.clone())),
        };
        Some((Text::new(shown.version.clone(), text), laid))
    }
}

fn make(job: VersionJob) -> (Option<Text>, Result<Made, CannotShow>) {
    let VersionJob {
        sheet,
        from,
        shows,
        now,
        is_over,
        ..
    } = job;
    let text = match from {
        From::Checked(text) => text,
        From::Loaded(bytes) => match sheet.check(bytes) {
            Ok(text) => text,
            Err(why) => return (None, Err(why)),
        },
    };
    let made = match (shows, now) {
        (VersionShows::Changes, Some(now)) => {
            let changes = changes_since(&text, &now, || is_over.load(Ordering::Relaxed));
            // Nobody waits for one that was broken off, so its reason is never seen.
            changes.map_or(Err(CannotShow::Interrupted), |it| Ok(Made::Changes(it)))
        }
        (VersionShows::Changes, None) => Err(CannotShow::Interrupted),
        (VersionShows::AsItWas, _) => {
            let was = sheet.as_it_was(&text);
            Ok(Made::AsItWas(was.lines, was.notes))
        }
    };
    (Some(text), made)
}

/// Begins the thread, which does all jobs that come until nobody can send any more. Says whether there is one.
pub(crate) type Begin = Box<dyn FnMut(Receiver<Job>) -> bool + Send>;

/// The loop's side of the thread.
pub(crate) struct Desk {
    begin: Begin,
    inbox: Sender<Message>,
    jobs: Option<Sender<Job>>,
    /// So many jobs were given and haven't ended.
    open: usize,
}

impl Desk {
    pub fn new(begin: Begin, inbox: Sender<Message>) -> Self {
        Self {
            begin,
            inbox,
            jobs: None,
            open: 0,
        }
    }

    pub fn give(&mut self, job: Job) {
        if self.jobs.is_none() {
            let (jobs, to_do) = channel();
            self.jobs = (self.begin)(to_do).then_some(jobs);
        }
        self.open += 1;
        let left = match &self.jobs {
            Some(jobs) => jobs.send(job).err().map(|error| error.0),
            None => Some(job),
        };
        // The phone is out of threads. The person can try it again.
        let done = left.map(|job| match job {
            Job::Open(page, shown) => Done::Opened(page, shown, None),
            Job::Version(job) => Done::Version(Box::new(VersionDone {
                page: job.page,
                is_over: job.is_over,
                text: None,
                made: Err(CannotShow::Interrupted),
            })),
        });
        if let Some(done) = done {
            let _ = self.inbox.send(Message::HasRead(done));
        }
    }

    /// A job has ended. The thread goes when nothing is left for it.
    pub fn is_done(&mut self) {
        self.open = self.open.saturating_sub(1);
        if self.open == 0 {
            self.jobs = None;
        }
    }
}
