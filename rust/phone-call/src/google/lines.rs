//! What was said, line by line.
//!
//! The computer passes the person's words on to the Fonso, so half a line must never look like a whole one. A line counts only when
//! its beginning, its words and its end have come and it's clear who has spoken. Everything else is **broken:** it's never
//! reported. If a broken one can have been the person's, the next thing that the voice wants to pass on isn't passed on, and the
//! voice asks the person to say it again.

use std::collections::{BTreeSet, VecDeque};
use std::fmt;

use super::said::{Part, Piece, Who};
use crate::events::Side;
use crate::words::{self, Said};

/// A place in the order in which Google has said things, counted over the whole call. Lines and questions share it, because a
/// question passes on what was begun before it.
pub(crate) type Place = u64;

/// A finished line.
pub(crate) struct Line {
    pub began: Place,
    pub side: Side,
    pub text: String,
}

/// A line whose end hasn't come yet.
struct Open {
    id: String,
    began: Place,
    side: Option<Side>,
    /// The words that stay.
    text: String,
    /// Google has said which words stay, even if there were none.
    has_final: bool,
    has_interim: bool,
}

impl Open {
    fn can_be_the_persons(&self) -> bool {
        self.side != Some(Side::Fonso)
    }
}

/// What the page shows.
struct Shown {
    began: Place,
    side: Side,
    text: String,
}

#[derive(Default)]
pub(super) struct Lines {
    last: Place,
    open: Vec<Open>,
    /// The ids of all lines that are finished or broken. Whatever comes for one of them again is passed over.
    over: BTreeSet<String>,
    /// Finished lines of the person that can't be reported yet, in the order in which they began.
    waiting: VecDeque<Line>,
    /// Where each broken line began that can have been the person's, until the voice has heard of it.
    lost: Vec<Place>,
    shown: Option<Shown>,
    /// The call is over. What begins now was never heard by anybody.
    is_closing: bool,
}

/// Without anything that was said.
impl fmt::Debug for Lines {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Lines({} open, {} over, {} waiting, {} lost)",
            self.open.len(),
            self.over.len(),
            self.waiting.len(),
            self.lost.len()
        )
    }
}

impl Lines {
    /// The next place in the order.
    pub fn place(&mut self) -> Place {
        self.last += 1;
        self.last
    }

    /// Takes a part of a line. A line of the voice comes back when it's finished. One of the person waits for its turn.
    pub fn take(&mut self, piece: Piece) -> Option<Line> {
        let place = self.place();
        let Some(id) = piece.id else {
            if piece.who != Who::Is(Side::Fonso) {
                self.lose(place);
            }
            return None;
        };
        if self.over.contains(&id) {
            return None;
        }
        let at = match self.open.iter().position(|open| open.id == id) {
            Some(at) => at,
            None if self.is_closing => return None,
            None => {
                self.open.push(Open {
                    id,
                    began: place,
                    side: None,
                    text: String::new(),
                    has_final: false,
                    has_interim: false,
                });
                let at = self.open.len() - 1;
                if !matches!(piece.part, Some(Part::Start)) {
                    // Its beginning is missing, and nobody knows what was in front of this.
                    if let Who::Is(side) = piece.who {
                        self.open[at].side = Some(side);
                    }
                    self.breaks(at);
                    return None;
                }
                at
            }
        };
        let open = &mut self.open[at];
        match (piece.who, open.side) {
            (Who::Unsaid, _) => {}
            (Who::Is(side), None) => open.side = Some(side),
            (Who::Is(side), Some(before)) if side == before => {}
            // Nobody can say any more whose line it is, so it can be the person's.
            _ => {
                open.side = None;
                self.breaks(at);
                return None;
            }
        }
        let mut interim = String::new();
        let mut is_over = false;
        match piece.part {
            None => {
                self.breaks(at);
                return None;
            }
            Some(Part::Start) => {}
            Some(Part::Final(words)) => {
                open.text.push_str(&words);
                open.has_final = true;
            }
            Some(Part::Interim(words)) => {
                interim = words;
                open.has_interim = true;
            }
            Some(Part::Stop) => is_over = true,
        }
        self.show(at, &interim);
        if is_over { self.stops(at) } else { None }
    }

    fn show(&mut self, at: usize, interim: &str) {
        let open = &self.open[at];
        let is_newer = (self.shown.as_ref()).is_none_or(|shown| open.began >= shown.began);
        if let Some(side) = open.side
            && is_newer
            && !(open.text.is_empty() && interim.is_empty())
        {
            self.shown = Some(Shown {
                began: open.began,
                side,
                text: format!("{}{interim}", words::end_of(&open.text)),
            });
        }
    }

    fn stops(&mut self, at: usize) -> Option<Line> {
        let open = &self.open[at];
        let has_only_interim = open.has_interim && !open.has_final;
        let Some(side) = open.side.filter(|_| !has_only_interim) else {
            self.breaks(at);
            return None;
        };
        let open = self.open.remove(at);
        self.over.insert(open.id);
        if open.text.is_empty() {
            return None;
        }
        let line = Line {
            began: open.began,
            side,
            text: open.text,
        };
        if side == Side::Fonso {
            return Some(line);
        }
        let at = self.waiting.partition_point(|it| it.began < line.began);
        self.waiting.insert(at, line);
        None
    }

    fn breaks(&mut self, at: usize) {
        let open = self.open.remove(at);
        if open.can_be_the_persons() {
            self.lose(open.began);
        }
        self.over.insert(open.id);
    }

    fn lose(&mut self, began: Place) {
        if !self.is_closing {
            self.lost.push(began);
        }
    }

    /// Something was said here that nobody can read.
    pub fn loses_something(&mut self) {
        let place = self.place();
        self.lose(place);
    }

    /// The connection is gone. Half a sentence with a hole would be passed on as if it were whole, so no line goes on over the next
    /// one.
    pub fn break_all(&mut self) {
        while !self.open.is_empty() {
            self.breaks(0);
        }
    }

    /// Whether a line that can be the person's was lost before this place. The voice hears of each one once.
    pub fn takes_loss_before(&mut self, place: Place) -> bool {
        let count = self.lost.len();
        self.lost.retain(|began| *began > place);
        self.lost.len() < count
    }

    /// Whether a line that can be the person's began before this place and goes on.
    pub fn goes_on_before(&self, place: Place) -> bool {
        (self.open.iter()).any(|open| open.began < place && open.can_be_the_persons())
    }

    /// The person's next line for a report. They go in the order in which they began. One that began after `until` belongs to what
    /// is passed on next, and waits.
    pub fn next(&mut self, until: Option<Place>) -> Option<Line> {
        let began = self.waiting.front()?.began;
        let is_later = until.is_some_and(|until| began > until);
        if is_later || self.goes_on_before(began) {
            return None;
        }
        self.waiting.pop_front()
    }

    /// The person or somebody else has ended the call. Lines that began before may still get their end.
    pub fn close(&mut self) {
        self.is_closing = true;
    }

    /// What was said last, for the page.
    pub fn said(&self) -> Option<Said> {
        let shown = self.shown.as_ref()?;
        Some(words::shown(shown.side, &shown.text))
    }
}
