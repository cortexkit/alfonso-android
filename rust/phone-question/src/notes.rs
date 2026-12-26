//! The person's notes on the document that a question wants a verdict on. They go with the answer.
//!
//! Whoever has the notes sends first what can't go along, and then hands over the rest. Only then the answer leaves, and both
//! are recorded in one step or not at all. This crate decides when that is, and what the page says about it.

use std::collections::BTreeSet;

use phone_merge::Millis;
use phone_notes::{Count, Problem, ReviewId, VerdictEnd};

use crate::{
    events::{Action, Command, NotesAre, NotesNow, NotesWaiting, TapId},
    half::NotesFailed,
    limits::NOTES,
    machine::Question,
    page::{Along, DocumentNotes, EarlierNotes, Opens, ReviewedDocument, WaitingNotes, What, Why},
    record::{Record, Versions},
};

/// How it stands with the notes.
#[derive(Debug, Default)]
pub(crate) struct Notes {
    /// `None` until somebody has said it.
    now: Option<NotesNow>,
    /// What waits on each document, also on those that this version of the question doesn't have any more.
    pub waiting: NotesWaiting,
    /// The [edition](phone_notes::WithAnAnswer::edition) of the notes that the person wants to leave behind.
    left_behind: Option<u64>,
    /// The edition for which [`Half::notes_failed`](crate::half::Half::notes_failed) is said.
    failed_at: Option<u64>,
    /// Notes went before the last answer, and the answer surely wasn't recorded.
    are_sent: bool,
    /// The answer that waits for them.
    held_back: Option<HeldBack>,
    /// The answer for which they were asked, until it's known what has become of it.
    asked: Option<Asked>,
}

#[derive(Debug)]
struct HeldBack {
    tap: TapId,
    command: Command,
    until: Millis,
}

#[derive(Debug)]
struct Asked {
    tap: TapId,
    /// So much goes along, as the page said it at the tap.
    count: Count,
    /// Something of it can't go with the answer itself and goes before it.
    has_more: bool,
    /// They were handed over.
    is_ready: bool,
    said_unknown: bool,
}

impl NotesNow {
    fn count(&self) -> Count {
        let (goes, before) = (self.with.goes, self.with.before);
        Count {
            notes: goes.notes + before.notes,
            answers: goes.answers + before.answers,
            marks: goes.marks + before.marks,
        }
    }
}

impl Question {
    // What is heard of them.

    pub(crate) fn notes_are_now(&mut self, now: NotesNow) {
        let before = self.notes.now.replace(now.clone());
        let is_new = before.as_ref().is_none_or(|before| {
            (before.count(), before.with.edition) != (now.count(), now.with.edition)
        });
        if is_new && !self.answer_is_on_its_way() {
            // The first tap was made on a page that said something else about them.
            self.armed = None;
        }
        let edition = now.with.edition;
        self.notes.left_behind = self.notes.left_behind.filter(|its| *its == edition);
        if self.half.notes_failed.is_some() {
            let failed_at = *self.notes.failed_at.get_or_insert(edition);
            if failed_at != edition || (now.count().is_empty() && !self.answer_is_on_its_way()) {
                self.notes_have_not_failed();
            }
        }
        if let Some(HeldBack { tap, .. }) = &self.notes.held_back
            && self.notes.asked.is_none()
        {
            // The tap came before anybody knew of them.
            let tap = *tap;
            if now.count().is_empty() {
                self.notes_have_come(tap, NotesAre::Ready(None));
            } else {
                self.notes.held_back = None;
                self.is_not_done(Why::NewNotes);
            }
        }
    }

    /// "Answer without the notes".
    pub(crate) fn leaves_the_notes(&mut self) {
        let is_offered = matches!(self.along(), Along::NotSent { .. });
        if let Some(now) = self.notes.now.as_ref().filter(|_| is_offered) {
            self.notes.left_behind = Some(now.with.edition);
            self.armed = None;
            self.notes_have_not_failed();
        }
    }

