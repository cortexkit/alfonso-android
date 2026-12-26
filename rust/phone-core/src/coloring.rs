//! The thread that works out the colors of code, for a chat and for an open document.
//!
//! There's one for all of it, with the lowest priority, and only as long as it has something to do. **It never gets a second job before
//! the first has ended:** the loop chooses anew each time, so what the person looks at comes next, and what they have scrolled past or
//! closed never comes. An open document lies over its chat, so it goes first.
//!
//! The words are on the screen before any of this begins. What goes wrong here costs colors and nothing else.

use std::io::{self, BufRead as _, BufReader, Read as _};
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::Ordering;

use phone_chat::{Number, ToColor};
use phone_colors::{Code, Language, MOST_TEXT};
use phone_words::Styled;

use crate::chatting::Chatting;
use crate::documents::{IsOver, Place, Shown, TextColors, TextNumber};
use crate::work::{Message, Work};

/// So many lines of a file are read in one job. So whoever closes the page of a long one doesn't leave work behind.
const AT_ONCE: usize = 1_000;

/// Something for the thread. Each gets one [`Done`].
pub(crate) enum Job {
    /// A piece of code in a chat.
    Piece {
        number: Number,
        language: Language,
        text: String,
    },
    /// Some lines of a text that is shown line by line.
    Lines {
        text: TextNumber,
        reading: Box<Reading>,
        /// By their numbers, which begin at one.
        lines: Range<u64>,
        is_over: IsOver,
    },
    /// The code in some blocks of a text.
    Blocks {
        text: TextNumber,
        laid: Shown,
        blocks: Range<u64>,
        is_over: IsOver,
    },
}

/// What became of a [`Job`].
pub(crate) enum Done {
    Piece(Number, Vec<Styled>),
    Lines {
        text: TextNumber,
        /// How far the text was read, for the next job. `None` when it can't be read.
        reading: Option<Box<Reading>>,
        lines: Range<u64>,
        /// `None` when more has to be read before these lines have theirs.
        colors: Option<Vec<TextColors>>,
    },
    Blocks(TextNumber, Vec<TextColors>),
}

/// A text of many lines, as far as it was read. A line means what the ones above it say, so reading always goes from the top.
pub(crate) struct Reading {
    place: Place,
    /// Where the next line begins, in bytes.
    at: u64,
    is_at_end: bool,
    code: Code,
}

impl Reading {
    pub fn new(place: Place, language: Language) -> Self {
        Self {
            place,
            at: 0,
            is_at_end: false,
            code: Code::new(language),
        }
    }

    /// Reads on up to this line, but not more than one job may. Says whether it has got there.
    fn reads_to(&mut self, line: usize) -> io::Result<bool> {
        let end = line.min(self.code.count() + AT_ONCE);
        if self.code.count() < end && !self.is_over() {
            let mut from = BufReader::new(self.place.read_from(self.at)?);
            let mut bytes = Vec::new();
            while self.code.count() < end && !self.is_over() {
                bytes.clear();
                // A line that is longer than that is the last one that counts.
                let most = MOST_TEXT as u64 + 1;
                let read = from.by_ref().take(most).read_until(b'\n', &mut bytes)?;
                self.at += read as u64;
                if read == 0 {
                    self.is_at_end = true;
                    break;
                }
                // The lines on the screen have no end and no mark in front, either.
                let text = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
                let text = text.strip_suffix(b"\r").unwrap_or(text);
                let mark = (self.code.count() == 0).then_some(b"\xEF\xBB\xBF");
                let text = mark
                    .and_then(|mark| text.strip_prefix(mark))
                    .unwrap_or(text);
                self.code.add(&String::from_utf8_lossy(text));
            }
            // Adding only collects them. The work is done here, so that it's never the work of a whole file at once.
            let count = self.code.count();
            self.code.parts(count.saturating_sub(1)..count);
        }
        Ok(self.code.count() >= line || self.is_over())
    }

