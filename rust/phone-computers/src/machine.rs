//! Who is asked when, and which answer counts.

use std::collections::BTreeMap;

use all_computers::{
    CountsThere, FromHere, Notes, Reach, Seen, Snapshot, Update, Which, ask_notes, updates, words,
};
use approval_standing::Standing;
use phone_views::ComputerKey;
use phone_views::{Millis, Now};
use sentences::Language;

use crate::KEPT;
use crate::events::{At, Came, Computer, Event, Offered, Order, QuestionId, What};
use crate::form::form;
use crate::made;
use crate::notes::versions;
use crate::page::{Opened, Page, Pulls, VersionNotes};
use updating::{SILENT, Updating};

mod updating;

/// A page that comes to the front asks no computer whose last answer is younger than this.
const FRESH: Millis = 10_000;
/// So often a computer is asked while a page is in front.
const EVERY: Millis = 60_000;
/// So often while several computers are updated and the page that shows it is in front.
const EVERY_IN_A_RUN: Millis = 10_000;
/// A question whose answer decides what happens next is asked again so soon after it has failed.
const SOON: Millis = 3_000;
/// The answer of a computer is written down at most so often while a page is in front.
const KEEP_EVERY: Millis = 60_000;
/// A larger answer isn't read at all. It's twice of what the service sends at most.
const MOST: usize = 2 * KEPT;

/// The answer of a computer whose service is too old to tell anything about itself.
const SERVICE_TOO_OLD: &str = "service_too_old";

/// The rules for the four pages.
#[derive(Debug)]
pub struct Computers {
    language: Language,
    all: Vec<One>,
    last_question: u64,
    /// The last question from before the app came to the front. The answer to an earlier question tells nothing of how a computer is now.
    front_after: u64,
    is_open: bool,
    app_is_in_front: bool,
    at: Option<At>,
    /// The person has pulled the page down, and the answers aren't there yet.
    is_refreshing: bool,
    whats_new: Option<WhatsNew>,
    updating: Updating,
    main: MainComputer,
}

/// The account's main computer. It's updated last, because the others get something from it.
#[derive(Debug, Default)]
struct MainComputer {
    /// Its fingerprint, as some computer has said it last.
    fingerprint: Option<String>,
    /// Somebody wants to know it, and it hasn't been said since.
    is_wanted: bool,
    /// Those that were asked for it since and haven't said it.
    asked: Vec<ComputerKey>,
}

/// What is known while the page with the updates is open, also below another one.
#[derive(Debug, Default)]
struct WhatsNew {
    /// The id of the part whose row is open.
    open: Option<String>,
    notes: BTreeMap<Which, (Notes, Vec<VersionNotes>)>,
}

/// One computer.
#[derive(Debug)]
struct One {
    its: Computer,
    /// The question that is under way.
    out: Option<Out>,
    /// What it said last.
    snapshot: Option<Snapshot>,
    /// It has answered since the start, or refused, so what was kept of it doesn't count any more.
    has_told: bool,
    /// Its service is too old to tell of itself. In this session that's its last word about it.
    is_too_old: bool,
    /// When it has answered in this session last.
    answered_at: Option<Millis>,
    /// When it's asked next in this session.
    next: Millis,
    /// When it was asked about itself last.
    asked_at: Option<Millis>,
    /// The question to which it has told of itself last in this session, and when that was asked.
    told: Option<(QuestionId, Millis)>,
    /// A question about itself has ended in this session, in whatever way.
    was_asked: bool,
    /// Something has happened there, so what it has said before, and what it says to a question up to this one, may be out of date.
    news_after: Option<QuestionId>,
    /// Whether what the person confirms here counts there, as it has said in this session, and when.
    counts: Option<(CountsThere, Millis)>,
    /// It couldn't accept what this phone signs, so it isn't asked for that any more in this session.
    takes_no_yes: bool,
    /// How far its clock is ahead of this phone's, by its newest answer.
    clock_ahead: Option<Millis>,
    /// What it said last was asked for and came since the app came to the front, and in this session.
    is_current: bool,
    /// When this session has begun, or since when the phone has been without one.
    session_since: Millis,
    /// Since when it has told nothing of itself, in this session and since the app came to the front.
    quiet_since: Millis,
    /// Somebody could say since the app came to the front whether it's there.
    reach_is_known: bool,
    /// The storage has said what it has of this computer.
    was_found: bool,
    /// Whom it couldn't tell what is new: the part and the version.
    no_notes: Vec<(Which, String)>,
    /// What was found in the storage, until a page is open and somebody needs it.
    found: Option<Vec<u8>>,
    keeping: Keeping,
}

