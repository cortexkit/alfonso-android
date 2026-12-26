//! Leaving the front with something under way.
//!
//! 1. The open page saves what is half written.
//! 2. The computers for which a post or a set of notes waits, or a tap, a yes for a vault or a signed permission is under way, stay connected, for
//!    half a minute at most.
//! 3. The computer of a call stays connected as long as the call lasts, and then once more for half a minute, because it has to hear of the
//!    end.
//! 4. What the outbox and the notes still have is told to the app, which makes a job of Android's for it. The end of a call that nobody could
//!    tell is part of that: an open call costs money. **It's told at once,** with the end of the half minute as its time, because Android can
//!    end or freeze the app in any moment of the half minute, and then nobody would ever make a job.
//! 5. What the job does stands in [`job`](super::job). It can come at any time, also in the half minute, and also in a core that Android has
//!    started only for it.

use phone_views::{ComputerKey, Millis, Now};

use super::job::{BackJob, Sessions};
use super::{Do, Doing, Number};
use crate::pages::Waits;

/// The computers are kept no longer than this.
const KEPT: Millis = 30_000;

/// Two moments that aren't further apart than this are the same one, worked out twice.
const SAME: Millis = 1_000;

#[derive(Default)]
pub(super) struct Leaving {
    /// The app is in the back, or was started there.
    pub is_back: bool,
    /// Everything goes on until then as if the app were in front. `None` if it was started in the back.
    pub goes_on_until: Option<Millis>,
    /// The app is in the back, and this is when nothing is kept any more.
    until: Option<Millis>,
    /// What is kept now.
    pub kept: Vec<Number>,
    /// The core keeps no computer connected any more for what waits, so only a job can send it now. After that only a call keeps one.
    has_told: bool,
    /// The computer of the call that is being made or runs, also while the app is in front.
    call: Option<Number>,
    /// The computers that have to hear of the end of a call.
    pub owed: Vec<Number>,
    /// Which computers stay connected and which have to say where the Fonsos are, as the connections were told last.
    pub told: Option<(Vec<Number>, Vec<Number>)>,
    pub job: Option<BackJob>,
    /// A job has gone on behind the half minute. From then on until the app is in front, what isn't [`kept`](Self::kept) is connected only
    /// for what waits.
    pub only_what_waits: bool,
    pub sessions: Sessions,
    /// The computers that were asked in a job where the Fonsos are and haven't said it, or only in part. No address there counts until
    /// they have, or until the app is in front, where the lists come anyway.
    pub not_said: Vec<Number>,
}

impl Leaving {
    pub fn start(is_back: bool) -> Self {
        Self {
            is_back,
            // Nothing is connected, and nobody has to be told that.
            told: Some((Vec::new(), Vec::new())),
            ..Self::default()
        }
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let until = self.until.filter(|_| !self.has_told);
        let job = self.job.as_ref().and_then(|job| job.wake_at);
        until.into_iter().chain(job).min()
    }
}

impl Doing {
    /// The app has left the front. Gives the computers that have to stay connected.
    pub fn back(&mut self, now: Now) -> Vec<Number> {
        self.questions_back(now);
        self.text_hears_of_the_front(false, now);
        self.tell_changes(phone_changes::Event::InFront(false), None, now);
        self.notes_back(now);
        let until = now.steady.saturating_add(KEPT);
        self.leaving.is_back = true;
        self.leaving.goes_on_until = Some(until);
        self.leaving.kept = self.still_needed(KEPT);
        self.leaving.told = Some((self.leaving.kept.clone(), Vec::new()));
        self.leaving.has_told = false;
        self.leaving.until = Some(until);
        self.look_what_is_left(now);
        self.leaving.kept.clone()
    }

    /// The app is in front again.
    pub fn front(&mut self, now: Now) {
        let leaving = std::mem::take(&mut self.leaving);
        (self.leaving.call, self.leaving.owed) = (leaving.call, leaving.owed);
        self.leaving.sessions = leaving.sessions;
        if self.app.waits.take().is_some() {
            self.app.has_news = true;
        }
        self.text_hears_of_the_front(true, now);
        self.tell_changes(phone_changes::Event::InFront(true), None, now);
        // Those that were there only for what waits are there for everybody now.
        self.hears_of_the_sessions(now);
        self.fonsos_were_seen(now);
        self.tell_outbox(chat_outbox::Event::Opened, now);
        self.looks_at_the_card_again(now);
        self.questions_front(now);
        self.notes_front(now);
    }

    /// Which computers a call needs: the one that it goes over, and those that have to hear of an end.
    pub fn calls_need(&mut self, call: Option<Number>, owed: Vec<Number>, now: Now) {
        let leaving = &mut self.leaving;
        let has_ended = leaving.call.is_some() && call.is_none();
        let owes_others = leaving.owed != owed;
        (leaving.call, leaving.owed) = (call, owed);
        if has_ended && leaving.until.is_some() {
            leaving.until = Some(now.steady.saturating_add(KEPT));
            leaving.has_told = false;
        }
        if has_ended || owes_others {
            self.look_what_is_left(now);
        }
    }

