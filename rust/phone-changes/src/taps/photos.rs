//! The photos of an answer or of a question back. They are brought to the computer first, and nothing goes without them.
//!
//! An upload belongs to one computer. When the Fonso has moved, its new computer has never seen the photos, and they are
//! brought there anew. **The person's time begins when they are there:** half a minute would be nothing for three photos on
//! a slow network.

use super::{OpenTap, Step};
use crate::ends::{End, Refused, Why};
use crate::events::{Action, ComputerId, Millis, NotBrought};
use crate::limits::{BRINGING, BROUGHT_ANEW};
use crate::turn::Turn;

/// What has become of the photos of a tap.
#[derive(Debug)]
pub(super) struct Uploads {
    /// The ids that they have on each computer.
    there: Vec<(ComputerId, Vec<String>)>,
    /// How much time is left to bring them.
    left: Millis,
    /// How often a computer didn't have them any more.
    lost: u32,
}

impl Default for Uploads {
    fn default() -> Self {
        Self {
            there: Vec::new(),
            left: BRINGING,
            lost: 0,
        }
    }
}

impl OpenTap {
    /// Makes sure that the computer has the photos before something is sent. Says whether it has them.
    pub(super) fn has_its_photos(&mut self, turn: &mut Turn) -> bool {
        let photos = self.tap.photos();
        if photos.is_empty() {
            return true;
        }
        let there = self.uploads.there.iter();
        let mut there = there.filter(|(computer, _)| *computer == self.computer);
        if let Some((_, ids)) = there.next() {
            self.stamp.uploads.clone_from(ids);
            return true;
        }
        turn.act(Action::Bring {
            id: self.id,
            computer: self.computer,
            photos: photos.to_vec(),
        });
        self.step = Step::Brings {
            since: turn.now.steady,
            until: turn.after(self.uploads.left),
        };
        false
    }

    pub fn has_brought(&mut self, brought: Result<Vec<String>, NotBrought>, turn: &Turn) {
        let Step::Brings { since, .. } = self.step else {
            return;
        };
        let spent = turn.now.steady - since;
        self.uploads.left = (self.uploads.left - spent).max(0);
        match brought {
            Ok(ids) if ids.len() == self.tap.photos().len() => {
                self.uploads.there.push((self.computer, ids));
                self.counts_from = turn.now.steady;
                self.until = turn.after(self.rules.time.whole);
                self.step = Step::Ready;
            }
            Ok(_) => self.cannot_bring(NotBrought::NotPossible),
            Err(why) => self.cannot_bring(why),
        }
    }

    pub(super) fn cannot_bring(&mut self, why: NotBrought) {
        self.step = Step::Over(match self.doubt {
            // It may have been done on another computer before the Fonso moved.
            true => End::MaybeArrived {
                looked: self.looked,
                word: self.word.take(),
            },
            false => End::Refused(Why::Photos(why).into()),
        });
    }

    /// The computer doesn't have the photos any more, and has saved nothing.
    pub(super) fn has_lost_its_photos(&mut self, refused: Refused) {
        self.uploads.lost += 1;
        if self.uploads.lost <= BROUGHT_ANEW {
            let here = self.computer;
            self.uploads.there.retain(|(computer, _)| *computer != here);
            self.step = Step::Ready;
        } else if self.doubt {
            self.word = refused.code().map(Into::into);
            self.give_up();
        } else {
            self.step = Step::Over(End::Refused(refused));
        }
    }
}
