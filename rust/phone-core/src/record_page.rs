//! The page with the record: what the app has done in the last half hour in which it ran, to look at and to share as a file.
//!
//! The record itself, and what can't get into it, is `phone_record`'s. Here is what a page of it needs.
//!
//! **The text stands still from the opening of the page on.** The record goes on growing meanwhile, and a file with other lines than those
//! that the person has just looked through would be a surprise. Shown once more, the page is read anew. The text is in memory only as
//! long as the page is open.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use phone_record::{Line, Recorder, Shown};
use phone_views::Millis;

use crate::clock::{Clock, Time};
use crate::documents::{Bench, reading};
use crate::kotlin::{Batch, CommandId, Content, End, Refused, View};
use crate::pages::PageNumber;
use crate::storage_page::{Part, Round};
use crate::work::{Message, Work};

/// The content of [`View::Record`]. Always whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordFacts {
    /// The number of this opening of the page, for [`Kind::OnRecord`](crate::Kind::OnRecord).
    pub number: PageNumber,
    /// `None` while the record is being read, which takes a moment.
    pub text: Option<RecordText>,
}

/// The record at the moment when its page was opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordText {
    /// When its first line was written, by the time of day. `None` when nothing was recorded.
    pub from: Option<Millis>,
    /// The same for its last line. **It can be earlier than `from`** when somebody has set the clock of the phone back.
    pub until: Option<Millis>,
    /// How many lines it has.
    pub lines: u32,
    /// In how many pieces the text comes, each with about 16 KB and whole lines. See [`OnRecord::Piece`].
    pub pieces: u32,
}

/// What the page of the record wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnRecord {
    /// Give this piece of the text, counted from 0. The answer is an [`End::RecordPiece`]. The pieces one behind the other are the text.
    Piece(u32),
    /// Make a file of the text for another app. The answer is an [`End::Shared`] when it's there. **Nothing is sent:** Android's own sheet
    /// asks to whom it goes.
    Share,
}

/// Something for the thread of the page. Each gets one [`Done`].
pub(crate) enum Job {
    /// Read the record for the opening with this number.
    Read(PageNumber),
    /// The app leaves the front: write what is still in memory.
    Flush,
    /// Say how much room the record takes, in this round, and with `true` delete all of it first.
    Count(Round, bool),
}

pub(crate) enum Done {
    /// With the name of the file, should the person share it.
    Read(PageNumber, Option<(Shown, String)>),
    /// The answer to a [`Job::Count`]. `None` when nobody could look.
    Counted(Round, Option<u64>),
    Nothing,
}

impl Job {
    /// What it comes to when the phone has no thread for it.
    fn is_not_done(&self) -> Done {
        match self {
            Self::Read(number) => Done::Read(*number, None),
            Self::Flush => Done::Nothing,
            Self::Count(round, _) => Done::Counted(*round, None),
        }
    }
}

/// Does a job on a thread that may wait.
pub(crate) fn work(recorder: &Recorder, job: Job) -> Done {
    match job {
        Job::Read(number) => {
            let shown = recorder.shown();
            Done::Read(number, Some((shown, recorder.file_name())))
        }
        Job::Flush => {
            recorder.flush();
            Done::Nothing
        }
        Job::Count(round, clears) => {
            if clears {
                recorder.clear();
            }
            Done::Counted(round, Some(recorder.bytes()))
        }
    }
}

/// The page, and the way to its thread.
pub(crate) struct RecordPage {
    pub bench: Bench<Job>,
    /// The number of the last opening.
    number: PageNumber,
    /// The page is on the screen.
    is_open: bool,
    text: Option<(Shown, String)>,
    has_news: bool,
    revision: u64,
}

impl RecordPage {
    pub fn new(bench: Bench<Job>) -> Self {
        Self {
            bench,
            number: 0,
            is_open: false,
            text: None,
            has_news: false,
            revision: 0,
        }
    }

    pub fn start_over(&mut self) {
        self.has_news = self.is_open;
    }

