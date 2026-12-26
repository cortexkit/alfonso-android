//! The notes on the document of a question, and what becomes of them with its answer.
//!
//! The page of the question decides when the answer leaves. Here it's told how many notes there are, its paper is asked for
//! them, and the paper hears what has become of the answer.

use std::collections::BTreeMap;

use phone_changes::Answer;
use phone_notes::{CallEnd, Count, Document, Event, FromReview, ReviewId, SetNumber, VerdictEnd};
use phone_question::{Event as OnQuestion, NotesAre, NotesNow, NotesWaiting, TapId};
use phone_views::{Millis, Now, QuestionId};
use phone_wire::ask_get;
use phone_wire::services::PREFRONTAL;
use serde_json::Value;

use super::super::Doing;
use super::super::ends::record_in;
use super::finding::For;
use super::{Notes, READING, end_of};
use crate::calls::Call;

/// A question whose answer was lost is read so long after the loss. Until then the change can still be on its way through
/// the computer.
const AFTER_A_DOUBT: Millis = 30_000;

/// What is known of the document of a question whose page is open, or was left a moment ago.
pub(super) struct OfQuestion {
    review: ReviewId,
    document: Option<Document>,
    /// What its page has heard.
    told: Option<NotesNow>,
}

/// Notes that go with an answer.
pub(super) struct Verdict {
    number: SetNumber,
    question: QuestionId,
    tap: TapId,
}

/// Notes that went with an answer of which nobody knows whether it was recorded.
pub(super) struct Unsure {
    number: SetNumber,
    /// When the question is read.
    at: Millis,
    /// It's being read.
    is_out: bool,
}

impl Unsure {
    pub fn wake_at(&self) -> Option<Millis> {
        // Without its computer nobody has to wake up for it. The next session is an event.
        (!self.is_out && self.at != Millis::MAX).then_some(self.at)
    }
}

impl Notes {
    /// So much waits on each artifact of this question, also on those that the question doesn't name any more.
    fn waiting_on(&self, id: &QuestionId) -> BTreeMap<String, Count> {
        // The documents of one question follow each other, and an empty name comes before all others.
        let first = Document::Attachment {
            question: id.clone(),
            artifact: String::new(),
        };
        let stored = self.unsent.range::<Document, _>(&first..);
        let stored = stored.map(|(document, unsent)| (document, unsent.count));
        // A paper that is being read has nothing to say yet.
        let papers = self.papers.range::<Document, _>(&first..);
        let papers = papers.map(|(document, paper)| {
            let machine = paper.machine.as_ref();
            (document, machine.map(phone_notes::Notes::unsent))
        });
        let mut waiting = BTreeMap::new();
        for (document, count) in stored {
            let Some(artifact) = artifact_on(document, id) else {
                break;
            };
            waiting.insert(artifact.to_owned(), count);
        }
        for (document, count) in papers {
            let Some(artifact) = artifact_on(document, id) else {
                break;
            };
            if let Some(count) = count {
                waiting.insert(artifact.to_owned(), count);
            }
        }
        waiting.retain(|_, count| !count.is_empty());
        waiting
    }

    /// Nobody has its page any more. The next one begins without knowing anything.
    pub fn question_is_gone(&mut self, id: &QuestionId) {
        self.told_of_waiting.remove(id);
    }
}

/// The artifact, if the document is one of this question.
fn artifact_on<'a>(document: &'a Document, id: &QuestionId) -> Option<&'a str> {
    match document {
        Document::Attachment { question, artifact } if question == id => Some(artifact),
        _ => None,
    }
}

impl Doing {
    // What the page of the question knows

    /// The page of a question has changed. Its document is looked for as soon as it names one.
    pub(in crate::doing) fn looks_at_the_question(&mut self, id: &QuestionId, now: Now) {
        self.looks_for_its_document(id, now);
        self.tells_of_waiting_notes(id, now);
    }

    fn looks_for_its_document(&mut self, id: &QuestionId, now: Now) {
        let Some(review) = self.review_of(id) else {
            return;
        };
        let known = self.notes.questions.get(id);
        if known.is_some_and(|known| known.review == review) {
            return;
        }
        self.question_leaves_its_paper(id, now);
        self.notes.questions.insert(
            id.clone(),
            OfQuestion {
                review: review.clone(),
                document: None,
                told: None,
            },
        );
        let seen = self.seen.questions.iter().find(|seen| seen.id == *id);
        let listed = seen.and_then(|seen| seen.listed.as_ref());
        let computer = listed.map(|listed| listed.computer.clone());
        self.finds(&review, computer, For::Question(id.clone()));
        if !self.notes.has_unsent() {
            // Then no answer has to wait for notes, also when no computer can say which document the review is on.
            self.tell_question_of_no_notes(id, now);
        }
    }

    /// Tells the page of the question about this document how many notes wait on it.
    pub(super) fn tells_of_waiting_notes_on(&mut self, document: &Document, now: Now) {
        if let Document::Attachment { question, .. } = document {
            self.tells_of_waiting_notes(question, now);
        }
    }