    /// Looks whether what was kept is still needed, and what a job has to do.
    pub fn look_what_is_left(&mut self, now: Now) {
        if !self.leaving.is_back {
            return;
        }
        self.looks_at_the_half_minute(now);
        self.looks_at_the_job(now);
        self.tells_who_stays();
        // In a job the app knows it from before, and hears at the end what is left.
        if self.leaving.job.is_none() {
            self.tells_what_waits(now);
        }
    }

    fn looks_at_the_half_minute(&mut self, now: Now) {
        let Some(until) = self.leaving.until else {
            return;
        };
        let left = until.saturating_sub(now.steady);
        let needed = if left > 0 {
            self.still_needed(left)
        } else {
            self.leaving.call.into_iter().collect()
        };
        // Only fewer. A computer that was closed isn't opened again for something that comes later.
        self.leaving.kept.retain(|number| needed.contains(number));
        let is_of_the_call = |number: &Number| self.leaving.call == Some(*number);
        self.leaving.has_told |= self.leaving.kept.iter().all(is_of_the_call);
        if self.leaving.kept.is_empty() {
            self.leaving.until = None;
        }
    }

    /// Tells the connections which computers stay, if they are others than before.
    fn tells_who_stays(&mut self) {
        let mut keep = self.leaving.kept.clone();
        let mut find = Vec::new();
        if let Some(job) = &self.leaving.job {
            keep.extend(&job.computers);
            find.clone_from(&job.find);
        }
        keep.sort_unstable();
        keep.dedup();
        let stays = (keep, find);
        if self.leaving.told.as_ref() != Some(&stays) {
            self.leaving.told = Some(stays.clone());
            self.act(Do::Keep(stays.0, stays.1));
        }
    }

    /// The computers for which something can go within this time.
    fn still_needed(&self, within: Millis) -> Vec<Number> {
        let posts = self.posts.left_to_send().unwrap_or_default();
        let soon = (posts.computers.into_iter()).filter(|(_, after)| *after < within);
        let posts = soon.filter_map(|(computer, _)| self.number_of(&computer.as_str().into()));
        let notes = self.notes.computers_to_send();
        let notes = notes.filter_map(|computer| self.number_of(computer));
        let yeses = self.vaults.under_way();
        let signed = self.publishing.under_way();
        let taps = self.taps.under_way();
        let mut needed: Vec<Number> = posts
            .chain(taps)
            .chain(notes)
            .chain(yeses)
            .chain(signed)
            .chain(self.leaving.call)
            .chain(self.leaving.owed.iter().copied())
            .collect();
        needed.sort_unstable();
        needed.dedup();
        needed
    }

    fn tells_what_waits(&mut self, now: Now) {
        // As long as the core does it itself, a job would be of no use.
        let itself = self.leaving.until.filter(|_| !self.leaving.has_told);
        let itself = itself.map_or(0, |until| until.saturating_sub(now.steady).max(0));
        let earliest = now.real.saturating_add(itself);
        let posts = self.posts.left_to_send().unwrap_or_default();
        let mut computers: Vec<(ComputerKey, Millis)> = (posts.computers.into_iter())
            .map(|(computer, after)| {
                let at = now.real.saturating_add(after).max(earliest);
                (computer.as_str().into(), at)
            })
            .collect();
        // Notes and the ends of calls wait for nothing but their computer.
        let owed = self.leaving.owed.iter();
        let mut now_at: Vec<ComputerKey> = owed.filter_map(|its| self.key_of(*its)).collect();
        now_at.extend(self.notes.computers_to_send().cloned());
        // And a message without an address for a computer that says where its Fonso is.
        for (_, on) in self.nobody_knows_where() {
            match on {
                Some(on) => now_at.push(on),
                None => now_at.extend(self.computers.iter().map(|(_, key)| key.clone())),
            }
        }
        for computer in now_at {
            match computers.iter_mut().find(|(its, _)| *its == computer) {
                Some((_, at)) => *at = earliest.min(*at),
                None => computers.push((computer, earliest)),
            }
        }
        // Nothing ever goes to one that isn't paired, so no job is of any use for it.
        computers.retain(|(computer, _)| self.number_of(computer).is_some());
        let waits = (!computers.is_empty()).then_some(Waits { computers });
        if !is_the_same(self.app.waits.as_ref(), waits.as_ref(), now) {
            self.app.waits = waits;
            self.app.has_news = true;
        }
    }

    /// Whether what waits may use a session with this computer now.
    pub(super) fn has_session(&self, key: &ComputerKey) -> bool {
        (self.number_of(key)).is_some_and(|number| self.here.contains(&number))
    }

    /// Whether everybody may.
    pub(super) fn has_session_for_all(&self, key: &ComputerKey) -> bool {
        (self.number_of(key)).is_some_and(|number| self.leaving.sessions.known.contains(&number))
    }
}

/// Whether both say the same to somebody who asks now: which computers, and from when on each. What has come is worked out anew at each
/// look, and that alone is no news.
fn is_the_same(one: Option<&Waits>, other: Option<&Waits>, now: Now) -> bool {
    let (Some(one), Some(other)) = (one, other) else {
        return one == other;
    };
    let is_same_time = |one: Millis, other: Millis| {
        (one <= now.real && other <= now.real) || one.saturating_sub(other).abs() <= SAME
    };
    let mut both = one.computers.iter().zip(&other.computers);
    one.computers.len() == other.computers.len()
        && both.all(|(one, other)| one.0 == other.0 && is_same_time(one.1, other.1))
}
