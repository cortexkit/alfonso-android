//! Everything that is read: which review belongs to the document, the whole of it once at each opening, and then what is
//! new in it.
//!
//! There is one reading at a time. So an answer that comes was either asked for after everything that the phone has, and
//! then it's newer, or something has come in between, and then the review's own times decide.

use phone_merge::Millis;

use crate::events::{Action, Call, CallEnd, CallId, Document, Request, ReviewId, Standing};
use crate::held::Held;
use crate::limits::{ANSWER, NONE_YET, PAGES, WATCH, pause};
use crate::machine::Notes;
use crate::place::Doubt;
use crate::review::{ListPage, Review, WatchPage};
use crate::turn::Turn;
use crate::wire;
use crate::written::Verdict;

/// What is known of the readings.
#[derive(Debug, Default)]
pub(crate) struct Look {
    /// The page was opened from this review, so it isn't looked for.
    named: Option<ReviewId>,
    /// The review that the page was opened from isn't there any more.
    is_gone: bool,
    /// The answer to the check for earlier notes, and when it came.
    newest: Option<(Option<ReviewId>, Millis)>,
    /// A set waits for the check.
    is_wanted: bool,
    /// The last check has failed.
    has_failed: bool,
    /// Where the check goes on, on the next page of the list.
    page: Option<Page>,
    /// The review that was read whole since the page was opened.
    whole: Option<ReviewId>,
    /// Reviews that have to be read whole for another reason, and since when.
    wanted: Vec<(ReviewId, u64)>,
    /// Pages of events that have come and aren't shown yet, because more follow.
    events: Option<Events>,
    /// When the events are asked for next.
    watch_at: Option<Millis>,
    reading: Option<Reading>,
    /// The check has a pause of its own, so that the page goes on with the review it knows while the list can't be read.
    check_pause: Pause,
    read_pause: Pause,
}

/// The pause after tries that have failed.
#[derive(Debug, Default)]
struct Pause {
    tries: u32,
    until: Millis,
}

impl Pause {
    fn begins(&mut self, turn: &Turn) {
        self.tries += 1;
        self.until = turn.after(pause(self.tries));
    }

    fn ends(&mut self) {
        *self = Self {
            tries: 0,
            until: Millis::MIN,
        };
    }
}

#[derive(Debug)]
struct Page {
    cursor: String,
    number: u32,
}

#[derive(Debug)]
struct Events {
    review: Review,
    cursor: String,
    /// One of them couldn't be taken over, so the whole review has to be read.
    is_whole_needed: bool,
}

#[derive(Debug)]
struct Reading {
    call: CallId,
    what: What,
    asked: u64,
    until: Millis,
    /// Something has happened meanwhile that makes its answer useless.
    is_void: bool,
}

#[derive(Clone, Debug)]
enum What {
    List { cursor: Option<String> },
    Whole(ReviewId),
    Events { review: ReviewId, had_cursor: bool },
}

/// The answer to "is there a review for this document?".
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Newest {
    Review(ReviewId),
    None,
    Unknown,
}

impl Look {
    /// The page is opened.
    pub fn begins(&mut self, named: Option<ReviewId>) {
        self.named = named;
        self.is_gone = false;
        self.newest = None;
        self.has_failed = false;
        self.whole = None;
        self.page = None;
        // The answers to a check and to a whole reading are as good for this opening. One page of events alone isn't.
        self.events = None;
        if let Some(reading) = &mut self.reading {
            reading.is_void |= matches!(reading.what, What::Events { .. });
        }
    }

    /// The Fonso runs on another computer now.
    pub fn has_moved(&mut self) {
        self.whole = None;
        self.page = None;
        self.is_void();
    }

    fn is_void(&mut self) {
        self.events = None;
        if let Some(reading) = &mut self.reading {
            reading.is_void = true;
        }
    }

    pub fn at_once(&mut self, turn: &Turn) {
        self.watch_at = Some(turn.now);
    }

    pub fn tries_now(&mut self, turn: &Turn) {
        self.has_failed = false;
        self.check_pause.ends();
        self.read_pause.ends();
        self.at_once(turn);
    }

    /// This review has to be read whole, by a reading that begins from now on.
    pub fn wants_whole(&mut self, review: ReviewId, turn: &Turn) {
        self.wanted.retain(|(wanted, _)| *wanted != review);
        self.wanted.push((review, turn.beat));
    }

    /// The review that new notes surely go into. `None` while that isn't known.
    pub fn surely(&self) -> Option<&ReviewId> {
        (self.named.as_ref())
            .or_else(|| self.newest.as_ref().and_then(|(review, _)| review.as_ref()))
    }

