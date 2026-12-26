//! The way of a set: from "Send" to the computer's receipt, with or without a question's answer.
//!
//! A set is on the storage before anything of it leaves. Its call is made once, when it's its turn, and from then on only
//! ever repeated byte for byte. The computer remembers its number for good, also when the Fonso has moved with its review.
//! So a repeat never makes anything twice, and there is no limit to them.

use std::sync::Arc;

use phone_merge::QuestionId;

use crate::events::{
    Action, Call, CallEnd, CallId, Refusal, Request, ReviewId, SetNumber, VerdictEnd,
};
use crate::held::Own;
use crate::limits::ANSWER;
use crate::look::Newest;
use crate::machine::Notes;
use crate::page::{Count, NotSent, Problem, TooLong, WithAnAnswer};
use crate::place::Doubt;
use crate::review::{Receipt, Review};
use crate::wire::{self, Part};
use crate::written::{Set, Verdict, WrittenAnswer, WrittenNote};

impl Notes {
    // ---- "Send".

    pub(crate) fn sends(&mut self, number: SetNumber) {
        if self.is_unreadable || self.knows_number(&number) {
            return;
        }
        let mut set = Set::new(number);
        let ready = self.takes_ready_notes(true);
        set.version = ready.first().and(self.shown_version());
        set.notes = ready;
        set.answers = extract(&mut self.written.answers, WrittenAnswer::is_ready);
        set.marks = std::mem::take(&mut self.written.marks);
        // When the newest review isn't known, the set waits until it is.
        set.review = self.look.surely().cloned();
        set.run.since = Some(self.turn.now);
        self.is_on_its_way(set);
    }

    fn is_on_its_way(&mut self, mut set: Set) {
        if set.is_empty() {
            return;
        }
        let problems = (set.notes.iter_mut().map(|note| &mut note.problem))
            .chain(set.answers.iter_mut().map(|answer| &mut answer.problem))
            .chain(set.marks.iter_mut().map(|mark| &mut mark.problem));
        problems.for_each(|problem| *problem = None);
        self.written.not_sent = None;
        self.was_sent = false;
        set.run.state = self.saver.changes_now(&self.turn);
        self.written.sets.push(set);
    }

    /// Whether these notes could go now. Without a version of the document nobody can say what they're about.
    pub(crate) fn is_ready(&self, note: &WrittenNote) -> bool {
        self.text.is_some() && self.may_go(note)
    }

    fn may_go(&self, note: &WrittenNote) -> bool {
        !self.takes_none && note.has_words() && !note.waits_for_words()
    }

    /// Whether something of the person's could still go from here, or is on its way.
    pub fn has_unsent(&self) -> bool {
        let written = &self.written;
        written.notes.iter().any(|note| self.may_go(note))
            || written.answers.iter().any(WrittenAnswer::is_ready)
            || !written.marks.is_empty()
            || !written.sets.is_empty()
            || written.verdict.is_some()
    }

    /// Everything of the person's that the computer hasn't taken yet: what is written, and what is on its way. What has no words
    /// doesn't count. It's the same number as [`Unsent::all`](crate::Unsent::all) of the record, but it changes with each letter and
    /// not only when the record is written.
    pub fn unsent(&self) -> Count {
        let written = &self.written;
        let mut unsent = Count {
            notes: (written.notes.iter())
                .filter(|note| !note.is_blank())
                .count(),
            answers: (written.answers.iter())
                .filter(|answer| !answer.text.trim().is_empty())
                .count(),
            marks: written.marks.len(),
        };
        let verdict = written.verdict.iter().map(|verdict| &verdict.set);
        for set in written.sets.iter().chain(verdict) {
            unsent.add(set.count());
        }
        unsent
    }

