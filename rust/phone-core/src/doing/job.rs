//! A job of Android's that lets out what waits, while the person looks at something else or has closed the app long ago.
//!
//! **Only what they have said and not seen arrive leaves in it:** messages, posts, sets of notes, and the ends of calls. A tap, a yes and
//! a signature are over for them, and the small things that are owed can wait. So those parts of the app don't hear of a session that
//! is there only for the job:
//!
//! | A session | Messages, notes, ends of calls | Everybody else |
//! |---|---|---|
//! | in front, and in the half minute behind it | hear of it | hear of it |
//! | in the job, with a computer that has to say first where the Fonsos are | hear of it when it has, or can't | hear nothing |
//! | in the job, with another one | hear of it | hear nothing |
//! | that goes on when the app comes to the front | have heard of it | hear of it now |
//!
//! # Where a message goes
//!
//! An address from the storage can be that of a chat that the Fonso has left. After a start of the app nobody knows a better one, and in
//! the back no list is kept up to date. So the computers that a message needs say it, by the two lists that
//! [`Event::Back`](phone_link::Event::Back) allows:
//!
//! - first the one that has the Fonso by the stored lists, or all of them when none is known;
//! - then the one that has it by the answer, and so on, [three times](HOPS) at most;
//! - **each once in a job,** also when it hasn't answered. So two computers that name each other end it, too.
//!
//! What has no address after that waits for the next job.

use std::collections::{BTreeMap, BTreeSet};

use phone_views::{ComputerKey, FonsoId, Millis, Now, Reach};

use super::{Doing, Number};

/// A computer without a session for so long can't be reached now.
const NOT_REACHED: Millis = 40_000;

/// So often a message follows its Fonso to another computer in one job.
const HOPS: u32 = 3;

#[derive(Default)]
pub(super) struct BackJob {
    /// The computers to which something can go now, or that have to say first where a Fonso is.
    pub computers: Vec<Number>,
    /// Those of them that have to say it.
    pub find: Vec<Number>,
    /// Those that have said it in this job, or couldn't.
    asked: BTreeSet<Number>,
    /// Those that have a session and haven't said it yet, so nobody uses it.
    held: BTreeSet<Number>,
    /// The computer on which each Fonso was at the last look, and how often that has changed.
    on: BTreeMap<FonsoId, (ComputerKey, u32)>,
    /// Since when each of the computers has had no session.
    away: BTreeMap<Number, Millis>,
    /// When the next one counts as not reached.
    pub wake_at: Option<Millis>,
    /// One of them has said it just now, or couldn't.
    has_news: bool,
    /// Nothing more can be done now.
    is_over: bool,
}

impl BackJob {
    /// This computer is still being asked where the Fonsos are.
    fn is_asking(&self, number: Number) -> bool {
        self.find.contains(&number) && !self.asked.contains(&number)
    }
}

/// Who has heard of which session.
#[derive(Default)]
pub(super) struct Sessions {
    /// All that there are.
    pub there: Vec<Number>,
    /// Those that everybody has heard of. What waits has heard of those in [`Doing::here`].
    pub known: Vec<Number>,
}

impl Doing {
    /// Android gives the app time for what waits. It's to be said again after each turn of the loop, until
    /// [`has_sent_what_waits`](Self::has_sent_what_waits).
    pub fn sends_what_waits(&mut self, now: Now) {
        if self.leaving.job.is_none() {
            self.leaving.job = Some(BackJob::default());
            // The connections may be new since they were told which computers stay.
            self.leaving.told = None;
        }
        self.look_what_is_left(now);
    }

    /// Nothing waits any more that could go now, or nobody who has to get something can be reached.
    pub fn has_sent_what_waits(&self) -> bool {
        self.leaving.job.as_ref().is_some_and(|job| job.is_over)
    }

    /// The job ends, whether or not it's done with everything. The connections close, and the app hears what still waits.
    pub fn sends_no_longer(&mut self, now: Now) {
        self.leaving.job = None;
        self.look_what_is_left(now);
    }