    // With an answer.

    /// Whether the answer that is just being sent has to wait for them.
    pub(crate) fn notes_go_along(&self) -> bool {
        let stay = self.notes.left_behind.is_some();
        !stay && (self.notes.now.as_ref()).is_none_or(|now| !now.count().is_empty())
    }

    pub(crate) fn waits_for_the_notes(&mut self, review: ReviewId, command: Command) {
        let Some(tap) = self.begins(What::Answer) else {
            return;
        };
        self.notes.held_back = Some(HeldBack {
            tap,
            command,
            until: self.turn.after(NOTES),
        });
        self.notes.are_sent = false;
        self.notes_have_not_failed();
        if let Some(now) = &self.notes.now {
            let with = now.with;
            self.notes.asked = Some(Asked {
                tap,
                count: now.count(),
                has_more: !with.before.is_empty() || with.goes.answers + with.goes.marks > 0,
                is_ready: false,
                said_unknown: false,
            });
            self.turn.act(Action::TakeNotes { tap, review });
        }
    }

    /// The answer hasn't left yet.
    pub(crate) fn waits_with_the_answer(&self) -> bool {
        self.notes.held_back.is_some()
    }

    pub(crate) fn notes_have_come(&mut self, tap: TapId, notes: NotesAre) {
        let held_back = self
            .notes
            .held_back
            .take_if(|held_back| held_back.tap == tap);
        let Some(HeldBack { mut command, .. }) = held_back else {
            return;
        };
        match notes {
            NotesAre::Staying(problem) => self.notes_fail(problem),
            NotesAre::Ready(ready) => {
                if self.waiting.is_some() || !self.is_open() {
                    // It isn't the question any more that the person has answered.
                    return self.is_not_done(Why::Ended);
                }
                if let Some(asked) = &mut self.notes.asked {
                    asked.is_ready = true;
                }
                if let Command::Answer { notes, .. } = &mut command {
                    *notes = ready;
                }
                self.goes_out(tap, command);
            }
        }
    }

    pub(crate) fn notes_are_overdue(&mut self) {
        let until = self
            .notes
            .held_back
            .as_ref()
            .map(|held_back| held_back.until);
        if until.is_some_and(|until| self.turn.is_overdue(until)) {
            self.notes_fail(None);
        }
    }

    fn notes_fail(&mut self, problem: Option<Problem>) {
        self.half.notes_failed = Some(NotesFailed { problem });
        self.notes.failed_at = self.notes.now.as_ref().map(|now| now.with.edition);
        self.is_not_done(Why::Notes);
    }

    /// The computer has refused an answer that had notes with it, and hasn't said anything that is known about the question.
    pub(crate) fn notes_were_refused(&mut self, code: &str) {
        if self
            .notes
            .asked
            .as_ref()
            .is_some_and(|asked| asked.is_ready && asked.count.notes > 0)
        {
            let problem = Some(match code {
                "review_not_found" => Problem::ReviewGone,
                code => Problem::Refused(code.to_owned()),
            });
            self.half.notes_failed = Some(NotesFailed { problem });
            self.notes.failed_at = self.notes.now.as_ref().map(|now| now.with.edition);
        }
    }

    pub(crate) fn notes_have_not_failed(&mut self) {
        self.notes.failed_at = None;
        if self.half.notes_failed.take().is_some() {
            self.saves_now();
        }
    }