#[derive(Debug)]
struct Out {
    id: QuestionId,
    session: u64,
    about: About,
    asked_at: Millis,
}

#[derive(Debug, PartialEq)]
enum About {
    Itself,
    /// The part, and the version to which its row leads.
    Notes(Which, String),
    Standing,
    Main,
}

/// What of a computer's answers is in the storage.
#[derive(Debug, Default)]
struct Keeping {
    /// What the one that is there says, without its measurements.
    form: Option<u64>,
    written_at: Option<Millis>,
    /// A newer one that says something else, and that has to be written.
    waits: Option<(Option<u64>, Vec<u8>)>,
}

impl One {
    fn new(its: Computer, now: Millis) -> Self {
        let mut one = Self {
            its,
            out: None,
            snapshot: None,
            has_told: false,
            is_too_old: false,
            answered_at: None,
            next: 0,
            asked_at: None,
            told: None,
            was_asked: false,
            news_after: None,
            counts: None,
            takes_no_yes: false,
            clock_ahead: None,
            is_current: false,
            session_since: now,
            quiet_since: now,
            reach_is_known: false,
            was_found: false,
            no_notes: Vec::new(),
            found: None,
            keeping: Keeping::default(),
        };
        one.reach_is_known = one.is_known_to_be_off();
        one
    }

    fn is_asked_about_itself(&self) -> bool {
        (self.out.as_ref()).is_some_and(|out| out.about == About::Itself)
    }

    /// Asks it at once, unless it's being asked already.
    fn is_due(&mut self, now: Millis) {
        if !self.is_asked_about_itself() {
            self.next = self.next.min(now);
        }
    }

    /// A new page is in front.
    fn is_looked_at(&mut self, now: Millis) {
        let is_fresh = self
            .answered_at
            .is_some_and(|at| now.saturating_sub(at) < FRESH);
        if !is_fresh {
            self.is_due(now);
        }
    }

    fn becomes(&mut self, its: Computer, now: Millis) {
        let (before, before_it) = (self.its.link.clone(), self.its.can_tell());
        self.its = its;
        self.reach_is_known |= self.is_known_to_be_off();
        let link = self.its.link.as_ref();
        if link.map(|link| &link.signs) != before.as_ref().map(|link| &link.signs) {
            // It has said that about another key, or for another pairing.
            self.counts = None;
        }
        if link.map(|link| link.session) != before.map(|link| link.session) {
            self.is_too_old = false;
            self.answered_at = None;
            self.told = None;
            (self.is_current, self.quiet_since, self.session_since) = (false, now, now);
            self.was_asked = false;
            self.counts = None;
            self.takes_no_yes = false;
            self.next = 0;
            self.no_notes.clear();
        } else if before_it.is_none() && self.its.can_tell().is_some() {
            self.is_looked_at(now);
        }
    }

    fn reach(&self) -> Reach {
        let since_ms = self.its.last_answer();
        if !self.its.is_there() {
            return Reach::Off { since_ms };
        }
        match self.its.link.as_ref().map(|link| link.read) {
            Some(Offered::TooOld) => Reach::TooOld,
            Some(Offered::SwitchedOff) => Reach::Refused,
            Some(Offered::Yes) if self.is_too_old => Reach::TooOld,
            // While it's being updated there can be no session, and it's there all the same.
            Some(Offered::Yes | Offered::NotKnownYet) | None => Reach::Connected,
        }
    }

    /// Something has happened there. It's asked at once, and what it says to a question from before doesn't count as news.
    fn needs_news(&mut self, last: u64, now: Millis) {
        self.news_after = Some(QuestionId(last));
        self.next = now;
    }

    fn may_be_updated(&self) -> FromHere {
        match self.its.link.as_ref().map(|link| link.update) {
            Some(Offered::Yes) => FromHere::Offered,
            Some(Offered::SwitchedOff) => FromHere::SwitchedOff,
            Some(Offered::TooOld) => FromHere::TooOld,
            Some(Offered::NotKnownYet) | None => FromHere::NotKnown,
        }
    }

