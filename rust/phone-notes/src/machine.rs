//! The machine: what each event changes, and what is to be done after it.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use phone_merge::{ComputerKey, Millis, QuestionId};

use crate::anchor::{Passage, Place, Text, find_all};
use crate::events::{
    Action, Change, Document, Draft, DraftId, Event, Field, Marks, NotBegun, NoteKey, On, Opening,
    ReviewId, SetNumber, Standing, Write, WriteId, Writes,
};
use crate::held::{Held, Own};
use crate::look::Look;
use crate::opening::FromReview;
use crate::page::{Changed, NotSent, Page, Problem};
use crate::place::Whereabouts;
use crate::review::{Note, State};
use crate::saver::Saver;
use crate::show;
use crate::spoken::Speech;
use crate::turn::Turn;
use crate::written::{Written, WrittenAnswer, WrittenMark, WrittenNote};

/// What comes out of an event.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Output {
    /// What to do, in this order.
    pub actions: Vec<Action>,
    /// What has changed on the page.
    pub changed: Vec<Changed>,
}

/// How much of the page an event can have changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Touched {
    #[default]
    Nothing,
    /// The words in this row.
    Row(NoteKey),
    Everything,
}

/// The notes on one document. See the [crate's description](crate).
#[derive(Debug)]
pub struct Notes {
    pub(crate) document: Document,
    pub(crate) turn: Turn,

    pub(crate) written: Written,
    pub(crate) saver: Saver,
    /// What was kept can't be read, so nothing is written over it.
    pub(crate) is_unreadable: bool,

    /// The reviews of this document that the phone knows.
    pub(crate) held: BTreeMap<ReviewId, Held>,
    /// Kept reviews that are to be deleted.
    forgotten: Vec<ReviewId>,
    /// Which one the page is about, and everything that is read.
    pub(crate) look: Look,
    /// Whether it's being asked where the Fonso is.
    pub(crate) whereabouts: Whereabouts,

    pub(crate) computer: Option<ComputerKey>,
    pub(crate) standing: Standing,
    pub(crate) is_open: bool,
    pub(crate) is_in_front: bool,
    /// When the page was opened.
    pub(crate) opened: Millis,
    pub(crate) takes_none: bool,
    pub(crate) was_sent: bool,

    pub(crate) text: Option<Text>,
    /// Where each passage is in this version. Each one is looked for once.
    pub(crate) places: HashMap<NoteKey, (Passage, Option<Place>)>,
    read: usize,
    /// See [`WithAnAnswer::edition`](crate::WithAnAnswer::edition).
    pub(crate) edition: u64,
    pub(crate) touched: Touched,
    pub(crate) page: Page,
}

impl Notes {
    /// Begins with what was kept. The page is empty until [`Event::Open`], but what is on its way goes on.
    pub fn begin(opening: Opening, now: Millis) -> (Self, Output) {
        let written = opening.written.as_ref().map(Written::read);
        let is_unreadable = matches!(written, Some(None));
        let written = written.flatten().unwrap_or_default();
        let mut held = BTreeMap::new();
        for one in opening.reviews.iter().filter_map(Held::read) {
            if one.review.document().as_ref() == Some(&opening.document) {
                held.insert(one.review.id.clone(), one);
            }
        }
        let takes_none = (written.not_sent.as_ref())
            .is_some_and(|not_sent| not_sent.problem == Problem::NotText);
        let mut notes = Self {
            document: opening.document,
            turn: Turn::new(now),
            written,
            saver: Saver::default(),
            is_unreadable,
            held,
            forgotten: Vec::new(),
            look: Look::default(),
            whereabouts: Whereabouts::default(),
            computer: None,
            standing: Standing::Away,
            is_open: false,
            is_in_front: false,
            opened: now,
            takes_none,
            was_sent: false,
            text: None,
            places: HashMap::new(),
            read: 0,
            edition: 0,
            touched: Touched::Everything,
            page: show::empty(),
        };
        for set in &notes.written.taken {
            if let Some(review) = &set.review {
                notes.look.wants_whole(review.clone(), &notes.turn);
            }
        }
        // If the review has the notes that went with a question's answer, they were taken, whatever the question says.
        let verdict = notes.written.verdict.as_ref();
        if let Some(review) = verdict.and_then(|verdict| verdict.set.review.clone()) {
            notes.look.wants_whole(review, &notes.turn);
        }
        let output = notes.goes_on();
        (notes, output)
    }

