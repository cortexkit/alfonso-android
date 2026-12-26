//! How far the summary of a chat's history is, by Magic Context's section `summarizer`. There are only codes with numbers here.

use crate::events::Millis;
use crate::json::Members;

/// How far it is. The card, the line in the chat and the page behind it all show this.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// What it does now.
    pub step: SummaryStep,
    /// The messages that this summary takes in all. `None` when Magic Context summarizes by itself, or doesn't say it.
    pub total: Option<u64>,
    /// How many of them are done.
    pub done: Option<u64>,
    /// How many times a model has written a part of it. The one that runs now isn't counted.
    pub runs: Option<u64>,
    /// When it has begun, by the computer's clock.
    pub started: Option<Millis>,
    /// How many messages of the chat aren't summarized yet, whoever asks for it.
    pub waiting: Option<u64>,
}

/// What a summary does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SummaryStep {
    /// It's being written.
    Runs,
    /// The account has reached its limit.
    WaitsForAccount {
        /// When it goes on by itself, if that's known.
        until: Option<Millis>,
    },
    /// Somebody has to sign in to an account again.
    WaitsForPerson,
    /// No model is free. That has no time, even when Magic Context names one for its next try.
    WaitsForCapacity,
    /// It waits for something that this version doesn't know.
    Waits,
    /// A part of it has failed, and it's tried again by itself.
    FailedRun {
        /// When.
        again: Millis,
    },
    /// It's paused, and nothing has failed. It goes on with the chat's next message.
    Paused,
    /// It's done.
    Finished {
        /// When, by the computer's clock.
        ended: Option<Millis>,
    },
    /// It has ended before its end.
    Stopped {
        /// When, by the computer's clock.
        ended: Option<Millis>,
        /// Because the chat's history has changed meanwhile. Other reasons aren't for the person.
        history_changed: bool,
    },
}

impl Summary {
    /// Whether it still goes on.
    pub fn is_active(&self) -> bool {
        !matches!(
            self.step,
            SummaryStep::Finished { .. } | SummaryStep::Stopped { .. }
        )
    }
}

/// The section as it came.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Section {
    state: String,
    on: Option<String>,
    until: Option<Millis>,
    waiting: Option<u64>,
    pub wrapup: Option<Wrapup>,
}

/// A summary that somebody has asked for, while it runs and for a while after its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Wrapup {
    started: Option<Millis>,
    total: Option<u64>,
    done: Option<u64>,
    runs: Option<u64>,
    ended: Option<String>,
    ended_at: Option<Millis>,
    reason: Option<String>,
}

/// Reads the answer of `session_data.read`. The outer `None` is one that can't be read, and the inner one a section without a word.
pub(crate) fn read(body: &[u8]) -> Option<Option<Section>> {
    let answer = Members::of_body(body)?;
    if answer
        .text("section")
        .is_some_and(|section| section != "summarizer")
    {
        return None;
    }
    let row = answer.members("row");
    if row.is_none() && !answer.is_there("section") {
        return None;
    }
    let section = row.and_then(|row| row.members("summarizer"));
    Some(section.and_then(|section| {
        Some(Section {
            state: section.text("state")?,
            on: section.text("on"),
            until: section.get("until_ms"),
            waiting: section.get("unsummarized_messages"),
            wrapup: section.members("wrapup").map(|wrapup| Wrapup {
                started: wrapup.get("started_ms"),
                total: wrapup.get("total_messages"),
                done: wrapup.get("done_messages"),
                runs: wrapup.get("runs_done"),
                ended: wrapup.text("ended"),
                ended_at: wrapup.get("ended_ms"),
                reason: wrapup.text("reason"),
            }),
        })
    }))
}

impl Wrapup {
    pub fn has_ended(&self) -> bool {
        self.ended.is_some()
    }
}

impl Section {
    /// What there is to say. `None` when nothing is summarized and nothing was, or when the state is one of a later version.
    pub fn summary(&self) -> Option<Summary> {
        let ended = self.wrapup.as_ref().filter(|wrapup| wrapup.has_ended());
        let going = self.wrapup.as_ref().filter(|wrapup| !wrapup.has_ended());
        let (step, wrapup) = match self.state.as_str() {
            "running" => (SummaryStep::Runs, going),
            "waiting" => {
                let step = match self.on.as_deref() {
                    Some("account") => SummaryStep::WaitsForAccount { until: self.until },
                    Some("person") => SummaryStep::WaitsForPerson,
                    Some("capacity") => SummaryStep::WaitsForCapacity,
                    _ => SummaryStep::Waits,
                };
                (step, going)
            }
            "paused" => match self.until {
                Some(again) => (SummaryStep::FailedRun { again }, going),
                None => (SummaryStep::Paused, going),
            },
            "idle" => {
                let wrapup = ended?;
                let ended = wrapup.ended_at;
                let step = match wrapup.ended.as_deref() {
                    Some("finished") => SummaryStep::Finished { ended },
                    // An end that this version doesn't know is no success.
                    end => SummaryStep::Stopped {
                        ended,
                        history_changed: end == Some("stopped")
                            && wrapup.reason.as_deref() == Some("history_changed"),
                    },
                };
                (step, Some(wrapup))
            }
            _ => return None,
        };
        Some(Summary {
            step,
            total: wrapup.and_then(|wrapup| wrapup.total),
            done: wrapup.and_then(|wrapup| wrapup.done),
            runs: wrapup.and_then(|wrapup| wrapup.runs),
            started: wrapup.and_then(|wrapup| wrapup.started),
            waiting: self.waiting,
        })
    }

    /// Magic Context is already summarizing by itself, so one that the person asks for now joins that work.
    pub fn would_be_joined(&self) -> bool {
        let is_asked_for = self
            .wrapup
            .as_ref()
            .is_some_and(|wrapup| !wrapup.has_ended());
        !is_asked_for && self.summary().is_some_and(|summary| summary.is_active())
    }
}
