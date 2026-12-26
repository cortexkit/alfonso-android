//! What the computer is told about the call: what it costs, what was said, and what was spoken for the Fonso.
//!
//! Each thing goes into one report. A report gets its number when it's closed, never changes from then on, and goes again with the
//! same bytes until the computer has taken it. The computer applies each number once. So nothing is lost and nothing counts twice,
//! whatever happens to an answer.

use std::collections::VecDeque;
use std::fmt;

use serde_json::json;
use serde_json::value::RawValue;

use super::lines::{Line, Place};
use crate::errand::Errand;
use crate::events::{Answer, AskId, ComputerId, How, Millis, Outcome, Request, Side};
use crate::limits::{
    COUNTS_IN_A_REPORT, LARGEST_END, LARGEST_REPORT, LINES_IN_A_REPORT, LONGEST_LINE, REPORT_AFTER,
    REPORT_AGAIN, REPORTS_IN_THE_END,
};
use crate::turn::Turn;
use crate::wire::{self, Refusal};

/// More than everything in a report or in an end that isn't one of its items: names, brackets, the number and the call's id.
const FRAME: usize = 512;

/// A report that is being filled. Its items are JSON already, so its length is known at every moment.
#[derive(Default)]
struct Filling {
    counts: Vec<String>,
    lines: Vec<String>,
    said: Vec<String>,
    /// All items together, each with the comma behind it.
    length: usize,
    /// Since when something waits in it.
    since: Option<Millis>,
    /// Where the first line of the person in it began.
    first: Option<Place>,
}

/// A report with its number. It never changes.
struct Report {
    number: u64,
    /// Its JSON, without the call's id.
    text: String,
    first: Option<Place>,
}

/// Something for a report.
#[derive(Clone, Copy)]
enum Item {
    Count,
    Line(Option<Place>),
    Said,
}

#[derive(Default)]
pub(crate) struct Reports {
    filling: Filling,
    /// All that the computer hasn't taken yet, in their order.
    closed: VecDeque<Report>,
    last_number: u64,
    last_line: u64,
    /// The send of the first of them.
    errand: Errand,
}

/// Without anything that was said.
impl fmt::Debug for Reports {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Reports({} not taken, the last is {}, {:?})",
            self.closed.len(),
            self.last_number,
            self.errand
        )
    }
}

/// The computer will never take a report of this call.
pub(crate) struct Never;

impl Reports {
    /// Something about the cost, exactly as Google has said it. Says whether it fits into a report at all.
    #[must_use]
    pub fn costs(&mut self, message: &RawValue, turn: &Turn) -> bool {
        let fits = message.get().len() < LARGEST_REPORT - FRAME;
        if fits {
            self.add(Item::Count, message.get().to_owned(), turn);
        }
        fits
    }

    /// A finished line. One that is too long for the computer becomes several, cut between two letters.
    pub fn says(&mut self, line: &Line, turn: &Turn) {
        let (speaker, began) = match line.side {
            Side::Person => ("person", Some(line.began)),
            Side::Fonso => ("voice", None),
        };
        let mut rest = &*line.text;
        while !rest.is_empty() {
            let (piece, later) = rest.split_at(rest.floor_char_boundary(LONGEST_LINE));
            rest = later;
            self.last_line += 1;
            let id = format!("line-{}", self.last_line);
            let row = json!({ "line_id": id, "speaker": speaker, "text": piece });
            self.add(Item::Line(began), row.to_string(), turn);
        }
    }

    /// Google's voice has got this to speak.
    pub fn spoke(&mut self, say_id: &str, turn: &Turn) {
        self.add(Item::Said, wire::text(&say_id), turn);
    }

    fn add(&mut self, item: Item, json: String, turn: &Turn) {
        if self.filling.length + json.len() + 1 > LARGEST_REPORT - FRAME {
            self.close();
        }
        let filling = &mut self.filling;
        filling.length += json.len() + 1;
        filling.since.get_or_insert(turn.now.steady);
        match item {
            Item::Count => filling.counts.push(json),
            Item::Said => filling.said.push(json),
            Item::Line(began) => {
                filling.lines.push(json);
                filling.first = filling.first.or(began);
            }
        }
        if filling.counts.len() == COUNTS_IN_A_REPORT || filling.lines.len() == LINES_IN_A_REPORT {
            self.close();
        }
    }

    /// Closes the report that is being filled, if there's anything in it.
    fn close(&mut self) {
        let filling = std::mem::take(&mut self.filling);
        if filling.since.is_none() {
            return;
        }
        self.last_number += 1;
        self.closed.push_back(Report {
            number: self.last_number,
            text: format!(
                r#"{{"said":[{}],"seq":{},"transcript":[{}],"usage":[{}]}}"#,
                filling.said.join(","),
                self.last_number,
                filling.lines.join(","),
                filling.counts.join(",")
            ),
            first: filling.first,
        });
    }

    /// Something is to be passed on. Whatever the person had begun to say before goes to the computer at once. Says whether the
    /// computer has all of it.
    pub fn has_all_before(&mut self, place: Place) -> bool {
        let is_before = |first: Option<Place>| first.is_some_and(|first| first < place);
        if is_before(self.filling.first) {
            self.close();
        }
        !self.closed.iter().any(|report| is_before(report.first))
    }

    pub fn go_on(&mut self, call: &str, computer: ComputerId, is_here: bool, turn: &mut Turn) {
        if (self.filling.since).is_some_and(|since| turn.has_come(since + REPORT_AFTER)) {
            self.close();
        }
        if let Some(ask) = self.errand.is_lost(turn) {
            let _ = self.ended(ask, &Outcome::Unknown);
        }
        if let Some(first) = self.closed.front()
            && self.errand.is_due(turn)
            && is_here
        {
            let request = wire::call_report(call, &first.text);
            self.errand
                .send(computer, request, How::Change, REPORT_AGAIN, turn);
        }
    }

    /// Takes the end of a send. `None` if it isn't one of these.
    pub fn ended(&mut self, ask: AskId, outcome: &Outcome) -> Option<Result<(), Never>> {
        let sent = self.errand.ended(ask)?;
        let first = self.closed.front()?;
        match outcome {
            Outcome::Ran(Answer::Body(bytes)) if wire::is_taken(bytes, first.number) => {
                self.closed.pop_front();
                return Some(Ok(()));
            }
            Outcome::Ran(Answer::Refused { code, detail })
                if Refusal::read(code.clone(), detail.as_deref()).is_for_good() =>
            {
                return Some(Err(Never));
            }
            _ => {}
        }
        self.errand.rests_until(sent.saturating_add(REPORT_AGAIN));
        Some(Ok(()))
    }

    /// There's a new session.
    pub fn try_again(&mut self) {
        self.errand.needs_no_pause();
    }

    /// Nothing more comes.
    pub fn close_the_last(&mut self) {
        self.close();
    }

    /// Whether the end of the call can carry all of them.
    pub fn fit_the_end(&self) -> bool {
        let length: usize = self.closed.iter().map(|it| it.text.len() + 1).sum();
        self.closed.len() <= REPORTS_IN_THE_END && length + FRAME <= LARGEST_END
    }

    /// The end of the call with all of them. From this moment on it carries them, and none of them goes by itself any more. So each
    /// repeat of the end says the same.
    pub fn in_the_end(&mut self, call: &str) -> Request {
        self.errand.give_up();
        let texts = self.closed.iter().map(|report| &*report.text);
        wire::call_ended_with(call, texts)
    }
}
