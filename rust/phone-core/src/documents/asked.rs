//! The files of a page of the web, for whoever draws it.
//!
//! Another process of the app draws the page and knows its files only by their numbers. Each of its questions is one call from a
//! thread of its own, which waits here. The work loop keeps the other end of the call, so **whoever waits always gets an end:**
//! from the rules when the file is there or won't come, when the page closes, and also when the core ends or its loop has died,
//! because the loop's end of the call goes with it.

use std::collections::BTreeMap;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use phone_documents::Stored;

use crate::pages::PageNumber;
use crate::work::Message;

/// So long the caller waits at most. The rules give up a file after the same time, so this counts only when a call was held back
/// before, or when the loop hangs.
const WAITS: Duration = Duration::from_secs(30);

/// The loop's end of a call. Whoever drops it says that the file isn't to be had.
pub(crate) type Caller = Sender<Option<Stored>>;

/// Asks the loop and waits for the end.
pub(crate) fn ask(inbox: &Sender<Message>, page: PageNumber, file: u64) -> Option<Stored> {
    let (caller, end) = channel();
    let _ = inbox.send(Message::PageNeeds(page, file, caller));
    end.recv_timeout(WAITS).ok().flatten()
}

/// All calls that have no end yet.
#[derive(Default)]
pub(super) struct Calls {
    /// By the page and the number of the file. Several can wait for the same one.
    waiting: BTreeMap<(PageNumber, u64), Vec<Caller>>,
    /// So many files are being looked at because somebody couldn't open them.
    looks: usize,
    /// Calls that came meanwhile. The rules still count the missing file as there and would name it once more.
    held: Vec<(PageNumber, u64, Caller)>,
}

impl Calls {
    /// Takes a call. Says whether the rules have to hear of it now. If not, it comes out of
    /// [`has_looked`](Self::has_looked).
    pub fn takes(&mut self, page: PageNumber, file: u64, caller: Caller) -> bool {
        let is_now = self.looks == 0;
        if is_now {
            self.waiting.entry((page, file)).or_default().push(caller);
        } else {
            self.held.push((page, file, caller));
        }
        is_now
    }

    pub fn looks_for_one(&mut self) {
        self.looks += 1;
    }

    /// One of the looks is over, and the rules know what it has found. Gives back the calls that can go on.
    pub fn has_looked(&mut self) -> Vec<(PageNumber, u64, Caller)> {
        self.looks = self.looks.saturating_sub(1);
        match self.looks {
            0 => std::mem::take(&mut self.held),
            _ => Vec::new(),
        }
    }

    /// The end of all calls for this file that have come so far.
    pub fn end(&mut self, page: PageNumber, file: u64, stored: Option<&Stored>) {
        for caller in self.waiting.remove(&(page, file)).into_iter().flatten() {
            // Whoever has waited too long is gone by now.
            let _ = caller.send(stored.cloned());
        }
    }

    /// Ends all calls for this page without a file.
    pub fn end_all_of(&mut self, page: PageNumber) {
        self.waiting.retain(|(its, _), _| *its != page);
        self.held.retain(|(its, ..)| *its != page);
    }

    pub fn count(&self) -> usize {
        self.waiting.values().map(Vec::len).sum::<usize>() + self.held.len()
    }
}
