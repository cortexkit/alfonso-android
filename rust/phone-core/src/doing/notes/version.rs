//! The sheet of an earlier version: loading its copy, having it checked and compared, and its rows for the screen.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use phone_changes::Answer;
use phone_notes::{
    CannotShow, Changes, Document, LineRows, RowWindow, Sheet as Copied, Text, VersionNote,
};
use phone_views::Millis;
use serde_json::json;

use super::super::{Do, Doing};
use super::page::OpenPage;
use crate::calls::Call;
use crate::notes::{OpenVersion, VersionIs, VersionPage, VersionShows};
use crate::pages::PageNumber;
use crate::reader::{From, Job, Made, VersionDone, VersionJob};

/// A computer gives out so many bytes of an artifact in one answer.
const PIECE: u64 = 1024 * 1024;
/// One piece may take so long.
const LOADING: Millis = 20_000;

/// An earlier version that is open.
pub(super) struct Sheet {
    copied: Copied,
    shows: VersionShows,
    /// The line of the version that has to be on the screen.
    line: Option<u32>,
    state: State,
    /// Told to the thread that works for this sheet when nobody waits any more. It's another one for each job.
    is_over: Arc<AtomicBool>,
}

enum State {
    /// The bytes that have come so far.
    Loading(Vec<u8>),
    Making,
    Cannot(CannotShow),
    Rows {
        rows: LineRows,
        first: usize,
        notes: Vec<VersionNote>,
    },
    Unchanged,
    TooLong(Vec<VersionNote>),
}

impl Sheet {
    fn ends(&self) {
        self.is_over.store(true, Ordering::Relaxed);
    }

    fn page(&self) -> OpenVersion {
        OpenVersion {
            version: self.copied.version().clone(),
            shows: self.shows,
            state: match &self.state {
                State::Loading(_) | State::Making => VersionIs::Coming,
                State::Cannot(why) => VersionIs::Cannot {
                    reason: why.clone(),
                    can_pass: why.can_pass(),
                },
                State::Rows { rows, first, notes } => VersionIs::Rows {
                    count: rows.count(),
                    window: window(rows, *first),
                    notes: notes.clone(),
                },
                State::Unchanged => VersionIs::Unchanged,
                State::TooLong(notes) => VersionIs::TooLong {
                    notes: notes.clone(),
                },
            },
        }
    }

    /// Where the rows begin that the screen gets first: a little above the line that it has to show.
    fn first(&self, rows: &LineRows) -> usize {
        const ABOVE: usize = 20;
        let row = self.line.and_then(|line| rows.row_of(line));
        row.map_or(0, |row| row.saturating_sub(ABOVE))
    }
}

fn window(rows: &LineRows, first: usize) -> RowWindow {
    rows.window(first.min(rows.count()))
}

impl OpenPage {
    pub(super) fn forgets_the_sheet(&mut self) {
        if let Some(sheet) = self.sheet.take() {
            sheet.ends();
        }
    }

    pub(super) fn scrolls(&mut self, to: usize) {
        if let Some(Sheet {
            state: State::Rows { first, .. },
            ..
        }) = &mut self.sheet
        {
            *first = to;
            self.sheet_has_news = true;
        }
    }

    fn sheet_cannot(&mut self, why: CannotShow) {
        if let Some(sheet) = &mut self.sheet {
            sheet.state = State::Cannot(why);
            self.sheet_has_news = true;
        }
    }
}

impl Doing {
    pub(super) fn opens_version(
        &mut self,
        document: &Document,
        number: u64,
        shows: VersionShows,
        line: Option<u32>,
    ) {
        let machine = (self.notes.papers.get(document)).and_then(|paper| paper.machine.as_ref());
        let copied = machine.and_then(|machine| machine.sheet(number));
        let (Some(page), Some(copied)) = (&mut self.notes.page, copied) else {
            return;
        };
        page.forgets_the_sheet();
        page.sheet_has_news = true;
        let version = copied.version().version.clone();
        page.sheet = Some(Sheet {
            copied,
            shows,
            line,
            state: State::Loading(Vec::new()),
            is_over: Arc::default(),
        });
        match page.texts.get(&version).cloned() {
            Some(text) => self.makes_the_rows(From::Checked(text)),
            None => self.loads_more(),
        }
    }

    /// Asks for the next piece of the copy, or has the whole one looked at.
    fn loads_more(&mut self) {
        let Some(page) = &mut self.notes.page else {
            return;
        };
        let Some(Sheet { copied, state, .. }) = &mut page.sheet else {
            return;
        };
        let State::Loading(bytes) = state else {
            return;
        };
        let (artifact, length) = match copied.copy() {
            Ok((artifact, length)) => (artifact.clone(), length),
            Err(why) => return page.sheet_cannot(why),
        };
        let there = bytes.len() as u64;
        if there >= length {
            let bytes = std::mem::take(bytes);
            return self.makes_the_rows(From::Loaded(bytes));
        }
        let number = page.number;
        let version = copied.version().number;
        let paper = page
            .document
            .as_ref()
            .and_then(|its| self.notes.papers.get(its));
        // A review and its copies are where its Fonso is.
        let Some(computer) = paper.and_then(|paper| paper.computer.clone()) else {
            return self.copy_cannot(CannotShow::NotReachable);
        };
        let params = json!({
            "artifactId": &*artifact, "offset": there, "length": PIECE.min(length - there),
        });
        let call = Call {
            service: phone_wire::services::PREFRONTAL,
            operation: "artifact.read_range",
            params: params.to_string(),
        };
        self.look_for_a_copy(number, (version, there), computer, call, LOADING);
    }