    /// Takes over what has happened, and says what to do and what has changed.
    ///
    /// `now` is a clock that only runs forward, also while the phone sleeps; on Android that is `CLOCK_BOOTTIME`. Where it
    /// starts doesn't matter, and it can be another place after each start of the app.
    pub fn handle(&mut self, event: Event, now: Millis) -> Output {
        self.turn.now = now;
        self.turn.beat += 1;
        self.turn.is_tick = matches!(event, Event::Tick);
        self.happens(event);
        self.goes_on()
    }

    /// The document.
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// The page as it is now.
    pub fn page(&self) -> &Page {
        &self.page
    }

    /// The review that the notes go into, if there is one already.
    pub fn review(&self) -> Option<&ReviewId> {
        self.current()
    }

    /// The notes that went with a question's answer of which nobody knows whether it was recorded, and that question. The
    /// caller reads the question, and says what it has found with [`Event::VerdictEnded`].
    pub fn unsure(&self) -> Option<(&SetNumber, &QuestionId)> {
        let verdict = self.written.verdict.as_ref()?;
        let is_asked = verdict.is_unsure && verdict.read_at.is_none();
        is_asked.then_some((&verdict.set.number, &verdict.question))
    }

    /// The moment at which the machine wants a [`Event::Tick`].
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// The page is closed, nothing is on its way, and everything is on the storage. The caller lets go of the machine.
    pub fn is_over(&self) -> bool {
        !self.is_open
            && self.written.sets.is_empty()
            && self.written.taken.is_empty()
            && self.written.verdict.is_none()
            && self.forgotten.is_empty()
            && (self.saver.is_kept() || self.is_unreadable)
            && !self.saver.is_out()
            && self.held.values().all(|held| held.saver.is_kept())
    }

    /// Finds the passage of a note in the text of an earlier version, which the caller has loaded by
    /// [`Before::copy`](crate::Before::copy).
    pub fn in_an_earlier_version(&self, note: &NoteKey, text: &Text) -> Option<Place> {
        let (passage, own) = self.passage(note)?;
        self.at_own_place(&passage, own.as_ref(), text)
            .or_else(|| passage.find(text))
    }

    /// So many bytes of the document were read to find passages, since the machine began. For tests: the time that this
    /// takes on a phone follows from it.
    pub fn bytes_read(&self) -> usize {
        self.read
    }

    // ---- What an event changes.

    fn happens(&mut self, event: Event) {
        match event {
            Event::Typed {
                field,
                edition,
                text,
            } => return self.is_typed(&field, edition, &text),
            Event::Begin { .. }
            | Event::Kind { .. }
            | Event::Answer { .. }
            | Event::Mark { .. }
            | Event::Discard(_)
            | Event::Spoken { .. }
            | Event::Waits { .. } => {
                self.edition += 1;
                self.touched = Touched::Everything;
            }
            // They change the page only by what follows from them.
            Event::Tick | Event::Stored(_) | Event::NotStored(_) => {}
            _ => self.touched = Touched::Everything,
        }
        match event {
            Event::Typed { .. } | Event::Tick => {}
            Event::Computer { computer, standing } => self.computer_is(computer, standing),
            Event::Open { review } => self.opens(review),
            Event::Shown(is_shown) => self.is_shown(is_shown),
            Event::Close => {
                self.sheet_closed();
                self.is_shown(false);
                self.is_open = false;
                self.was_sent = false;
            }
            Event::Text(text) => {
                if self.text.as_ref() != Some(&text) {
                    self.text = Some(text);
                    self.places.clear();
                }
            }
            Event::Alert => self.look.at_once(&self.turn),

            Event::Begin {
                id,
                kind,
                on,
                version,
            } => {
                if let Err(why) = self.begins(id.clone(), kind, on, &version) {
                    self.turn.act(Action::NotBegun { id, why });
                }
            }
            Event::Kind { note, kind } => self.becomes(&note, kind),
            Event::Answer { id, note } => self.answers(id, &note),
            Event::Mark { note, mark } => self.marks(&note, mark),
            Event::Discard(draft) => {
                let named = match &draft {
                    Draft::Mark(key) => self.named(key).map(|(review, note)| (review, note.id)),
                    _ => None,
                };
                if self.written.throws_away(&draft, named) {
                    self.written.is_mended();
                    self.saver.changes_now(&self.turn);
                }
            }
            Event::Spoken { field, said } => {
                if !self.is_unreadable && self.written.says(&field, &said) {
                    self.written.is_mended();
                    self.saver.changes_now(&self.turn);
                }
            }
            Event::Waits { field, waits } => {
                if let Some((_, speech, _)) = self.written.field_mut(&field)
                    && speech.is_waited_for != waits
                {
                    speech.is_waited_for = waits;
                    self.saver.changes_now(&self.turn);
                }
            }
            Event::SheetClosed => self.sheet_closed(),
            Event::Saw(key) => {
                let Some((review, note)) = self.named(&key) else {
                    return;
                };
                if let Some(held) = self.held.get_mut(&review)
                    && held.is_seen(&note.id)
                {
                    held.saver.changes(&self.turn);
                }
            }

            Event::Send(number) => self.sends(number),
            Event::Verdict {
                number,
                question,
                review,
            } => self.gives_verdict(number, question, review),
            Event::VerdictEnded(number, end) => self.verdict_ended(&number, end),
            Event::TakeBack(number) => self.takes_back(&number),
            Event::Delete(number) => self.deletes(&number),
            Event::TryNow => self.tries_now(),

            Event::Ended(call, end) => {
                if let Some(end) = self.set_ended(call, end) {
                    self.look_ended(call, end);
                }
            }
            Event::Place(number, place) => self.place_is_known(number, place),
            Event::Stored(write) => {
                if self.saver.is_stored(write) {
                    for set in &mut self.written.sets {
                        set.run.is_kept |= self.saver.has(set.run.state);
                    }
                } else {
                    let _ = (self.held.values_mut()).any(|held| held.saver.is_stored(write));
                }
            }
            Event::NotStored(write) => self.is_not_stored(write),
        }
    }

