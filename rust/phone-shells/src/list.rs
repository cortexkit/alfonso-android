//! The list of a Fonso's commands: how it's read, and which rows come of it.
//!
//! A computer tells of its commands with a watch. An older one is asked for its list every few seconds instead. What a command prints
//! changes its entry each time, and none of that is shown here. So each entry is made into its row again when it changes, and the
//! list is news only when that row is another one.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::{Value, json};

use crate::events::{Choice, ComputerId, Failure, Millis, Now, Number, Order};
use crate::rows::{ShellRow, quiet_at};
use crate::shell::{Shell, Shells, Told};
use crate::turn::{Link, Pause, SECOND, Turn, Watch, read};

/// A computer without the watch is asked for the list this often.
const EVERY: Millis = 5 * SECOND;

/// So long one page of the list may take.
const PATIENCE: Millis = 20 * SECOND;

/// At most so many pages of a list are read.
const PAGES: u64 = 10;

/// The commands of a Fonso, as they are now. Of two that are equal, both look the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commands {
    /// The Fonso.
    pub fonso: Arc<str>,
    /// The computer that its rows are of. None while nobody knows where the Fonso is.
    pub computer: Option<ComputerId>,
    /// Whose commands it has.
    pub choice: Choice,
    /// How it stands.
    pub state: ListState,
    /// The computer doesn't answer.
    pub is_silent: bool,
    /// How many aren't over: the number at the tab. None until the list was read once.
    pub runs: Option<u32>,
    /// What isn't over, then what is, each the newest first.
    pub rows: Vec<Arc<ShellRow>>,
    /// The computer has more than the phone reads, and these are so many: "Showing the newest 500."
    pub cut: Option<u32>,
}

/// How the list stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListState {
    /// It's being read for the first time. There are no rows, because they come only when all are here.
    Reading,
    /// It's as the computer has it. Without rows, there is nothing.
    Current,
    /// These are the rows that were read last, and nobody has tried in vain to read newer ones.
    Older,
    /// The last reading has failed, and it's tried again by itself. The rows are those that were read last. When
    /// [`runs`](Commands::runs) is None, there never were any.
    Failed,
    /// The computer tells phones nothing about commands, so there is no such tab.
    NotOffered,
}

/// In which way the computer tells of its commands. It's found out anew in each session.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Way {
    #[default]
    Watch,
    /// It doesn't have the watch, so it's asked again and again.
    Ask,
    None,
}

/// A list that is being asked for, page by page.
#[derive(Debug)]
struct Reading {
    number: Number,
    link: Link,
    /// The page that is on its way, counted from zero.
    page: u64,
    /// When the first one was asked for.
    began: Millis,
}

#[derive(Debug, Default)]
pub(crate) struct Listing {
    shells: Shells,
    /// A whole list was here.
    is_known: bool,
    way: Way,
    watch: Option<Watch>,
    /// The first answer of the watch is here with all its parts.
    has_whole: bool,
    reading: Option<Reading>,
    /// The last reading page by page has brought all, in this session.
    was_read: bool,
    again_at: Option<Millis>,
    pause: Pause,
    has_failed: bool,
    cut: Option<u32>,
    rows: BTreeMap<String, Arc<ShellRow>>,
    /// When a row becomes another one because its command prints nothing. It can be too early, never too late.
    quiet_at: Option<Millis>,
    was_current: bool,
    pub is_new: bool,
}

impl Listing {
    /* ------------------------------------------------------------ what is asked */

    /// Asks for what is missing. Called only while the person can see the list.
    pub fn follow(&mut self, fonso: &str, choice: Choice, turn: &mut Turn) {
        let is_due = self.again_at.is_none_or(|at| turn.now.steady >= at);
        if !is_due || turn.link.is_none() || self.watch.is_some() || self.reading.is_some() {
            return;
        }
        self.again_at = None;
        match self.way {
            Way::Watch => {
                self.has_whole = false;
                self.watch = Watch::open("shells.watch", params(fonso, choice), turn);
            }
            Way::Ask => self.ask(0, turn.now.steady, params(fonso, choice), turn),
            Way::None => {}
        }
    }