    /// Looks what the job has still to do.
    pub(super) fn looks_at_the_job(&mut self, now: Now) {
        if let Some(job) = &mut self.leaving.job
            && std::mem::take(&mut job.has_news)
        {
            // An address that has come with the first of the two lists was held back until now.
            self.fonsos_were_seen(now);
        }
        let Some(mut job) = self.leaving.job.take() else {
            return;
        };
        let is_behind_the_half_minute =
            (self.leaving.goes_on_until).is_none_or(|until| until <= now.steady);
        self.leaving.only_what_waits |= is_behind_the_half_minute;

        let find = self.who_says_where(&mut job);
        let mut computers = self.could_go_to();
        computers.extend(&find);
        computers.sort_unstable();
        computers.dedup();
        job.held.retain(|number| find.contains(number));
        job.away.retain(|number, _| computers.contains(number));
        for number in &computers {
            if self.leaving.sessions.there.contains(number) {
                job.away.remove(number);
            } else {
                job.away.entry(*number).or_insert(now.steady);
            }
        }
        let until = |since: &Millis| since.saturating_add(NOT_REACHED);
        job.wake_at = (job.away.values().map(until))
            .chain(self.leaving.goes_on_until)
            .filter(|at| *at > now.steady)
            .min();
        job.is_over = computers.iter().all(|number| {
            let since = job.away.get(number);
            since.is_some_and(|since| until(since) <= now.steady || self.refuses(*number))
        });
        (job.computers, job.find) = (computers, find);
        self.leaving.job = Some(job);
        self.hears_of_the_sessions(now);
    }

    /// A computer that has refused this phone gets no link.
    fn refuses(&self, number: Number) -> bool {
        let key = self.key_of(number);
        let its = (self.seen.computers.iter()).find(|its| Some(&its.key) == key.as_ref());
        its.is_some_and(|its| matches!(its.reach, Reach::Refused { .. } | Reach::NotPaired { .. }))
    }

    /// The computers to which something of the kinds above can go now.
    fn could_go_to(&self) -> Vec<Number> {
        let posts = self.posts.left_to_send().unwrap_or_default().computers;
        let posts = posts.into_iter().filter(|(_, after)| *after <= 0);
        let posts = posts.filter_map(|(computer, _)| self.number_of(&computer.as_str().into()));
        let notes = self.notes.computers_to_send();
        let notes = notes.filter_map(|computer| self.number_of(computer));
        let owed = self.leaving.owed.iter().copied();
        posts.chain(notes).chain(owed).collect()
    }

    /// The Fonsos for whom something waits without an address, each with its computer by the last word of the lists.
    pub(super) fn nobody_knows_where(&self) -> Vec<(FonsoId, Option<ComputerKey>)> {
        let fonsos = self.posts.left_to_send().unwrap_or_default().fonsos;
        let fonsos = fonsos.into_iter().map(|its| FonsoId::from(its.as_str()));
        let with_its_computer = fonsos.map(|fonso| {
            let on = self.last_computer_of(&fonso).cloned();
            let on = on.filter(|on| self.number_of(on).is_some());
            (fonso, on)
        });
        with_its_computer.collect()
    }

    /// The computers that have to say where a Fonso is, and haven't in this job.
    fn who_says_where(&self, job: &mut BackJob) -> Vec<Number> {
        let mut find = BTreeSet::new();
        for (fonso, on) in self.nobody_knows_where() {
            let Some(on) = on else {
                find.extend(self.computers.iter().map(|(number, _)| *number));
                continue;
            };
            let (last, hops) = job.on.entry(fonso).or_insert((on.clone(), 0));
            if *last != on {
                *last = on.clone();
                *hops += 1;
            }
            if *hops <= HOPS {
                find.extend(self.number_of(&on));
            }
        }
        find.retain(|number| !job.asked.contains(number));
        find.into_iter().collect()
    }

    /// Whether the address of a chat there doesn't count: it can be only half of what the computer says, because only both lists together
    /// say where a Fonso is.
    pub(super) fn has_yet_to_say_it(&self, computer: &ComputerKey) -> bool {
        self.number_of(computer).is_some_and(|number| {
            let job = self.leaving.job.as_ref();
            job.is_some_and(|job| job.is_asking(number)) || self.leaving.not_said.contains(&number)
        })
    }

