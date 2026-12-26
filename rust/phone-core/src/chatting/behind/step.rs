//! What the screen has of the page of a step, and which lines of its texts it gets next.
//!
//! All texts stay in Rust, also one of four megabytes. The screen gets windows of 200 lines or 64 KB: those that it asks for, and
//! without being asked the first ones of a text that is new to it, so that nothing is empty for a moment, and the newest ones of an
//! output whose end it shows.

use std::collections::{BTreeSet, VecDeque};
use std::sync::Arc;
use std::sync::atomic::Ordering;

use phone_chat::{Chats, Copied, Origin, Printing, Step, StepLines, Text, TextId};

use super::{StepNews, TextLines};
use crate::documents::{CopyIs, IsOver, RowsFrom, TextNumber, WriteText};
use crate::pages::PageNumber;

/// So many bytes of lines come without being asked for, in one batch. A tool can have ten long arguments.
const BY_THEMSELVES: usize = 64 * 1024;

/// So many bytes of lines go in one batch. What is asked for beyond that comes with the next one.
const IN_A_BATCH: usize = 256 * 1024;

/// The output, as far as the screen has it.
struct Shown {
    text: TextNumber,
    /// So many bytes were printed by then, also those that aren't held any more.
    printed: u64,
    /// The last line that the screen has.
    line: u64,
    /// That line was the text's last one, so more of it can come.
    is_open: bool,
    /// Where the screen last asked for lines.
    place: u64,
}

pub(in crate::chatting) struct StepPage {
    pub number: PageNumber,
    /// The screen has nothing of it.
    is_new: bool,
    /// The page as it was told last.
    last: Option<Step>,
    /// The texts whose first lines have come by themselves.
    begun: BTreeSet<TextNumber>,
    output: Option<Shown>,
    /// The output's end is on the screen.
    follows: bool,
    asked: VecDeque<(TextNumber, RowsFrom)>,
    copied: Option<Copied>,
    file: CopyIs,
    file_is_new: bool,
    /// The file that is being written isn't wanted any more, once it's set.
    is_over: Option<IsOver>,
}

impl Drop for StepPage {
    fn drop(&mut self) {
        self.forgets_the_file();
    }
}

fn weight(lines: &StepLines) -> usize {
    lines.lines.iter().map(|line| line.text.len()).sum()
}

fn last_line(text: &Text) -> u64 {
    (text.first + text.lines).saturating_sub(1)
}

fn printed(output: &Printing) -> u64 {
    output.earlier + output.text.bytes
}

fn name_of(text: TextId) -> &'static str {
    match text {
        TextId::Output => "output.txt",
        TextId::Command => "command.txt",
        TextId::Change => "change.txt",
        TextId::Arguments => "arguments.txt",
        TextId::About | TextId::Field(_) => "text.txt",
    }
}

impl StepPage {
    pub fn new(number: PageNumber) -> Self {
        Self {
            number,
            is_new: true,
            last: None,
            begun: BTreeSet::new(),
            output: None,
            follows: true,
            asked: VecDeque::new(),
            copied: None,
            file: CopyIs::None,
            file_is_new: false,
            is_over: None,
        }
    }

    fn forgets_the_file(&mut self) {
        if let Some(is_over) = self.is_over.take() {
            is_over.store(true, Ordering::Relaxed);
        }
        self.file = CopyIs::None;
    }

    /// The text that the screen knows by this number, if the page still has it.
    fn text(&self, number: TextNumber, chats: &Chats) -> Option<TextId> {
        let texts = self.last.as_ref()?.texts();
        let text = texts.into_iter().find(|text| text.number == number)?.id;
        chats.has_step_text(text, number).then_some(text)
    }

    // The person

    pub fn asks(&mut self, text: TextNumber, from: RowsFrom) {
        if !self.asked.contains(&(text, from)) {
            self.asked.push_back((text, from));
        }
    }

