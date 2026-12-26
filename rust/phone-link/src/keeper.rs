//! The state machine: takes an event, applies it, and then looks at what has to be done.

use std::collections::BTreeMap;

use crate::computer::Computer;
use crate::events::{Action, ComputerId, Event, LinkId, Millis, ReadingId, WatchId};
use crate::kept::Kept;
use crate::things::{Thing, Wanted};
use crate::turn::{MINUTE, SECOND, Turn};

/// After this time in the back everything is closed.
const OPEN_IN_THE_BACK: Millis = 30 * SECOND;

/// A return after a longer time than this is like a start: what the phone shows is old.
const LONG_AWAY: Millis = 5 * MINUTE;

/// A timer that is later than this wasn't late by itself: Android had stopped the app.
const LATE: Millis = SECOND;

/// Changes of the network are gathered for so long, and then each link is checked once. A network that is gone counts as gone
/// only after the same time.
///
/// Android reports a single hop as several changes in a row, and between Wi-Fi and mobile data it often names no network at all
/// for a moment (270 to 420 ms on a simulated Android 10). A page that said "no connection" for that moment would flicker. Each check of a link without a session starts a round of
/// attempts, and a computer takes only a dozen of them in a row from one address, so quick checks could lock the phone
/// out for a while.
const GATHERED: Millis = SECOND;

type Computers = BTreeMap<ComputerId, Computer>;

/// Where the app is.
#[derive(Clone, Copy, Debug)]
enum App {
    Front,
    /// In the back since a moment, with everything open until another.
    Back {
        since: Millis,
        close_at: Millis,
    },
    /// In the back since a moment, with everything closed. `None` before the app is in front for the first time.
    Closed {
        since: Option<Millis>,
    },
}

/// Decides what is watched, read and connected. See the [crate] for how it's used.
#[derive(Clone, Debug)]
pub struct Keeper {
    turn: Turn,
    app: App,
    /// The phone belongs to an account.
    signed_in: bool,
    /// The connection to the account's service is open.
    account: bool,
    /// The phone may show notifications.
    alerts: bool,
    /// The computers whose link stays when everything else is closed, from the last [`Event::Back`].
    keep: Vec<ComputerId>,
    /// Those of them that have to say where the Fonsos are, from the same event.
    find: Vec<ComputerId>,
    /// Since when the phone could hear anybody at all: the app is in front, and a network is there.
    present: Millis,
    /// The phone has no network, and the pages know it.
    offline: bool,
    /// When a network that has just gone counts as gone, if none has come by then.
    gone_at: Option<Millis>,
    /// When the links are to be checked, because the network has changed.
    check_at: Option<Millis>,
    /// When the app last came to the front, and all links were made or checked.
    returned: Option<Millis>,
    list: Vec<Wanted>,
    computers: Computers,
}

