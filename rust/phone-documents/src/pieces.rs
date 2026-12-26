//! The way of one document from its first byte to its last: what is asked for next, what has come, what is written.

use std::collections::BTreeMap;
use std::sync::Arc;

use sha2::{Digest, Sha256};

use crate::events::{AskId, FileName, WriteId};
use crate::folder::hex;
use crate::kind::{Facts, Looker};
use crate::limits::LEAST_PIECE;

/// A document of a known size that is on its way.
///
/// Pieces can come in any order. They are looked at and written in the order of the document, one after the other, and one
/// that is ahead waits in memory. So what counts as loaded is always the beginning of the document, whole and on the
/// storage. A piece in memory takes the place of one that could be asked for, so a slow storage makes the network wait.
#[derive(Debug)]
pub(crate) struct Pieces {
    /// The unfinished file.
    pub file: FileName,
    pub size: u64,
    /// `None` for something that is still being written at the computer.
    pub sha256: Option<Arc<str>>,
    /// Places and lengths that were asked for in vain.
    gaps: Vec<(u64, u64)>,
    /// Nothing behind this was ever asked for.
    next: u64,
    out: BTreeMap<AskId, (u64, u64)>,
    come: BTreeMap<u64, Vec<u8>>,
    /// So much was looked at and handed on to be written.
    taken: u64,
    writing: Option<(WriteId, u64)>,
    pub written: u64,
    /// The last piece was handed on.
    pub is_given: bool,
    sum: Sha256,
    looker: Looker,
}

/// What came doesn't fit to what was there before, so the document is another one by now.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Changed;

/// The next bytes to be written.
#[derive(Debug)]
pub(crate) struct Next {
    pub at: u64,
    pub bytes: Vec<u8>,
    /// The document is whole with them, and its checksum is right. This is what it is.
    pub whole: Option<Facts>,
}

impl Pieces {
    pub fn new(file: FileName, size: u64, sha256: Option<Arc<str>>) -> Self {
        Self {
            file,
            size,
            sha256,
            gaps: Vec::new(),
            next: 0,
            out: BTreeMap::new(),
            come: BTreeMap::new(),
            taken: 0,
            writing: None,
            written: 0,
            is_given: false,
            sum: Sha256::new(),
            looker: Looker::default(),
        }
    }

    /// The first piece came together with the size.
    pub fn begin_with(&mut self, bytes: Vec<u8>) -> Result<(), Changed> {
        let length = bytes.len() as u64;
        if length > self.size || (length == 0 && self.size > 0) {
            return Err(Changed);
        }
        self.next = length;
        if length > 0 {
            self.come.insert(0, bytes);
        }
        Ok(())
    }

    /// Nothing was asked for yet, or everything was in vain.
    pub fn has_nothing(&self) -> bool {
        self.taken == 0 && self.come.is_empty() && self.out.is_empty()
    }

    /// Whether something is still to be asked for.
    pub fn misses_something(&self) -> bool {
        !self.gaps.is_empty() || self.next < self.size
    }

    pub fn is_asking(&self) -> bool {
        !self.out.is_empty()
    }

    /// The bytes that are asked for, wait here or are being written. `None` if there are none of either.
    pub fn busy_with(&self) -> Option<u64> {
        let asked = self.out.values().map(|(_, length)| length).sum::<u64>();
        let writing = self.writing.map(|(_, length)| length);
        let is_busy = !self.out.is_empty() || !self.come.is_empty() || writing.is_some();
        is_busy.then(|| asked + self.held() + writing.unwrap_or_default())
    }

    /// The place and the length of the next piece, if there may be one more at once.
    pub fn next_piece(&self, longest: u64, at_once: usize) -> Option<(u64, u64)> {
        let busy = self.out.len() + self.come.len() + usize::from(self.writing.is_some());
        // Pieces that are ahead wait for the one before them. After a break in the connection it can be the only one that's
        // missing, and then they mustn't keep it from being asked for.
        let is_stuck =
            self.out.is_empty() && self.writing.is_none() && !self.come.contains_key(&self.taken);
        if busy >= at_once && !is_stuck {
            return None;
        }
        let first = self.gaps.iter().min().copied();
        let (at, length) = first.unwrap_or((self.next, self.size - self.next));
        (length > 0).then_some((at, length.min(longest)))
    }

    pub fn asked(&mut self, ask: AskId, at: u64, length: u64) {
        match self.gaps.iter().position(|(gap, _)| *gap == at) {
            Some(gap) => {
                let (_, whole) = self.gaps.swap_remove(gap);
                if whole > length {
                    self.gaps.push((at + length, whole - length));
                }
            }
            None => self.next = at + length,
        }
        self.out.insert(ask, (at, length));
    }

    /// The question had no answer.
    pub fn lost(&mut self, ask: AskId) {
        self.gaps.extend(self.out.remove(&ask));
    }

    /// The place of the piece that was asked for.
    pub fn place(&self, ask: AskId) -> Option<u64> {
        self.out.get(&ask).map(|(at, _)| *at)
    }

    /// The answer is here.
    pub fn came(&mut self, ask: AskId, bytes: Vec<u8>) -> Result<(), Changed> {
        let Some((at, length)) = self.out.remove(&ask) else {
            return Ok(());
        };
        let has = bytes.len() as u64;
        if has == 0 || has > length {
            return Err(Changed);
        }
        // A computer may give less than was asked for.
        if has < length {
            self.gaps.push((at + has, length - has));
        }
        self.come.insert(at, bytes);
        Ok(())
    }

    /// What is to be written now, if nothing else is being written.
    pub fn next_write(&mut self) -> Result<Option<Next>, Changed> {
        if self.writing.is_some() || self.is_given {
            return Ok(None);
        }
        let bytes = match self.come.remove(&self.taken) {
            Some(bytes) => bytes,
            None if self.size == 0 => Vec::new(),
            None => return Ok(None),
        };
        let at = self.taken;
        self.taken += bytes.len() as u64;
        self.sum.update(&bytes);
        self.looker.take(&bytes);
        let is_last = self.taken == self.size;
        if is_last {
            let sum = hex(&self.sum.clone().finalize());
            if self.sha256.as_ref().is_some_and(|sha256| **sha256 != *sum) {
                return Err(Changed);
            }
            self.is_given = true;
        }
        let whole = is_last.then(|| self.facts());
        Ok(Some(Next { at, bytes, whole }))
    }

    pub fn writes(&mut self, write: WriteId, length: u64) {
        self.writing = Some((write, length));
    }

    pub fn is_writing(&self, write: WriteId) -> bool {
        self.writing.is_some_and(|(number, _)| number == write)
    }

    /// The write is on the storage.
    pub fn stored(&mut self) {
        if let Some((_, length)) = self.writing.take() {
            self.written += length;
        }
    }

    /// What is known about it by now.
    pub fn facts(&self) -> Facts {
        self.looker.facts(self.size)
    }

    /// Whether its beginning was seen, so that [`facts`](Self::facts) says something.
    pub fn is_known(&self) -> bool {
        self.taken > 0 || self.is_given
    }

    /// The bytes that wait here to be written.
    pub fn held(&self) -> u64 {
        self.come.values().map(|bytes| bytes.len() as u64).sum()
    }

    /// The bytes that it has on the storage, or will have soon.
    pub fn taken(&self) -> u64 {
        self.taken
    }
}

/// The length of the next piece after one was lost, because a smaller one has the better chance to come in time.
pub(crate) fn smaller(length: u64) -> u64 {
    (length / 2).max(LEAST_PIECE)
}