    pub(crate) fn computer_is(&mut self, computer: ComputerKey, standing: Standing) {
        let has_moved = self
            .computer
            .as_ref()
            .is_some_and(|before| *before != computer);
        if has_moved {
            // The place in the events was the old computer's.
            self.look.has_moved();
            self.whereabouts.has_moved();
            for held in self.held.values_mut() {
                if held.kept.cursor.take().is_some() {
                    held.saver.changes(&self.turn);
                }
            }
        }
        self.computer = Some(computer);
        self.standing = standing;
        if standing == Standing::Here {
            // A new session is a reason to try everything that waits.
            self.tries_now();
        }
    }

    pub(crate) fn tries_now(&mut self) {
        for set in &mut self.written.sets {
            set.run.not_before = self.turn.now;
            set.run.tries = 0;
        }
        self.look.tries_now(&self.turn);
    }

    fn opens(&mut self, review: Option<FromReview>) {
        self.is_open = true;
        self.is_in_front = true;
        self.opened = self.turn.now;
        self.was_sent = false;
        let review = review.filter(|from| from.document == self.document);
        self.look
            .begins(review.as_ref().map(|from| from.held.review.id.clone()));
        self.look.at_once(&self.turn);
        if let Some(from) = review {
            let id = from.held.review.id.clone();
            if from.is_fresh {
                // It was asked for by somebody else, and nobody says when.
                self.is_whole(from.held.review, None);
            } else {
                self.held.entry(id).or_insert(*from.held);
            }
        }
    }

    fn is_shown(&mut self, is_shown: bool) {
        if is_shown && !self.is_in_front {
            self.look.at_once(&self.turn);
        }
        self.is_in_front = is_shown && self.is_open;
        if !is_shown {
            // Android may end the app from now on.
            self.saver.hurries(&self.turn);
            for held in self.held.values_mut() {
                held.saver.hurries(&self.turn);
            }
        }
    }

    pub(crate) fn is_here(&self) -> bool {
        self.standing == Standing::Here && self.computer.is_some()
    }

    fn can_write(&self) -> bool {
        self.is_open && !self.is_unreadable
    }

    // ---- What a person writes.

    fn begins(
        &mut self,
        id: DraftId,
        kind: Writes,
        on: On,
        version: &Arc<str>,
    ) -> Result<(), NotBegun> {
        if !self.can_write() || self.takes_none {
            return Err(NotBegun::TakesNone);
        }
        let key = NoteKey::of(&id);
        if self.written.knows(&id) || self.page.rows.contains_key(&key) {
            // The same event once more.
            return Ok(());
        }
        let text = self.text.as_ref().filter(|text| text.version() == version);
        let text = text.ok_or(NotBegun::OtherVersion)?;
        let passage = match on {
            On::Passage(bytes) => Some(Passage::of(text, bytes).map_err(NotBegun::Passage)?),
            On::Whole => None,
        };
        let wording = match (kind, &passage) {
            (Writes::Comment | Writes::Question, _) => None,
            (Writes::Change, Some(passage)) => Some(passage.exact().clone()),
            (Writes::Change, None) => return Err(NotBegun::WholeDocument),
        };
        let nth = self.written.next();
        self.written.notes.push(WrittenNote {
            id,
            nth,
            kind: kind.as_kind(),
            passage,
            version: version.clone(),
            text: "".into(),
            wording,
            aside: None,
            problem: None,
            edition: 0,
            speech: Speech::default(),
            wording_speech: Speech::default(),
            sent_as: None,
        });
        self.was_sent = false;
        Ok(())
    }

