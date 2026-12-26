//! One paired computer: its link, the things kept from it, the queue of its readings, and how it stands.

use std::collections::BTreeMap;

use crate::events::{Action, Away, ComputerId, LinkId, Millis, Older, Standing};
use crate::kept::{Kept, LONGEST_UPDATE, update_shows};
use crate::things::{ALWAYS, Rank, Stays, Thing, WHERE_FONSOS_ARE, Wanted};
use crate::turn::{SECOND, Turn};
use crate::words::WatchEnd;

/// How many readings of one computer may be under way at once.
const READINGS: usize = 4;

/// How many of them may be readings that the person doesn't wait for with open eyes. The place that remains is for what
/// the person opens while slow readings run.
const READINGS_BESIDE: usize = 3;

/// What no screen needs any more is kept for so long.
const KEPT_AFTER_LEAVING: Millis = 15 * SECOND;

/// The first retries wait 1, 2, 4, 8 and 16 seconds between attempts. A minute of `ClosedWithoutAnswer`
/// allows several retries, but a silent close can come from a different device at the computer's old address.
const UNPAIR_HINT_AFTER: Millis = 60 * SECOND;

/// After this time without a session a computer counts as silent. A change from Wi-Fi to mobile data takes one or two
/// seconds and never shows.
///
/// With a session, a question without an answer isn't silence: a long answer on a slow network and a service that thinks
/// take their time. After this time the link is checked instead, and only when its session is dead was it silence.
const SILENT_AFTER: Millis = 10 * SECOND;

/// What is known about whether it answers. [`Standing`] is what is told, and has the two reasons on top that win over
/// this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answers {
    /// Not yet, since this moment.
    NotYet(Millis),
    /// The checks of its link are answered, and none of its services has said anything in this session. What the phone
    /// holds may be old, so it mustn't look like today's.
    OnlyTheLink,
    /// A service has spoken. A new session leaves it at that for ten seconds, because a change of the network doesn't
    /// show.
    Yes,
    /// It's silent, and stays so until something comes from it. A new session alone isn't enough.
    No,
}

/// The computer has announced that it restarts, and hasn't been heard since.
#[derive(Clone, Copy, Debug)]
struct Restart {
    since: Millis,
    /// There was a new session since. The next thing that comes from the computer ends the restart. What came before the
    /// new session was only on its way when the computer went.
    is_back: bool,
}

/// A session, as far as it says how the computer stands.
#[derive(Clone, Copy, Debug)]
struct Session {
    begun: Millis,
    /// When its last check was answered, or when it began.
    alive: Millis,
    /// A service has said something in it: an answer, a refusal, a notice or the end of a watch.
    has_spoken: bool,
    /// How far it is with saying where the Fonsos are, while the app is in the back.
    finding: Finding,
}

/// See [`Event::Back`](crate::Event::Back).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Finding {
    NotAsked,
    Asked,
    Over,
}

#[derive(Clone, Debug)]
pub(crate) struct Computer {
    id: ComputerId,
    pub link: Option<LinkId>,
    session: Option<Session>,
    /// It has refused this phone for good, so there's no link any more.
    pub refused: bool,
    away: Option<(Away, Millis)>,
    /// Without an update of one of the two there's no session. Any session ends it.
    pub too_old: Option<Older>,
    pub things: BTreeMap<Thing, Kept>,
    answers: Answers,
    /// Since when a reading has been open while nothing has come from the computer. `None` when none is open.
    ///
    /// It isn't bound to one reading: when one was too slow and the next one begins, the phone still waits. After the end
    /// of a session it stays as it was then, because it says whether the computer had been silent already.
    unanswered: Option<Millis>,
    /// The same for a question that somebody else has asked. Only the computer can end this wait, or the end of the session.
    unanswered_elsewhere: Option<Millis>,
    /// When its link was last checked.
    checked: Millis,
    /// When the last session ended.
    lost: Millis,
    /// It outlasts the link: whoever returns while the computer restarts finds it restarting.
    restart: Option<Restart>,
    told: Option<Standing>,
}

impl Computer {
    pub fn new(id: ComputerId, now: Millis) -> Self {
        let things = ALWAYS.map(|thing| (thing, Kept::new(thing, now)));
        Self {
            id,
            link: None,
            session: None,
            refused: false,
            away: None,
            too_old: None,
            things: things.into(),
            answers: Answers::NotYet(now),
            unanswered: None,
            unanswered_elsewhere: None,
            checked: Millis::MIN,
            lost: now,
            restart: None,
            told: None,
        }
    }

    // What happens to the link

