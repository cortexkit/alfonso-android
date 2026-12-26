//! The bytes of a video for Android's player, which may play it while it's still coming.
//!
//! The player asks on a thread of its own for bytes at some place, and waits until there are some. The work loop says which
//! parts are on the storage. Only those are read here, straight from the file, and nothing of a video is ever held in memory.
//!
//! When all of it is there, the file gets another name. Whoever has it open goes on reading, so it's opened once and stays open.

use std::fs::File;
use std::io::{self, ErrorKind, Read as _, Seek as _, SeekFrom};
use std::ops::Range;
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use phone_documents::FileName;
use phone_views::Millis;

use crate::clock::{Alarm, Clock, Moment};
use crate::pages::PageNumber;
use crate::work::Message;

/// What has come of [`Video::fill`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filled {
    /// So many bytes were written to the beginning, at least one.
    Bytes(usize),
    /// The video ends before this place.
    End,
    /// They aren't there yet, and the time is over. Whoever still needs them asks again.
    NotYet,
}

/// These bytes will never come: the page is closed, the video turned out to be damaged, or the phone can't store it. The page
/// says which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoIsOver;

/// The video of an open page, see [`Cores::video`](crate::Cores::video). For any thread. All copies are the same one.
#[derive(Clone)]
pub struct Video(Arc<Bytes>);

struct Bytes {
    page: PageNumber,
    clock: Arc<dyn Clock>,
    inbox: Sender<Message>,
    state: Mutex<State>,
    changed: Condvar,
}

struct State {
    /// What the page shows. `None` while it's loaded anew after its file was lost.
    now: Option<Now>,
    is_over: bool,
}

struct Now {
    size: u64,
    there: Vec<Range<u64>>,
    /// Where it lies, and by which name the core knows it, unless it's a copy of the person's own.
    path: PathBuf,
    name: Option<FileName>,
    /// Opened by the first who reads.
    file: Option<Arc<Mutex<File>>>,
}

/// How a video stands, for [`Video::stands`].
pub(crate) struct Stands {
    pub size: u64,
    pub there: Vec<Range<u64>>,
    pub path: PathBuf,
    pub name: Option<FileName>,
    /// It's the same file as before, by another name.
    pub is_the_same: bool,
}

impl Video {
    pub(crate) fn new(page: PageNumber, clock: Arc<dyn Clock>, inbox: Sender<Message>) -> Self {
        Self(Arc::new(Bytes {
            page,
            clock,
            inbox,
            state: Mutex::new(State {
                now: None,
                is_over: false,
            }),
            changed: Condvar::new(),
        }))
    }

    /// Fills `into` with the bytes from `at` on, as many as are there, and waits up to so many milliseconds for the first one.
    ///
    /// What is asked for here is loaded next. A thread that waits here can't be interrupted, so ask for a moment at a time, and
    /// ask again as long as the player still wants these bytes.
    pub fn fill(&self, into: &mut [u8], at: u64, patience: Millis) -> Result<Filled, VideoIsOver> {
        let until = self.0.clock.now().awake.saturating_add(patience);
        let mut has_asked = false;
        let mut state = self.lock();
        loop {
            if state.is_over {
                return Err(VideoIsOver);
            }
            if let Some(now) = &mut state.now {
                if at >= now.size || into.is_empty() {
                    return Ok(Filled::End);
                }
                if let Some(count) = count_at(&now.there, at, into.len()) {
                    match now.open() {
                        Ok(file) => {
                            let name = now.name.clone();
                            // The storage can be slow, and the loop never waits for it.
                            drop(state);
                            return self.read(&file, &mut into[..count], at, name);
                        }
                        // It's just getting its name, or Android has deleted it. The core finds out which.
                        Err(_) => self.is_missing(now.name.clone()),
                    }
                } else if !has_asked {
                    has_asked = true;
                    let length = into.len() as u64;
                    let _ = self
                        .0
                        .inbox
                        .send(Message::VideoNeeds(self.0.page, at, length));
                }
            }
            if self.0.clock.now().awake >= until {
                return Ok(Filled::NotYet);
            }
            state = self.wait(state, until);
        }
    }

