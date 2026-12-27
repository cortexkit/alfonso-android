//! The drawing thread: when there is one, what it gets to do, and what it says.
//!
//! There is at most one, and only as long as it has something to do. The work loop ends it when everything that it was given
//! is done. When the loop itself ends, the thread finishes the picture it's busy with, writes nothing any more, and goes.
//!
//! Everything about the files is done here, one after the other. So a file that has to go is gone before another picture is
//! written under the same name.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use phone_pictures::{Color, Drawing, Drawn, Event, FileName, Fingerprint, Genome};

use super::drawing::Painter;
use super::folder::Folder;
use crate::kotlin::Note;
use crate::storage_page::Round;
use crate::work::Message;

/// Something for the drawing thread. Each gets one [`Done`].
#[derive(Debug)]
pub(crate) enum Job {
    /// Draw this and write it.
    Draw(Drawing),
    /// Work out this color.
    FindColor {
        fingerprint: Fingerprint,
        genome: Genome,
        kind: Arc<str>,
        version: u32,
    },
    Delete(Vec<FileName>),
    /// Somebody couldn't read this file. If it isn't a whole picture, delete what is there.
    Check(FileName),
    /// Say how much room all pictures take, in this round.
    Count(Round),
}

/// What became of a [`Job`].
#[derive(Debug, Default)]
pub(crate) struct Done {
    /// For whoever decides about the pictures.
    pub event: Option<Event>,
    pub note: Option<Note>,
    /// The answer to a [`Job::Count`]. `None` in it when nobody could look.
    pub counted: Option<(Round, Option<u64>)>,
}

/// Does the jobs. It belongs to the drawing thread.
#[derive(Clone)]
pub(crate) struct Artist {
    pub folder: Folder,
    pub painter: Arc<dyn Painter>,
    pub clock: Arc<dyn crate::clock::Clock>,
}

impl Artist {
    /// Does one job. `None` if the core has ended meanwhile: the next one may have the folder already, and nobody would hear
    /// of what is written now.
    pub fn work(&self, job: Job, has_ended: impl Fn() -> bool) -> Option<Done> {
        Some(match job {
            Job::Draw(drawing) => {
                // A mistake in the library costs this one picture, and nothing else.
                let drawn = catch(|| self.painter.draw(&drawing));
                let color = (drawing.with_color)
                    .then(|| self.color(&drawing.genome, &drawing.kind, drawing.version))
                    .flatten();
                if has_ended() {
                    return None;
                }
                self.write(drawing, drawn, color)
            }
            Job::FindColor {
                fingerprint,
                genome,
                kind,
                version,
            } => {
                let color = self.color(&genome, &kind, version);
                Done {
                    event: Some(Event::ColorFound(fingerprint, color)),
                    ..Done::default()
                }
            }
            Job::Delete(names) => {
                self.folder.delete(&names);
                Done::default()
            }
            Job::Check(name) => {
                let is_whole = self.folder.is_whole(&name);
                if !is_whole {
                    self.folder.delete(&[&name]);
                }
                Done {
                    event: (!is_whole).then_some(Event::FileGone(name)),
                    ..Done::default()
                }
            }
            Job::Count(round) => Done {
                counted: Some((round, Some(self.folder.bytes()))),
                ..Done::default()
            },
        })
    }

    fn color(&self, genome: &Genome, kind: &str, version: u32) -> Option<Color> {
        catch(|| self.painter.color(genome, kind, version))
    }

    fn write(&self, drawing: Drawing, drawn: Option<Vec<u8>>, color: Option<Color>) -> Done {
        let Drawing {
            file,
            kind,
            version,
            pixels,
            ..
        } = drawing;
        let (end, note) = match drawn {
            None => {
                let kind = kind.as_ref().into();
                let note = Note::CannotBeDrawn { kind, version };
                (Drawn::CannotBeDrawn, Some(note))
            }
            Some(colors) => {
                match self
                    .folder
                    .write(&file, pixels, &colors, self.clock.now().lasting)
                {
                    Ok(()) => (Drawn::Written { color }, None),
                    Err(error) => {
                        // The words of the system would name the file, and with it the Fonso's picture.
                        let note = Note::PictureNotWritten(error.kind().to_string());
                        (Drawn::NotWritten { color }, Some(note))
                    }
                }
            }
        };
        Done {
            event: Some(Event::Drawn(file, end)),
            note,
            ..Done::default()
        }
    }
}

/// `None` also after a panic.
fn catch<T>(call: impl FnOnce() -> Option<T>) -> Option<T> {
    catch_unwind(AssertUnwindSafe(call)).ok().flatten()
}

/// Begins a drawing thread, which does all jobs that come until nobody can send any more. Says whether there is one.
pub(crate) type Begin = Box<dyn FnMut(Receiver<Job>) -> bool + Send>;

/// The loop's side of the drawing thread.
pub(crate) struct Easel {
    begin: Begin,
    inbox: Sender<Message>,
    /// The way to the thread, as long as there is one.
    jobs: Option<Sender<Job>>,
    /// So many jobs were given and haven't ended.
    open: usize,
}

impl Easel {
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
        if let Some(job) = left {
            // The phone is out of threads. It's as if the storage had refused: the next try comes when the person looks at
            // something else.
            let mut counted = None;
            let event = match job {
                Job::Draw(drawing) => {
                    let end = Drawn::NotWritten { color: None };
                    Some(Event::Drawn(drawing.file, end))
                }
                Job::FindColor { fingerprint, .. } => Some(Event::ColorFound(fingerprint, None)),
                Job::Delete(_) | Job::Check(_) => None,
                Job::Count(round) => {
                    counted = Some((round, None));
                    None
                }
            };
            let done = Done {
                event,
                note: None,
                counted,
            };
            let _ = self.inbox.send(Message::Drawn(done));
        }
    }

    pub fn is_there(&self) -> bool {
        self.jobs.is_some()
    }

    /// A job has ended.
    pub fn is_done(&mut self) {
        self.open = self.open.saturating_sub(1);
    }

    /// Lets the thread go if nothing is left for it. To be said at the end of each turn, when what follows from the last
    /// picture was given already.
    pub fn rest(&mut self) {
        if self.open == 0 {
            self.jobs = None;
        }
    }
}

/// Puts the calling thread behind all others that want to run. Needs no special right.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) fn stand_behind_the_others() -> Result<(), String> {
    /// The lowest that there is.
    const LAST: i32 = 19;
    let this = rustix::thread::gettid();
    // For Linux a thread is a small process, so this is about the one thread and not about the whole app.
    rustix::process::setpriority_process(Some(this), LAST).map_err(|error| error.to_string())
}

/// Only tests run here.
#[cfg(not(any(target_os = "linux", target_os = "android")))]
pub(crate) fn stand_behind_the_others() -> Result<(), String> {
    Ok(())
}

#[cfg(all(test, any(target_os = "linux", target_os = "android")))]
mod tests {
    use super::*;

    #[test]
    fn only_the_thread_that_asks_stands_behind_the_others() {
        let priority = || {
            let this = rustix::thread::gettid();
            rustix::process::getpriority_process(Some(this)).expect("it's known")
        };
        let before = priority();
        let drawing = std::thread::spawn(move || {
            stand_behind_the_others().expect("it needs no right");
            priority()
        });
        assert_eq!(drawing.join().expect("no panic"), 19);
        assert_eq!(priority(), before);
    }
}