    pub fn connect(&mut self, turn: &mut Turn) {
        if self.link.is_none() && !self.refused {
            let link = LinkId(turn.number());
            self.link = Some(link);
            turn.act(Action::Connect(self.id, link));
        }
    }

    pub fn disconnect(&mut self, turn: &mut Turn) {
        if let Some(link) = self.link.take() {
            turn.act(Action::Disconnect(link));
            self.session_down(turn.now);
            self.away = self.away.filter(|(why, _)| *why == Away::RemovedByComputer);
            // The phone has ended it, so that says nothing about the computer.
            self.unanswered = None;
            self.unanswered_elsewhere = None;
        }
    }

    /// Ends the link, and forgets that the computer has refused this phone. The next look makes a new link where one is needed.
    pub fn begins_anew(&mut self, turn: &mut Turn) {
        self.disconnect(turn);
        self.away = None;
        if std::mem::take(&mut self.refused) {
            // What it said before the refusal is no sign that it answers this phone now.
            self.answers = Answers::NotYet(turn.now);
        }
    }

    pub fn check(&mut self, turn: &mut Turn) {
        if let Some(link) = self.link {
            self.checked = turn.now;
            turn.act(Action::Check(link));
        }
    }

    pub fn session_up(&mut self, now: Millis) {
        self.session_down(now);
        self.away = None;
        self.session = Some(Session {
            begun: now,
            alive: now,
            has_spoken: false,
            finding: Finding::NotAsked,
        });
        self.unanswered = None;
        self.unanswered_elsewhere = None;
        self.too_old = None;
        if let Some(restart) = &mut self.restart {
            restart.is_back = true;
        }
    }

    pub fn session_down(&mut self, now: Millis) {
        if self.session.take().is_some() {
            self.lost = now;
            for kept in self.things.values_mut() {
                kept.session_ended(now);
            }
        }
    }

    pub fn link_refused(&mut self, turn: &mut Turn) {
        self.disconnect(turn);
        self.refused = true;
        self.restart = None;
    }

    pub fn link_away(&mut self, reason: Option<Away>, now: Millis) {
        if self.away.map(|(why, _)| why) == reason {
            return;
        }
        self.away = reason.map(|why| (why, now));
        if reason.is_some() {
            self.too_old = None;
        }
    }

    pub fn reset_unpair_hint(&mut self, now: Millis) {
        if let Some((Away::ClosedWithoutAnswer, since)) = &mut self.away {
            *since = now;
        }
    }

    pub fn operations_changed(&mut self) {
        for kept in self.things.values_mut() {
            kept.allowed();
        }
    }

    // What the computer says

    pub fn restarts(&mut self, now: Millis) {
        // One that restarts again before it has said anything has only been away for longer.
        let before = self.restart.map(|restart| restart.since);
        let since = before.filter(|since| now.saturating_sub(*since) < LONGEST_UPDATE);
        self.restart = Some(Restart {
            since: since.unwrap_or(now),
            is_back: false,
        });
    }

    /// A service of the computer has said something.
    pub fn heard(&mut self) {
        if let Some(session) = &mut self.session {
            session.has_spoken = true;
        }
        self.unanswered = None;
        self.unanswered_elsewhere = None;
        self.answers = Answers::Yes;
        self.restart = self.restart.filter(|restart| !restart.is_back);
    }

    /// The same for a word that somebody else has got. One of a session that is over says nothing any more.
    pub fn heard_elsewhere(&mut self) {
        if self.session.is_some() {
            self.heard();
        }
    }

    /// Somebody else has waited for an answer for as long as this computer may be silent.
    pub fn waits_elsewhere(&mut self, now: Millis) {
        if self.session.is_some() {
            let since = now.saturating_sub(SILENT_AFTER);
            self.unanswered_elsewhere.get_or_insert(since);
        }
    }

    /// Since when anybody waits for an answer while nothing has come.
    fn waits_since(&self) -> Option<Millis> {
        let both = [self.unanswered, self.unanswered_elsewhere];
        both.into_iter().flatten().min()
    }

    /// The check of the link was answered, so the computer is there.
    ///
    /// Its services are as they were. When one has spoken in this session, everything is well again. Otherwise the
    /// computer isn't silent any more, but it doesn't answer yet either, and a restart isn't over. Nothing before
    /// `not_before` counts, as in [`judge`](Self::judge).
    pub fn link_alive(&mut self, not_before: Millis, now: Millis) {
        let Some(session) = &mut self.session else {
            return;
        };
        if session.has_spoken {
            return self.heard();
        }
        session.alive = now;
        let has_waited = now >= too_long(session.begun, not_before);
        self.unanswered = None;
        self.unanswered_elsewhere = None;
        if self.answers != Answers::Yes || has_waited {
            self.answers = Answers::OnlyTheLink;
        }
    }

