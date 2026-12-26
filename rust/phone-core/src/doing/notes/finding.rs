//! From a review to its document. An alert and a question name only the review, and the review says what it's on.
//!
//! A review is only where its Fonso is, and here nobody knows which Fonso that is. So one computer is asked after the other, and
//! the first that has it is the right one. **When all have said no, it still can have passed by:** its Fonso has gone from a computer
//! that wasn't asked yet to one that was. So it's asked where all Fonsos are. When each is where it was before the first question,
//! with the same number of moves, the review is gone. Otherwise all computers are asked once more.

use phone_changes::Answer;
use phone_notes::{CallEnd, CannotOpen, Event, FromReview, Record, ReviewId, SameSince};
use phone_store::{Error, KeptReview};
use phone_views::{ComputerKey, Millis, Now, QuestionId};

use super::super::facts::Places;
use super::super::{Do, Doing};
use super::{PLACES, READING, end_of};
use crate::calls::Call;
use crate::storing::Job;

/// A review whose document isn't known yet.
pub(super) struct Finding {
    review: ReviewId,
    /// The computer that has named it. It's asked first.
    first: Option<ComputerKey>,
    /// The page waits for it, or these questions.
    pub for_page: bool,
    pub questions: Vec<QuestionId>,
    /// The computers that were asked and don't have it, and whether one of them didn't answer.
    asked: Vec<ComputerKey>,
    silent: Vec<ComputerKey>,
    /// Somebody is being asked just now, the storage first.
    is_out: bool,
    /// So many questions have gone out to computers.
    count: u64,
    /// The number of the first one of this round. In a round each computer is asked once.
    round: u64,
    places: SameSince<Places>,
    /// All computers have said no, and now it's asked where the Fonsos are: since when, and until when.
    waits: Option<(Millis, Millis)>,
}

impl Finding {
    pub fn wake_at(&self) -> Option<Millis> {
        self.waits.map(|(_, until)| until)
    }

    fn begins_a_round(&mut self) {
        self.asked.clear();
        self.round = self.count + 1;
    }
}

/// Who needs the document of a review.
pub(super) enum For {
    Page,
    Question(QuestionId),
}

impl Doing {
    pub(super) fn finds(&mut self, review: &ReviewId, first: Option<ComputerKey>, whom: For) {
        let at = (self.notes.finding.iter()).position(|finding| finding.review == *review);
        let at = at.unwrap_or_else(|| {
            self.notes.finding.push(Finding {
                review: review.clone(),
                first,
                for_page: false,
                questions: Vec::new(),
                asked: Vec::new(),
                silent: Vec::new(),
                is_out: true,
                count: 0,
                round: 1,
                places: SameSince::default(),
                waits: None,
            });
            self.act(Do::Job(Job::ReadReview(review.clone())));
            self.notes.finding.len() - 1
        });
        let finding = &mut self.notes.finding[at];
        match whom {
            For::Page => finding.for_page = true,
            For::Question(question) => finding.questions.push(question),
        }
    }

    fn finding(&mut self, review: &ReviewId) -> Option<&mut Finding> {
        (self.notes.finding.iter_mut()).find(|finding| finding.review == *review)
    }

    /// The storage says what it has kept of the review.
    pub fn review_was_read(
        &mut self,
        review: &ReviewId,
        kept: Result<Option<KeptReview>, Error>,
        now: Now,
    ) {
        let kept = kept.unwrap_or(None).map(|kept| Record::new(kept.record));
        match kept.as_ref().and_then(FromReview::kept) {
            Some(from) => self.is_found(review, &from, now),
            None => {
                if let Some(finding) = self.finding(review) {
                    finding.is_out = false;
                    self.asks_the_next(review, now);
                }
            }
        }
    }

    /// Asks one computer after the other.
    fn asks_the_next(&mut self, review: &ReviewId, now: Now) {
        let here: Vec<ComputerKey> = (self.computers.iter())
            .filter(|(number, _)| self.here.contains(number))
            .map(|(_, key)| key.clone())
            .collect();
        let has_absent = here.len() < self.computers.len();
        let is_free = |finding: &&mut Finding| !finding.is_out && finding.waits.is_none();
        let Some(finding) = self.finding(review).filter(is_free) else {
            return;
        };
        let is_new = |key: &&ComputerKey| {
            here.contains(key) && !finding.asked.contains(key) && !finding.silent.contains(key)
        };
        let first = finding.first.iter().find(is_new);
        if let Some(computer) = first.or_else(|| here.iter().find(is_new)).cloned() {
            finding.is_out = true;
            finding.count += 1;
            let request = FromReview::request(review);
            let call = Call {
                service: request.service(),
                operation: "review.get",
                params: request.params().to_owned(),
            };
            return self.look_for_a_review(review.clone(), computer, call, READING);
        }
        if has_absent || !finding.silent.is_empty() {
            return self.is_not_found(review, CannotOpen::NoAnswer, now);
        }
        if finding.asked.is_empty() {
            // There is no computer.
            return self.is_not_found(review, CannotOpen::Gone, now);
        }
        finding.waits = Some((now.steady, now.steady.saturating_add(PLACES)));
        self.act(Do::PlacesAreOld);
    }