    // The sessions

    /// The lists of this computer have come that say where the Fonsos are, or they don't come in this session.
    pub(super) fn were_found(&mut self, number: Number, is_known: bool) {
        self.leaving.not_said.retain(|its| *its != number);
        if !is_known {
            self.leaving.not_said.push(number);
        }
        if let Some(job) = &mut self.leaving.job {
            job.asked.insert(number);
            // Whoever waits for this hears of the session behind the lists, in the same turn of the loop.
            job.held.remove(&number);
            job.has_news = true;
        }
    }

    pub(super) fn session_is_there(&mut self, number: Number, now: Now) {
        // It can be a new one in the place of another, and then everybody hears only of this one.
        self.has_no_session(number);
        self.leaving.sessions.there.push(number);
        if let Some(job) = &mut self.leaving.job
            && self.leaving.only_what_waits
            && job.find.contains(&number)
        {
            job.held.insert(number);
        }
        self.hears_of_the_sessions(now);
    }

    pub(super) fn session_is_gone(&mut self, number: Number, now: Now) {
        self.leaving.sessions.there.retain(|its| *its != number);
        if let Some(job) = &mut self.leaving.job {
            job.held.remove(&number);
        }
        self.hears_of_the_sessions(now);
    }

    /// The computer isn't paired any more, and everybody hears that in another way.
    pub(super) fn has_no_session(&mut self, number: Number) {
        let sessions = &mut self.leaving.sessions;
        sessions.there.retain(|its| *its != number);
        sessions.known.retain(|its| *its != number);
        self.here.retain(|its| *its != number);
    }

    /// The computers with a session that everybody may use.
    pub fn sessions_for_all(&self) -> &[Number] {
        &self.leaving.sessions.known
    }

    /// The computers whose sessions nobody may use, because they haven't said yet where the Fonsos are.
    pub fn held_back(&self) -> Vec<Number> {
        let job = self.leaving.job.as_ref();
        job.map_or(Vec::new(), |job| job.held.iter().copied().collect())
    }

    /// Whether only what waits may use a session with this computer.
    pub(super) fn is_only_for_what_waits(&self, number: Number) -> bool {
        self.leaving.only_what_waits && !self.leaving.kept.contains(&number)
    }

    /// The same for all that there are.
    pub fn only_for_what_waits(&self) -> Vec<Number> {
        let there = self.leaving.sessions.there.iter().copied();
        there
            .filter(|number| self.is_only_for_what_waits(*number))
            .collect()
    }

    /// Tells everybody of the sessions that they may use, and takes back the others.
    pub(super) fn hears_of_the_sessions(&mut self, now: Now) {
        let held = self.held_back();
        let there = self.leaving.sessions.there.clone();
        let here: Vec<Number> = (there.into_iter())
            .filter(|number| !held.contains(number))
            .collect();
        let known: Vec<Number> = (here.iter().copied())
            .filter(|number| !self.is_only_for_what_waits(*number))
            .collect();

        let is_over = |number: &Number| !here.contains(number);
        for number in self
            .here
            .extract_if(.., |its| is_over(its))
            .collect::<Vec<_>>()
        {
            let was_known = self.leaving.sessions.known.contains(&number);
            self.leaving.sessions.known.retain(|its| *its != number);
            self.session_down(number, was_known, now);
        }
        let is_over = |number: &Number| !known.contains(number);
        let old = &mut self.leaving.sessions.known;
        for number in old.extract_if(.., |its| is_over(its)).collect::<Vec<_>>() {
            self.others_hear_of_the_end(number, now);
        }
        for number in here {
            let is_known = known.contains(&number);
            if !self.here.contains(&number) {
                self.here.push(number);
                if is_known {
                    self.leaving.sessions.known.push(number);
                }
                self.session_up(number, is_known, now);
            } else if is_known && !self.leaving.sessions.known.contains(&number) {
                self.leaving.sessions.known.push(number);
                self.others_hear_of_it(number, now);
            }
        }
    }
}