    fn facts(&self) -> RecordFacts {
        RecordFacts {
            number: self.number,
            text: self.text.as_ref().map(|(shown, _)| RecordText {
                from: shown.from,
                until: shown.until,
                lines: shown.lines,
                pieces: shown.pieces(),
            }),
        }
    }
}

impl Work {
    /// Notes something for the record alone.
    pub(crate) fn records(&self, line: Line) {
        self.recorder().write(line);
    }

    pub(crate) fn on_the_record(&mut self, job: Job) {
        if let Err(job) = self.record_page.bench.give(job) {
            self.tells_itself(Message::OfTheRecord(job.is_not_done()));
        }
    }

    /// The person looks at this page now. The one of the record is read anew each time that it's shown.
    pub(crate) fn record_sees_the_view(&mut self, view: &View) {
        let page = &mut self.record_page;
        // Another page has nothing to do with a megabyte of text.
        page.text = None;
        page.is_open = *view == View::Record;
        page.has_news = page.is_open;
        if page.is_open {
            page.number += 1;
            let job = Job::Read(page.number);
            self.on_the_record(job);
        } else {
            self.shared.forget(&View::Record);
        }
    }

    pub(crate) fn record_was_read(&mut self, done: Done) {
        self.record_page.bench.is_done();
        if let Done::Counted(round, bytes) = done {
            return self.has_counted(round, Part::Record(bytes));
        }
        let page = &mut self.record_page;
        if let Done::Read(number, text) = done
            && page.is_open
            && page.number == number
        {
            // Without a thread there's nothing to show, and a page that waits for ever would be worse than an empty one.
            page.text = Some(text.unwrap_or_else(|| (Shown::nothing(), String::new())));
            page.has_news = true;
        }
    }

    pub(crate) fn on_record(
        &mut self,
        id: CommandId,
        number: PageNumber,
        what: OnRecord,
        now: Time,
    ) {
        let page = &self.record_page;
        let open = page.text.as_ref().filter(|_| page.number == number);
        let Some((shown, name)) = open else {
            return self.reply(id, End::Refused(Refused::Gone));
        };
        match what {
            OnRecord::Piece(place) => {
                let end = match shown.piece(place) {
                    Some(piece) => End::RecordPiece(piece.to_owned()),
                    None => End::Refused(Refused::Gone),
                };
                self.reply(id, end);
            }
            OnRecord::Share => {
                let file = reading::RecordFile {
                    command: id,
                    name: name.clone(),
                    text: Arc::clone(&shown.text),
                };
                self.papers.documenting.shares_the_record(file, now.now());
            }
        }
    }

    pub(crate) fn tells_of_the_record(&mut self) {
        if self.record_page.has_news && self.shared.has_room(&View::Record) {
            let page = &mut self.record_page;
            page.has_news = false;
            page.revision += 1;
            let batch = Batch {
                view: View::Record,
                revision: page.revision,
                content: Content::Record(Box::new(page.facts())),
            };
            self.shared.tell(batch);
        }
        self.record_page.bench.rest();
    }
}

/// Where the record lies below Android's cache folder for the app. Nothing else may lie there.
pub fn record_folder(cache_folder: &Path) -> PathBuf {
    cache_folder.join("record")
}

/// Has the record ask this clock.
pub fn record_clock(clock: Arc<dyn Clock>) -> phone_record::Now {
    Arc::new(move || {
        let now = clock.now();
        phone_record::Moment {
            awake: now.awake,
            real: now.real,
        }
    })
}

/// A record for tests and for programs without screens: it has no thread of its own, so lines are written only when somebody asks for
/// the record or the app leaves the front. Its times are in UTC.
#[doc(hidden)]
pub fn recorder(cache_folder: &Path, clock: Arc<dyn Clock>) -> Arc<Recorder> {
    let folder = record_folder(cache_folder);
    Arc::new(Recorder::new(folder, record_clock(clock), Arc::new(|_| 0)))
}