    /// Tells the page of a question how many notes wait on each of its documents, if it's something else than before.
    pub(super) fn tells_of_waiting_notes(&mut self, id: &QuestionId, now: Now) {
        if !self.questions.has(id) {
            return;
        }
        let known = self.notes.questions.get(id);
        let reviewed = known.and_then(|known| known.document.as_ref());
        let mut finding = self.notes.finding.iter();
        let waiting = NotesWaiting {
            on: self.notes.waiting_on(id),
            reviewed: reviewed
                .and_then(|document| artifact_on(document, id))
                .map(ToOwned::to_owned),
            looks_for_the_reviewed: finding.any(|finding| finding.questions.contains(id)),
        };
        let told = self.notes.told_of_waiting.get(id);
        if told.map_or(waiting == NotesWaiting::default(), |told| *told == waiting) {
            return;
        }
        (self.notes.told_of_waiting).insert(id.clone(), waiting.clone());
        self.tell_question(id, OnQuestion::Waiting(waiting), now);
    }

    pub(super) fn question_is_on(&mut self, id: &QuestionId, from: &FromReview, now: Now) {
        let Some(known) = self.notes.questions.get_mut(id) else {
            return;
        };
        let document = from.document().clone();
        known.document = Some(document.clone());
        let paper = self.notes.papers.get(&document);
        if paper.is_some_and(|paper| !paper.is_open) {
            // For the page of the question it's open, and nobody looks at it: its review is read once.
            self.opens_paper(&document, Some(from.clone()), now);
            self.tell_paper(&document, Event::Shown(false), now);
        }
        self.tells_questions(&document, now);
    }

    /// The page of a question is gone.
    pub(in crate::doing) fn question_leaves_its_paper(&mut self, id: &QuestionId, now: Now) {
        let Some(known) = self.notes.questions.remove(id) else {
            return;
        };
        self.nobody_finds(false, Some(id));
        self.notes
            .verdicts
            .retain(|verdict| verdict.question != *id);
        if let Some(document) = known.document {
            self.paper_is_left(&document, now);
        }
    }

    pub(super) fn has_a_question(&self, document: &Document) -> bool {
        let mut questions = self.notes.questions.values();
        questions.any(|known| known.document.as_ref() == Some(document))
    }

    /// Tells the pages of the questions about this document how it stands with the notes.
    pub(super) fn tells_questions(&mut self, document: &Document, now: Now) {
        let paper = self.notes.papers.get(document);
        let Some(machine) = paper.and_then(|paper| paper.machine.as_ref()) else {
            return;
        };
        let bar = &machine.page().bar;
        let so = |review: &ReviewId| NotesNow {
            with: machine.with_an_answer(review),
            new_answers: bar.new_answers,
            refused: bar
                .not_sent
                .as_ref()
                .map(|not_sent| not_sent.problem.clone()),
        };
        let its = self.notes.questions.iter();
        let its = its.filter(|(_, known)| known.document.as_ref() == Some(document));
        let its: Vec<_> = its
            .map(|(id, known)| (id.clone(), so(&known.review)))
            .collect();
        for (id, so) in its {
            self.tell_question_of_notes(&id, so, now);
        }
    }

    pub(super) fn tell_question_of_no_notes(&mut self, id: &QuestionId, now: Now) {
        self.tell_question_of_notes(id, NotesNow::default(), now);
    }

    fn tell_question_of_notes(&mut self, id: &QuestionId, so: NotesNow, now: Now) {
        let Some(known) = self.notes.questions.get_mut(id) else {
            return;
        };
        if known.told.as_ref() != Some(&so) {
            known.told = Some(so.clone());
            self.tell_question(id, OnQuestion::Notes(so), now);
        }
    }

    pub(super) fn questions_lose(&mut self, document: &Document, now: Now) {
        let its = self.notes.questions.iter_mut();
        let its = its.filter(|(_, known)| known.document.as_ref() == Some(document));
        let mut lost = Vec::new();
        for (id, known) in its {
            known.document = None;
            lost.push(id.clone());
        }
        for id in lost {
            self.tell_question_of_no_notes(&id, now);
        }
    }

    // With the answer

    /// The answer waits for the notes.
    pub(in crate::doing) fn takes_the_notes(&mut self, id: &QuestionId, tap: TapId, now: Now) {
        let known = self.notes.questions.get(id);
        let place = known.and_then(|known| known.document.clone().zip(Some(known.review.clone())));
        let Some((document, review)) = place else {
            let stays = OnQuestion::NotesAre(tap, NotesAre::Staying(None));
            return self.tell_question(id, stays, now);
        };
        let number = self.new_set();
        self.notes.verdicts.push(Verdict {
            number: number.clone(),
            question: id.clone(),
            tap,
        });
        let question = id.clone();
        let gives = Event::Verdict {
            number,
            question,
            review,
        };
        self.tell_paper(&document, gives, now);
    }

    fn verdict(&self, number: &SetNumber) -> Option<(QuestionId, TapId)> {
        let mut verdicts = self.notes.verdicts.iter();
        let its = verdicts.find(|verdict| verdict.number == *number)?;
        Some((its.question.clone(), its.tap))
    }