    /// What would go with the answer of a question that names this review.
    ///
    /// The computer wants no version there, so the notes can go although nobody has opened the document since the start of
    /// the app. Answers and marks for another review stay, and go with the next "Send".
    pub fn with_an_answer(&self, review: &ReviewId) -> WithAnAnswer {
        let written = &self.written;
        let goes = written.notes.iter().filter(|note| self.may_go(note));
        let mut with = WithAnAnswer {
            goes: Count {
                notes: goes.count(),
                answers: (written.answers.iter())
                    .filter(|its| its.review == *review && its.is_ready())
                    .count(),
                marks: (written.marks.iter())
                    .filter(|its| its.review == *review)
                    .count(),
            },
            ..WithAnAnswer::default()
        };
        with.cannot = written.notes.len() - with.goes.notes;
        with.edition = self.edition;
        let verdict = written.verdict.iter().map(|verdict| &verdict.set);
        for set in written.sets.iter().chain(verdict) {
            with.before.add(set.count());
        }
        with
    }

    fn shown_version(&self) -> Option<Arc<str>> {
        self.text.as_ref().map(|text| text.version().clone())
    }

    /// The notes that are ready, each with its passage as it stands in the version that is shown. One that isn't in this
    /// version goes as it was made: the computer wants its lines, and the quote says what is meant.
    fn takes_ready_notes(&mut self, needs_the_text: bool) -> Vec<WrittenNote> {
        let ready: Vec<bool> = (self.written.notes.iter())
            .map(|note| self.is_ready(note) || (!needs_the_text && self.may_go(note)))
            .collect();
        let mut ready = ready.into_iter();
        let mut notes = extract(&mut self.written.notes, |_| ready.next().unwrap_or(false));
        for note in &mut notes {
            let place = (self.places.get(&note.key())).and_then(|(_, place)| place.as_ref());
            if let (Some(text), Some(place)) = (&self.text, place) {
                note.sent_as = crate::Passage::of(text, place.bytes.clone()).ok();
            }
        }
        notes
    }

    // ---- With a question's answer.

    /// The notes go with the question's answer. The service takes no answers and marks there, so those go before it as a
    /// set of their own.
    pub(crate) fn gives_verdict(
        &mut self,
        number: SetNumber,
        question: QuestionId,
        review: ReviewId,
    ) {
        if self.knows_number(&number) {
            return;
        }
        if self.is_unreadable || self.written.verdict.is_some() {
            return self.turn.act(Action::VerdictStays(number));
        }
        let mut before = Set::new(format!("{number}-1").into());
        before.answers = extract(&mut self.written.answers, |answer| {
            answer.review == review && answer.is_ready()
        });
        before.marks = extract(&mut self.written.marks, |mark| mark.review == review);
        before.review = Some(review.clone());
        before.run.since = Some(self.turn.now);
        self.is_on_its_way(before);

        let mut set = Set::new(number);
        set.notes = self.takes_ready_notes(false);
        set.version = self.shown_version();
        set.review = Some(review);
        self.written.not_sent = None;
        self.was_sent = false;
        // Everything that the person has sent before has to be there before the answer.
        let after = self
            .written
            .sets
            .iter()
            .map(|set| set.number.clone())
            .collect();
        self.written.verdict = Some(Verdict {
            set,
            question,
            is_handed_over: false,
            after,
            was_said: false,
            is_unsure: false,
            read_at: None,
            was_open: false,
        });
        self.saver.changes_now(&self.turn);
    }

    pub(crate) fn verdict_goes_on(&mut self) -> bool {
        let Some(verdict) = &mut self.written.verdict else {
            return false;
        };
        if verdict.was_said {
            return false;
        }
        let waits = (self.written.sets.iter()).any(|set| verdict.after.contains(&set.number));
        if waits {
            return false;
        }
        if !verdict.is_handed_over {
            verdict.is_handed_over = true;
            verdict.set.run.state = self.saver.changes_now(&self.turn);
            return true;
        }
        if !self.saver.has(verdict.set.run.state) {
            return false;
        }
        verdict.was_said = true;
        let number = verdict.set.number.clone();
        let review_round =
            (!verdict.set.notes.is_empty()).then(|| wire::review_round(&verdict.set));
        self.turn.act(Action::HandOver {
            number,
            review_round,
        });
        true
    }

    /// A set that had to go before the verdict wasn't taken, so the verdict stays, too.
    pub(crate) fn verdict_loses(&mut self, number: &SetNumber) {
        let waited = |verdict: &mut Verdict| !verdict.was_said && verdict.after.contains(number);
        if let Some(verdict) = self.written.verdict.take_if(waited) {
            self.turn
                .act(Action::VerdictStays(verdict.set.number.clone()));
            self.written.comes_back(verdict.set);
        }
    }