    /// Whether what the person signs counts there. Only what it has said itself in this session says so, and an answer from an earlier one can't
    /// be confirmed.
    fn counts_there(&self, is_called: bool) -> CountsThere {
        let has_key = self
            .its
            .link
            .as_ref()
            .is_some_and(|link| link.signs.is_some());
        if !is_called || self.told.is_none() || !has_key {
            CountsThere::NotKnown
        } else if self.takes_no_yes {
            CountsThere::No
        } else {
            self.counts
                .map_or(CountsThere::NotKnown, |(counts, _)| counts)
        }
    }

    /// Takes the first look at what was found.
    fn unpacks(&mut self) {
        let Some(found) = self.found.take() else {
            return;
        };
        if !self.has_told && self.snapshot.is_none() {
            self.snapshot = Snapshot::read_answer(&found).ok();
        }
        if self.keeping.form.is_none() && self.keeping.written_at.is_none() {
            self.keeping.form = form(&found);
        }
    }

    /// An answer has come, and the storage may have to hear of it.
    fn is_to_keep(&mut self, answer: &[u8]) {
        // A computer that sends more than the service ever does is believed, but it takes no room here.
        if answer.len() > KEPT {
            return;
        }
        let form = form(answer);
        self.keeping.waits =
            (form.is_none() || form != self.keeping.form).then(|| (form, answer.to_owned()));
    }

    fn keeps(&mut self, now: Millis) -> Option<Order> {
        let (form, answer) = self.keeping.waits.take()?;
        self.keeping.form = form;
        self.keeping.written_at = Some(now);
        Some(Order::Keep {
            computer: self.its.key.clone(),
            answer,
        })
    }

    /// When what waits may be written while a page is in front. It can have passed.
    fn keeps_at(&self) -> Option<Millis> {
        self.keeping.waits.as_ref()?;
        Some(self.keeping.written_at.map_or(0, |at| at + KEEP_EVERY))
    }
}

/// What this phone calls a computer, in one text. Two with the same name have to be told apart in a sentence, too.
fn called(its: &Computer) -> String {
    match &its.name.mark {
        Some(mark) => format!("{} ({mark})", its.name.name),
        None => its.name.name.to_string(),
    }
}

/// `is_called`: the phone knows by which name the computers know it. Without that it can't sign anything for them.
fn seen<'a>(
    all: &'a [One],
    names: &'a [String],
    is_called: bool,
    main: Option<&str>,
) -> Vec<Seen<'a>> {
    let all = all.iter().zip(names);
    all.map(|(one, name)| Seen {
        id: one.its.key.as_str(),
        name,
        here: false,
        main: main.is_some() && one.its.fingerprint.as_deref() == main,
        reach: one.reach(),
        snapshot: one.snapshot.as_ref(),
        updates_from_here: one.may_be_updated(),
        counts_there: one.counts_there(is_called),
        clock_ahead_ms: one.clock_ahead,
        is_current: one.is_current,
    })
    .collect()
}

/// Those that can't say what this update brings.
fn without<'a>(all: &'a [One], update: &Update) -> Vec<&'a str> {
    let cant = |one: &&One| {
        let offers = (one.its.link.as_ref()).is_some_and(|link| link.notes == Offered::Yes);
        let has_refused =
            (one.no_notes.iter()).any(|(which, to)| *which == update.which && *to == update.to);
        !offers || !one.its.is_there() || has_refused
    };
    let all = all.iter().filter(cant);
    all.map(|one| one.its.key.as_str()).collect()
}

impl Default for Computers {
    fn default() -> Self {
        Self {
            language: Language::English,
            all: Vec::new(),
            last_question: 0,
            front_after: 0,
            is_open: false,
            app_is_in_front: false,
            at: None,
            is_refreshing: false,
            whats_new: None,
            updating: Updating::default(),
            main: MainComputer::default(),
        }
    }
}