    /// Which review a set without one goes to. That there's none is believed only for a moment.
    pub fn newest(&self, turn: &Turn) -> Newest {
        match (self.surely(), &self.newest) {
            (Some(review), _) => Newest::Review(review.clone()),
            (None, Some((None, at))) if turn.now - at <= NONE_YET => Newest::None,
            _ => Newest::Unknown,
        }
    }

    /// A set waits for the check. It says whether that is new.
    pub fn checks_for_a_set(&mut self) -> bool {
        !std::mem::replace(&mut self.is_wanted, true)
    }

    /// The first set has begun a review.
    pub fn is_begun(&mut self, review: &ReviewId, turn: &Turn) {
        if self.named.is_none() {
            self.newest = Some((Some(review.clone()), turn.now));
            self.has_failed = false;
            self.page = None;
            self.is_void();
        }
    }

    /// A reading of the review was in vain.
    pub fn fails(&mut self, turn: &Turn) {
        self.read_pause.begins(turn);
    }

    /// The check was in vain.
    pub fn check_fails(&mut self, turn: &Turn) {
        self.has_failed = true;
        self.check_pause.begins(turn);
    }

    pub fn is_gone(&self) -> bool {
        self.is_gone
    }

    pub fn has_failed(&self) -> bool {
        self.has_failed
    }

    /// The list is asked right now for a set that waits.
    pub fn is_checking_for_a_set(&self) -> bool {
        self.is_wanted
            && (self.reading.as_ref())
                .is_some_and(|reading| matches!(reading.what, What::List { .. }))
    }

    /// Whether the check has its answer.
    pub fn is_known(&self) -> bool {
        self.named.is_some() || self.newest.is_some()
    }
}

impl Notes {
    /// The review that the page is about: the one it was opened from, or the document's newest. Until the computer has
    /// said which one that is, it's the newest that the phone has kept.
    pub(crate) fn current(&self) -> Option<&ReviewId> {
        if self.look.is_known() {
            return self.look.surely();
        }
        (self.held.values())
            .max_by_key(|held| held.review.created_at_ms)
            .map(|held| &held.review.id)
    }

    /// Asks for what comes next, one thing at a time.
    pub(crate) fn looks(&mut self) -> bool {
        if let Some(reading) = &self.look.reading {
            let (call, until) = (reading.call, reading.until);
            return self.turn.is_overdue(until) && {
                self.look_ended(call, CallEnd::Unknown);
                true
            };
        }
        if !self.is_here() || self.whereabouts.is_asked() {
            return false;
        }
        let Some(what) = self.next_reading() else {
            return false;
        };
        let request = match &what {
            What::List { cursor } => Request::list(&self.document, cursor.as_deref()),
            What::Whole(review) => Request::get(review),
            What::Events { review, .. } => {
                let kept = self.held.get(review);
                let kept = kept.and_then(|held| held.kept.cursor.as_deref());
                let more = self.look.events.as_ref();
                Request::watch(review, more.map(|events| &*events.cursor).or(kept))
            }
        };
        let Some(computer) = self.computer.clone() else {
            return false;
        };
        let number = self.turn.call_number();
        self.look.reading = Some(Reading {
            call: number,
            what,
            asked: self.turn.beat,
            until: self.turn.after(ANSWER),
            is_void: false,
        });
        self.turn.act(Action::Call(Call {
            number,
            computer,
            request,
        }));
        true
    }

    fn next_reading(&mut self) -> Option<What> {
        let look = &self.look;
        let is_checked = look.named.is_some()
            || match look.newest {
                Some(_) => !look.is_wanted,
                None => !look.is_wanted && !self.is_in_front,
            };
        if !is_checked && self.turn.has_come(look.check_pause.until) {
            let cursor = look.page.as_ref().map(|page| page.cursor.clone());
            return Some(What::List { cursor });
        }
        let wanted = look.wanted.first();
        let wanted = wanted.map(|(review, _)| What::Whole(review.clone()));
        let next = wanted.or_else(|| {
            let is_shown = self.is_in_front && !look.is_gone;
            let current = self.current().filter(|_| {
                // Before the check has an answer, the kept review could be the wrong one.
                is_shown && (look.is_known() || look.has_failed)
            })?;
            let review = current.clone();
            if look.whole.as_ref() != Some(&review) {
                return Some(What::Whole(review));
            }
            let kept = self.held.get(&review)?.kept.cursor.as_ref();
            let had_cursor = look.events.is_some() || kept.is_some();
            Some(What::Events { review, had_cursor })
        })?;
        let is_due = match next {
            What::Events { .. } if look.events.is_none() => look.watch_at,
            _ => None,
        };
        let at = look.read_pause.until.max(is_due.unwrap_or(Millis::MIN));
        self.turn.has_come(at).then_some(next)
    }