    pub(super) fn notes_are_ready(&mut self, number: &SetNumber, round: Option<String>, now: Now) {
        if let Some((question, tap)) = self.verdict(number) {
            let ready = OnQuestion::NotesAre(tap, NotesAre::Ready(round));
            self.tell_question(&question, ready, now);
        }
    }

    pub(super) fn notes_stay(&mut self, document: &Document, number: &SetNumber, now: Now) {
        let paper = self.notes.papers.get(document);
        let machine = paper.and_then(|paper| paper.machine.as_ref());
        let not_sent = machine.and_then(|machine| machine.page().bar.not_sent.as_ref());
        let why = not_sent.map(|not_sent| not_sent.problem.clone());
        if let Some((question, tap)) = self.verdict(number) {
            self.notes
                .verdicts
                .retain(|verdict| verdict.number != *number);
            let stays = OnQuestion::NotesAre(tap, NotesAre::Staying(why));
            self.tell_question(&question, stays, now);
        }
    }

    /// The page of the question says what has become of its answer.
    pub(in crate::doing) fn answer_with_notes_ended(
        &mut self,
        id: &QuestionId,
        tap: TapId,
        end: VerdictEnd,
        now: Now,
    ) {
        let is_it = |verdict: &Verdict| verdict.question == *id && verdict.tap == tap;
        let Some(at) = self.notes.verdicts.iter().position(is_it) else {
            return;
        };
        let number = self.notes.verdicts[at].number.clone();
        if end != VerdictEnd::Unknown {
            self.notes.verdicts.remove(at);
        }
        let known = self.notes.questions.get(id);
        if let Some(document) = known.and_then(|known| known.document.clone()) {
            self.tell_paper(&document, Event::VerdictEnded(number, end), now);
        }
    }

    // After a doubt

    /// Reads the question when nobody knows whether its answer was recorded, also after a start and when its page is gone.
    pub(super) fn looks_what_became_of_an_answer(&mut self, document: &Document, now: Now) {
        let is_from_here = |number: &SetNumber| {
            let mut verdicts = self.notes.verdicts.iter();
            verdicts.any(|verdict| verdict.number == *number)
        };
        let paper = self.notes.papers.get(document);
        let machine = paper.and_then(|paper| paper.machine.as_ref());
        let unsure = machine.and_then(phone_notes::Notes::unsure);
        let unsure = unsure.map(|(number, question)| {
            let after = if is_from_here(number) {
                AFTER_A_DOUBT
            } else {
                0
            };
            (number.clone(), question.clone(), after)
        });
        let Some(paper) = self.notes.papers.get_mut(document) else {
            return;
        };
        let Some((number, question, after)) = unsure else {
            paper.unsure = None;
            return;
        };
        if paper.unsure.as_ref().is_none_or(|its| its.number != number) {
            paper.unsure = Some(Unsure {
                number: number.clone(),
                at: now.steady.saturating_add(after),
                is_out: false,
            });
        }
        let computer = paper.computer.clone();
        let computer = computer.filter(|computer| self.has_session_for_all(computer));
        let paper = self.notes.papers.get_mut(document);
        let Some(unsure) = paper.and_then(|paper| paper.unsure.as_mut()) else {
            return;
        };
        if unsure.is_out || (unsure.at > now.steady && unsure.at != Millis::MAX) {
            return;
        }
        let Some(computer) = computer else {
            unsure.at = Millis::MAX;
            return;
        };
        unsure.is_out = true;
        let call = Call {
            service: PREFRONTAL,
            operation: "ask.get",
            params: ask_get(question.as_str()).to_string(),
        };
        self.look_for_an_answered_question(document.clone(), number, computer, call, READING);
    }

    pub(in crate::doing) fn answered_question_was_read(
        &mut self,
        document: &Document,
        number: &SetNumber,
        answer: Option<Answer>,
        now: Now,
    ) {
        let paper = self.notes.papers.get_mut(document);
        let unsure = paper.and_then(|paper| paper.unsure.as_mut());
        let Some(unsure) = unsure.filter(|unsure| unsure.number == *number) else {
            return;
        };
        unsure.is_out = false;
        unsure.at = now.steady.saturating_add(AFTER_A_DOUBT);
        let CallEnd::Answered(body) = end_of(answer) else {
            return;
        };
        let end = match record_in(&body) {
            Some(record) if is_open(record.get()) => VerdictEnd::Open,
            // Somebody has answered it, or this computer doesn't have it any more.
            _ => VerdictEnd::Over,
        };
        self.tell_paper(document, Event::VerdictEnded(number.clone(), end), now);
    }
}

/// Whether the record is of a question that still waits.
fn is_open(record: &str) -> bool {
    let record: Value = serde_json::from_str(record).unwrap_or_default();
    ["answeredAt", "autoProceededAt", "canceledAt", "resolution"]
        .iter()
        .all(|name| record.get(name).is_none_or(Value::is_null))
}