impl Computers {
    /// Takes an event, and says what to do. Everything that waits goes by the steady clock. The time of day is only for what is signed, and for
    /// what the shared rules compare with the moment at which a computer was there last.
    pub fn handle(&mut self, event: Event<'_>, time: Now) -> Vec<Order> {
        let now = time.steady;
        let mut orders = Vec::new();
        self.updating.begins(time, &mut orders);
        let was_in_front = self.is_in_front();
        match event {
            Event::Computers(computers) => self.are(computers, now, &mut orders),
            Event::Speaks(language) => self.language = language,
            Event::IsCalled(name) => self.is_called(name, &mut orders),
            Event::InFront(is_in_front) => {
                if is_in_front && !self.app_is_in_front {
                    self.comes_to_the_front(now);
                }
                self.app_is_in_front = is_in_front;
                self.updating.may_store_again();
            }
            Event::Locked => self.is_locked(&mut orders),
            Event::Opened => {
                self.is_open = true;
                self.all.iter_mut().for_each(One::unpacks);
            }
            Event::Closed => {
                self.is_open = false;
                self.at = None;
                self.whats_new = None;
                self.main.is_wanted = false;
                self.main.asked.clear();
                self.updates_are_left(&mut orders);
                // Who is updated just now is asked on without a page.
                let reads: Vec<bool> = self.all.iter().map(|one| self.reads(one)).collect();
                let out = (self.all.iter_mut().zip(reads)).filter_map(|(one, reads)| {
                    let out = one.out.as_ref()?;
                    let goes_on = reads && matches!(out.about, About::Itself);
                    one.out.take_if(|_| !goes_on)
                });
                orders.extend(out.map(|out| Order::Forget(out.id)));
            }
            Event::Comes(at) => {
                let was_at = self.at.clone();
                self.comes(at, now);
                if was_at == Some(At::Updates) && self.at != was_at {
                    self.updates_are_left(&mut orders);
                }
                self.updating.may_store_again();
            }
            Event::Leaves(at) => {
                if self.at == Some(at.clone()) {
                    self.at = None;
                    if at == At::Updates {
                        self.updates_are_left(&mut orders);
                    }
                }
            }
            Event::Pulled => self.is_pulled(now),
            Event::Unfolds { part, is_open } => {
                if let Some(new) = &mut self.whats_new {
                    if is_open {
                        new.open = Some(part.to_owned());
                    } else if new.open.as_deref() == Some(part) {
                        new.open = None;
                    }
                }
            }
            Event::Updates(what) => self.person_updates(what, time, &mut orders),
            Event::Signed(id, signed) => self.was_signed(id, signed, time, &mut orders),
            Event::Changed(id, became) => self.has_changed(id, became, time, &mut orders),
            Event::FoundRun(value) => self.updating.found_run(value, &mut orders),
            Event::Ended(id, came) => self.ended(id, came, time, &mut orders),
            Event::Found(computer, value) => {
                let one = self.all.iter_mut().find(|one| one.its.key == computer);
                if let Some(one) = one {
                    one.found = value.map(<[u8]>::to_owned);
                    one.was_found = true;
                    if self.is_open {
                        one.unpacks();
                    }
                }
            }
            Event::Tick => {}
        }
        if self.is_in_front() && !was_in_front {
            self.all.iter_mut().for_each(|one| one.is_looked_at(now));
        }
        self.goes_on(time, &mut orders);
        orders
    }

    fn seen<'a>(&'a self, names: &'a [String]) -> Vec<Seen<'a>> {
        let main = self.main.fingerprint.as_deref();
        seen(&self.all, names, self.updating.is_called(), main)
    }

    fn wants_the_main_one(&mut self) {
        self.main.is_wanted = true;
        self.main.asked.clear();
    }

    fn is_in_front(&self) -> bool {
        self.is_open && self.app_is_in_front && self.at.is_some()
    }

    fn are(&mut self, computers: Vec<Computer>, now: Millis, orders: &mut Vec<Order>) {
        let mut before = std::mem::take(&mut self.all);
        for its in computers {
            let known = (before.iter())
                .position(|one| one.its.key == its.key && one.its.pairing == its.pairing);
            self.all.push(match known {
                Some(at) => {
                    let mut one = before.swap_remove(at);
                    one.becomes(its, now);
                    one
                }
                None => {
                    orders.push(Order::Find(its.key.clone()));
                    One::new(its, now)
                }
            });
        }
        for one in &before {
            self.updating.loses(&one.its.key);
        }
        let gone = before.into_iter().filter_map(|one| one.out);
        orders.extend(gone.map(|out| Order::Forget(out.id)));
    }