    /// The end of a reading. One that nobody waits for is let go.
    pub(crate) fn look_ended(&mut self, call: CallId, end: CallEnd) {
        let is_its = |reading: &mut Reading| reading.call == call;
        let Some(reading) = self.look.reading.take_if(is_its) else {
            return;
        };
        if reading.is_void {
            return;
        }
        let is_moving = self.standing == Standing::Moving;
        match (reading.what, end) {
            (What::List { cursor }, end) => self.list_ended(call, cursor.is_some(), end),
            (What::Whole(review), CallEnd::Answered(body)) => {
                match wire::read::<Review>(&body).filter(|read| read.id == review) {
                    Some(read) => {
                        self.look.read_pause.ends();
                        let asked = reading.asked;
                        (self.look.wanted)
                            .retain(|(wanted, since)| *wanted != review || *since > asked);
                        self.is_whole(read, Some(asked));
                    }
                    None => self.look.read_pause.begins(&self.turn),
                }
            }
            (What::Events { review, .. }, CallEnd::Answered(body)) => {
                match wire::read::<WatchPage>(&body).filter(|page| page.review == review) {
                    Some(page) => self.events_come(page),
                    None => self.look.read_pause.begins(&self.turn),
                }
            }
            (What::Whole(review) | What::Events { review, .. }, CallEnd::Refused(refusal))
                if refusal.may_have_moved() && !is_moving =>
            {
                self.look.events = None;
                self.doubts(call, Doubt::Review(review, !refusal.is_released()));
            }
            (What::Events { review, had_cursor }, CallEnd::Refused(refusal))
                if refusal.is("invalid_cursor") && had_cursor =>
            {
                // Whatever the reason, nobody can say any more what is missing.
                self.look.events = None;
                self.look.whole = None;
                if let Some(held) = self.held.get_mut(&review)
                    && held.kept.cursor.take().is_some()
                {
                    held.saver.changes(&self.turn);
                }
            }
            (What::Events { .. }, _) => {
                self.look.events = None;
                self.look.watch_at = Some(self.turn.after(WATCH));
            }
            (What::Whole(_), _) => self.look.read_pause.begins(&self.turn),
        }
    }

    fn list_ended(&mut self, call: CallId, had_cursor: bool, end: CallEnd) {
        let page = match end {
            CallEnd::Answered(body) => wire::read::<ListPage>(&body),
            CallEnd::Refused(refusal) => {
                if refusal.is("invalid_subject") && self.is_attachment() {
                    return self.takes_no_notes();
                }
                if refusal.is_released() {
                    self.look.page = None;
                    return self.doubts(call, Doubt::List(false));
                }
                if refusal.is("invalid_cursor") && had_cursor {
                    // Once more from the beginning. With the pause after a failure it can't go round and round.
                    self.look.page = None;
                }
                None
            }
            CallEnd::DidNotRun | CallEnd::Unknown => None,
        };
        let number = self.look.page.as_ref().map_or(1, |page| page.number);
        let Some(page) = page.filter(|_| number <= PAGES) else {
            self.look.page = None;
            return self.look.check_fails(&self.turn);
        };
        // The newest comes first, so the first one that fits is it. The filter of the list is checked once more: notes in
        // another question's review would reach somebody else.
        let newest = (page.reviews.into_iter())
            .find(|row| row.subject.document(&row.agent_id).as_ref() == Some(&self.document))
            .map(|row| row.id);
        let before = self.look.page.take().map(|page| page.cursor);
        match (newest, page.next_cursor) {
            (None, Some(cursor)) if before.as_ref() != Some(&cursor) => {
                self.look.page = Some(Page {
                    cursor,
                    number: number + 1,
                });
            }
            // The same page again and again: nobody can say whether there is a review.
            (None, Some(_)) => self.look.check_fails(&self.turn),
            // This phone knows one. If it has moved along with its Fonso, the old computer lists nothing.
            (None, None) if !self.held.is_empty() => self.doubts(call, Doubt::List(true)),
            (newest, _) => self.has_newest(newest),
        }
    }

    /// The document surely has no review, whatever this phone has kept.
    pub(crate) fn has_no_review(&mut self) {
        let gone: Vec<ReviewId> = self.held.keys().cloned().collect();
        for review in &gone {
            self.review_is_gone(review);
        }
        self.has_newest(None);
    }

    fn has_newest(&mut self, newest: Option<ReviewId>) {
        self.look.newest = Some((newest, self.turn.now));
        self.look.is_wanted = false;
        self.look.has_failed = false;
        self.look.check_pause.ends();
    }