    pub fn watch_ended(&mut self, thing: Thing, end: WatchEnd, turn: &mut Turn) {
        if end.is_a_sign_of_life() {
            self.heard();
        }
        if end == WatchEnd::SessionGone {
            // The report about the session itself may come a moment later. Until then nothing new is tried in it.
            self.session_down(turn.now);
        } else if let Some(kept) = self.things.get_mut(&thing) {
            kept.watch_ended(end, turn);
        }
    }

    // What the person and the network do

    /// What the phone shows of this computer may be old by now.
    pub fn was_away(&mut self, now: Millis) {
        self.answers = Answers::NotYet(now);
    }

    /// The app is in front. What is found out in the back is found out anew the next time.
    pub fn is_in_front(&mut self) {
        if let Some(session) = &mut self.session {
            session.finding = Finding::NotAsked;
        }
    }

    /// The phone had no network, so the silence wasn't the computer's.
    pub fn is_forgiven(&mut self, now: Millis) {
        if self.answers == Answers::No {
            self.answers = Answers::NotYet(now);
        }
    }

    pub fn try_again(&mut self, turn: &mut Turn) {
        for kept in self.things.values_mut() {
            kept.try_again(turn);
        }
    }

    // What has to be done now

    /// Takes in what the screens need, and drops what nobody needs any more.
    pub fn choose(&mut self, list: &[Wanted], turn: &mut Turn) {
        let mine = || list.iter().filter(|wanted| wanted.computer == self.id);
        for wanted in mine() {
            self.things
                .entry(wanted.thing)
                .or_insert_with(|| Kept::new(wanted.thing, turn.now));
        }
        self.things.retain(|thing, kept| {
            let listed = mine().filter(|wanted| wanted.thing == *thing);
            let listed = listed.map(|wanted| wanted.rank).min();
            kept.rank = listed.map_or(kept.how.rank, |rank| rank.min(kept.how.rank));
            if listed.is_some() || kept.how.stays != Stays::WhileShown {
                kept.left = None;
                return true;
            }
            let left = *kept.left.get_or_insert(turn.now);
            let over = turn.has_come(left.saturating_add(KEPT_AFTER_LEAVING));
            if over {
                kept.stop(turn);
            }
            !over
        });
    }

    /// Ends everything that isn't needed in the back. With `finds` it has to say where the Fonsos are, once in its session.
    pub fn rest(&mut self, finds: bool, turn: &mut Turn) {
        let finding = self.session.map(|session| session.finding);
        let is_asked = finds && finding == Some(Finding::Asked);
        for kept in self.things.values_mut() {
            if !(is_asked && WHERE_FONSOS_ARE.contains(&kept.thing)) {
                kept.stop(turn);
            }
        }
        self.things
            .retain(|_, kept| kept.how.stays == Stays::Always);
        let Some(session) = &mut self.session else {
            return;
        };
        let its = || {
            WHERE_FONSOS_ARE
                .iter()
                .filter_map(|thing| self.things.get(thing))
        };
        let is_read = its().any(|kept| kept.reads.open.is_some());
        let is_known = its().all(|kept| kept.is_answered);
        match session.finding {
            Finding::NotAsked if finds => {
                session.finding = Finding::Asked;
                for thing in WHERE_FONSOS_ARE {
                    if let Some(kept) = self.things.get_mut(&thing) {
                        kept.is_read_in_the_back(self.id, turn);
                    }
                }
            }
            Finding::Asked if !is_read => {
                session.finding = Finding::Over;
                turn.act(Action::WereFound {
                    computer: self.id,
                    is_known,
                });
            }
            Finding::NotAsked | Finding::Asked | Finding::Over => {}
        }
    }

    /// No alert can be shown any more, so nothing that is only for them is of any use.
    pub fn has_no_alerts(&mut self, turn: &mut Turn) {
        for kept in self.things.values_mut().filter(|kept| kept.how.for_alerts) {
            kept.stop(turn);
        }
    }

    /// Opens and begins what is due. What is only for the alerts waits without `for_alerts`.
    pub fn work(&mut self, for_alerts: bool, turn: &mut Turn) {
        if self.session.is_none() {
            return;
        }
        for kept in self.things.values_mut() {
            kept.open_if_due(self.id, turn);
        }
        self.begin_readings(for_alerts, turn);
    }

