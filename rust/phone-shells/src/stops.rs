//! Stopping a command, from the press of the button to what became of it.
//!
//! A command can be stopped twice without harm. So nothing has to be remembered beyond the page, and after a doubt the button is
//! simply there again. **That a command was stopped is never taken from here:** only its row says it.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::events::{Millis, Now, Number, Order, StopEnd};
use crate::shell::Shell;
use crate::turn::{Link, SECOND, Turn, is_never, read};

/// So long nothing is said about a stop without an answer. The list can still say meanwhile that the command has ended.
const SILENT_FOR: Millis = 20 * SECOND;

/// So long the answer may take. One that comes after the page has said that there was none still counts.
const PATIENCE: Millis = 30 * SECOND;

/// The place of the button "Stop" on the page of a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopButton {
    /// The button is there.
    Offered,
    /// "Stopping…": the stop is on its way to the computer, or from there to a build server.
    Stopping,
    /// The computer doesn't answer, so nothing can be stopped from here.
    Silent,
    /// This phone may only look at the commands of this computer.
    OnlyLooks,
    /// There is nothing to stop.
    Nothing,
}

/// What came of a stop, where the row of the command doesn't say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopSaid {
    /// "It had already ended." The row says how.
    AlreadyEnded,
    /// The computer couldn't confirm that it stopped.
    NotConfirmed,
    /// The computer didn't answer.
    NoAnswer,
    /// "This shell isn't listed any more." Also when nobody has pressed anything, and the command has left the list without
    /// an end.
    NotListed,
}

/// How far the last stop of a command is.
#[derive(Clone, Copy, Debug)]
enum Stands {
    Sent {
        number: Number,
        /// Then the page says that nobody has answered.
        until: Millis,
    },
    /// A build server has been told, and the list will say when the command has ended.
    Pending,
    Said(StopSaid),
}

/// What an answer has brought beside what it says about the stop.
#[derive(Debug, Default)]
pub(crate) struct Brought {
    /// The row of the command.
    pub shell: Option<Shell>,
    /// The phone may only look, in this session.
    pub only_looks: Option<Link>,
}

#[derive(Debug, Default)]
pub(crate) struct Stops {
    /// Every stop without an end, also one after which the button was pressed again.
    sent: BTreeMap<Number, (String, Link)>,
    stands: BTreeMap<String, Stands>,
}

impl Stops {
    pub fn press(&mut self, task: &str, turn: &mut Turn) {
        let Some(link) = turn.link else { return };
        let number = turn.number();
        turn.out.push(Order::Stop {
            number,
            computer: link.computer,
            session: link.session,
            operation: "shells.stop",
            params: json!({ "task_id": task }),
            patience: PATIENCE,
        });
        self.sent.insert(number, (task.to_owned(), link));
        let until = turn.now.steady + SILENT_FOR;
        self.stands
            .insert(task.to_owned(), Stands::Sent { number, until });
    }

    /// Takes in the end of a stop.
    pub fn ended(&mut self, number: Number, end: &StopEnd) -> Brought {
        let Some((task, link)) = self.sent.remove(&number) else {
            return Brought::default();
        };
        let mut brought = Brought::default();
        let stands = match end {
            StopEnd::Answer(body) => {
                let answer = read(body);
                brought.shell = (answer.get("row"))
                    .and_then(Shell::of)
                    .filter(|shell| shell.task == task);
                match answer.get("result").and_then(Value::as_str) {
                    // Its row says so. Until there's one that does, nobody has said it.
                    Some("stopped" | "stop_pending") => Some(Stands::Pending),
                    Some("already_finished") => Some(Stands::Said(StopSaid::AlreadyEnded)),
                    Some("not_found") => Some(Stands::Said(StopSaid::NotListed)),
                    // Not confirmed, or a word that is new.
                    Some(_) => Some(Stands::Said(StopSaid::NotConfirmed)),
                    None => None,
                }
            }
            StopEnd::Refused(code) if code == "shells_read_only" || is_never(code) => {
                brought.only_looks = Some(link);
                self.stands.remove(&task);
                return brought;
            }
            StopEnd::Refused(code) if code == "shell_not_found" => {
                Some(Stands::Said(StopSaid::NotListed))
            }
            StopEnd::Refused(_) => Some(Stands::Said(StopSaid::NotConfirmed)),
            StopEnd::DidNotRun => Some(Stands::Said(StopSaid::NoAnswer)),
            StopEnd::Unknown => None,
        };
        // After a doubt, the page waits for the list until its time is over. And when the button was pressed again meanwhile, that
        // stop is the one that counts.
        let is_newer_out = matches!(self.stands.get(&task), Some(Stands::Sent { number: newer, .. }) if *newer != number);
        if let Some(stands) = stands.filter(|_| !is_newer_out) {
            self.stands.insert(task, stands);
        }
        brought
    }

    pub fn tick(&mut self, now: Now) {
        for stands in self.stands.values_mut() {
            if matches!(stands, Stands::Sent { until, .. } if now.steady >= *until) {
                *stands = Stands::Said(StopSaid::NoAnswer);
            }
        }
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let until = |stands: &Stands| match stands {
            Stands::Sent { until, .. } => Some(*until),
            _ => None,
        };
        self.stands.values().filter_map(until).min()
    }

    /// What the page of a command says about stopping it.
    pub fn view(
        &self,
        shell: &Shell,
        is_gone: bool,
        only_looks: bool,
        is_silent: bool,
    ) -> (StopButton, Option<StopSaid>) {
        let stands = self.stands.get(&shell.task);
        // Of a command that is lost nobody knows whether it still runs. A doubt about its stop stays a doubt.
        let is_lost = shell.end.why.as_deref() == Some("lost");
        let is_surely_over = shell.has_ended && !is_lost;
        if is_gone {
            return (StopButton::Nothing, Some(StopSaid::NotListed));
        }
        let said = match stands {
            Some(Stands::Sent { .. }) if !is_surely_over => return (StopButton::Stopping, None),
            // Nobody can say any more what became of it, until the computer is back.
            Some(Stands::Pending) if !shell.has_ended && is_silent => Some(StopSaid::NoAnswer),
            Some(Stands::Pending) if !shell.has_ended => return (StopButton::Stopping, None),
            Some(Stands::Said(said @ (StopSaid::NotConfirmed | StopSaid::NoAnswer))) => {
                (!is_surely_over).then_some(*said)
            }
            Some(Stands::Said(StopSaid::NotListed)) if shell.has_ended => None,
            Some(Stands::Said(said)) => Some(*said),
            _ => None,
        };
        let is_in_doubt = matches!(said, Some(StopSaid::NotConfirmed | StopSaid::NoAnswer));
        let button = match said {
            Some(StopSaid::AlreadyEnded | StopSaid::NotListed) => StopButton::Nothing,
            _ if shell.has_ended && !is_in_doubt => StopButton::Nothing,
            _ if only_looks => StopButton::OnlyLooks,
            _ if is_silent => StopButton::Silent,
            _ => StopButton::Offered,
        };
        (button, said)
    }
}