    /// The lists say where the Fonsos are, or the time for that is over.
    pub(super) fn finding_knows_the_places(&mut self, now: Now) {
        let asked = self.seen.places_asked;
        let places = &self.seen.places;
        let (mut gone, mut unknown, mut again) = (Vec::new(), Vec::new(), Vec::new());
        for finding in &mut self.notes.finding {
            // Also before anybody was asked: a place that was known before the question is what the later one is compared with.
            let since = places.clone().map(|places| {
                let so_far = finding.count;
                finding.places.since(places, so_far)
            });
            let Some((asks, until)) = finding.waits else {
                continue;
            };
            let review = finding.review.clone();
            // One that was paired meanwhile hasn't been asked yet.
            let mut computers = self.computers.iter();
            let all_were_asked = computers.all(|(_, key)| finding.asked.contains(key));
            match since.filter(|_| asked.is_some_and(|asked| asked >= asks)) {
                Some(since) if finding.round > since && all_were_asked => gone.push(review),
                Some(_) => {
                    finding.begins_a_round();
                    again.push(review);
                }
                None if until <= now.steady => {
                    // As soon as a computer has a new session, all of them are asked once more.
                    finding.begins_a_round();
                    unknown.push(review);
                }
                None => continue,
            }
            finding.waits = None;
        }
        for review in gone {
            self.is_not_found(&review, CannotOpen::Gone, now);
        }
        for review in unknown {
            self.is_not_found(&review, CannotOpen::NoAnswer, now);
        }
        for review in again {
            self.asks_the_next(&review, now);
        }
    }

    pub(in crate::doing) fn review_was_asked(
        &mut self,
        review: &ReviewId,
        computer: ComputerKey,
        answer: Option<Answer>,
        now: Now,
    ) {
        let end: CallEnd = end_of(answer);
        let Some(finding) = self.finding(review) else {
            return;
        };
        finding.is_out = false;
        match FromReview::read(review, &end) {
            Ok(from) => return self.is_found(review, &from, now),
            Err(CannotOpen::Gone) => finding.asked.push(computer),
            Err(CannotOpen::NoAnswer) => finding.silent.push(computer),
            Err(why @ CannotOpen::NotOnThePhone) => return self.is_not_found(review, why, now),
        }
        self.asks_the_next(review, now);
    }

    /// A computer is there again. It's asked for what it couldn't say.
    pub(in crate::doing) fn finds_again(&mut self, computer: &ComputerKey, now: Now) {
        for finding in &mut self.notes.finding {
            finding.silent.retain(|its| its != computer);
        }
        let reviews = self.notes.finding.iter().map(|its| its.review.clone());
        for review in reviews.collect::<Vec<_>>() {
            self.asks_the_next(&review, now);
        }
    }

    fn is_found(&mut self, review: &ReviewId, from: &FromReview, now: Now) {
        let at = (self.notes.finding.iter()).position(|finding| finding.review == *review);
        let Some(finding) = at.map(|at| self.notes.finding.remove(at)) else {
            return;
        };
        self.begins_paper(from.document(), None);
        if finding.for_page {
            self.page_is_on(from.document(), Some(from.clone()), now);
        }
        for question in finding.questions {
            self.question_is_on(&question, from, now);
        }
    }

    /// It's said, and when a computer was missing it goes on looking as soon as one comes back.
    fn is_not_found(&mut self, review: &ReviewId, why: CannotOpen, now: Now) {
        let Some(finding) = self.finding(review) else {
            return;
        };
        let (for_page, questions) = (finding.for_page, finding.questions.clone());
        if why != CannotOpen::NoAnswer {
            self.notes
                .finding
                .retain(|finding| finding.review != *review);
        }
        if for_page {
            self.page_has_no_document(why);
        }
        if why != CannotOpen::NoAnswer {
            for question in questions {
                // Nothing can be written on it here, so nothing can stay behind.
                self.tell_question_of_no_notes(&question, now);
                self.tells_of_waiting_notes(&question, now);
            }
        }
    }

    /// The page was closed, or a question's.
    pub(super) fn nobody_finds(&mut self, page: bool, question: Option<&QuestionId>) {
        for finding in &mut self.notes.finding {
            finding.for_page &= !page;
            finding.questions.retain(|its| Some(its) != question);
        }
        (self.notes.finding).retain(|finding| finding.for_page || !finding.questions.is_empty());
    }

    /// Somebody looks at a paper from now on.
    pub(super) fn opens_paper(
        &mut self,
        document: &phone_notes::Document,
        review: Option<FromReview>,
        now: Now,
    ) {
        if let Some(paper) = self.notes.papers.get_mut(document) {
            paper.is_open = true;
            self.tell_paper(document, Event::Open { review }, now);
        }
    }
}