    pub(crate) fn verdict_is_not_stored(&mut self) {
        if let Some(verdict) = self.written.verdict.take_if(|verdict| !verdict.was_said) {
            self.turn
                .act(Action::VerdictStays(verdict.set.number.clone()));
            self.written.comes_back(verdict.set);
            self.written.not_sent = Some(NotSent {
                problem: Problem::NotStored,
                is_marked: false,
            });
        }
    }

    pub(crate) fn verdict_ended(&mut self, number: &SetNumber, end: VerdictEnd) {
        let is_it = |verdict: &mut Verdict| verdict.set.number == *number;
        let Some(mut verdict) = self.written.verdict.take_if(is_it) else {
            return;
        };
        match end {
            VerdictEnd::Taken => self.is_taken(verdict.set, None),
            VerdictEnd::NotTaken => {
                self.written.comes_back(verdict.set);
                self.saver.changes_now(&self.turn);
            }
            VerdictEnd::Open | VerdictEnd::Over if verdict.set.notes.is_empty() => {
                // Nothing went along, so nothing can be missing.
                self.saver.changes_now(&self.turn);
            }
            VerdictEnd::Unknown | VerdictEnd::Open | VerdictEnd::Over => {
                verdict.is_unsure = true;
                if end != VerdictEnd::Unknown {
                    verdict.read_at.get_or_insert(self.turn.beat);
                    verdict.was_open = end == VerdictEnd::Open;
                }
                // If the notes are in the review, that answers it, too.
                if let Some(review) = &verdict.set.review {
                    self.look.wants_whole(review.clone(), &self.turn);
                }
                self.written.verdict = Some(verdict);
            }
        }
    }

    // ---- The person ends a set.

    fn takes_out(&mut self, number: &SetNumber, may_have_arrived: bool) -> Option<Set> {
        let at = self.written.sets.iter().position(|set| {
            set.number == *number
                && set.run.out.is_none()
                && set.may_have_arrived() == may_have_arrived
        })?;
        self.saver.changes_now(&self.turn);
        Some(self.written.sets.remove(at))
    }

    pub(crate) fn takes_back(&mut self, number: &SetNumber) {
        if let Some(set) = self.takes_out(number, false) {
            self.written.comes_back(set);
            self.verdict_loses(number);
        }
    }

    pub(crate) fn deletes(&mut self, number: &SetNumber) {
        if let Some(set) = self.takes_out(number, true) {
            // If it has arrived, the review shows it.
            if let Some(review) = set.review {
                self.look.wants_whole(review, &self.turn);
            }
            self.verdict_loses(number);
        }
    }

    // ---- The oldest set.

    pub(crate) fn first_set_goes_on(&mut self) -> bool {
        let is_here = self.is_here() && !self.whereabouts.is_asked();
        let Some(set) = self.written.sets.first_mut() else {
            return false;
        };
        if let Some((call, until, _)) = set.run.out {
            // An answer that nobody brings says nothing about the set.
            return self.turn.is_overdue(until) && {
                self.set_ended(call, CallEnd::Unknown);
                true
            };
        }
        if !is_here || !self.turn.has_come(set.run.not_before) {
            return false;
        }
        if set.request.is_none() {
            return self.is_addressed();
        }
        if !self.saver.has(set.run.state) {
            return false;
        }
        let Some((computer, request)) = self.computer.clone().zip(set.request.clone()) else {
            return false;
        };
        let number = self.turn.call_number();
        set.run.out = Some((number, self.turn.after(ANSWER), self.turn.beat));
        set.run.sent_to = Some(computer.clone());
        let call = Call {
            number,
            computer,
            request,
        };
        self.turn.act(Action::Call(call));
        true
    }

