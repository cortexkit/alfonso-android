//! How the client library measures the time that a call may take: the clocks of all calls in a session stand still while a
//! long answer is arriving in it.
//!
//! The worlds of `phone-link` and `phone-core` both use this file, so that there is one idea of what the library does.

use std::collections::VecDeque;

type Millis = i64;

/// After this time without a new piece of a long answer, the clocks run on.
const STALLED: Millis = 5_000;

/// The long answers of one session. It carries one after the other.
pub struct Arrivals<Answer> {
    /// Each with the time that it takes. The first one is arriving.
    queue: VecDeque<(Answer, Millis)>,
    /// When the first one has begun.
    begun: Millis,
    /// For how long the clocks have stood still, without the last time.
    stood: Millis,
    /// Since when they stand still, and until when if no piece comes any more.
    still: Option<(Millis, Option<Millis>)>,
}

impl<Answer> Arrivals<Answer> {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::new(),
            begun: 0,
            stood: 0,
            still: None,
        }
    }

    pub fn push(&mut self, answer: Answer, takes: Millis, now: Millis) {
        if self.queue.is_empty() {
            self.begun = now;
            self.still = Some((now, None));
        }
        self.queue.push_back((answer, takes));
    }

    /// When the first one is there as a whole.
    pub fn next_at(&self) -> Option<Millis> {
        let (_, takes) = self.queue.front()?;
        Some(self.begun + takes)
    }

    /// When all of them are there.
    pub fn over_at(&self) -> Option<Millis> {
        let takes = self.queue.iter().map(|(_, takes)| takes);
        (!self.queue.is_empty()).then(|| self.begun + takes.sum::<Millis>())
    }

    /// The first one, if it's there now.
    pub fn take(&mut self, now: Millis) -> Option<Answer> {
        self.next_at().filter(|at| *at <= now)?;
        let (answer, _) = self.queue.pop_front()?;
        self.begun = now;
        self.stop_if_empty(now);
        Some(answer)
    }

    /// The phone has given this one up, and the computer stops to send it.
    pub fn cancel(&mut self, is_it: impl Fn(&Answer) -> bool, now: Millis) {
        if self.queue.front().is_some_and(|(first, _)| is_it(first)) {
            self.begun = now;
        }
        let before = self.queue.len();
        self.queue.retain(|(answer, _)| !is_it(answer));
        if self.queue.len() < before {
            self.stop_if_empty(now);
        }
    }

    /// The connection is dead, and no piece comes any more.
    pub fn stall(&mut self, now: Millis) {
        self.queue.clear();
        if let Some((_, until @ None)) = &mut self.still {
            *until = Some(now + STALLED);
        }
    }

    fn stop_if_empty(&mut self, now: Millis) {
        if self.queue.is_empty() {
            self.stood = self.stood(now);
            self.still = None;
        }
    }

    /// For how long the clocks have stood still until now, in the whole session.
    pub fn stood(&self, now: Millis) -> Millis {
        let last = self.still.map_or(0, |(since, until)| {
            until.map_or(now, |until| until.min(now)) - since
        });
        self.stood + last
    }
}

/// The clock of one call, or of several that were begun together.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    pub asked: Millis,
    patience: Millis,
    /// For how long the clocks of the session had stood still before.
    stood: Millis,
}

impl Clock {
    pub fn new<Answer>(arrivals: &Arrivals<Answer>, patience: Millis, now: Millis) -> Self {
        Self {
            asked: now,
            patience,
            stood: arrivals.stood(now),
        }
    }

    /// The time that is left. It's used up when that is zero.
    pub fn left<Answer>(&self, arrivals: &Arrivals<Answer>, now: Millis) -> Millis {
        let still = arrivals.stood(now) - self.stood;
        (self.patience - (now - self.asked - still)).max(0)
    }
}