    pub(crate) fn is_attachment(&self) -> bool {
        matches!(self.document, Document::Attachment { .. })
    }

    /// The document isn't a text. What waits for the check comes back as drafts, and stays readable.
    fn takes_no_notes(&mut self) {
        self.takes_none = true;
        self.look.newest = Some((None, self.turn.now));
        self.look.is_wanted = false;
        self.look.has_failed = false;
        let sets = std::mem::take(&mut self.written.sets);
        for set in sets {
            if set.request.is_none() && !set.notes.is_empty() {
                self.verdict_loses(&set.number);
                self.written.comes_back(set);
                self.saver.changes_now(&self.turn);
            } else {
                self.written.sets.push(set);
            }
        }
    }

    pub(crate) fn review_is_gone(&mut self, review: &ReviewId) {
        self.look.wanted.retain(|(wanted, _)| wanted != review);
        self.look.events = None;
        // The computer has had them. There's nothing left to compare them with.
        let before = self.written.taken.len();
        (self.written.taken).retain(|set| set.review.as_ref() != Some(review));
        if before != self.written.taken.len() {
            self.saver.changes_now(&self.turn);
        }
        // Nobody can say any more whether these have ever been there, and the words must not be lost.
        let is_read = |verdict: &mut Verdict| {
            verdict.read_at.is_some() && verdict.set.review.as_ref() == Some(review)
        };
        if let Some(verdict) = self.written.verdict.take_if(is_read) {
            self.written.comes_back(verdict.set);
            self.saver.changes_now(&self.turn);
        }
        if self.look.named.as_ref() == Some(review) {
            self.look.is_gone = true;
        } else if self.look.surely() == Some(review) {
            self.look.newest = None;
            // The list may still name it, so the check doesn't come right away.
            self.look.check_fails(&self.turn);
        }
        self.forgets(review);
    }

    /// A whole review has come. It says whether it's taken over: one that may be older than what the phone has changes
    /// nothing.
    ///
    /// `asked` is when it was asked for. What was asked for after the phone's state had come is newer for sure, also when
    /// the computer's clock was set back meanwhile. Otherwise the review's own time decides. That's also so when nobody
    /// knows when the state was made (`None`): a repeated set can bring the receipt of its first time.
    pub(crate) fn is_whole(&mut self, review: Review, asked: Option<u64>) -> bool {
        let id = review.id.clone();
        let known = self.held.get(&id);
        let is_newer = known.is_none_or(|held| {
            asked.is_some_and(|asked| asked >= held.came)
                || review.updated_at_ms > held.review.updated_at_ms
                || review == held.review
        });
        if !is_newer {
            return false;
        }
        if self.current().is_none_or(|current| *current == id) {
            self.look.whole = Some(id.clone());
        }
        // Events that were asked for before are older than this, and would turn the page back.
        self.look.events = None;
        if let Some(reading) = &mut self.look.reading
            && matches!(reading.what, What::Events { .. })
        {
            reading.is_void = true;
            self.look.watch_at = Some(self.turn.now);
        }
        let is_known = known.is_some();
        let held = (self.held.entry(id.clone())).or_insert_with(|| Held::new(review.clone()));
        if !is_known || held.review != review {
            held.review = review;
            held.saver.changes_now(&self.turn);
        }
        held.came = self.turn.beat;
        self.is_recognized_in(&id, asked);
        true
    }

    /// A page of events. They're shown when the last one is there: in between, an event that is older than the page could
    /// turn it back for a moment.
    fn events_come(&mut self, page: WatchPage) {
        self.look.read_pause.ends();
        let Some(held) = self.held.get_mut(&page.review) else {
            return;
        };
        let events = self.look.events.take();
        let has_begun = events.is_some();
        let mut events = events.unwrap_or_else(|| Events {
            review: held.review.clone(),
            cursor: String::new(),
            is_whole_needed: false,
        });
        for event in &page.events {
            events.is_whole_needed |= !events.review.takes_over(event);
        }
        let is_moving_on = page.cursor != events.cursor || !page.events.is_empty();
        events.cursor = page.cursor;
        if page.more && (is_moving_on || !has_begun) {
            self.look.events = Some(events);
            return;
        }
        if events.is_whole_needed {
            self.look.whole = None;
        } else if held.review != events.review {
            held.review = events.review;
            held.came = self.turn.beat;
            held.saver.changes_now(&self.turn);
        }
        if held.kept.cursor.as_ref() != Some(&events.cursor) {
            held.kept.cursor = Some(events.cursor);
            held.saver.changes(&self.turn);
        }
        self.look.watch_at = Some(self.turn.after(WATCH));
    }
}
