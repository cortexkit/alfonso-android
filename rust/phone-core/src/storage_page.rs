//! The page with what the app keeps on the phone, how much room each kind of it takes, and "Clear".
//!
//! # Who counts and who deletes
//!
//! Each kind of thing has one thread that alone changes it. The same thread deletes and counts it, one after the other, so a number never is
//! from before the deletion that it belongs to, and nothing else needs a lock.
//!
//! | Part | Thread |
//! |---|---|
//! | the chats, the rooms and boards, the genomes; the files that wait to be sent | the storage |
//! | the finished pictures of the Fonsos | drawing |
//! | the documents and pictures of the computers | the folder of documents |
//! | the copies for other apps | reading documents |
//! | the record | the record |
//!
//! Counting goes in **rounds:** each asks all of them once. A round begins when the page is opened and with each "Clear", and never otherwise.
//! A "Clear" has its answer when its round is over, and then the numbers on the page are those after it. Two at once are two rounds.
//!
//! # What stays
//!
//! Whatever a page shows at this moment, and what another app may just be reading. It's still there afterwards, so it's still counted.
//! What waits to be sent isn't touched by anything here, and neither is anything of `sent.db`.

use phone_pictures::Event as PictureEvent;
use phone_store::{CachePart, CacheSizes, Error};

use crate::clock::Time;
use crate::kotlin::{Batch, CommandId, Content, End, Note, Refused, View};
use crate::pictures::easel;
use crate::record_page;
use crate::storing::{Counted, Job};
use crate::work::Work;

/// The content of [`View::Storage`]. Always whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageFacts {
    /// Every kind of thing, in the order of the page.
    pub rows: Vec<StorageLine>,
    /// All of them together. `None` until the last one was counted.
    pub sum: Option<u64>,
    /// Something is being deleted.
    pub is_clearing: bool,
}

/// One row of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageLine {
    /// What it's about.
    pub row: StorageRow,
    /// How many bytes it takes. `None` while it's being counted, or if it can't be.
    pub bytes: Option<u64>,
    /// There is a "Clear" for it. Only what waits to be sent has none.
    pub can_be_cleared: bool,
}

/// What the app keeps on the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StorageRow {
    /// "Saved chats", with the cards of the tools in them.
    Chats,
    /// The pictures and files from the computers, and the copies of them for other apps. "Clear" leaves a copy that is younger than an hour,
    /// because the other app may not have read it yet.
    Files,
    /// "Rooms and boards".
    RoomsAndBoards,
    /// "Creatures": the Fonsos' pictures, and what they are drawn from.
    Creatures,
    /// "Waiting to send": the words of messages and posts that haven't arrived, and all files, voice recordings and shares that haven't gone
    /// out, also those beside a message that isn't sent yet. **It can't be cleared.**
    WaitingToSend,
    /// The record, see [`View::Record`].
    Record,
}

impl StorageRow {
    /// All of them, in the order of the page.
    pub const ALL: [Self; 6] = [
        Self::Chats,
        Self::Files,
        Self::RoomsAndBoards,
        Self::Creatures,
        Self::WaitingToSend,
        Self::Record,
    ];
}

/// The number of a round.
pub(crate) type Round = u64;

/// What one thread has counted.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Part {
    /// What `cache.db` holds, and the files that wait to be sent. `None` for what couldn't be read.
    Storage(Option<CacheSizes>, Option<u64>),
    Pictures(Option<u64>),
    Documents(Option<u64>),
    Copies(Option<u64>),
    Record(Option<u64>),
}

/// So many answers end a round.
const PARTS: u32 = 5;

/// A round that isn't over.
struct Open {
    number: Round,
    /// So many answers are still to come.
    waits: u32,
    /// The "Clear" that has begun it, and how that has ended so far.
    clears: Option<(CommandId, Result<(), Error>)>,
}

/// What is known, each for itself, because it comes from several threads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Sizes {
    cache: Option<CacheSizes>,
    waiting: Option<u64>,
    pictures: Option<u64>,
    documents: Option<u64>,
    copies: Option<u64>,
    record: Option<u64>,
}

impl Sizes {
    fn take(&mut self, part: Part, words: u64) {
        match part {
            Part::Storage(cache, files) => {
                self.cache = cache;
                self.waiting = files.map(|files| files.saturating_add(words));
            }
            Part::Pictures(bytes) => self.pictures = bytes,
            Part::Documents(bytes) => self.documents = bytes,
            Part::Copies(bytes) => self.copies = bytes,
            Part::Record(bytes) => self.record = bytes,
        }
    }

    fn of(&self, row: StorageRow) -> Option<u64> {
        match row {
            StorageRow::Chats => Some(self.cache?.chats),
            StorageRow::Files => self.documents?.checked_add(self.copies?),
            StorageRow::RoomsAndBoards => Some(self.cache?.rooms_and_boards),
            StorageRow::Creatures => self.pictures?.checked_add(self.cache?.genomes),
            StorageRow::WaitingToSend => self.waiting,
            StorageRow::Record => self.record,
        }
    }
}

#[derive(Default)]
pub(crate) struct StoragePage {
    is_open: bool,
    /// The page was opened before the store was, and nothing could be counted.
    waits_for_the_store: bool,
    last: Round,
    open: Vec<Open>,
    sizes: Sizes,
    /// The rounds that the drawing thread hasn't been asked for. It gets that behind the deletions of the same turn.
    pictures: Vec<Round>,
    /// The same for the storage, with what it deletes. A chat that the person leaves for this page is written in the same turn, and that
    /// has to come first.
    stored: Vec<(Round, Vec<CachePart>)>,
    told: Option<StorageFacts>,
    revision: u64,
}