    fn comes(&mut self, at: At, now: Millis) {
        if !self.is_open || self.at.as_ref() == Some(&at) {
            return;
        }
        // What is new is forgotten with its page, and not when another page lies over that.
        if at == At::Updates {
            self.wants_the_main_one();
            self.updates_have_come();
            self.whats_new.get_or_insert_default();
        } else {
            self.whats_new = None;
        }
        self.at = Some(at);
        self.all.iter_mut().for_each(|one| one.is_looked_at(now));
    }

    fn is_pulled(&mut self, now: Millis) {
        if !self.is_in_front() {
            return;
        }
        for one in &mut self.all {
            one.is_due(now);
            one.no_notes.clear();
            one.takes_no_yes = false;
            // What it has said stays until it says something else, or the button would go away for a moment.
            if let Some((_, at)) = &mut one.counts {
                *at = now - EVERY;
            }
        }
        self.updating.may_store_again();
        self.is_refreshing = true;
    }

    fn ended(&mut self, id: QuestionId, came: Came<'_>, time: Now, orders: &mut Vec<Order>) {
        let now = time.steady;
        let is_its = |one: &One| one.out.as_ref().is_some_and(|out| out.id == id);
        let is_in_the_run = (self.all.iter()).any(|one| is_its(one) && self.is_in_the_run(one));
        let Some(one) = self.all.iter_mut().find(|one| is_its(one)) else {
            return;
        };
        let Some(out) = one.out.take() else { return };
        // What ended with the last session says nothing about this one.
        let link = one.its.link.as_ref();
        let is_this_session = link.is_some_and(|link| link.session == out.session);
        match out.about {
            About::Itself => {
                match came {
                    Came::Answer(body) => match read(body) {
                        Ok(snapshot) => {
                            let told_at = snapshot.read_at_ms();
                            one.clock_ahead = told_at.map(|at| at.saturating_sub(time.real));
                            one.snapshot = Some(snapshot);
                            if is_this_session {
                                one.told = Some((id, out.asked_at));
                                one.news_after.take_if(|last| *last < id);
                                if id.0 > self.front_after {
                                    (one.is_current, one.quiet_since) = (true, now);
                                    one.reach_is_known = true;
                                }
                            }
                            self.updating.was_read(&one.its.key, id, orders);
                            (one.has_told, one.is_too_old) = (true, false);
                            one.is_to_keep(body);
                        }
                        Err(why) => orders.push(Order::Note(why)),
                    },
                    Came::Refused(SERVICE_TOO_OLD) if is_this_session => {
                        (one.has_told, one.is_too_old) = (true, true);
                        one.news_after = None;
                    }
                    // `not_ready` is among them: it says so for some seconds after a start.
                    Came::Refused(_) | Came::Nothing => {}
                }
                if is_this_session {
                    one.was_asked = true;
                    if came != Came::Nothing {
                        one.answered_at = Some(now);
                    }
                }
                if one.news_after.is_some() {
                    // What was asked before the news is asked at once once more.
                    let is_older = one.news_after.is_some_and(|last| id <= last);
                    one.next = if is_older { now } else { now + SOON };
                } else if is_in_the_run && !one.is_current && now - one.quiet_since < SILENT {
                    // The next one may be waiting for this. After a while it isn't any more.
                    one.next = now + SOON;
                }
            }
            About::Standing => {
                let signs = link.and_then(|link| link.signs.as_ref());
                if let (Some(signs), true) = (signs, is_this_session) {
                    let reply = match came {
                        Came::Answer(body) => approval_standing::read(body),
                        Came::Refused(_) | Came::Nothing => Default::default(),
                    };
                    // It counts only for the key with which this phone signs now.
                    let is_ours = reply.fingerprint.as_deref() == Some(&*signs.key);
                    let counts = match (is_ours, reply.standing) {
                        (true, Standing::Counts) => CountsThere::Yes,
                        (true, Standing::Waits) => CountsThere::AsksFirst,
                        // Without a key of this phone there, nothing that it signs can count.
                        (true, Standing::NotListed) | (_, Standing::NoKey) => CountsThere::No,
                        _ => CountsThere::NotKnown,
                    };
                    one.counts = Some((counts, now));
                    if counts == CountsThere::Yes {
                        one.takes_no_yes = false;
                        self.updating.was_allowed(&one.its.key, now);
                    }
                }
            }
            About::Main => {
                let said = match came {
                    Came::Answer(body) => main_in(body),
                    Came::Refused(_) | Came::Nothing => None,
                };
                if let Some(said) = said {
                    (self.main.fingerprint, self.main.is_wanted) = (said, false);
                }
            }
            About::Notes(which, to) => {
                let notes = match came {
                    Came::Answer(body) => Notes::read_answer(body)
                        .map_err(|why| orders.push(Order::Note(why.to_string())))
                        .ok()
                        .filter(|notes| *notes.which() == which),
                    Came::Refused(_) | Came::Nothing => None,
                };
                let found = notes
                    .as_ref()
                    .is_some_and(|notes| is_for(notes, &which, &to));
                // It can also have another update by now, or none. It says so itself when it's asked about itself the next time.
                if !found && is_this_session {
                    one.no_notes.push((which.clone(), to));
                }
                if let (Some(notes), Some(new)) = (notes, &mut self.whats_new) {
                    let shown = versions(&notes);
                    new.notes.insert(which, (notes, shown));
                }
            }
        }
    }