impl Keeper {
    /// A keeper that knows no computer. The app counts as in the back until the first [`Event::Front`].
    ///
    /// The seed decides by how much waits are shortened or lengthened. It should differ from phone to phone.
    pub fn new(seed: u64) -> Self {
        Self {
            turn: Turn::new(seed),
            app: App::Closed { since: None },
            signed_in: false,
            account: false,
            alerts: false,
            keep: Vec::new(),
            find: Vec::new(),
            present: Millis::MIN,
            offline: false,
            gone_at: None,
            check_at: None,
            returned: None,
            list: Vec::new(),
            computers: Computers::new(),
        }
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A time earlier than the last
    /// one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Millis) -> Vec<Action> {
        self.turn.now = self.turn.now.max(now);
        self.turn.wake = None;
        self.take(event);
        self.settle();
        std::mem::take(&mut self.turn.actions)
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. `None` if there is nothing to wait
    /// for. Every call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// Only writes down what is true now. What follows from it is decided in [`settle`](Self::settle), so no rule has
    /// to be written once for each event that can lead to it.
    fn take(&mut self, event: Event) {
        let turn = &mut self.turn;
        let now = turn.now;
        let computers = &mut self.computers;
        match event {
            Event::Paired(paired) => {
                computers.retain(|id, computer| {
                    let stays = paired.contains(id);
                    if !stays {
                        computer.disconnect(turn);
                    }
                    stays
                });
                for id in paired {
                    computers
                        .entry(id)
                        .or_insert_with(|| Computer::new(id, now));
                }
            }
            Event::SignedIn(signed_in) => self.signed_in = signed_in,
            Event::Wanted(list) => self.list = list,
            Event::ConnectAnew(id) => {
                if let Some(computer) = computers.get_mut(&id) {
                    computer.begins_anew(turn);
                }
            }
            Event::Alerts(alerts) => {
                self.alerts = alerts;
                if !alerts {
                    for computer in computers.values_mut() {
                        computer.has_no_alerts(turn);
                    }
                }
            }
            Event::Front => self.front(),
            Event::Back { keep, find } => {
                self.keep = keep;
                self.find = find;
                if let App::Front = self.app {
                    self.app = App::Back {
                        since: now,
                        close_at: now.saturating_add(OPEN_IN_THE_BACK),
                    };
                    turn.act(Action::Save);
                }
            }
            Event::NetworkChanged => self.network_changed(),
            Event::NetworkGone => {
                if !self.offline {
                    self.gone_at.get_or_insert(now.saturating_add(GATHERED));
                    self.check_at = None;
                }
            }

            Event::SessionUp(link) => {
                if let Some(computer) = by_link(computers, link) {
                    computer.session_up(now);
                }
            }
            Event::SessionDown(link) => {
                if let Some(computer) = by_link(computers, link) {
                    computer.session_down(now);
                }
            }
            Event::Restarting(link) => {
                if let Some(computer) = by_link(computers, link) {
                    computer.restarts(now);
                }
            }
            Event::LinkAlive(link) => {
                if let Some(computer) = by_link(computers, link) {
                    computer.link_alive(self.present, now);
                }
            }
            Event::LinkRefused(link) => {
                if let Some(computer) = by_link(computers, link) {
                    computer.link_refused(turn);
                }
            }
            Event::LinkAway(link, reason) => {
                if let Some(computer) = by_link(computers, link) {
                    computer.link_away(reason, now);
                }
            }
            Event::PhoneSlept => {
                for computer in computers.values_mut() {
                    computer.reset_unpair_hint(now);
                }
            }
            Event::NoCommonVersion(link, older) => {
                if let Some(computer) = by_link(computers, link) {
                    computer.too_old = Some(older);
                }
            }
            Event::OperationsChanged(link) => {
                if let Some(computer) = by_link(computers, link) {
                    computer.operations_changed();
                }
            }

            Event::Notice(watch) => {
                if let Some(kept) = heard_on(computers, watch) {
                    kept.noticed(turn);
                }
            }
            Event::NothingNew(watch) => {
                if let Some(kept) = heard_on(computers, watch) {
                    kept.has_nothing_new(turn);
                }
            }
            Event::UnreadableNotice(watch) => {
                if let Some(kept) = heard_on(computers, watch) {
                    kept.noticed_unreadable(turn);
                }
            }
            Event::WatchEnded(watch, end) => {
                if let Some((computer, thing)) = by_watch(computers, watch) {
                    computer.watch_ended(thing, end, turn);
                }
            }

            Event::NothingToWatch(watch) => {
                // Nothing was sent, so this is no sign of life.
                if let Some((computer, thing)) = by_watch(computers, watch)
                    && let Some(kept) = computer.things.get_mut(&thing)
                {
                    kept.had_nothing_to_watch();
                }
            }
            Event::WatchAnew(computer, thing) => {
                let computer = computers.get_mut(&computer);
                if let Some(kept) = computer.and_then(|computer| computer.things.get_mut(&thing)) {
                    kept.watch_anew(turn);
                }
            }

            Event::MustRead(computer, thing) => {
                let computer = computers.get_mut(&computer);
                if let Some(kept) = computer.and_then(|computer| computer.things.get_mut(&thing)) {
                    kept.must_be_read(turn);
                }
            }
            Event::Answered(reading) => {
                if let Some(kept) = heard_from(computers, reading) {
                    kept.answered(now);
                }
            }
            Event::AnsweredInPart(reading) => {
                if let Some(kept) = heard_from(computers, reading) {
                    kept.answered_in_part(reading, turn);
                }
            }
            Event::Refused(reading, refusal) => {
                // An answer with an error is an answer: the computer is there.
                if let Some(kept) = heard_from(computers, reading) {
                    kept.refused(refusal, turn);
                }
            }
            Event::Failed(reading) => {
                if let Some((computer, thing)) = by_reading(computers, reading)
                    && let Some(kept) = computer.things.get_mut(&thing)
                {
                    kept.reads.failed(turn);
                }
            }
            Event::TooSlow(reading) => {
                // Nothing has come, so this is no sign of life.
                if let Some((computer, thing)) = by_reading(computers, reading)
                    && let Some(kept) = computer.things.get_mut(&thing)
                {
                    kept.reads.too_slow(now);
                }
            }
            Event::NothingToRead(reading) => {
                // Nothing was sent, so this is neither a sign of life nor a failure.
                if let Some((computer, thing)) = by_reading(computers, reading)
                    && let Some(kept) = computer.things.get_mut(&thing)
                {
                    kept.reads.had_nothing_to_ask();
                }
            }

            Event::Heard(computer) => {
                if let Some(computer) = computers.get_mut(&computer) {
                    computer.heard_elsewhere();
                }
            }
            Event::Waits(computer) => {
                if let Some(computer) = computers.get_mut(&computer) {
                    computer.waits_elsewhere(now);
                }
            }

            Event::Tick => {}
        }
    }

    fn front(&mut self) {
        let now = self.turn.now;
        let since = match self.app {
            App::Front => return,
            App::Back { since, .. } => Some(since),
            App::Closed { since } => since,
        };
        let was_long = since.is_some_and(|since| now.saturating_sub(since) > LONG_AWAY);
        self.app = App::Front;
        self.present = now;
        self.returned = Some(now);
        for computer in self.computers.values_mut() {
            computer.is_in_front();
            if was_long {
                computer.was_away(now);
            }
        }
        self.try_everything();
    }

    fn network_changed(&mut self) {
        let now = self.turn.now;
        let was_between_two = self.gone_at.take().is_some();
        let is_back = std::mem::replace(&mut self.offline, false);
        if is_back {
            self.turn.act(Action::Offline(false));
            self.present = now;
            for computer in self.computers.values_mut() {
                computer.is_forgiven(now);
            }
        }
        // The return to the front has just tried everything. Without a network it did so in vain.
        let has_just_returned = self
            .returned
            .is_some_and(|at| now < at.saturating_add(GATHERED));
        if is_back || was_between_two || !has_just_returned {
            self.check_at.get_or_insert(now.saturating_add(GATHERED));
        }
    }

    /// Checks the account connection and every link, and gives everything that didn't work another chance.
    fn try_everything(&mut self) {
        self.check_at = None;
        if self.account {
            self.turn.act(Action::CheckAccount);
        }
        for computer in self.computers.values_mut() {
            computer.check(&mut self.turn);
            computer.try_again(&mut self.turn);
        }
    }

    /// Looks at everything and does what is due. A second look at the same moment finds nothing.
    fn settle(&mut self) {
        if self.gone_at.is_some_and(|at| self.turn.has_come(at)) {
            self.gone_at = None;
            self.offline = true;
            self.turn.act(Action::Offline(true));
        }
        if self.check_at.is_some_and(|at| self.turn.has_come(at)) {
            self.try_everything();
        }
        let is_working = self.is_working();
        let is_closed = matches!(self.app, App::Closed { .. });
        let for_alerts = self.alerts && matches!(self.app, App::Front);
        let has_account = self.signed_in && (!is_closed || self.keeps_a_link());
        if has_account && !self.account {
            self.account = true;
            self.turn.act(Action::Account(true));
        }
        let turn = &mut self.turn;
        for (id, computer) in &mut self.computers {
            // A link needs the account: the way over the relay leads through it.
            if self.signed_in && (!is_closed || self.keep.contains(id)) {
                computer.connect(turn);
            } else {
                computer.disconnect(turn);
            }
            if is_closed {
                computer.rest(self.find.contains(id), turn);
            } else {
                computer.choose(&self.list, turn);
            }
            if is_working {
                computer.work(for_alerts, turn);
            }
            computer.note_the_wait(turn.now);
            // Nobody looks while the app is in the back, and Android may stop it there for any time. So no silence
            // counts that wasn't in front, and none has to be looked into.
            if let App::Front = self.app {
                computer.judge(self.present, turn);
            }
            let present = matches!(self.app, App::Front).then_some(self.present);
            computer.tell(is_closed, present, turn);
        }
        if self.account && !has_account {
            self.account = false;
            self.turn.act(Action::Account(false));
        }
    }

    /// Whether a computer that is needed in the back can have a link.
    fn keeps_a_link(&self) -> bool {
        let mut kept = self.keep.iter().filter_map(|id| self.computers.get(id));
        kept.any(|computer| !computer.refused)
    }

    /// Whether new things may begin. Closes everything when its time in the back is over.
    fn is_working(&mut self) -> bool {
        let App::Back { since, close_at } = self.app else {
            return matches!(self.app, App::Front);
        };
        let now = self.turn.now;
        if !self.turn.has_come(close_at) {
            return now < since.saturating_add(OPEN_IN_THE_BACK);
        }
        if now > close_at.saturating_add(LATE) {
            // The app was stopped and goes on. Most often that's because the person has come back, and the news of that
            // is right behind. Closing now would mean to open everything again a moment later.
            let close_at = now.saturating_add(LATE);
            self.turn.has_come(close_at);
            self.app = App::Back { since, close_at };
        } else {
            self.app = App::Closed { since: Some(since) };
        }
        false
    }
}

fn by_link(computers: &mut Computers, link: LinkId) -> Option<&mut Computer> {
    computers
        .values_mut()
        .find(|computer| computer.link == Some(link))
}

fn by_watch(computers: &mut Computers, watch: WatchId) -> Option<(&mut Computer, Thing)> {
    find(computers, |kept| kept.watch() == Some(watch))
}

fn by_reading(computers: &mut Computers, reading: ReadingId) -> Option<(&mut Computer, Thing)> {
    find(computers, |kept| kept.reading() == Some(reading))
}

fn find(
    computers: &mut Computers,
    is_it: impl Fn(&Kept) -> bool,
) -> Option<(&mut Computer, Thing)> {
    computers.values_mut().find_map(|computer| {
        let thing = computer.things.values().find(|kept| is_it(kept))?.thing;
        Some((computer, thing))
    })
}

/// The thing of this watch. Its service has just said something, and that is noted for the computer.
fn heard_on(computers: &mut Computers, watch: WatchId) -> Option<&mut Kept> {
    let (computer, thing) = by_watch(computers, watch)?;
    computer.heard();
    computer.things.get_mut(&thing)
}

/// The thing of this reading. Its service has just answered, and that is noted for the computer.
fn heard_from(computers: &mut Computers, reading: ReadingId) -> Option<&mut Kept> {
    let (computer, thing) = by_reading(computers, reading)?;
    computer.heard();
    computer.things.get_mut(&thing)
}