    /// Makes the call of the oldest set, now that the computer is there. What belongs to another review becomes a set of
    /// its own behind it.
    fn is_addressed(&mut self) -> bool {
        let Some(set) = self.written.sets.first() else {
            return false;
        };
        let review = if set.notes.is_empty() {
            let first = (set.answers.first().map(|answer| &answer.review))
                .or(set.marks.first().map(|mark| &mark.review));
            first.cloned()
        } else if let Some(review) = &set.review {
            Some(review.clone())
        } else {
            match self.look.newest(&self.turn) {
                Newest::Review(review) => Some(review),
                Newest::None => None,
                Newest::Unknown => return self.look.checks_for_a_set(),
            }
        };
        let mut set = self.written.sets.remove(0);
        let mut other = Set::new("".into());
        let is_other = |its: &ReviewId| Some(its) != review.as_ref();
        other.answers = extract(&mut set.answers, |answer| is_other(&answer.review));
        other.marks = extract(&mut set.marks, |mark| is_other(&mark.review));
        set.request = Some(match &review {
            Some(review) => Request::round(review, &set),
            None => Request::create(&self.document, &set),
        });
        set.review = review;
        let state = self.saver.changes_now(&self.turn);
        set.run.state = state;
        if !other.is_empty() {
            other.number = format!("{}-1", set.number).into();
            other.run = set.run.clone();
            if let Some(verdict) = &mut self.written.verdict
                && verdict.after.contains(&set.number)
            {
                verdict.after.push(other.number.clone());
            }
            self.written.sets.insert(0, other);
        }
        self.written.sets.insert(0, set);
        true
    }

    /// The end of a set's call. It gives the end back if it's of another call.
    pub(crate) fn set_ended(&mut self, call: CallId, end: CallEnd) -> Option<CallEnd> {
        let is_its = |set: &Set| set.run.out.is_some_and(|(out, ..)| out == call);
        let Some(at) = self.written.sets.iter().position(is_its) else {
            return Some(end);
        };
        let is_moving = self.standing == crate::Standing::Moving;
        let set = &mut self.written.sets[at];
        let asked = set.run.out.take().map_or(0, |(.., beat)| beat);
        set.run.is_frozen = false;
        match end {
            CallEnd::Answered(body) => {
                let receipt = wire::read::<Receipt>(&body);
                if let Some(receipt) = receipt.filter(|receipt| receipt.is_for(set)) {
                    let set = self.written.sets.remove(at);
                    self.is_taken(set, Some((receipt, asked)));
                    return None;
                }
                // It has probably taken it, but nothing here shows it.
                set.run.is_in_doubt = true;
            }
            CallEnd::Refused(refusal) if !is_moving && refusal.may_have_moved() => {
                if set.run.sent_to != self.computer {
                    // It's from the old computer, and everything is on the new one by now.
                    set.run.not_before = self.turn.now;
                    return None;
                }
                let doubt = Doubt::Set(set.number.clone(), refusal);
                self.doubts(call, doubt);
                return None;
            }
            CallEnd::Refused(refusal) => {
                set.run.is_frozen = refusal.is_frozen();
                if !is_moving && !refusal.passes(set.run.is_in_doubt) {
                    let set = self.written.sets.remove(at);
                    self.is_refused(set, &refusal);
                    return None;
                }
            }
            CallEnd::DidNotRun => {}
            CallEnd::Unknown => set.run.is_in_doubt = true,
        }
        set.run.waits(&self.turn);
        None
    }

    /// The computer has the set. It stays in the record until the kept review shows all of it, so that nothing the person
    /// has just sent is ever missing on the page.
    fn is_taken(&mut self, mut set: Set, receipt: Option<(Receipt, u64)>) {
        self.was_sent = true;
        set.run.out = None;
        set.run.taken_at = self.turn.beat;
        if let Some((receipt, asked)) = receipt {
            let review = receipt.review.id.clone();
            set.run.taken_as = (receipt.replies.iter())
                .map(|taken| taken.reply.clone())
                .collect();
            let is_first = set.review.is_none();
            set.review = Some(review.clone());
            if is_first {
                self.look.is_begun(&review, &self.turn);
            }
            // A repeat's answer may be the one of the first time, so only its own time says whether it's newer.
            let asked = (!receipt.replayed).then_some(asked);
            if self.is_whole(receipt.review, asked) {
                self.is_shown_in(&review, &mut set);
            } else {
                self.look.wants_whole(review, &self.turn);
            }
            self.written.taken.push(set);
        } else {
            if let Some(review) = &set.review {
                self.look.wants_whole(review.clone(), &self.turn);
            }
            self.written.taken.push(set);
            // It must not count as "nobody knows" after the next start.
            self.saver.changes_now(&self.turn);
        }
    }