    /// It's known what has become of the answer that they were for, or that nobody knows it.
    ///
    /// After a doubt the question alone proves nothing: it can have been opened again since our answer was recorded.
    pub(crate) fn notes_ended(&mut self, end: VerdictEnd) {
        self.notes.held_back = None;
        let Some(asked) = &mut self.notes.asked else {
            return;
        };
        let tap = asked.tap;
        if end == VerdictEnd::Unknown {
            if !std::mem::replace(&mut asked.said_unknown, true) {
                self.turn.act(Action::NotesEnded { tap, end });
            }
            return;
        }
        let end = match end {
            VerdictEnd::NotTaken if asked.said_unknown => VerdictEnd::Open,
            // Without a doubt it's sure that this wasn't our answer.
            VerdictEnd::Over if !asked.said_unknown => VerdictEnd::NotTaken,
            end => end,
        };
        self.notes.are_sent = end != VerdictEnd::Taken && asked.has_more && asked.is_ready;
        self.notes.asked = None;
        self.turn.act(Action::NotesEnded { tap, end });
    }

    // What the page says.

    pub(crate) fn document(&self, record: &Record) -> Option<ReviewedDocument> {
        let review = record.review.clone()?;
        let now = self.notes.now.clone().unwrap_or_default();
        Some(ReviewedDocument {
            review,
            unsent: now.count(),
            cannot: now.with.cannot,
            new_answers: now.new_answers,
            along: self.along(),
        })
    }

    /// Finds the notes on each document of the question, on the version that hangs there now and on those before it.
    pub(crate) fn waiting_notes(&self, record: &Record) -> WaitingNotes {
        let waiting = &self.notes.waiting;
        let on = |artifact: &str| waiting.on.get(artifact).copied().unwrap_or_default();
        // What hangs on the talk is never replaced.
        let of_the_talk = record
            .thread
            .iter()
            .flat_map(|said| said.attachments.iter());
        let of_the_talk = of_the_talk.filter_map(|attachment| match &attachment.opens {
            Some(Opens::Artifact(artifact)) => Some((artifact, &[][..])),
            _ => None,
        });
        let of_the_question = record.versions.iter();
        let all = of_the_question
            .map(|Versions { artifact, earlier }| (artifact, earlier.as_slice()))
            .chain(of_the_talk);
        let mut documents = Vec::new();
        let mut shown = BTreeSet::new();
        let mut known: BTreeSet<&String> = waiting.reviewed.iter().collect();
        for (artifact, earlier) in all {
            if !shown.insert(artifact) {
                continue;
            }
            known.insert(artifact);
            known.extend(earlier);
            let mut count = Count::default();
            let mut opens = None;
            for before in earlier {
                let its = on(before);
                if !its.is_empty() {
                    count.add(its);
                    // The oldest one comes first.
                    opens = Some(before.clone());
                }
            }
            let here = on(artifact);
            if !here.is_empty() || opens.is_some() {
                documents.push(DocumentNotes {
                    artifact: artifact.clone(),
                    here,
                    earlier: opens.map(|opens| EarlierNotes { count, opens }),
                });
            }
        }
        let mut on_removed = Count::default();
        // As long as nobody knows what the review is on, its document would look like one that was removed.
        if !waiting.looks_for_the_reviewed {
            let removed = (waiting.on.iter()).filter(|(artifact, _)| !known.contains(artifact));
            removed.for_each(|(_, count)| on_removed.add(*count));
        }
        WaitingNotes {
            documents,
            on_removed,
        }
    }

    fn along(&self) -> Along {
        if self.answer_is_on_its_way() {
            let asked = self.notes.asked.as_ref();
            return asked.map_or(Along::Nothing, |asked| Along::Go(asked.count));
        }
        let Some(now) = &self.notes.now else {
            return Along::Nothing;
        };
        let count = now.count();
        if count.is_empty() {
            return if self.notes.are_sent {
                Along::Sent
            } else {
                Along::Nothing
            };
        }
        if self.notes.left_behind.is_some() {
            return Along::Stay(count);
        }
        let failed = self.half.notes_failed.as_ref();
        if failed.is_some() || now.refused.is_some() {
            let problem = now.refused.clone();
            let problem = problem.or_else(|| failed.and_then(|failed| failed.problem.clone()));
            return Along::NotSent { count, problem };
        }
        Along::Go(count)
    }
}
