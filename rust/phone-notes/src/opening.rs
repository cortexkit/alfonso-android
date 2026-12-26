//! Opening a document from its review: from an alert, or from a question that asks for a verdict.
//!
//! Then nobody knows yet which document it is. The review says it, so it's read before there is a machine.

use std::sync::Arc;

use crate::events::{CallEnd, Document, Record, Request, ReviewId};
use crate::held::Held;
use crate::review::Review;
use crate::wire;

/// A review that a page is opened from.
#[derive(Clone, Debug)]
pub struct FromReview {
    pub(crate) document: Document,
    pub(crate) held: Box<Held>,
    /// It was read just now, and not taken from what was kept.
    pub(crate) is_fresh: bool,
}

/// Why a document can't be opened from its review.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CannotOpen {
    /// The computer doesn't have the review. If its Fonso runs on another computer by now, that one has it. So the caller
    /// asks where the Fonso is, after this answer, and says "gone" only for the computer that has run it since before the question
    /// ([`SameSince`](crate::SameSince)).
    Gone,
    /// It's on a change of code, or on something that this version doesn't know.
    NotOnThePhone,
    /// The computer couldn't be asked, or its answer can't be read.
    NoAnswer,
}

impl FromReview {
    /// The question to the computer that runs the Fonso.
    pub fn request(review: &ReviewId) -> Request {
        Request::get(review)
    }

    /// Reads the answer.
    ///
    /// # Errors
    ///
    /// When there is no document to open.
    pub fn read(review: &ReviewId, end: &CallEnd) -> Result<Self, CannotOpen> {
        let body = match end {
            CallEnd::Answered(body) => body,
            CallEnd::Refused(refusal) if refusal.may_have_moved() => {
                return Err(CannotOpen::Gone);
            }
            _ => return Err(CannotOpen::NoAnswer),
        };
        let read: Option<Review> = wire::read(body);
        let read = read.filter(|read| read.id == *review);
        Self::of(Held::new(read.ok_or(CannotOpen::NoAnswer)?), true)
    }

    /// Takes what was kept of the review, for a phone that can't reach the computer. `None` if it's of no use.
    pub fn kept(record: &Record) -> Option<Self> {
        Self::of(Held::read(record)?, false).ok()
    }

    fn of(held: Held, is_fresh: bool) -> Result<Self, CannotOpen> {
        Ok(Self {
            document: held.review.document().ok_or(CannotOpen::NotOnThePhone)?,
            held: Box::new(held),
            is_fresh,
        })
    }

    /// The document that the review is on. The caller loads it, and gives the machine what was kept for it.
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// The version that the review has seen last, if it says one.
    pub fn version(&self) -> Option<&Arc<str>> {
        self.held.review.subject.sha256.as_ref()
    }
}