impl StoragePage {
    fn facts(&self) -> StorageFacts {
        let rows = StorageRow::ALL.map(|row| StorageLine {
            row,
            bytes: self.sizes.of(row),
            can_be_cleared: row != StorageRow::WaitingToSend,
        });
        StorageFacts {
            sum: (rows.iter()).try_fold(0_u64, |sum, row| sum.checked_add(row.bytes?)),
            rows: rows.into(),
            is_clearing: self.open.iter().any(|round| round.clears.is_some()),
        }
    }

    pub fn start_over(&mut self) {
        self.told = None;
    }
}

impl Work {
    /// The person looks at this page now.
    pub(crate) fn storage_sees_the_view(&mut self, view: &View, now: Time) {
        let was_open = std::mem::replace(&mut self.storage_page.is_open, *view == View::Storage);
        if !self.storage_page.is_open {
            self.storage_page.waits_for_the_store = false;
            if was_open {
                self.shared.forget(&View::Storage);
            }
            return;
        }
        if !was_open {
            // What was counted the last time is of no use any more.
            self.storage_page.sizes = Sizes::default();
            self.storage_page.told = None;
        }
        if self.meeting.is_none() {
            self.storage_page.waits_for_the_store = true;
            return;
        }
        self.begins_a_round(&[], None, now);
    }

    /// The store is open now.
    pub(crate) fn storage_can_be_counted(&mut self, now: Time) {
        if std::mem::take(&mut self.storage_page.waits_for_the_store) {
            self.begins_a_round(&[], None, now);
        }
    }

    /// Deletes what these rows are about.
    pub(crate) fn clears_the_storage(&mut self, id: CommandId, rows: &[StorageRow], now: Time) {
        if rows.contains(&StorageRow::WaitingToSend) {
            // No page has a button for it, and nothing else of the wish is done either.
            return self.reply(id, End::Refused(Refused::Malformed));
        }
        self.begins_a_round(rows, Some(id), now);
    }

    fn begins_a_round(&mut self, clears: &[StorageRow], command: Option<CommandId>, now: Time) {
        let clears = |row| clears.contains(&row);
        self.storage_page.last += 1;
        let round = self.storage_page.last;
        self.storage_page.open.push(Open {
            number: round,
            waits: PARTS,
            clears: command.map(|id| (id, Ok(()))),
        });

        let parts = [
            (StorageRow::Chats, CachePart::Chats),
            (StorageRow::RoomsAndBoards, CachePart::RoomsAndBoards),
            (StorageRow::Creatures, CachePart::Genomes),
        ];
        let parts = parts.into_iter().filter(|(row, _)| clears(*row));
        let parts = parts.map(|(_, part)| part).collect();
        self.storage_page.stored.push((round, parts));
        if clears(StorageRow::Creatures)
            && let Some(meeting) = &mut self.meeting
        {
            meeting.picture_event(PictureEvent::Clear);
        }
        self.storage_page.pictures.push(round);
        let documents = &mut self.papers.documenting;
        documents.counts(round, clears(StorageRow::Files), now.now());
        self.on_the_record(record_page::Job::Count(round, clears(StorageRow::Record)));
    }

    /// Asks the drawing thread for its number, when it has got everything else of this turn.
    pub(crate) fn counts_the_pictures(&mut self) {
        for round in std::mem::take(&mut self.storage_page.pictures) {
            self.give_the_easel(easel::Job::Count(round));
        }
    }

    /// The same for the storage. To be called when the turn has written everything.
    pub(crate) fn counts_what_is_stored(&mut self) {
        for (round, parts) in std::mem::take(&mut self.storage_page.stored) {
            self.job(Job::Count(round, parts));
        }
    }

    /// The storage has deleted what it had to, and has counted.
    pub(crate) fn storage_was_counted(&mut self, counted: Counted) {
        let Counted {
            round,
            cleared,
            cache,
            waiting,
        } = counted;
        if let Err(error) = &cleared {
            // It's about `cache.db` alone, and nothing that the person has written is in there.
            self.note(Note::Store(error.clone()));
        }
        let mut open = self.storage_page.open.iter_mut();
        if let Some(open) = open.find(|open| open.number == round)
            && let Some((_, end)) = &mut open.clears
        {
            *end = cleared;
        }
        self.has_counted(round, Part::Storage(cache, waiting));
    }

    pub(crate) fn has_counted(&mut self, round: Round, part: Part) {
        let words = self
            .doing
            .as_ref()
            .map_or(0, |doing| doing.words_that_wait());
        let page = &mut self.storage_page;
        // An older round says what was true before a newer one has deleted something.
        if round == page.last && page.is_open {
            page.sizes.take(part, words);
        }
        let Some(place) = page.open.iter().position(|open| open.number == round) else {
            return;
        };
        page.open[place].waits -= 1;
        if page.open[place].waits > 0 {
            return;
        }
        if let Some((id, end)) = page.open.remove(place).clears {
            let end = match end {
                Ok(()) => End::Done,
                Err(Error::Full) => End::Refused(Refused::StorageFull),
                Err(_) => End::Refused(Refused::Storage),
            };
            // The page with the new numbers goes out in the same turn.
            self.reply(id, end);
        }
    }

    pub(crate) fn tells_of_the_storage(&mut self) {
        let page = &mut self.storage_page;
        if !page.is_open {
            return;
        }
        let facts = page.facts();
        if page.told.as_ref() != Some(&facts) && self.shared.has_room(&View::Storage) {
            page.revision += 1;
            page.told = Some(facts.clone());
            self.shared.tell(Batch {
                view: View::Storage,
                revision: page.revision,
                content: Content::Storage(Box::new(facts)),
            });
        }
    }
}