    pub fn follows(&mut self, follows: bool) {
        self.follows = follows;
        // The newest lines may have come while nobody looked at them.
        if follows
            && let Some(output) = &self.output
            && let Some(printing) = self.last.as_ref().and_then(|step| step.output.as_ref())
            && printing.text.number == output.text
            && last_line(&printing.text) > output.line
        {
            let end = last_line(&printing.text) + 1;
            self.asks(output.text, RowsFrom::Before(end));
        }
    }

    pub fn copies(&mut self, text: TextNumber, chats: &Chats) {
        if let Some(text) = self.text(text, chats) {
            self.copied = chats.step_copy(text);
        }
    }

    /// The text that has to be written into a file, if the page still has it.
    pub fn shares(&mut self, text: TextNumber, chats: &Chats) -> Option<WriteText> {
        let id = self.text(text, chats)?;
        let text = chats.step_file(id)?.into_owned();
        self.forgets_the_file();
        let is_over = IsOver::default();
        self.is_over = Some(is_over.clone());
        self.file = CopyIs::Coming;
        self.file_is_new = true;
        Some(WriteText {
            page: self.number,
            name: name_of(id),
            text,
            is_over,
        })
    }

    pub fn was_written(&mut self, which: &IsOver, is: CopyIs) {
        // One that was given up says nothing any more, and the next one may be on its way.
        if self
            .is_over
            .take_if(|its| Arc::ptr_eq(its, which))
            .is_some()
        {
            self.file = is;
            self.file_is_new = true;
        }
    }

    pub fn starts_over(&mut self) {
        self.is_new = true;
        self.begun.clear();
        self.output = None;
    }

    // The page

    pub fn has_news(&self, chats: &Chats) -> bool {
        self.is_new
            || self.file_is_new
            || self.copied.is_some()
            || !self.asked.is_empty()
            || chats.has_news_of_step()
    }

    /// What is new, if anything is. `has_pictures` says that its pictures or its Fonsos look different, and whoever asks puts them in.
    pub fn take(&mut self, chats: &mut Chats, has_pictures: bool) -> Option<StepNews> {
        let drawn = chats.step();
        let is_drawn = drawn.is_some() || self.is_new;
        if let Some(step) = drawn {
            if self
                .last
                .as_ref()
                .is_some_and(|last| last.call != step.call)
            {
                self.begins_with_another_call();
            }
            self.last = Some(step);
        }
        let step = self.last.clone()?;
        let mut lines = Vec::new();
        if is_drawn {
            self.brings_lines(&step, chats, &mut lines);
        }
        let mut size: usize = lines.iter().map(|its: &TextLines| weight(&its.lines)).sum();
        while size < IN_A_BATCH
            && let Some((text, from)) = self.asked.pop_front()
        {
            if let Some(some) = self.lines(&step, text, from, chats) {
                size += weight(&some.lines);
                lines.push(some);
            }
        }
        let copied = self.copied.take();
        let file_is_new = std::mem::take(&mut self.file_is_new);
        let is_nothing = !is_drawn && !file_is_new && !has_pictures;
        if is_nothing && copied.is_none() && lines.is_empty() {
            // All that was asked for is gone.
            return None;
        }
        Some(StepNews {
            number: self.number,
            is_whole: std::mem::take(&mut self.is_new),
            step,
            pictures: Vec::new(),
            faces: Vec::new(),
            lines,
            copied,
            file: self.file.clone(),
        })
    }

    fn begins_with_another_call(&mut self) {
        self.forgets_the_file();
        self.begun.clear();
        self.output = None;
        self.follows = true;
        self.copied = None;
    }

    /// The lines that the screen has asked for.
    fn lines(
        &mut self,
        step: &Step,
        number: TextNumber,
        from: RowsFrom,
        chats: &Chats,
    ) -> Option<TextLines> {
        let text = self.text(number, chats)?;
        let lines = match from {
            RowsFrom::At(first) => chats.step_lines(text, first),
            RowsFrom::Before(end) => chats.step_lines_before(text, end),
        }?;
        if let Some(output) = &step.output
            && output.text.number == number
        {
            self.has_got(output, &lines);
            if let Some(shown) = &mut self.output {
                let (RowsFrom::At(place) | RowsFrom::Before(place)) = from;
                shown.place = place;
            }
        }
        Some(TextLines {
            text: number,
            lines,
        })
    }