    fn copy_cannot(&mut self, why: CannotShow) {
        if let Some(page) = &mut self.notes.page {
            page.sheet_cannot(why);
        }
    }

    /// A piece of the copy has come, as it is, or nothing.
    pub(in crate::doing) fn copy_has_come(
        &mut self,
        number: PageNumber,
        (version, at): (u64, u64),
        answer: Option<Answer>,
    ) {
        let page = self
            .notes
            .page
            .as_mut()
            .filter(|page| page.number == number);
        let sheet = page.and_then(|page| page.sheet.as_mut());
        let Some(sheet) = sheet.filter(|sheet| sheet.copied.version().number == version) else {
            return;
        };
        let State::Loading(bytes) = &mut sheet.state else {
            return;
        };
        if bytes.len() as u64 != at {
            return;
        }
        match answer {
            Some(Answer::Body(piece)) if !piece.is_empty() => {
                bytes.extend(piece);
                self.loads_more();
            }
            Some(Answer::Body(_)) => self.copy_cannot(CannotShow::Interrupted),
            Some(Answer::Refused { code, .. }) => self.copy_cannot(CannotShow::refused(&code)),
            None => self.copy_cannot(CannotShow::NotReachable),
        }
    }

    fn makes_the_rows(&mut self, from: From) {
        let Some(page) = &mut self.notes.page else {
            return;
        };
        let now = page.text.as_ref().map(|(text, _)| text.clone());
        let Some(sheet) = &mut page.sheet else {
            return;
        };
        sheet.ends();
        sheet.is_over = Arc::default();
        sheet.state = State::Making;
        let job = VersionJob {
            page: page.number,
            sheet: sheet.copied.clone(),
            from,
            shows: sheet.shows,
            now,
            is_over: sheet.is_over.clone(),
        };
        self.act(Do::Read(Job::Version(Box::new(job))));
    }

    /// Another version is on the screen now, so what has changed since is something else.
    pub(super) fn compares_again(&mut self) {
        let Some(page) = &mut self.notes.page else {
            return;
        };
        let Some(sheet) = page.sheet.as_ref() else {
            return;
        };
        let is_loading = matches!(sheet.state, State::Loading(_));
        let text = page.texts.get(&sheet.copied.version().version).cloned();
        if let Some(text) = text.filter(|_| sheet.shows == VersionShows::Changes && !is_loading) {
            page.sheet_has_news = true;
            self.makes_the_rows(From::Checked(text));
        }
    }

    pub(super) fn version_was_made(&mut self, done: VersionDone) {
        let page = self.notes.page.as_mut();
        let Some(page) = page.filter(|page| page.number == done.page) else {
            return;
        };
        if let Some(text) = done.text {
            remembers(page, text);
        }
        let Some(sheet) = &mut page.sheet else {
            return;
        };
        if !Arc::ptr_eq(&sheet.is_over, &done.is_over) {
            return;
        }
        sheet.state = match done.made {
            Err(why) => State::Cannot(why),
            Ok(Made::AsItWas(Some(rows), notes)) => State::Rows {
                first: sheet.first(&rows),
                rows,
                notes,
            },
            Ok(Made::AsItWas(None, notes)) => State::TooLong(notes),
            Ok(Made::Changes(Changes::Rows(rows))) => State::Rows {
                first: sheet.first(&rows),
                rows,
                notes: Vec::new(),
            },
            Ok(Made::Changes(Changes::Nothing)) => State::Unchanged,
            Ok(Made::Changes(Changes::TooLong)) => State::TooLong(Vec::new()),
        };
        page.sheet_has_news = true;
    }

    pub(in crate::doing) fn has_news_of_a_version(&self) -> bool {
        let page = self.notes.page.as_ref();
        page.is_some_and(|page| page.sheet_has_news)
    }

    pub(in crate::doing) fn version_starts_over(&mut self) {
        if let Some(page) = &mut self.notes.page {
            page.sheet_has_news = true;
        }
    }

    pub(in crate::doing) fn takes_version(&mut self) -> Option<VersionPage> {
        let page = self.notes.page.as_mut()?;
        page.sheet_has_news = false;
        Some(VersionPage {
            number: page.number,
            open: page.sheet.as_ref().map(Sheet::page),
        })
    }
}

/// As long as the document is open, a version is loaded once.
fn remembers(page: &mut OpenPage, text: Text) {
    page.texts.insert(text.version().clone(), text);
}