    fn becomes(&mut self, key: &NoteKey, kind: Writes) {
        if self.is_unreadable {
            return;
        }
        let note = self
            .written
            .notes
            .iter_mut()
            .find(|note| note.key() == *key);
        if note.is_some_and(|note| note.becomes(kind)) {
            self.written.is_mended();
            self.saver.changes(&self.turn);
        }
    }

    fn answers(&mut self, id: DraftId, key: &NoteKey) {
        if !self.can_write() || self.written.knows(&id) {
            return;
        }
        let Some((review, note)) = self.named(key) else {
            return;
        };
        if !self.is_there(&review, &note.id) {
            return;
        }
        let nth = self.written.next();
        self.written.answers.push(WrittenAnswer {
            id,
            nth,
            review,
            note: note.id.clone(),
            text: "".into(),
            problem: None,
            edition: 0,
            speech: Speech::default(),
            about: Arc::new(note),
        });
        self.was_sent = false;
    }

    fn marks(&mut self, key: &NoteKey, mark: Marks) {
        let Some((review, note)) = self.named(key).filter(|_| self.can_write()) else {
            return;
        };
        if !self.is_there(&review, &note.id) || self.is_mark_on_its_way(&review, &note.id) {
            return;
        }
        let state = match mark {
            Marks::Open => State::Open,
            Marks::Done => State::Done,
        };
        self.was_sent = false;
        self.saver.changes_now(&self.turn);
        if state == note.state {
            (self.written.marks).retain(|mark| mark.review != review || mark.note != note.id);
            self.written.is_mended();
            return;
        }
        if let Some(known) = self.written.mark_mut(&review, &note.id) {
            known.state = state;
            known.problem = None;
        } else {
            let nth = self.written.next();
            self.written.marks.push(WrittenMark {
                nth,
                review,
                note: note.id.clone(),
                state,
                problem: None,
                about: Arc::new(note),
            });
        }
        self.written.is_mended();
    }

    fn is_typed(&mut self, field: &Field, edition: u32, text: &str) {
        if self.is_unreadable {
            return;
        }
        let written = &mut self.written;
        let (row, words, problem, newest, speech) = match field {
            Field::Words(key) | Field::Wording(key) => {
                let Some(note) = written.notes.iter_mut().find(|note| note.key() == *key) else {
                    return;
                };
                let (words, speech) = match (field, &mut note.wording) {
                    (Field::Wording(_), Some(wording)) => (wording, &mut note.wording_speech),
                    (Field::Wording(_), None) => return,
                    _ => (&mut note.text, &mut note.speech),
                };
                let row = Some(key.clone());
                (row, words, &mut note.problem, note.edition, speech)
            }
            Field::Answer(id) => {
                let Some(answer) = written.answers.iter_mut().find(|one| one.id == *id) else {
                    return;
                };
                let row = show::row_of(&self.page, &answer.id);
                let (words, speech) = (&mut answer.text, &mut answer.speech);
                (row, words, &mut answer.problem, answer.edition, speech)
            }
        };
        // Written over words that aren't the newest: those that the app has put there since would be lost.
        if edition < newest || **words == *text {
            return;
        }
        speech.spoken.changed(words, text);
        *words = text.into();
        *problem = None;
        self.edition += 1;
        self.written.is_mended();
        self.saver.changes(&self.turn);
        self.touched = match (std::mem::take(&mut self.touched), row) {
            (Touched::Nothing, Some(row)) => Touched::Row(row),
            _ => Touched::Everything,
        };
    }

    fn sheet_closed(&mut self) {
        let written = &mut self.written;
        written.notes.retain(|note| !note.is_blank());
        written.answers.retain(|answer| !answer.is_blank());
        written.is_mended();
        self.saver.hurries(&self.turn);
    }

    // ---- Which note is meant.

    /// The note behind a row, as the computer has it or as it was when the person wrote something on it.
    pub(crate) fn named(&self, key: &NoteKey) -> Option<(ReviewId, Note)> {
        (self.sources().into_iter())
            .find(|source| source.key == *key)
            .and_then(|source| source.sent())
            .map(|(review, note)| (review.clone(), note.clone()))
    }