    /// Everything that follows from how things are now: what is asked and what is written.
    fn goes_on(&mut self, time: Now, orders: &mut Vec<Order>) {
        let now = time.steady;
        self.updates_go_on(time, orders);
        let is_in_front = self.is_in_front();
        for one in &mut self.all {
            if !is_in_front || one.keeps_at().is_some_and(|at| at <= now) {
                orders.extend(one.keeps(now));
            }
        }
        if is_in_front {
            self.asks_what_is_new(now, orders);
        }
        for at in 0..self.all.len() {
            let one = &self.all[at];
            if one.out.is_some() {
                continue;
            }
            let session = one.its.can_tell();
            if let Some(session) = session.filter(|_| self.reads(one) && self.next_of(one) <= now) {
                let one = &mut self.all[at];
                (one.next, one.asked_at) = (now + EVERY, Some(now));
                self.asks(at, session, About::Itself, now, orders);
            } else if self.standing_at(one).is_some_and(|at| at <= now)
                && let Some(session) = session
            {
                self.asks(at, session, About::Standing, now, orders);
            }
        }
        self.asks_for_the_main_one(now, orders);
        self.is_refreshing &= is_in_front
            && (self.all.iter()).any(|one| {
                one.is_asked_about_itself() || one.its.can_tell().is_some() && one.next <= now
            });
    }

    /// Who can be asked which one is the main computer, if somebody has to know it. One after the other, until one has said it.
    fn can_name_the_main_one(&self) -> impl Iterator<Item = (usize, u64)> {
        // Only the order of the updates goes by it.
        let can_update =
            |one: &One| (one.its.link.as_ref()).is_some_and(|link| link.update == Offered::Yes);
        let is_wanted =
            self.main.is_wanted && self.app_is_in_front && self.all.iter().any(can_update);
        let all = self.all.iter().enumerate().filter(move |_| is_wanted);
        all.filter_map(|(at, one)| {
            let link = one.its.link.as_ref().filter(|link| link.names_main)?;
            let can_be_asked = one.its.is_there() && !self.main.asked.contains(&one.its.key);
            can_be_asked.then_some((at, link.session))
        })
    }

    fn asks_for_the_main_one(&mut self, now: Millis, orders: &mut Vec<Order>) {
        let is_out = |one: &One| one.out.as_ref().is_some_and(|out| out.about == About::Main);
        if self.all.iter().any(is_out) {
            return;
        }
        let free = (self.can_name_the_main_one()).find(|(at, _)| {
            let one = self.all.get(*at);
            one.is_some_and(|one| one.out.is_none())
        });
        if let Some((at, session)) = free {
            self.main.asked.push(self.all[at].its.key.clone());
            self.asks(at, session, About::Main, now, orders);
        }
    }

    /// Whether it's asked about itself from time to time.
    fn reads(&self, one: &One) -> bool {
        self.is_in_front() || self.app_is_in_front && self.is_in_the_run(one)
    }

