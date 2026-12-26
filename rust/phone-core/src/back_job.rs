//! The loop's part of a job of Android's: when one can begin, how long it lasts, and who hears of its end.
//!
//! What leaves in it, and what doesn't, stands in `doing::job`.
//!
//! **The reply comes behind the page.** Android gives the next job its time by what [`AppFacts::waits`](crate::AppFacts::waits) says, and a
//! reply would overtake that on its way to Kotlin. So the command has its reply when the app has fetched what still waits.

use phone_views::Millis;

use crate::app::Stage;
use crate::clock::Time;
use crate::doing::Doing;
use crate::kotlin::{CommandId, End, View};
use crate::work::Work;

/// A job works no longer than this, however much still waits.
const WORK: Millis = 240_000;

#[derive(Default)]
pub(crate) struct Jobs {
    /// The commands that wait for the end of the job.
    asked: Vec<CommandId>,
    /// The job ends then at the latest. `None` when there's none.
    until: Option<Millis>,
    /// Android takes its time back.
    is_cut_off: bool,
    /// The commands whose job is over, until the app has what still waits.
    over: Vec<CommandId>,
}

impl Jobs {
    pub fn wake_at(&self) -> Option<Millis> {
        self.until
    }
}

/// Whether a job can do anything.
enum CanWork {
    Yes,
    /// The store, its keys or the driver aren't there yet.
    NotYet,
    /// Nothing waits, or nothing may leave.
    No,
}

impl Work {
    /// Android gives the app time for what waits.
    pub(crate) fn begins_a_job(&mut self, id: CommandId, again: bool, now: Time) {
        if again {
            // Its job was over with the core that had it.
            return self.reply(id, End::NotSent);
        }
        // One that comes while another one runs does the same work and has the same end.
        self.back_jobs.asked.push(id);
        let until = now.steady.saturating_add(WORK);
        self.back_jobs.until.get_or_insert(until);
    }

    pub(crate) fn job_is_cut_off(&mut self) {
        self.back_jobs.is_cut_off = self.back_jobs.until.is_some();
    }

    fn can_work(&mut self) -> CanWork {
        if self.counts_as_front() || self.is_a_demo() || self.is_leaving() {
            return CanWork::No;
        }
        if let Stage::CantOpen { .. } = self.page.change().stage {
            return CanWork::No;
        }
        if self.meeting.is_none() {
            return CanWork::NotYet;
        }
        if !self.membership.signed_in {
            return CanWork::No;
        }
        if !self.has_driver() || !self.entrance.is_there() {
            return CanWork::NotYet;
        }
        match self.entrance.has_joined() {
            true => CanWork::Yes,
            false => CanWork::No,
        }
    }

    /// Goes on with the job, and ends it when it's over. It comes behind everything else of a turn, because all of that can bring
    /// something that waits.
    pub(crate) fn look_at_the_job(&mut self, now: Time) {
        let Some(until) = self.back_jobs.until else {
            return;
        };
        let is_over = self.back_jobs.is_cut_off || until <= now.steady;
        let is_over = is_over
            || match self.can_work() {
                CanWork::No => true,
                CanWork::NotYet => false,
                CanWork::Yes => {
                    self.doing(|doing| doing.sends_what_waits(now.now()));
                    self.carry(now);
                    (self.doing.as_ref()).is_some_and(Doing::has_sent_what_waits)
                }
            };
        if is_over {
            self.back_jobs.until = None;
            self.back_jobs.is_cut_off = false;
            let asked = std::mem::take(&mut self.back_jobs.asked);
            self.back_jobs.over.extend(asked);
            self.doing(|doing| doing.sends_no_longer(now.now()));
            self.carry(now);
        }
    }

    /// Says that a job is over, as soon as the app has the page that says what still waits.
    pub(crate) fn tells_of_jobs(&mut self) {
        if !self.back_jobs.over.is_empty()
            && !self.page.has_news()
            && self.shared.has_room(&View::App)
        {
            for id in std::mem::take(&mut self.back_jobs.over) {
                self.reply(id, End::Done);
            }
        }
    }
}