    /// Notes which lines of the output the screen has now.
    fn has_got(&mut self, output: &Printing, lines: &StepLines) {
        let text = &output.text;
        let Some(last) = lines.lines.last().map(|line| line.number) else {
            return;
        };
        let first = lines.lines[0].number;
        let end = last_line(text);
        let before = (self.output.take()).filter(|before| before.text == text.number);
        let line = before.as_ref().map_or(last, |before| before.line.max(last));
        self.output = Some(Shown {
            text: text.number,
            printed: printed(output),
            line,
            is_open: line >= end,
            place: before.map_or(first, |before| before.place),
        });
    }

    /// Lines that come without being asked for.
    fn brings_lines(&mut self, step: &Step, chats: &Chats, lines: &mut Vec<TextLines>) {
        if let Some(output) = &step.output {
            self.brings_output(output, chats, lines);
        }
        let mut size: usize = lines.iter().map(|its| weight(&its.lines)).sum();
        for text in step.texts() {
            if text.id == TextId::Output || text.whole.is_some() || size >= BY_THEMSELVES {
                continue;
            }
            if self.begun.insert(text.number)
                && let Some(first) = chats.step_lines(text.id, text.first)
            {
                size += weight(&first);
                lines.push(TextLines {
                    text: text.number,
                    lines: first,
                });
            }
        }
    }

    fn brings_output(&mut self, output: &Printing, chats: &Chats, lines: &mut Vec<TextLines>) {
        let text = &output.text;
        if text.whole.is_some() {
            // It's on the page already.
            self.output = None;
            return;
        }
        let end = last_line(text) + 1;
        let newest = || chats.step_lines_before(TextId::Output, end);
        let from = |first: u64| chats.step_lines(TextId::Output, first);
        let mut give = |some: StepLines| {
            lines.push(TextLines {
                text: text.number,
                lines: some,
            });
        };
        let Some(shown) = self.output.take_if(|shown| shown.text == text.number) else {
            // Another text than before, or the first one.
            let before = self.output.take();
            let some = match output.from {
                // Where the person was in the lines of the running command.
                Origin::Stored => match before {
                    Some(_) if self.follows => newest(),
                    Some(before) => from(before.place.saturating_add_signed(output.shift)),
                    None => from(text.first),
                },
                Origin::Running if self.follows => newest(),
                Origin::Running | Origin::Screen => from(text.first),
            };
            if let Some(some) = some.filter(|some| !some.lines.is_empty()) {
                self.has_got(output, &some);
                give(some);
            }
            return;
        };
        if shown.printed == printed(output) {
            self.output = Some(shown);
            return;
        }
        // The line at which the text ended can go on now, whether or not the person looks at the end.
        let open = shown.is_open.then_some(shown.line);
        self.output = Some(Shown {
            printed: printed(output),
            is_open: shown.is_open && !self.follows && shown.line + 1 >= end,
            ..shown
        });
        let newest = self.follows.then(newest).flatten().map(|mut newest| {
            // The screen has everything above that.
            let has = |line: &phone_chat::StepLine| line.number < open.unwrap_or(shown.line + 1);
            let count = newest.lines.len();
            newest.lines.retain(|line| !has(line));
            newest.more_before |= newest.lines.len() < count;
            newest
        });
        let first = (newest.as_ref()).and_then(|newest| newest.lines.first().map(|its| its.number));
        if let Some(open) = open
            && first.is_none_or(|first| first > open)
            && let Some(mut its) = from(open)
        {
            its.lines.retain(|line| line.number == open);
            its.more_behind |= open + 1 < end;
            if !its.lines.is_empty() {
                give(its);
            }
        }
        if let Some(newest) = newest.filter(|newest| !newest.lines.is_empty()) {
            self.has_got(output, &newest);
            give(newest);
        }
    }
}