    /// When it's asked about itself next. That can have passed.
    fn next_of(&self, one: &One) -> Millis {
        let is_watched = self.at == Some(At::Updates) && self.is_in_front() && self.is_watched();
        match one.asked_at {
            Some(asked) if is_watched => one.next.min(asked + EVERY_IN_A_RUN),
            _ => one.next,
        }
    }

    /// When it's asked next whether what the person confirms here counts there. Only those ask who show it, or who need it for a run.
    fn standing_at(&self, one: &One) -> Option<Millis> {
        let link = one.its.link.as_ref()?;
        let can_be_asked = link.update == Offered::Yes
            && link.standing == Offered::Yes
            && link.signs.is_some()
            && one.told.is_some();
        let is_shown = self.is_in_front() && self.at == Some(At::Updates);
        if !can_be_asked || !(is_shown || self.reads(one) && self.is_in_the_run(one)) {
            return None;
        }
        match one.counts {
            None => Some(0),
            Some((_, at)) => is_shown.then_some(at + EVERY),
        }
    }

    fn asks(
        &mut self,
        at: usize,
        session: u64,
        about: About,
        now: Millis,
        orders: &mut Vec<Order>,
    ) {
        self.last_question += 1;
        let id = QuestionId(self.last_question);
        let Some(one) = self.all.get_mut(at) else {
            return;
        };
        orders.push(Order::Ask {
            id,
            computer: one.its.key.clone(),
            what: match &about {
                About::Itself => What::Itself,
                About::Notes(which, _) => What::Notes(which.id().to_owned()),
                About::Standing => What::Standing,
                About::Main => What::Main,
            },
        });
        one.out = Some(Out {
            id,
            session,
            about,
            asked_at: now,
        });
    }

    /// Asks one computer what the version in the open row brings, unless that's known or being asked.
    fn asks_what_is_new(&mut self, now: Millis, orders: &mut Vec<Order>) {
        let Some(open) = self.whats_new.as_ref().and_then(|new| new.open.clone()) else {
            return;
        };
        let names: Vec<String> = self.all.iter().map(|one| called(&one.its)).collect();
        let (update, whom) = {
            let seen = self.seen(&names);
            let mut rows = updates(&seen).into_iter();
            let update = rows.find(|update| update.which.id() == open);
            let whom = (update.as_ref())
                .and_then(|update| ask_notes(&seen, &update.which, &without(&self.all, update)))
                .and_then(|id| self.all.iter().position(|one| one.its.key.as_str() == id));
            (update, whom)
        };
        let known = (update.as_ref()).is_some_and(|update| self.notes_for(update).is_some());
        let Some(update) = update.filter(|update| known || whom.is_some() || self.is_asked(update))
        else {
            // The row is gone, or nobody can say what stands in it. It closes, and doesn't open again by itself.
            if let Some(new) = &mut self.whats_new {
                new.open = None;
            }
            return;
        };
        if known || self.is_asked(&update) {
            return;
        }
        let Some(whom) = whom else { return };
        let Some(one) = self.all.get(whom) else {
            return;
        };
        let link = one.its.link.as_ref().filter(|_| one.out.is_none());
        if let Some(session) = link.map(|link| link.session) {
            let about = About::Notes(update.which, update.to);
            self.asks(whom, session, about, now, orders);
        }
    }

    fn is_asked(&self, update: &Update) -> bool {
        let mut out = self.all.iter().filter_map(|one| one.out.as_ref());
        out.any(|out| match &out.about {
            About::Notes(which, to) => *which == update.which && *to == update.to,
            About::Itself | About::Standing | About::Main => false,
        })
    }

    fn notes_for(&self, update: &Update) -> Option<&(Notes, Vec<VersionNotes>)> {
        let its = self.whats_new.as_ref()?.notes.get(&update.which)?;
        its.0.belongs_to(update).then_some(its)
    }

    /// The next moment for an [`Event::Tick`]. It lies behind the last event.
    pub fn wake_at(&self) -> Option<Millis> {
        let is_in_front = self.is_in_front();
        let asks = (self.all.iter())
            .filter(|one| one.out.is_none() && one.its.can_tell().is_some())
            .flat_map(|one| {
                let itself = self.reads(one).then(|| self.next_of(one));
                [itself, self.standing_at(one)]
            });
        let keeps = self.all.iter().filter(|_| is_in_front);
        asks.flatten()
            .chain(keeps.filter_map(One::keeps_at))
            .chain(self.updates_wake_at())
            .min()
    }