    /// The queue: the most urgent first, and among the equally urgent the one that waits longest.
    fn begin_readings(&mut self, for_alerts: bool, turn: &mut Turn) {
        let open = |kept: &&Kept| kept.reads.open.is_some();
        let beside = |kept: &&Kept| kept.rank != Rank::OnScreen;
        let mut all = self.things.values().filter(open).count();
        let mut others = self.things.values().filter(open).filter(beside).count();

        let mut queue: Vec<&mut Kept> = Vec::new();
        for kept in self.things.values_mut() {
            // One that has to wait for something else than the time isn't asked, or it would wake the keeper.
            if (for_alerts || !kept.how.for_alerts) && kept.is_reading_due(turn) {
                queue.push(kept);
            }
        }
        queue.sort_by_key(|kept| (kept.rank, kept.reads.owed));
        for kept in queue {
            let is_beside = beside(&&*kept);
            if all >= READINGS || (is_beside && others >= READINGS_BESIDE) {
                break;
            }
            all += 1;
            others += usize::from(is_beside);
            kept.begin_reading(self.id, turn);
        }
    }

    /// Notes since when the phone waits for an answer. To be called after everything that can begin or end a reading.
    pub fn note_the_wait(&mut self, now: Millis) {
        if self.session.is_some() {
            let mut things = self.things.values();
            let is_open = things.any(|kept| kept.reads.open.is_some());
            self.unanswered = is_open.then(|| self.unanswered.unwrap_or(now));
        }
    }

    /// Has the link checked when a question has had no answer for too long, and finds out whether the computer has been
    /// silent for too long. Nothing before `not_before` counts: the phone itself was away then.
    pub fn judge(&mut self, not_before: Millis, turn: &mut Turn) {
        if self.session.is_some()
            && let Some(asked) = self.waits_since()
            && turn.has_come(too_long(asked.max(self.checked), not_before))
        {
            self.check(turn);
            // If this one gets no answer, there is another one.
            turn.has_come(too_long(self.checked, not_before));
        }
        let silent_since = match (self.answers, self.session) {
            (Answers::No, _) => None,
            // The checks find out whether it's there.
            (_, Some(_)) if self.waits_since().is_some() => None,
            (Answers::NotYet(since), _) => Some(since),
            // Without an open reading there are no checks. When none gets through, nobody ever says anything.
            (_, Some(session)) => (!session.has_spoken).then_some(session.alive),
            // When the end of the session came, the ten seconds were over for a question that nobody had answered.
            (_, None) => {
                let asked = self.waits_since();
                let overdue = asked.filter(|asked| too_long(*asked, not_before) <= self.lost);
                Some(overdue.unwrap_or(self.lost))
            }
        };
        if silent_since.is_some_and(|since| turn.has_come(too_long(since, not_before))) {
            self.answers = Answers::No;
        }
    }

    /// Tells how the computer stands, if that has changed.
    ///
    /// When everything is closed, a restart stays as it was told, however long it takes: its time would be the only thing
    /// to wake up for, and nobody looks. The return finds out whether it's over.
    pub fn tell(&mut self, is_closed: bool, present: Option<Millis>, turn: &mut Turn) {
        if is_closed && self.restart.is_some() {
            return;
        }
        // Every thing is asked, because each may want to wake the keeper.
        let answers = self.answers == Answers::Yes;
        let restart = self.restart;
        let mut updating = restart.is_some_and(|restart| update_shows(restart.since, turn));
        for kept in self.things.values_mut() {
            updating |= kept.is_updating(answers, turn);
        }
        let away = self.away.and_then(|(why, since)| {
            Some(match why {
                Away::RemovedByComputer => Standing::Refused,
                Away::NotPaired => Standing::NotPaired,
                Away::AccountUnreachable => Standing::AccountUnreachable,
                Away::Failed => Standing::LinkFailed,
                Away::ClosedWithoutAnswer => {
                    if present.is_some_and(|at| {
                        turn.has_come(since.max(at).saturating_add(UNPAIR_HINT_AFTER))
                    }) {
                        Standing::MayBeUnpaired
                    } else {
                        return None;
                    }
                }
            })
        });
        let standing = if self.refused {
            Standing::Refused
        } else if let Some(away) = away {
            away
        } else if let Some(older) = self.too_old {
            Standing::TooOld(older)
        } else if updating {
            Standing::Updating
        } else {
            match self.answers {
                Answers::NotYet(_) | Answers::OnlyTheLink => Standing::Connecting,
                Answers::Yes => Standing::Answering,
                Answers::No => Standing::Silent,
            }
        };
        if self.told != Some(standing) {
            self.told = Some(standing);
            turn.act(Action::Stands(self.id, standing));
        }
    }
}

/// When a wait that has begun at this moment is too long. The time before `not_before` doesn't count.
fn too_long(since: Millis, not_before: Millis) -> Millis {
    since.max(not_before).saturating_add(SILENT_AFTER)
}