    /// The review shows all of the set. What only this phone knows of it is where its passages stood.
    fn is_shown_in(&mut self, review: &ReviewId, set: &mut Set) {
        set.run.out = None;
        set.run.is_shown = true;
        set.review = Some(review.clone());
        let Some(held) = self.held.get_mut(review) else {
            return;
        };
        for note in &set.notes {
            let Some(made) = note.passage_to_send().and_then(crate::Passage::made) else {
                continue;
            };
            let version = match &note.sent_as {
                Some(_) => set.version.as_ref(),
                None => Some(&note.version),
            };
            let own = Own {
                version: version.unwrap_or(&note.version).clone(),
                start: made.start,
            };
            held.kept.own.insert(note.id.as_str().into(), own);
            held.saver.changes_now(&self.turn);
        }
    }

    /// Nothing of the set was taken. Everything in it can be changed again, and the next try has a new number.
    pub(crate) fn is_refused(&mut self, mut set: Set, refusal: &Refusal) {
        let problem = refusal.problem();
        let part = refusal.part().or_else(|| too_long(&set, &problem));
        let marked = match part {
            Some(Part::Note(at)) => set.notes.get_mut(at).map(|note| &mut note.problem),
            Some(Part::Answer(at)) => set.answers.get_mut(at).map(|answer| &mut answer.problem),
            Some(Part::Mark(at)) => set.marks.get_mut(at).map(|mark| &mut mark.problem),
            None => None,
        };
        let is_marked = marked.is_some();
        if let Some(marked) = marked {
            *marked = Some(problem.clone());
        }
        match (&problem, &set.review) {
            (Problem::NotText, _) if !is_marked => self.takes_none = self.is_attachment(),
            (Problem::ReviewGone, Some(review)) => {
                let review = review.clone();
                self.review_is_gone(&review);
            }
            _ => {}
        }
        self.written.not_sent = Some(NotSent { problem, is_marked });
        self.verdict_loses(&set.number);
        self.written.comes_back(set);
        self.saver.changes_now(&self.turn);
    }

    /// Lets go of what the kept review shows by now.
    pub(crate) fn lets_go_of_taken_sets(&mut self) -> bool {
        let before = self.written.taken.len();
        let held = &self.held;
        self.written.taken.retain(|set| {
            let held = set.review.as_ref().and_then(|review| held.get(review));
            // The review has to be on the storage. Until then the set alone knows what was sent.
            !held.is_some_and(|held| set.run.is_shown && held.saver.is_kept())
        });
        let has_changed = before != self.written.taken.len();
        if has_changed {
            self.saver.changes_now(&self.turn);
        }
        has_changed
    }