    fn ask(&mut self, page: u64, began: Millis, params: Value, turn: &mut Turn) {
        let Some(link) = turn.link else { return };
        let number = turn.number();
        turn.out.push(Order::Ask {
            number,
            computer: link.computer,
            session: link.session,
            operation: "shells.list",
            params,
            patience: PATIENCE,
        });
        self.reading = Some(Reading {
            number,
            link,
            page,
            began,
        });
    }

    /// Nobody looks any more, or everything that was open is over with its session.
    pub fn rest(&mut self, turn: &mut Turn) {
        if let Some(watch) = self.watch.take() {
            watch.close(turn);
        }
        if let Some(reading) = self.reading.take()
            && turn.link == Some(reading.link)
        {
            turn.out.push(Order::Forget(reading.number));
        }
        self.shells.cut_off();
        self.has_whole = false;
        self.was_read = false;
        self.again_at = None;
        self.pause = Pause::default();
    }

    /// There is a new session, perhaps with another version of the computer's programs.
    pub fn new_session(&mut self) {
        self.way = Way::default();
    }

    fn failed(&mut self, at: Millis) {
        self.shells.cut_off();
        self.has_failed = true;
        self.again_at = Some(at);
    }

    /* ---------------------------------------------------------------- answers */

    pub fn is_watch(&self, number: Number) -> bool {
        (self.watch.as_ref()).is_some_and(|watch| watch.number == number)
    }

    /// Takes in what the watch has brought. Says what of the list is another one now.
    pub fn notice(&mut self, fonso: &str, body: &[u8], turn: &mut Turn) -> Told {
        match self.shells.take(ours(fonso), &read(body)) {
            Ok(told) => {
                if told == Told::Whole {
                    self.has_whole = true;
                    self.cut = None;
                }
                self.look_after(&told, turn.now);
                told
            }
            Err(_) => {
                // Without one of its parts the list would be half of one.
                if let Some(watch) = self.watch.take() {
                    let at = turn.now.steady + self.pause.next();
                    self.failed(at);
                    watch.close(turn);
                }
                Told::Nothing
            }
        }
    }

    pub fn watch_ended(&mut self, number: Number, result: &Result<(), Failure>, now: Now) {
        let Some(watch) = self.watch.take_if(|watch| watch.number == number) else {
            return;
        };
        self.shells.cut_off();
        if matches!(result, Err(failure) if failure.is_never()) {
            self.way = Way::Ask;
            return;
        }
        let at = watch.again_at(&mut self.pause, now);
        if self.has_whole {
            // Nothing that was asked for has failed. Whether the next watch does will show.
            self.again_at = Some(at);
        } else {
            self.failed(at);
        }
    }

    /// Takes in an answer. None if it wasn't one to this list.
    pub fn answer(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        (fonso, choice): (&str, Choice),
        turn: &mut Turn,
    ) -> Option<Told> {
        let reading = (self.reading).take_if(|reading| reading.number == number)?;
        let next_time = (reading.began + EVERY).max(turn.now.steady);
        let body = match result {
            Ok(body) => read(body),
            Err(failure) if failure.is_never() => {
                self.shells.cut_off();
                self.way = Way::None;
                return Some(Told::Nothing);
            }
            Err(_) => {
                self.failed(next_time);
                return Some(Told::Nothing);
            }
        };
        let Some(rows) = body.get("rows").and_then(Value::as_array) else {
            self.failed(next_time);
            return Some(Told::Nothing);
        };
        let cursor = body.get("next_cursor").and_then(Value::as_str);
        let is_last = cursor.is_none() || reading.page + 1 >= PAGES;
        let told = (self.shells).part(ours(fonso), reading.page, is_last, rows);
        match cursor {
            Some(cursor) if !is_last => {
                let mut params = params(fonso, choice);
                params["cursor"] = cursor.into();
                self.ask(reading.page + 1, reading.began, params, turn);
            }
            _ => {
                self.was_read = true;
                self.again_at = Some(next_time);
                let all = self.shells.all().count();
                self.cut = cursor.map(|_| u32::try_from(all).unwrap_or(u32::MAX));
            }
        }
        let told = told.unwrap_or(Told::Nothing);
        self.look_after(&told, turn.now);
        Some(told)
    }

    pub fn too_slow(&mut self, number: Number, now: Now) {
        let reading = (self.reading).take_if(|reading| reading.number == number);
        if reading.is_some() {
            let at = now.steady + self.pause.next();
            self.failed(at);
        }
    }

