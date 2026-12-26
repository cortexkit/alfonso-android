//! A video that plays while it loads: its pieces come in the order in which the player needs them.

use std::ops::Range;
use std::sync::Arc;

use crate::events::{AskId, FileName, WriteId};
use crate::limits::LEAST_PIECE;
use crate::pieces::Changed;

/// So many places that the player has named are remembered. It reads pictures and sound at two places at once, and what it
/// has named before the last jump isn't needed any more.
const NEEDS: usize = 4;

/// The way of a video whose size and checksum are known.
///
/// The file is as long as the video from the start, and the pieces are written to their places. So nothing can be looked at
/// in the order of the document while it comes, as [`Pieces`](crate::pieces::Pieces) does it: when all of it is there, the
/// file is read once from its beginning to its end.
#[derive(Debug)]
pub(crate) struct Stream {
    pub file: FileName,
    pub size: u64,
    pub sha256: Arc<str>,
    /// What wasn't asked for yet, in order. No two of them touch.
    missing: Vec<Range<u64>>,
    /// What is on the storage, in order. No two of them touch.
    there: Vec<Range<u64>>,
    out: Option<(AskId, Range<u64>)>,
    come: Option<(u64, Vec<u8>)>,
    writing: Option<(WriteId, Range<u64>)>,
    /// What the player waits for, the last one first.
    needs: Vec<Range<u64>>,
    /// The player is about here, so the rest comes from here on.
    near: u64,
    /// The file has its length.
    pub is_made: bool,
    /// It's looked at as a whole, or it's getting its name.
    pub looking: Option<WriteId>,
    pub is_getting_its_name: bool,
    /// The computer doesn't answer. What is there can be watched all the same.
    pub is_stuck: bool,
}

impl Stream {
    /// `there` is the beginning that is on the storage already.
    pub fn new(file: FileName, size: u64, sha256: Arc<str>, there: u64) -> Self {
        let mut stream = Self {
            file,
            size,
            sha256,
            missing: Vec::new(),
            there: Vec::new(),
            out: None,
            come: None,
            writing: None,
            needs: Vec::new(),
            near: 0,
            is_made: false,
            looking: None,
            is_getting_its_name: false,
            is_stuck: false,
        };
        add(&mut stream.missing, there..size);
        add(&mut stream.there, 0..there);
        stream
    }

    /// The player needs these bytes and can't go on without them.
    pub fn needs(&mut self, at: u64, length: u64) {
        let end = at.saturating_add(length.max(1)).min(self.size);
        if at < end {
            self.needs.retain(|need| *need != (at..end));
            self.needs.insert(0, at..end);
            self.needs.truncate(NEEDS);
            self.near = at;
        }
    }

    pub fn there(&self) -> &[Range<u64>] {
        &self.there
    }

    pub fn loaded(&self) -> u64 {
        self.there.iter().map(|part| part.end - part.start).sum()
    }

    pub fn misses_something(&self) -> bool {
        !self.missing.is_empty()
    }

    pub fn is_asking(&self) -> bool {
        self.out.is_some()
    }

    /// Everything is on the storage, and nobody has looked at it as a whole.
    pub fn is_complete(&self) -> bool {
        self.loaded() == self.size && self.looking.is_none()
    }

    /// The place and the length of the next piece.
    ///
    /// The question that is under way comes to its end first, also when the player has jumped: a player that reads at two
    /// places would make each question end the other one, and nothing would ever come.
    pub fn next_piece(&mut self, longest: u64) -> Option<(u64, u64)> {
        if self.out.is_some() || self.come.is_some() || self.writing.is_some() {
            return None;
        }
        let there = &self.there;
        let is_there = |need: &Range<u64>| {
            let holds = |part: &Range<u64>| part.start <= need.start && need.end <= part.end;
            there.iter().any(holds)
        };
        self.needs.retain(|need| !is_there(need));
        let first_missing_in = |need: &Range<u64>| {
            let part = self.missing.iter().find(|part| part.end > need.start)?;
            (part.start < need.end).then(|| (part, part.start.max(need.start)))
        };
        let needed = self.needs.iter().find_map(first_missing_in);
        let behind = || {
            let part = self.missing.iter().find(|part| part.end > self.near)?;
            Some((part, part.start.max(self.near)))
        };
        let first = || self.missing.first().map(|part| (part, part.start));
        let (part, at) = needed.or_else(behind).or_else(first)?;
        // From an even place on, so that a player that goes back a little finds what it needs.
        let at = (at - at % LEAST_PIECE).max(part.start);
        Some((at, (part.end - at).min(longest)))
    }

    pub fn asked(&mut self, ask: AskId, at: u64, length: u64) {
        let piece = at..at + length;
        take(&mut self.missing, &piece);
        self.out = Some((ask, piece));
    }

    pub fn place(&self, ask: AskId) -> Option<u64> {
        let (number, piece) = self.out.as_ref()?;
        (*number == ask).then_some(piece.start)
    }

    pub fn lost(&mut self, ask: AskId) {
        if let Some((_, piece)) = self.out.take_if(|(number, _)| *number == ask) {
            add(&mut self.missing, piece);
        }
    }

    pub fn came(&mut self, ask: AskId, bytes: Vec<u8>) -> Result<(), Changed> {
        let Some((_, piece)) = self.out.take_if(|(number, _)| *number == ask) else {
            return Ok(());
        };
        let end = piece.start + bytes.len() as u64;
        if bytes.is_empty() || end > piece.end {
            return Err(Changed);
        }
        add(&mut self.missing, end..piece.end);
        self.come = Some((piece.start, bytes));
        Ok(())
    }

    /// The piece that is to be written now.
    pub fn next_write(&mut self) -> Option<(u64, Vec<u8>)> {
        self.come.take_if(|_| self.writing.is_none())
    }

    pub fn writes(&mut self, write: WriteId, at: u64, length: u64) {
        self.writing = Some((write, at..at + length));
    }

    pub fn is_writing(&self, write: WriteId) -> bool {
        self.looking == Some(write) || self.writing.as_ref().is_some_and(|(one, _)| *one == write)
    }

    pub fn stored(&mut self) {
        if let Some((_, piece)) = self.writing.take() {
            add(&mut self.there, piece);
        }
    }

    pub fn held(&self) -> u64 {
        self.come
            .as_ref()
            .map_or(0, |(_, bytes)| bytes.len() as u64)
    }
}

/// Puts a part among the others and joins those that touch.
fn add(parts: &mut Vec<Range<u64>>, new: Range<u64>) {
    if new.is_empty() {
        return;
    }
    let at = parts.partition_point(|part| part.end < new.start);
    let end = parts.partition_point(|part| part.start <= new.end);
    let joined = parts[at..end].iter().fold(new, |one, other| {
        one.start.min(other.start)..one.end.max(other.end)
    });
    parts.splice(at..end, [joined]);
}

/// Takes a part away. It lies inside of one of the others.
fn take(parts: &mut Vec<Range<u64>>, gone: &Range<u64>) {
    let Some(at) = parts.iter().position(|part| part.end > gone.start) else {
        return;
    };
    let part = parts[at].clone();
    let rest = [part.start..gone.start, gone.end..part.end];
    parts.splice(at..=at, rest.into_iter().filter(|rest| !rest.is_empty()));
}