    /// Nothing more comes of it.
    fn is_over(&self) -> bool {
        self.is_at_end || self.code.is_full()
    }
}

impl Job {
    /// What it comes to when the phone has no thread for it, or when the library has panicked.
    pub fn is_not_done(&self) -> Done {
        match self {
            Self::Piece { number, .. } => Done::Piece(*number, Vec::new()),
            Self::Lines { text, lines, .. } => Done::Lines {
                text: *text,
                reading: None,
                lines: lines.clone(),
                colors: None,
            },
            Self::Blocks { text, .. } => Done::Blocks(*text, Vec::new()),
        }
    }

    pub fn work(self) -> Done {
        let otherwise = self.is_not_done();
        catch_unwind(AssertUnwindSafe(|| self.does())).unwrap_or(otherwise)
    }

    fn does(self) -> Done {
        let otherwise = self.is_not_done();
        match self {
            Self::Piece {
                number,
                language,
                text,
            } => Done::Piece(number, phone_colors::inks(language, &text)),
            Self::Lines {
                text,
                mut reading,
                lines,
                is_over,
            } => {
                let place = |number: u64| usize::try_from(number.saturating_sub(1)).unwrap_or(0);
                let wanted = place(lines.start)..place(lines.end);
                if is_over.load(Ordering::Relaxed) {
                    return otherwise;
                }
                let Ok(is_there) = reading.reads_to(wanted.end) else {
                    return otherwise;
                };
                let colors = is_there.then(|| {
                    let inks = reading.code.inks(wanted);
                    let is_empty = inks.iter().all(Vec::is_empty);
                    let its = TextColors::Lines {
                        first: lines.start,
                        lines: inks,
                    };
                    (!is_empty).then_some(its).into_iter().collect()
                });
                Done::Lines {
                    text,
                    reading: Some(reading),
                    lines,
                    colors,
                }
            }
            Self::Blocks {
                text,
                laid,
                blocks,
                is_over,
            } => {
                let mut colors = Vec::new();
                for (number, block) in blocks.clone().zip(laid.blocks(blocks)) {
                    if is_over.load(Ordering::Relaxed) {
                        return otherwise;
                    }
                    for code in block.codes() {
                        let Some(language) = Language::of_word(code.language) else {
                            continue;
                        };
                        let inks = phone_colors::inks(language, &code.text.text);
                        if !inks.is_empty() {
                            colors.push(TextColors::Code {
                                block: number,
                                within: code.within,
                                inks,
                            });
                        }
                    }
                }
                Done::Blocks(text, colors)
            }
        }
    }
}

impl Chatting {
    /// The next piece of code in the open chat whose colors somebody has to work out.
    fn next_to_color(&mut self) -> Option<Job> {
        while let Some(ToColor {
            number,
            language,
            text,
        }) = self.take_code()
        {
            match Language::of_word(&language) {
                Some(language) => {
                    return Some(Job::Piece {
                        number,
                        language,
                        text,
                    });
                }
                None => self.is_colored(number, Vec::new()),
            }
        }
        None
    }
}

impl Work {
    pub(crate) fn has_colored(&mut self, done: Done) {
        self.papers.colors.is_done();
        match done {
            Done::Piece(number, inks) => self.chatting(|its| its.is_colored(number, inks)),
            done => self.papers.documenting.has_colored(done),
        }
    }

    /// Gives the thread its next job, if it has none. To be said at the end of each turn, when the rows have gone out.
    pub(crate) fn works_on_colors(&mut self) {
        if self.is_in_front() && !self.papers.colors.is_busy() {
            let job = self.papers.documenting.next_to_color();
            let job = job.or_else(|| self.chats.chatting.as_mut()?.next_to_color());
            if let Some(job) = job
                && let Err(job) = self.papers.colors.give(job)
            {
                self.tells_itself(Message::Colored(job.is_not_done()));
            }
        }
        self.papers.colors.rest();
    }
}
