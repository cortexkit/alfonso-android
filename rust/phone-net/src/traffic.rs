//! Measurements for a probe. No question parameters or answer bodies go to its observer.

use std::sync::Arc;

use cortexkit_fed_client::{OriginCallError, Terminal};
use fed_core::frame::CallFrameKind;
use phone_core::{Call, ReadingId, WatchId};
use serde::Deserialize;
use tokio::time::Instant;

use crate::record::ComputerNumber;

/// A number of this run only, to distinguish concurrent calls of the same operation. It identifies an order, not a chat or a Fonso.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrafficTicket {
    /// A question's position in a batch read.
    Read(ReadingId, usize),
    /// A question the driver may dial a computer to ask.
    Look(u64),
    /// A question of the chat.
    Chat(u64),
    /// A question of a feature.
    Feature(u64),
    /// A watch of the connection keeper.
    Watch(WatchId),
    /// A watch of the chat.
    ChatWatch(u64),
    /// A watch of a feature.
    FeatureWatch(u64),
}

/// How the measurement ended, without retaining any words of the answer.
#[derive(Debug, PartialEq, Eq)]
pub enum TrafficEnd {
    /// The question was answered or the watch opened.
    Answer,
    /// The computer declined the question; only the code is kept.
    Refused(String),
    /// No answer came back.
    None,
}

/// One completed question or one successful watch opening. The watch's later notices are not answers.
#[derive(Debug, PartialEq, Eq)]
pub struct Traffic {
    /// The local order that caused this traffic.
    pub ticket: TrafficTicket,
    /// The computer's number in this run of the driver.
    pub computer: ComputerNumber,
    /// The service that was addressed.
    pub service: &'static str,
    /// The operation that was sent.
    pub operation: &'static str,
    /// Whether this was a watch opening rather than a question.
    pub is_watch: bool,
    /// Size of the outgoing body, before transport framing.
    pub bytes_out: usize,
    /// Size of the answer body before parsing, or zero when there is no body.
    pub bytes_back: usize,
    /// Whole milliseconds spent waiting for the answer or opening.
    pub took_ms: u64,
    /// How the question or watch opening ended.
    pub end: TrafficEnd,
}

/// Called without a driver lock. An observer must return at once and leave reporting or formatting to its caller's thread.
pub type TrafficObserver = Arc<dyn Fn(Traffic) + Send + Sync>;

pub(crate) struct Question<'a> {
    observe: &'a TrafficObserver,
    begun: Instant,
    sample: Option<Traffic>,
}

impl<'a> Question<'a> {
    pub fn begins(
        observe: &'a TrafficObserver,
        (computer, ticket): (ComputerNumber, TrafficTicket),
        call: &Call,
        bytes_out: usize,
    ) -> Self {
        Self {
            observe,
            begun: Instant::now(),
            sample: Some(Traffic {
                ticket,
                computer,
                service: call.service,
                operation: call.operation,
                is_watch: false,
                bytes_out,
                bytes_back: 0,
                took_ms: 0,
                end: TrafficEnd::None,
            }),
        }
    }

    pub fn answered(&mut self, result: &Result<Terminal, OriginCallError>) {
        if let Some(mut sample) = self.sample.take() {
            sample.took_ms = crate::computer::since(self.begun);
            (sample.bytes_back, sample.end) = answer(result);
            (self.observe)(sample);
        }
    }
}

impl Drop for Question<'_> {
    fn drop(&mut self) {
        // A forgotten question or a lost session can drop the pending transport future without an answer.
        if let Some(mut sample) = self.sample.take() {
            sample.took_ms = crate::computer::since(self.begun);
            (self.observe)(sample);
        }
    }
}

fn answer(result: &Result<Terminal, OriginCallError>) -> (usize, TrafficEnd) {
    #[derive(Deserialize)]
    struct Refused {
        code: String,
    }
    match result {
        Ok(terminal) if terminal.kind == CallFrameKind::Error => {
            let end = serde_json::from_slice::<Refused>(&terminal.body)
                .map_or(TrafficEnd::None, |refused| {
                    TrafficEnd::Refused(refused.code)
                });
            (terminal.body.len(), end)
        }
        Ok(terminal) => (terminal.body.len(), TrafficEnd::Answer),
        Err(OriginCallError::MutationRequired | OriginCallError::SurfaceUnsupported) => {
            (0, TrafficEnd::Refused("unknown_method".to_owned()))
        }
        Err(_) => (0, TrafficEnd::None),
    }
}