    /// Something else than the list has told of one of its commands.
    pub fn learn(&mut self, shell: &Shell, now: Now) {
        self.shells.learn(shell);
        self.look_at(&shell.task, now);
    }

    pub fn get(&self, task: &str) -> Option<&Shell> {
        self.shells.get(task)
    }

    /// Whether a command that isn't in the list isn't listed at the computer either.
    pub fn is_whole(&self) -> bool {
        self.is_known && self.cut.is_none()
    }

    /* ------------------------------------------------------------------- rows */

    fn look_after(&mut self, told: &Told, now: Now) {
        match told {
            Told::Nothing => {}
            Told::One(task) => self.look_at(task, now),
            Told::Whole => {
                self.is_new |= !self.is_known;
                self.is_known = true;
                self.has_failed = false;
                self.look_at_all(now);
            }
        }
    }

    /// Makes the row of one command anew.
    fn look_at(&mut self, task: &str, now: Now) {
        let Some(shell) = self.shells.get(task) else {
            self.is_new |= self.rows.remove(task).is_some();
            return;
        };
        if let Some(at) = quiet_at(shell, now.real) {
            let at = steady(at, now);
            self.quiet_at = Some(self.quiet_at.map_or(at, |before| before.min(at)));
        }
        let row = ShellRow::of(shell, now.real);
        if self.rows.get(task).is_none_or(|held| **held != row) {
            self.rows.insert(task.to_owned(), Arc::new(row));
            self.is_new = true;
        }
    }

    fn look_at_all(&mut self, now: Now) {
        self.quiet_at = None;
        let gone: Vec<String> = (self.rows.keys())
            .filter(|task| self.shells.get(task).is_none())
            .cloned()
            .collect();
        let all: Vec<String> = self.shells.all().map(|shell| shell.task.clone()).collect();
        for task in gone.iter().chain(&all) {
            self.look_at(task, now);
        }
    }

    /// Whether the computer tells at once when something of this list changes.
    pub fn is_current(&self, answers: bool) -> bool {
        answers
            && match self.way {
                Way::Watch => self.watch.is_some() && self.has_whole,
                Way::Ask => self.was_read && !self.has_failed,
                Way::None => false,
            }
    }

    /// The last thing after each event: notes what has changed by the time alone. While nobody tells what the commands do, no time
    /// passes for them either: nobody knows then whether one is quiet.
    pub fn settle(&mut self, answers: bool, now: Now) {
        let is_current = self.is_current(answers);
        let is_due = self.quiet_at.is_some_and(|at| now.steady >= at);
        if is_current && (is_due || !self.was_current) {
            self.look_at_all(now);
        }
        self.was_current = is_current;
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let quiet_at = self.quiet_at.filter(|_| self.was_current);
        self.again_at.into_iter().chain(quiet_at).min()
    }

    pub fn state(&self, answers: bool) -> ListState {
        if self.way == Way::None {
            ListState::NotOffered
        } else if self.is_current(answers) {
            ListState::Current
        } else if self.has_failed {
            ListState::Failed
        } else if self.is_known {
            ListState::Older
        } else {
            ListState::Reading
        }
    }

    pub fn runs(&self) -> Option<u32> {
        let runs = self.rows.values().filter(|row| !row.how.is_over()).count();
        self.is_known
            .then(|| u32::try_from(runs).unwrap_or(u32::MAX))
    }

    pub fn rows(&self) -> Vec<Arc<ShellRow>> {
        let mut rows: Vec<Arc<ShellRow>> = self.rows.values().cloned().collect();
        rows.sort_by_cached_key(|row| row.order());
        rows
    }

    pub fn cut(&self) -> Option<u32> {
        self.cut
    }
}

/// When it will be this time of day, on the clock that never goes back.
pub(crate) fn steady(real: i64, now: Now) -> Millis {
    now.steady.saturating_add(real.saturating_sub(now.real))
}

fn params(fonso: &str, choice: Choice) -> Value {
    json!({ "agent_ids": [fonso], "include_workers": choice == Choice::WithWorkers })
}

/// The computer is asked for one Fonso only. If it sends more, nothing of that may stand under this name.
fn ours(fonso: &str) -> impl Fn(&Shell) -> bool {
    move |shell| shell.holder.fonso.as_deref() == Some(fonso)
}
