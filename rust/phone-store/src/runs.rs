//! Runs of commands with "/": which ones the person hasn't seen the end of, and what the send log says about each.
//!
//! Android ends the app soon after it has gone to the back, so a run often outlives the process that has sent it. The client library
//! goes on finding out what became of what it has sent, and writes it into the send log, but it doesn't know what a press is. So
//! each run is kept with the highest number that the log had given out before it. **Whatever stands in the log behind that number, for
//! the same computer and the same call, belongs to this run,** or to another one that was out at the same time. Several lines can,
//! because each repeat of a run is a change of its own for the library.
//!
//! A line that is missing means that nothing has left, because the library writes it first. That's why
//! [`tidy`](crate::LibraryStore::tidy) leaves those of a kept run alone.

use std::fmt;

use phone_merge::ComputerKey;
use rusqlite::{Connection, Row, Transaction, params};

use crate::commands::{NewCommand, Start};
use crate::error::Error;
use crate::identity::Counter;
use crate::library::public_key;
use crate::sent::Sent;

/// A run of a command that is about to go out.
#[derive(Clone, Copy)]
pub struct NewRun<'a> {
    /// The computer that it goes to.
    pub computer: &'a ComputerKey,
    /// What a new start has to know of it, in the caller's own form.
    pub record: &'a str,
    /// The ids of all other runs that may still send something to the same computer. Behind this moment nobody can tell in the log
    /// which line is whose.
    pub others: &'a [String],
}

/// A run whose end the person hasn't seen.
#[derive(Clone, PartialEq, Eq)]
pub struct KeptRun {
    /// The id of its command.
    pub id: String,
    /// The computer that it was sent to.
    pub computer: ComputerKey,
    /// What was kept of it.
    pub record: String,
}

/// Without the record, which has the words of a service.
impl fmt::Debug for KeptRun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "KeptRun({} at {:?})", self.id, self.computer)
    }
}

/// What the send log has about a kept run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunSends {
    /// Every send that belongs to it, or may belong to it, in their order. Without any, nothing has ever left.
    pub sends: Vec<SendIs>,
    /// One of them may belong to another run instead.
    pub is_mixed: bool,
}

/// What is known of one send.
#[derive(Clone, PartialEq, Eq)]
pub enum SendIs {
    /// Nobody knows yet. The library asks in the next session.
    Open,
    /// It surely never reached the service.
    NotSent,
    /// Nobody will find out any more.
    Unknown,
    /// The answer has come.
    Answered {
        /// It's a refusal.
        is_error: bool,
        /// As it came.
        body: Vec<u8>,
    },
}

/// Without the body.
impl fmt::Debug for SendIs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open => f.write_str("Open"),
            Self::NotSent => f.write_str("NotSent"),
            Self::Unknown => f.write_str("Unknown"),
            Self::Answered { is_error, body } => {
                write!(f, "Answered(error: {is_error}, {} bytes)", body.len())
            }
        }
    }
}

/// The lines of the send log that belong to a kept run `r`. The names are those of the one call that runs a command.
const ITS_SENDS: &str =
    "e.fingerprint = r.fingerprint AND e.module = 'occipital' AND e.name = 'commands.run'
     AND e.number > r.since AND (r.until IS NULL OR e.number <= r.until)";