    fn read(
        &self,
        file: &Mutex<File>,
        into: &mut [u8],
        at: u64,
        name: Option<FileName>,
    ) -> Result<Filled, VideoIsOver> {
        let mut read = || {
            let mut file = file.lock().unwrap_or_else(PoisonError::into_inner);
            file.seek(SeekFrom::Start(at))?;
            file.read_exact(into)
        };
        let read: io::Result<()> = read();
        match read {
            Ok(()) => Ok(Filled::Bytes(into.len())),
            Err(_) => {
                self.is_missing(name);
                Ok(Filled::NotYet)
            }
        }
    }

    fn is_missing(&self, name: Option<FileName>) {
        if let Some(name) = name {
            let _ = self.0.inbox.send(Message::DocumentGone(name));
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock()
    }

    fn wait<'a>(&'a self, state: MutexGuard<'a, State>, until: Millis) -> MutexGuard<'a, State> {
        // Only a clock whose time a test moves rings it.
        let bytes = Arc::downgrade(&self.0);
        let alarm = Alarm::new(move || {
            if let Some(bytes) = bytes.upgrade() {
                // With the lock, so that a thread that is about to wait can't miss it.
                drop(bytes.lock());
                bytes.changed.notify_all();
            }
        });
        let sleep = self.0.clock.sleep(Moment::Awake(until), &alarm);
        let state = match sleep {
            Some(sleep) => {
                let woken = self.0.changed.wait_timeout(state, sleep);
                woken.unwrap_or_else(PoisonError::into_inner).0
            }
            None => (self.0.changed.wait(state)).unwrap_or_else(PoisonError::into_inner),
        };
        self.0.clock.is_up(&alarm);
        state
    }

    // For the work loop

    /// The page has the video in this state now, or doesn't have it for the moment.
    pub(crate) fn stands(&self, stands: Option<Stands>) {
        let mut state = self.lock();
        let before = state.now.take();
        state.now = stands.map(|stands| {
            let file = before.filter(|_| stands.is_the_same);
            Now {
                size: stands.size,
                there: stands.there,
                path: stands.path,
                name: stands.name,
                file: file.and_then(|now| now.file),
            }
        });
        drop(state);
        self.0.changed.notify_all();
    }

    /// Nothing more comes. Everybody who waits is let go.
    pub(crate) fn is_over(&self) {
        let mut state = self.lock();
        state.is_over = true;
        state.now = None;
        drop(state);
        self.0.changed.notify_all();
    }
}

impl Bytes {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The videos of the open pages, for those who ask from outside.
#[derive(Default)]
pub(crate) struct Videos(Mutex<Option<(PageNumber, Video)>>);

impl Videos {
    pub fn of(&self, page: PageNumber) -> Option<Video> {
        let video = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let (number, video) = video.as_ref()?;
        (*number == page).then(|| video.clone())
    }

    /// At most one page is open.
    pub fn is(&self, video: Option<(PageNumber, Video)>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = video;
    }
}

impl Now {
    fn open(&mut self) -> io::Result<Arc<Mutex<File>>> {
        if let Some(file) = &self.file {
            return Ok(file.clone());
        }
        let file = File::open(&self.path)?;
        if file.metadata()?.len() < self.size {
            return Err(ErrorKind::UnexpectedEof.into());
        }
        Ok(self.file.insert(Arc::new(Mutex::new(file))).clone())
    }
}

/// So many bytes of those that are wanted can be read from there. `None` when not even the first one can.
fn count_at(there: &[Range<u64>], at: u64, wanted: usize) -> Option<usize> {
    let part = there.iter().find(|part| part.contains(&at))?;
    let left = usize::try_from(part.end - at).unwrap_or(usize::MAX);
    Some(left.min(wanted))
}
