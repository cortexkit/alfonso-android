//! The commands of the Fonso and its workers, with what the work is called for which a worker runs one.
//!
//! `phone-shells` follows them at the computer. What it can't know is the title of the work: Code Tools only names the worker.

use std::sync::Arc;

use phone_board::OwnWords;
use phone_shells::{Choice, Commands, ComputerId, ListState, ShellRow, Who};

use crate::{details::Details, work::Work};

/// The tab with the commands. Two that are equal look the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellsPage {
    /// The number at the tab: how many aren't over. `None` until the list was read once.
    pub runs: Option<u32>,
    /// How the list stands.
    pub state: ListState,
    /// The computer doesn't answer.
    pub is_silent: bool,
    /// The computer that the rows are of.
    pub computer: Option<ComputerId>,
    /// Whose commands these are.
    pub choice: Choice,
    /// The commands: what isn't over, then what is, each the newest first.
    pub rows: Vec<ShellLine>,
    /// As [`Commands::cut`].
    pub cut: Option<u32>,
}

/// One command in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellLine {
    /// The command.
    pub row: Arc<ShellRow>,
    /// The title of the work for which a worker has started it. `None` for a command of the Fonso itself, and when the work
    /// isn't known here or has no title. Then the screen says "A worker".
    pub worker: Option<OwnWords>,
}

impl Details {
    /// The tab with the commands. `None` if the list is another Fonso's.
    pub fn shells(&self, list: &Commands) -> Option<ShellsPage> {
        if *list.fonso != *self.fonso.as_str() {
            return None;
        }
        let rows = list.rows.iter().map(|row| ShellLine {
            row: row.clone(),
            worker: self.worker(&row.who),
        });
        Some(ShellsPage {
            runs: list.runs,
            state: list.state,
            is_silent: list.is_silent,
            computer: list.computer,
            choice: list.choice,
            rows: rows.collect(),
            cut: list.cut,
        })
    }

    /// What the work is called for which this worker has started a command. For the page of one command, too.
    pub fn worker(&self, who: &Who) -> Option<OwnWords> {
        let Who::Worker { execution, session } = who else {
            return None;
        };
        let has = |work: &Work, name: &Option<Arc<str>>| {
            let name = name.as_ref();
            name.is_some_and(|name| work.worker_names.contains(name))
        };
        let on_top = self.top.now.running.iter().chain(&self.top.now.paused);
        let all = on_top.chain(self.copies.values().map(|copy| &copy.work));
        // A session can be used again for the next piece of work, and an execution never is. So that one counts more, and of
        // several that share a session, the one that began last.
        let fits = |work: &Arc<Work>| {
            let by_execution =
                execution.as_ref().is_some_and(|name| *name == work.key.id) || has(work, execution);
            (by_execution || has(work, session)).then_some((by_execution, work.worker.began))
        };
        let best = all.filter_map(|work| Some((fits(work)?, work)));
        let (_, work) = best.max_by_key(|(fit, _)| *fit)?;
        work.title.clone()
    }
}