impl Sent {
    /// The same as [`start_command`](Self::start_command) for a run, which is kept in the same step.
    pub fn start_run(&self, command: &NewCommand<'_>, run: &NewRun<'_>) -> Result<Start, Error> {
        let fingerprint = public_key(run.computer)
            .map_err(|_| Error::System("no computer has this key".into()))?
            .fingerprint();
        // Before the write, because the numbers are given out under a lock of their own. One that somebody else gets in between isn't
        // for a run, or it's for one of `others`.
        let since = self.last_number(Counter::Changes);
        self.start_with(command, |transaction| {
            // Whatever isn't out any more has no further line in the log.
            let mut kept = transaction.prepare(
                "SELECT press FROM kept_runs WHERE computer = ?1 AND until IS NULL AND press <> ?2",
            )?;
            let kept = kept.query_map([run.computer.as_str(), command.id], |row| {
                row.get::<_, String>(0)
            })?;
            let mut is_alone = true;
            for other in kept.collect::<Result<Vec<_>, _>>()? {
                let change = if run.others.contains(&other) {
                    is_alone = false;
                    "UPDATE kept_runs SET mixed_from = min(ifnull(mixed_from, ?2), ?2) WHERE press = ?1"
                } else {
                    "UPDATE kept_runs SET until = max(since, ?2) WHERE press = ?1"
                };
                transaction.execute(change, params![other, since])?;
            }
            transaction.execute(
                "INSERT INTO kept_runs (press, computer, fingerprint, since, mixed_from, record)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    command.id,
                    run.computer.as_str(),
                    fingerprint,
                    since,
                    (!is_alone).then_some(since),
                    run.record
                ],
            )?;
            Ok(())
        })
    }

    /// Something else has to be known of this run from now on. When it isn't kept, nothing is written.
    pub fn change_run(&self, id: &str, record: &str) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute(
                "UPDATE kept_runs SET record = ?2 WHERE press = ?1",
                [id, record],
            )?;
            Ok(())
        })
    }

    /// The person has seen how this run has ended, or nobody has to hear of it any more.
    pub fn forget_run(&self, id: &str) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute("DELETE FROM kept_runs WHERE press = ?1", [id])?;
            Ok(())
        })
    }

    /// Every run that is kept, the oldest first.
    pub fn kept_runs(&self) -> Result<Vec<KeptRun>, Error> {
        self.file.read(|connection| {
            let mut statement = connection
                .prepare("SELECT press, computer, record FROM kept_runs ORDER BY since, rowid")?;
            let runs = statement.query_map([], |row| {
                Ok(KeptRun {
                    id: row.get(0)?,
                    computer: row.get::<_, String>(1)?.into(),
                    record: row.get(2)?,
                })
            })?;
            Ok(runs.collect::<Result<_, _>>()?)
        })
    }

    /// What the send log has about this run. `None` when it isn't kept: then nobody can say anything of it.
    pub fn sends_of_run(&self, id: &str) -> Result<Option<RunSends>, Error> {
        self.file.read(|connection| {
            let mut statement = connection.prepare(&format!(
                "SELECT e.state, e.kind, e.body, ifnull(e.number > r.mixed_from, 0)
                 FROM kept_runs r LEFT JOIN effects e ON {ITS_SENDS}
                 WHERE r.press = ?1 ORDER BY e.number"
            ))?;
            let mut rows = statement.query([id])?;
            let mut found = None;
            while let Some(row) = rows.next()? {
                let run = found.get_or_insert_with(RunSends::default);
                // One line without a send stands there for a run that has none.
                if let Some(state) = row.get::<_, Option<String>>(0)? {
                    run.sends.push(send_is(&state, row)?);
                    run.is_mixed |= row.get::<_, bool>(3)?;
                }
            }
            Ok(found)
        })
    }
}

fn send_is(state: &str, row: &Row) -> Result<SendIs, Error> {
    Ok(match state {
        "open" => SendIs::Open,
        "not_sent" => SendIs::NotSent,
        "ambiguous" => SendIs::Unknown,
        "recorded" => match row.get::<_, Option<Vec<u8>>>(2)? {
            Some(body) => SendIs::Answered {
                is_error: row.get::<_, String>(1)? == "error",
                body,
            },
            // Nothing throws it away as long as the run is kept. Without it nobody can say what it was.
            None => SendIs::Unknown,
        },
        _ => return Err(Error::Damaged),
    })
}

/// The numbers of all lines of the send log that belong to a kept run.
pub(crate) fn needed_sends(connection: &Connection) -> Result<Vec<i64>, Error> {
    let mut statement = connection.prepare(&format!(
        "SELECT DISTINCT e.number FROM kept_runs r JOIN effects e ON {ITS_SENDS}"
    ))?;
    let numbers = statement.query_map([], |row| row.get(0))?;
    Ok(numbers.collect::<Result<_, _>>()?)
}

/// The pairing with this computer is over, and nobody waits for the end of a run there.
pub(crate) fn forget(transaction: &Transaction, computer: &str) -> Result<(), Error> {
    transaction.execute("DELETE FROM kept_runs WHERE computer = ?1", [computer])?;
    Ok(())
}