    /// Looks for what was written here in a review that was just read.
    pub(crate) fn is_recognized_in(&mut self, id: &ReviewId, asked: Option<u64>) {
        let Some(review) = self.held.get(id).map(|held| &held.review) else {
            return;
        };
        let is_in = |note: &WrittenNote| is_note_in(review, note);
        // The receipt was lost, but the round is there. It was taken as a whole.
        let is_here = |set: &Set| {
            let is_round =
                (review.rounds.iter()).any(|round| *round.send_id == *set.number.as_str());
            !set.notes.is_empty() && (is_round || set.notes.iter().all(is_in))
        };
        let mut arrived = Vec::new();
        if let Some(at) =
            (self.written.sets.iter()).position(|set| set.may_have_arrived() && is_here(set))
        {
            arrived.push(self.written.sets.remove(at));
        }
        if let Some(verdict) = (self.written.verdict)
            .take_if(|verdict| verdict.is_handed_over && is_here(&verdict.set))
        {
            arrived.push(verdict.set);
        }
        // A question's answer was recorded without the notes that had to go with it. They're drafts again.
        let mut left_behind = Vec::new();
        let mut never_left = None;
        let is_newer = |read: u64| asked.is_some_and(|asked| asked >= read);
        if let Some(verdict) = (self.written.verdict).take_if(|verdict| {
            verdict.set.review.as_ref() == Some(id) && verdict.read_at.is_some_and(is_newer)
        }) {
            if verdict.was_open {
                never_left = Some(verdict.set);
            } else {
                left_behind.push(verdict.set);
            }
        }
        let mut shown = Vec::new();
        for set in std::mem::take(&mut self.written.taken) {
            // A state that was asked for before the set was taken can lack it, and so can the receipt of a repeated set,
            // which may be the one of its first time.
            let may_be_older = asked.is_none_or(|asked| asked < set.run.taken_at);
            if set.review.as_ref() != Some(id) || (may_be_older && !is_here(&set)) {
                self.written.taken.push(set);
            } else if set.request.is_none() && !set.notes.is_empty() && !is_here(&set) {
                left_behind.push(set);
            } else {
                shown.push(set);
            }
        }
        // The same note under the same id is there already, whatever this phone knows of it. With other words it's
        // something that the person has written since then, and it gets an id of its own.
        let before = self.written.notes.len();
        (self.written.notes).retain(|note| !(is_in(note) && is_same(review, note)));
        let mut has_changed =
            !left_behind.is_empty() || never_left.is_some() || before != self.written.notes.len();
        for note in self.written.notes.iter_mut().filter(|note| is_in(note)) {
            note.id = format!("{}-{}", note.id, note.nth).as_str().into();
            has_changed = true;
        }
        self.was_sent |= !arrived.is_empty();
        for mut set in shown.into_iter().chain(arrived) {
            self.is_shown_in(id, &mut set);
            self.written.taken.push(set);
        }
        if let Some(set) = never_left {
            self.written.comes_back(set);
        }
        for set in left_behind {
            self.written.comes_back(set);
            self.written.not_sent = Some(NotSent {
                problem: Problem::NotWithTheAnswer,
                is_marked: false,
            });
        }
        if has_changed {
            self.saver.changes_now(&self.turn);
        }
    }
}

fn is_note_in(review: &Review, note: &WrittenNote) -> bool {
    (review.notes.iter()).any(|its| its.client_note_id.as_deref() == Some(note.id.as_str()))
}

fn is_same(review: &Review, note: &WrittenNote) -> bool {
    (review.notes.iter())
        .filter(|its| its.client_note_id.as_deref() == Some(note.id.as_str()))
        .any(|its| {
            its.text.as_deref().unwrap_or_default().trim() == note.text.trim()
                && its.replacement == note.wording
        })
}

/// When the computer names only the kind of text that is too long, it's found by its length.
fn too_long(set: &Set, problem: &Problem) -> Option<Part> {
    let Problem::TooLong {
        what: Some(what),
        limit: Some(limit),
    } = problem
    else {
        return None;
    };
    let is_longer = |text: &str| text.len() as u64 > *limit;
    match what {
        TooLong::Words => (set.notes.iter())
            .position(|note| is_longer(&note.text))
            .map(Part::Note)
            .or_else(|| {
                (set.answers.iter())
                    .position(|answer| is_longer(&answer.text))
                    .map(Part::Answer)
            }),
        TooLong::Wording => (set.notes.iter())
            .position(|note| note.wording.as_deref().is_some_and(is_longer))
            .map(Part::Note),
        TooLong::Quote => (set.notes.iter())
            .position(|note| (note.passage_to_send()).is_some_and(|its| is_longer(its.exact())))
            .map(Part::Note),
    }
}

impl Receipt {
    /// Whether it says that everything of this set was taken.
    fn is_for(&self, set: &Set) -> bool {
        let is_its_review = set
            .review
            .as_ref()
            .is_none_or(|review| *review == self.review.id);
        is_its_review
            && (set.notes.iter()).all(|note| self.client_note_ids.contains_key(note.id.as_str()))
    }
}

/// Takes out what fits, in its order.
fn extract<T>(from: &mut Vec<T>, mut fits: impl FnMut(&T) -> bool) -> Vec<T> {
    from.extract_if(.., |one| fits(one)).collect()
}