    /// Whether the note is in the review that the page is about.
    pub(crate) fn is_there(&self, review: &ReviewId, note: &str) -> bool {
        self.current() == Some(review)
            && !self.look.is_gone()
            && (self.held.get(review)).is_some_and(|held| held.review.note(note).is_some())
    }

    pub(crate) fn is_mark_on_its_way(&self, review: &ReviewId, note: &str) -> bool {
        (self.written.sets.iter().flat_map(|set| &set.marks))
            .any(|mark| mark.review == *review && *mark.note == *note)
    }

    // ---- What follows.

    fn goes_on(&mut self) -> Output {
        loop {
            self.turn.wake = None;
            let goes_on = self.lets_go_of_taken_sets()
                | self.verdict_goes_on()
                | self.place_is_overdue()
                | self.first_set_goes_on()
                | self.looks();
            self.writes();
            if !goes_on {
                break;
            }
            self.touched = Touched::Everything;
        }
        let changed = self.shows();
        Output {
            actions: std::mem::take(&mut self.turn.actions),
            changed,
        }
    }

    fn writes(&mut self) {
        let turn = &mut self.turn;
        for review in std::mem::take(&mut self.forgotten) {
            let number = turn.write_number();
            let change = Change::Review {
                review,
                record: None,
            };
            turn.act(Action::Write(Write { number, change }));
        }
        for (review, held) in &mut self.held {
            if let Some(number) = held.saver.begins(turn) {
                let change = Change::Review {
                    review: review.clone(),
                    record: held.record(),
                };
                turn.act(Action::Write(Write { number, change }));
            }
        }
        if self.is_unreadable {
            return;
        }
        if let Some(number) = self.saver.begins(turn) {
            let change = Change::Written(self.written.record());
            turn.act(Action::Write(Write { number, change }));
        }
    }

    fn is_not_stored(&mut self, write: WriteId) {
        if !self.saver.is_not_stored(write, &self.turn) {
            let turn = &self.turn;
            let _ = (self.held.values_mut()).any(|held| held.saver.is_not_stored(write, turn));
            return;
        }
        self.touched = Touched::Everything;
        // A set that was never written down doesn't go. "Sending" would be a promise that the end of the app breaks.
        let (kept, lost) = std::mem::take(&mut self.written.sets)
            .into_iter()
            .partition(|set| set.run.is_kept);
        self.written.sets = kept;
        let lost: Vec<_> = lost;
        if !lost.is_empty() {
            self.written.not_sent = Some(NotSent {
                problem: Problem::NotStored,
                is_marked: false,
            });
        }
        for set in lost {
            self.verdict_loses(&set.number);
            self.written.comes_back(set);
        }
        self.verdict_is_not_stored();
    }

    pub(crate) fn forgets(&mut self, review: &ReviewId) {
        if self.held.remove(review).is_some() {
            self.forgotten.push(review.clone());
        }
    }

    // ---- Where a passage is.

    /// Looks for all passages that weren't looked for in this version, together.
    pub(crate) fn finds_passages(&mut self) {
        let Some(text) = &self.text else {
            return;
        };
        let mut new = Vec::new();
        let mut places = std::mem::take(&mut self.places);
        for source in self.sources() {
            let Some(passage) = source.passage() else {
                continue;
            };
            if places
                .get(&source.key)
                .is_some_and(|(known, _)| *known == passage)
            {
                continue;
            }
            let own = self.at_own_place(&passage, source.own(self).as_ref(), text);
            if let Some(place) = own {
                places.insert(source.key, (passage, Some(place)));
            } else {
                new.push((source.key, passage));
            }
        }
        if !new.is_empty() {
            let wanted: Vec<&Passage> = new.iter().map(|(_, passage)| passage).collect();
            let found = find_all(text, &wanted);
            self.read += found.read;
            for ((key, passage), place) in new.into_iter().zip(found.places) {
                places.insert(key, (passage, place));
            }
        }
        self.places = places;
    }

    fn passage(&self, key: &NoteKey) -> Option<(Passage, Option<Own>)> {
        let sources = self.sources();
        let source = sources.iter().find(|source| source.key == *key)?;
        Some((source.passage()?, source.own(self)))
    }

    /// Where this phone's own note stands in the very version that it was written on.
    fn at_own_place(&self, passage: &Passage, own: Option<&Own>, text: &Text) -> Option<Place> {
        let own = own?;
        (own.version == *text.version())
            .then(|| passage.at_its_own_place(text, own.start))
            .flatten()
    }

    /// Whether this number was used by a set that isn't settled.
    pub(crate) fn knows_number(&self, number: &SetNumber) -> bool {
        self.written.all_sets().any(|set| set.number == *number)
    }
}