    /// How far the clock of this computer is ahead of this phone's, by its newest answer. A computer refuses what was signed too far in its own
    /// future or past. Nothing is decided by it here.
    pub fn clock_ahead(&self, computer: &ComputerKey) -> Option<Millis> {
        let one = self.all.iter().find(|one| one.its.key == *computer)?;
        one.clock_ahead
    }

    /// Everything that the four pages show now.
    pub fn page(&self) -> Page {
        let language = self.language;
        let can_be_asked = self.all.iter().any(|one| one.its.can_tell().is_some());
        let pulls = match (self.is_refreshing, can_be_asked) {
            (true, _) => Pulls::UnderWay,
            (false, true) => Pulls::Offered,
            (false, false) => Pulls::Not,
        };
        if !can_be_asked && self.all.iter().all(|one| one.snapshot.is_none()) {
            return Page {
                pulls,
                ..Page::default()
            };
        }
        let names: Vec<String> = self.all.iter().map(|one| called(&one.its)).collect();
        let seen = self.seen(&names);
        let computers: Vec<Computer> = self.all.iter().map(|one| one.its.clone()).collect();
        let pairs = || self.all.iter().zip(&seen);
        let is_awaited = |one: &One| {
            one.snapshot.is_none()
                && one.reach() == Reach::Connected
                && (one.answered_at.is_none() && one.its.can_tell().is_some())
        };
        let opens = |update: &Update| {
            let known = self.notes_for(update);
            let can_be_asked =
                || ask_notes(&seen, &update.which, &without(&self.all, update)).is_some();
            let opens = known.is_some() || self.is_asked(update) || can_be_asked();
            let open = self.whats_new.as_ref().and_then(|new| new.open.as_deref());
            let is_open = opens && open == Some(update.which.id());
            (opens, is_open.then(|| self.opened(update)))
        };
        let has_told = |its: &Computer| {
            let one = self.all.iter().find(|one| one.its.key == its.key);
            one.is_some_and(|one| one.snapshot.is_some() || one.answered_at.is_some())
        };
        Page {
            pulls,
            updates_row: made::updates_row(language, &seen),
            list: pairs()
                .filter_map(|(one, its)| made::in_list(language, &one.its, its))
                .collect(),
            computers: (self.all.iter())
                .map(|one| made::parts_of(language, &one.its, &seen, is_awaited(one)))
                .collect(),
            updates: Some(self.with_the_run(made::updates_page(
                language, &seen, &computers, has_told, opens,
            ))),
        }
    }

    fn opened(&self, update: &Update) -> Opened {
        let language = self.language;
        let known = self.notes_for(update);
        let notes = known.map(|(notes, _)| notes);
        Opened {
            is_awaited: known.is_none(),
            notes: known.map(|(_, shown)| shown.clone()).unwrap_or_default(),
            older: notes.and_then(|notes| words::older_notes(language, notes)),
            comes_with: (notes.and_then(Notes::notes_in))
                .map(|which| words::notes_in(language, which)),
            others: words::others(language, &update.others),
        }
    }
}

/// Whether these notes are about this version of this part.
fn is_for(notes: &Notes, which: &Which, to: &str) -> bool {
    notes.belongs_to(&Update {
        which: which.clone(),
        name: String::new(),
        from: None,
        to: to.to_owned(),
        others: Vec::new(),
        notes_in: None,
    })
}

/// The fingerprint in an answer to [`MAIN`](crate::MAIN): which one is the main computer, or that there's none. `None` if it says neither.
fn main_in(body: &[u8]) -> Option<Option<String>> {
    let body: serde_json::Value = serde_json::from_slice(body).ok()?;
    match body.get("main")? {
        serde_json::Value::Null => Some(None),
        main => Some(Some(main.get("fingerprint")?.as_str()?.to_owned())),
    }
}

fn read(body: &[u8]) -> Result<Snapshot, String> {
    if body.len() > MOST {
        return Err(format!("a computer's answer has {} bytes", body.len()));
    }
    Snapshot::read_answer(body).map_err(|why| why.to_string())
}
