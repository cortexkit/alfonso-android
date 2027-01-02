//! Updating several computers one after the other, with one signature of the person.
//!
//! What may begin when, `all-computers` decides, from what the computers say about themselves and from what its [`Run`] remembers. Here stands
//! what it can't know: what the person has seen and signed, who gets that, and in which order things are written down and sent.
//!
//! | Step | What happens |
//! |---|---|
//! | The sheet | It has a number for what would be signed. A press with an older number signs nothing. |
//! | The signature | One for all ticked computers. Each of them gets it at once, for ten minutes at most, and always the same one. |
//! | Asking | Nothing begins before each computer has answered and was read anew, is gone, or asks for permission on its own screen. |
//! | The run | One computer begins when the shared rules name it. |
//! | After a start of the app | The run goes on as it was written down. |
//!
//! **Nothing leaves the phone before the run is written down with it.** So the order to write stands directly in front of every yes and every
//! start: a write that fails holds back only the one change behind it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use all_computers::{
    ComputerName, Next, Offer, Reach, Run, RunLine, RunState, Seen, Stand, StartEnd, Then, Tick,
    offers_all, refused, ticks, where_it_stands, words,
};
use phone_views::{ComputerKey, Millis, Now, Reach as Answers};
use sentences::{Filling, Language, Of, Sentence};
use serde::{Deserialize, Serialize};

use super::{About, Computers, One, called};
use crate::events::{
    At, Became, ChangeId, Offered, OnUpdate, Order, QuestionId, SignId, Signed, Signs, SignsAs,
};
use crate::notes::served;
use crate::page::{NotStored, TickRow, UpdateSheet, UpdatesAll, UpdatesPage};

const SECOND: Millis = 1_000;
const MINUTE: Millis = 60 * SECOND;

/// A computer takes what was signed only for so long.
const SIGNED_COUNTS: Millis = 10 * MINUTE;
/// A computer that is there and says nothing to what was signed holds up the others for no longer.
const HOLDS_UP: Millis = 30 * SECOND;
/// So long after a start has ended, the same computer isn't told again to begin.
const START_AGAIN: Millis = 10 * SECOND;
/// A computer whose connection stands and that has said nothing for so long counts as off.
pub(super) const SILENT: Millis = 3 * MINUTE;
/// What a computer of the run has said counts for so long as what it is now. One that hangs sends no news either, and the next one mustn't begin on an
/// older word of it. Each of them is asked every minute at least.
const IS_CURRENT: Millis = 90 * SECOND;
/// For a little longer than the shared rules take a lost connection for the restart that belongs to an update.
const STILL_RESTARTS: Millis = 6 * MINUTE;
/// So long after it was confirmed a run is over, whatever has become of it.
const RUN_LASTS: Millis = 180 * MINUTE;
/// The pauses before something is sent once more. Each is twice as long as the one before.
const FIRST_PAUSE: Millis = 2 * SECOND;
const LONGEST_PAUSE: Millis = 30 * SECOND;
/// A computer waiting for permission can take the same yes once somebody has allowed the phone there.
const ALLOW_PAUSE: Millis = 10 * SECOND;
/// One signature is for so many computers at most.
const MOST: usize = 32;
/// The service for paired devices couldn't pass it on, or has got no answer. So nobody knows whether it has arrived.
const NOT_READY: &str = "not_ready";
/// The codes with which computers refuse something are short. A longer one means nothing here, and it doesn't get into the storage.
const LONGEST_CODE: usize = 64;

fn known(code: &str) -> &str {
    Some(code)
        .filter(|code| code.len() <= LONGEST_CODE)
        .unwrap_or_default()
}

fn pause(tries: u32) -> Millis {
    (FIRST_PAUSE << tries.min(8)).min(LONGEST_PAUSE)
}

/// What is known of the sheet, of what was signed and of the run.
#[derive(Debug, Default)]
pub(super) struct Updating {
    /// By which name the computers know this phone.
    me: Option<Arc<str>>,
    has_begun: bool,
    /// Every number that is given out here comes from this count.
    last: u64,
    sheet: Option<SheetIs>,
    /// The newest press is last. Earlier ones keep only computers waiting for permission on their own screen.
    presses: Vec<Press>,
    run: Option<Mine>,
    /// The storage has said whether an earlier start of the app has left a run.
    was_found: bool,
    /// What only this start of the app knows about the starts of the run.
    starts: BTreeMap<ComputerKey, StartIs>,
    /// Those of the run that were unpaired since it has begun. Paired again, such a computer is another one for it: the run ends as if it were still
    /// missing, and doesn't go on there.
    lost: BTreeSet<ComputerKey>,
    /// The run is confirmed, and the computers haven't all said yet whether they have taken that.
    is_asking: bool,
    /// The lines of a run that is over, as they stood there last. Nobody looks at that run again, whatever happens at its computers.
    ended: Vec<RunLine>,
    /// Something was written down that can't be read, at this moment. It can be a run in which a computer is at work, so no new one begins
    /// before every run from then is over.
    unreadable: Option<Millis>,
    /// Nothing goes on in it at the moment, and the person needn't say anything to it here.
    is_idle: bool,
    /// The page with the updates was left just now.
    is_left: bool,
    /// The person has left the page while nothing was going on, so the page looks as always again. Somebody who was off can still come back and
    /// get its turn, and then the lines are back, too.
    is_hidden: bool,
    question: Option<Question>,
    not_stored: Option<NotStored>,
    /// When all of this was looked at last, on the steady clock and by the time of day.
    looked_at: Millis,
    looked_at_real: Millis,
}

/// The run, and the name by which the computers knew this phone when the person confirmed it.
#[derive(Debug)]
struct Mine {
    by: Arc<str>,
    run: Run,
}

/// The same as it's written down. No name of a computer is in it, and nothing that was signed. What stands around the run can be read also when the
/// run itself is from another version of the app.
#[derive(Serialize, Deserialize)]
struct Kept<'a> {
    /// The run has it, too, but tells nobody, and a run in another name has to be found out after a start of the app.
    #[serde(borrow)]
    by: std::borrow::Cow<'a, str>,
    /// When it was written.
    at_ms: Millis,
    run: String,
}

/// The starts of one computer.
#[derive(Debug, Default)]
struct StartIs {
    /// The one that is on its way.
    out: Option<StartOut>,
    /// Only an answer to a later question says how the computer is since the start.
    after: u64,
    ended_at: Option<Millis>,
}

#[derive(Debug)]
struct StartOut {
    id: ChangeId,
    plan: String,
    /// The run as if this start had never been, with everything else that has happened since.
    before: Run,
}

/// The question whether the next one begins all the same, as it stands on the page.
#[derive(Debug)]
struct Question {
    /// Another one for another question.
    stamp: u64,
    /// What stands there about the one in the way.
    line: RunLine,
    then: String,
}

/// To what something that the person confirms now would belong.
enum Joins {
    ANewRun,
    /// The run that there is. With ids, only these are asked for.
    TheRun(Option<Vec<String>>),
}

/// What the shared rules say, and whether every computer of the run that's there has said how it is now. Before that they only wait.
struct Stands {
    stand: Stand,
    is_known: bool,
}

impl Stands {
    fn waits_for_permission(&self, computer: &ComputerKey) -> bool {
        self.stand
            .lines
            .iter()
            .any(|line| line.id == computer.as_str() && line.state == RunState::AllowThere)
    }
}

/// The sheet in which computers are ticked.
#[derive(Debug)]
struct SheetIs {
    id: u64,
    stamp: u64,
    /// Those that the person wants, also while one can't be updated.
    ticked: Vec<ComputerKey>,
    /// What a press signs.
    signs: Vec<Row>,
    couldnt_sign: bool,
}

/// What the person has pressed for.
#[derive(Debug)]
struct Press {
    id: SignId,
    rows: Vec<Row>,
    issued_at_ms: Millis,
    /// From then on no computer takes it any more.
    until: Millis,
    signed_at: Millis,
    is_signed: bool,
    /// Nobody has the signature any more.
    is_forgotten: bool,
}

/// One computer in it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    signs: Signs,
    /// The fingerprint of the phone's key.
    key: Arc<str>,
    pairing: u32,
    state: RowIs,
    was_refused: bool,
    awaits_permission: bool,
    tries: u32,
    again_at: Millis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowIs {
    /// It has to get what was signed.
    Waits,
    Out(ChangeId),
    /// It has answered, or it's given up. Now it has to be read anew.
    AwaitsNews,
    Settled,
}

impl Mine {
    fn kept(&self, at_ms: Millis) -> Option<Vec<u8>> {
        let kept = Kept {
            by: (&*self.by).into(),
            at_ms,
            run: self.run.to_kept(),
        };
        serde_json::to_vec(&kept).ok()
    }

    /// If it can't be read, the error says when it was written, as far as at least that can be read.
    fn from_kept(value: &[u8]) -> Result<Self, Option<Millis>> {
        let kept: Kept<'_> = serde_json::from_slice(value).map_err(|_| None)?;
        Ok(Self {
            by: kept.by.into(),
            run: Run::from_kept(&kept.run).ok_or(Some(kept.at_ms))?,
        })
    }
}

impl Updating {
    /// What the last start of the app has left is asked for once.
    pub(super) fn begins(&mut self, time: Now, orders: &mut Vec<Order>) {
        (self.looked_at, self.looked_at_real) = (time.steady, time.real);
        if !std::mem::replace(&mut self.has_begun, true) {
            orders.push(Order::FindRun);
        }
    }

    pub(super) fn is_called(&self) -> bool {
        self.me.is_some()
    }

    pub(super) fn found_run(&mut self, value: Option<&[u8]>, orders: &mut Vec<Order>) {
        if std::mem::replace(&mut self.was_found, true) {
            return;
        }
        match value.map(Mine::from_kept) {
            Some(Ok(mine)) => self.run = Some(mine),
            Some(Err(at)) => {
                self.unreadable = Some(at.unwrap_or(self.looked_at_real));
                if at.is_none() {
                    // The next start of the app counts from now, too, and not from its own beginning.
                    let kept = Kept {
                        by: Default::default(),
                        at_ms: self.looked_at_real,
                        run: String::new(),
                    };
                    orders.push(Order::KeepRun(serde_json::to_vec(&kept).ok()));
                }
            }
            None => {}
        }
        self.drops_the_run_of_another(orders);
    }

    /// Another account, or another name of this phone at the computers, has nothing of a run.
    fn drops_the_run_of_another(&mut self, orders: &mut Vec<Order>) {
        let Some(me) = &self.me else { return };
        if self.run.as_ref().is_some_and(|mine| mine.by != *me) {
            orders.push(Order::KeepRun(None));
            self.forgets_the_run();
        }
    }

    /// What can't be read is taken away once it can't matter any more. This phone's clock can also have been set back since.
    fn forgets_what_is_unreadable(&mut self, real: Millis, orders: &mut Vec<Order>) {
        let is_old = |at: &mut Millis| real.saturating_sub(*at).unsigned_abs() >= RUN_LASTS as u64;
        if self.unreadable.take_if(is_old).is_some() {
            orders.push(Order::KeepRun(None));
        }
    }

    /// The person has seen how it has ended, or sees it now.
    fn ends_the_run(&mut self, lines: Vec<RunLine>, orders: &mut Vec<Order>) {
        orders.push(Order::KeepRun(None));
        let was_left = self.is_hidden || self.is_left;
        self.forgets_the_run();
        self.is_left = false;
        if !was_left {
            self.ended = lines;
        }
    }

    /// The person does something by which the storage may have room again, or they want to see whether it has.
    pub(super) fn may_store_again(&mut self) {
        self.not_stored = None;
    }

    fn last_look(&self) -> Now {
        Now {
            steady: self.looked_at,
            real: self.looked_at_real,
        }
    }

    fn number(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    fn is_signing(&self) -> bool {
        self.presses.last().is_some_and(|press| !press.is_signed)
    }

    /// Only once it's known that it's a run in the name that this phone has now.
    fn run(&self) -> Option<&Run> {
        let mine = self.run.as_ref()?;
        (self.me.as_ref() == Some(&mine.by)).then_some(&mine.run)
    }

    fn in_run(&self, computer: &ComputerKey) -> Option<&str> {
        let mut all = self.run()?.computers();
        all.find_map(|(id, plan)| (id == computer.as_str()).then_some(plan))
    }

    fn row(&self, computer: &ComputerKey) -> Option<&Row> {
        self.presses
            .iter()
            .filter(|press| press.is_signed)
            .flat_map(|press| &press.rows)
            .find(|row| row.signs.computer == *computer)
    }

    /// A standing we already asked for can make the next retry due sooner, without asking for more standings.
    pub(super) fn was_allowed(&mut self, computer: &ComputerKey, now: Millis) {
        let mut rows = self
            .presses
            .iter_mut()
            .filter(|press| press.is_signed)
            .flat_map(|press| &mut press.rows);
        if let Some(row) = rows.find(|row| row.signs.computer == *computer)
            && row.awaits_permission
            && row.state == RowIs::Waits
        {
            row.again_at = now;
        }
    }

    /// Nothing of it is left here. What is written down stays.
    fn forgets_the_run(&mut self) {
        (self.run, self.question) = (None, None);
        (self.is_asking, self.is_idle, self.is_hidden) = (false, false, false);
        self.starts.clear();
        self.lost.clear();
        self.ended.clear();
    }

    /// This computer was unpaired, and perhaps it's paired again already.
    pub(super) fn loses(&mut self, computer: &ComputerKey) {
        if self.in_run(computer).is_some() {
            self.lost.insert(computer.clone());
        }
    }

    fn stores(&self, orders: &mut Vec<Order>) {
        if let Some(mine) = &self.run {
            orders.push(Order::KeepRun(mine.kept(self.looked_at_real)));
        }
    }

    /// Something has happened to the run. It counts for a start that's on its way, too, also if that turns out never to have left.
    fn happens(&mut self, what: impl Fn(&Run) -> Run) -> bool {
        let Some(mine) = &mut self.run else {
            return false;
        };
        let now = what(&mine.run);
        for out in self.starts.values_mut().filter_map(|its| its.out.as_mut()) {
            out.before = what(&out.before);
        }
        let is_new = now != mine.run;
        mine.run = now;
        is_new
    }

    fn changes_the_run(&mut self, orders: &mut Vec<Order>, what: impl Fn(&Run) -> Run) {
        if self.happens(what) {
            self.stores(orders);
        }
    }

    /// The question on the page follows what the run wants to know.
    fn asks(&mut self, stand: &Stand) {
        let Next::AskToGoOn { about, then } = &stand.next else {
            self.question = None;
            return;
        };
        let Some(line) = stand.lines.iter().find(|line| line.id == *about) else {
            return;
        };
        // Since when it's gone doesn't stand in the question.
        let is_away = |line: &RunLine| matches!(line.state, RunState::Away { .. });
        let is_the_same = self.question.as_ref().is_some_and(|its| {
            let is_about_the_same = its.line.id == line.id && its.then == *then;
            let both_are_away = is_away(&its.line) && is_away(line);
            is_about_the_same && (both_are_away || its.line.state == line.state)
        });
        if !is_the_same {
            self.question = Some(Question {
                stamp: self.number(),
                line: line.clone(),
                then: then.clone(),
            });
        }
    }

    /// The computer has told of itself. Every time, the run hears of it, and it's only written down when that has changed something.
    pub(super) fn was_read(
        &mut self,
        computer: &ComputerKey,
        question: QuestionId,
        orders: &mut Vec<Order>,
    ) {
        let after = self.starts.get(computer).map_or(0, |its| its.after);
        if question.0 > after {
            self.changes_the_run(orders, |run| run.read_anew(computer.as_str()));
        }
    }

    fn forgets_signatures(&mut self, orders: &mut Vec<Order>) {
        for press in &mut self.presses {
            press.forgets_signature(orders);
        }
    }
}

impl Press {
    /// The signature isn't needed any more, or mustn't be used any more.
    fn forgets_signature(&mut self, orders: &mut Vec<Order>) {
        if self.is_signed && !std::mem::replace(&mut self.is_forgotten, true) {
            orders.push(Order::ForgetSigned(self.id));
        }
    }
}

impl One {
    /// Everybody can tell that it isn't there, and not only that it's being looked for.
    pub(super) fn is_known_to_be_off(&self) -> bool {
        match self.its.reach {
            Answers::Silent { .. }
            | Answers::Refused { .. }
            | Answers::NotPaired { .. }
            | Answers::TooOld { .. } => true,
            Answers::Answering | Answers::Updating | Answers::Connecting { .. } => false,
        }
    }

    /// Nothing more can be learned of it now: it has told of itself in this session, can't do that, or is off.
    fn is_known(&self) -> bool {
        let link = self.its.link.as_ref().map(|link| link.read);
        self.told.is_some()
            || self.is_too_old
            || self.is_known_to_be_off()
            || matches!(link, Some(Offered::TooOld | Offered::SwitchedOff))
    }

    /// How the shared rules see it in a run, where more hangs on it than on a page: whether the next computer begins.
    fn reach_in_a_run(&self, time: Now) -> Reach {
        let is_looked_for = matches!(self.its.reach, Answers::Connecting { .. })
            && self.its.link.is_none()
            && !self.reach_is_known;
        // Nobody knows yet whether it's off. Its line would say for a moment that it is.
        let reach = match is_looked_for {
            true => Reach::Connected,
            false => self.reach(),
        };
        let silent = self
            .silent_since(time)
            .filter(|_| reach == Reach::Connected);
        silent.map_or(reach, |since| Reach::Off {
            since_ms: Some(since),
        })
    }

    /// By the time of day, if it has said nothing for so long that it counts as off, although its connection stands.
    fn silent_since(&self, time: Now) -> Option<Millis> {
        let silence = time.steady.saturating_sub(self.quiet_since);
        let heard_last = || self.its.last_answer();
        (silence >= SILENT)
            .then(|| heard_last().unwrap_or_else(|| time.real.saturating_sub(silence)))
    }

    /// Whether this phone may update it isn't known yet, and it will be in a moment: a new session says one thing after the other. Without that, the
    /// shared rules take it for a computer that can't be updated, and a run that could go on with it would be over.
    fn is_settling(&self, now: Millis) -> bool {
        let Some(link) = self.its.link.as_ref() else {
            return false;
        };
        let can_still_say = link.update == Offered::NotKnownYet
            || link.update == Offered::Yes
                && match link.standing {
                    Offered::NotKnownYet => true,
                    Offered::Yes => link.signs.is_none() || self.counts.is_none(),
                    Offered::TooOld | Offered::SwitchedOff => false,
                };
        // It can also stay like that, when its services don't come up or the phone has lost its key.
        can_still_say && now.saturating_sub(self.session_since) < SILENT
    }

    /// In which session it can be told something about an update.
    fn update_session(&self) -> Option<u64> {
        let link = self.its.link.as_ref()?;
        (link.update == Offered::Yes && self.its.is_there()).then_some(link.session)
    }

    fn signs(&self) -> Option<&SignsAs> {
        self.its.link.as_ref()?.signs.as_ref()
    }
}

impl Row {
    /// Whether the computer still knows this phone by what was signed. `None` while nobody can say it.
    fn still_fits(&self, one: &One) -> Option<bool> {
        let signs = one.signs()?;
        Some(signs.key == self.key && signs.pairing_id == self.signs.pairing_id)
    }

    fn needs_signature(&self) -> bool {
        matches!(self.state, RowIs::Waits | RowIs::Out(_))
    }
}

fn computer_name(one: &One) -> ComputerName {
    ComputerName {
        id: one.its.key.as_str().to_owned(),
        name: called(&one.its),
    }
}

/// The names as a list: "Birch and Oak server".
fn names(language: Language, computers: &[ComputerName]) -> Sentence {
    let names = computers.iter().map(|one| one.name.as_str());
    let pieces = Filling::names(language, names, Of::Computer);
    Sentence {
        language,
        pieces: pieces
            .map(|names| names.pieces().to_vec())
            .unwrap_or_default(),
    }
}

impl Computers {
    // For the reading

    /// Computers are being updated, or the next one waits for something.
    pub(super) fn is_running(&self) -> bool {
        self.updating.run().is_some()
    }

    pub(super) fn is_in_the_run(&self, one: &One) -> bool {
        self.is_running() && self.updating.in_run(&one.its.key).is_some()
    }

    // What has happened

    pub(super) fn is_called(&mut self, name: Option<Arc<str>>, orders: &mut Vec<Order>) {
        let is_another = |me: &Arc<str>| name.as_ref().is_some_and(|name| name != me);
        if self.updating.me.as_ref().is_some_and(is_another) {
            // Everything was confirmed in another name.
            self.closes_the_sheet(orders);
            self.updating.forgets_signatures(orders);
            self.updating.presses.clear();
            self.updating.is_asking = false;
            self.updating.ended.clear();
        }
        if name.is_some() {
            self.updating.me = name;
            self.updating.drops_the_run_of_another(orders);
        }
    }

    /// What a computer has said before tells nothing any more of how it is now: another app was in front, perhaps for hours.
    pub(super) fn comes_to_the_front(&mut self, now: Millis) {
        self.front_after = self.last_question;
        for at in 0..self.all.len() {
            let is_in_the_run = self.is_in_the_run(&self.all[at]);
            let (last, one) = (self.last_question, &mut self.all[at]);
            (one.is_current, one.quiet_since) = (false, now);
            one.reach_is_known = one.is_known_to_be_off();
            if is_in_the_run {
                one.needs_news(last, now);
            }
        }
    }

    /// No yes leaves a phone that was locked since. Whoever opens it again may be somebody else.
    pub(super) fn is_locked(&mut self, orders: &mut Vec<Order>) {
        self.ends_the_check(orders);
        for press in &self.updating.presses {
            for row in &press.rows {
                if let RowIs::Out(id) = row.state {
                    orders.push(Order::TakeBack(id));
                }
            }
        }
        self.updating.forgets_signatures(orders);
    }

    /// The run is shown, and something in it goes on.
    pub(super) fn is_watched(&self) -> bool {
        self.is_running() && !self.updating.is_idle
    }

    pub(super) fn updates_have_come(&mut self) {
        self.updating.is_left = false;
    }

    /// The page with the updates isn't in front any more.
    pub(super) fn updates_are_left(&mut self, orders: &mut Vec<Order>) {
        self.closes_the_sheet(orders);
        self.updating.is_left = true;
        self.updating.ended.clear();
    }

    fn ends_the_check(&mut self, orders: &mut Vec<Order>) {
        if self.updating.is_signing()
            && let Some(press) = self.updating.presses.pop()
        {
            orders.push(Order::EndSign(press.id));
        }
    }

    fn closes_the_sheet(&mut self, orders: &mut Vec<Order>) {
        self.ends_the_check(orders);
        self.updating.sheet = None;
    }

    pub(super) fn person_updates(&mut self, what: OnUpdate, time: Now, orders: &mut Vec<Order>) {
        match what {
            OnUpdate::Opens => self.opens_the_sheet(time),
            OnUpdate::Ticks {
                sheet,
                computer,
                is_ticked,
            } => {
                let is_signing = self.updating.is_signing();
                let its = self.updating.sheet.as_mut();
                if let Some(its) = its.filter(|its| its.id == sheet && !is_signing) {
                    its.ticked.retain(|one| *one != computer);
                    if is_ticked {
                        its.ticked.push(computer);
                    }
                }
            }
            OnUpdate::Presses { sheet, stamp } => self.signs(sheet, stamp, time, orders),
            OnUpdate::Cancels(sheet) => {
                if self
                    .updating
                    .sheet
                    .as_ref()
                    .is_some_and(|its| its.id == sheet)
                {
                    self.closes_the_sheet(orders);
                }
            }
            OnUpdate::GoesOn { about, then, stamp } => {
                let question = self.updating.question.as_ref().filter(|its| {
                    let is_about = (its.line.id.as_str(), its.then.as_str());
                    its.stamp == stamp && is_about == (about.as_str(), then.as_str())
                });
                // What the person knows is what stood there, also when the computer says something else by now.
                if let Some(line) = question.map(|its| its.line.clone()) {
                    self.updating
                        .changes_the_run(orders, |run| run.goes_on(&line));
                }
            }
        }
    }

    // The sheet

    /// Whether something that the person confirms now could be updated, and with which others. `None` as long as something is under way: until then
    /// nothing more can be confirmed.
    fn can_confirm(&self, time: Now) -> Option<Joins> {
        let updating = &self.updating;
        let is_unknown = !updating.was_found || updating.unreadable.is_some();
        if is_unknown || self.all.is_empty() || updating.is_asking {
            return None;
        }
        if updating.run().is_none() {
            return Some(Joins::ANewRun);
        }
        match self.stand(time)?.stand.next {
            Next::Done | Next::AskToGoOn { .. } => Some(Joins::TheRun(None)),
            Next::AskAgain { ids, .. } => Some(Joins::TheRun(Some(ids))),
            Next::Over => Some(Joins::ANewRun),
            Next::Start(_) | Next::Wait => None,
        }
    }

    /// The computers as the sheet has them. One of the run that says nothing any more can't be ticked: it counts as off in the run, and it can be at
    /// work there, which a new confirmation would make the run forget.
    fn seen_in_the_sheet<'a>(&'a self, names: &'a [String]) -> Vec<Seen<'a>> {
        let time = self.updating.last_look();
        let mut seen = self.seen(names);
        for (its, one) in seen.iter_mut().zip(&self.all) {
            let silent = one.silent_since(time).filter(|_| self.is_in_the_run(one));
            if let (Some(since), Reach::Connected) = (silent, its.reach) {
                its.reach = Reach::Off {
                    since_ms: Some(since),
                };
            }
        }
        seen
    }

    /// The button that opens the sheet for all computers, if it's offered.
    ///
    /// For a button that's also there when only one computer has updates, take `all_computers::opens` here, with `words::open`. The title of the
    /// sheet is `words::open_title` then.
    fn button_for_all(&self, seen: &[Seen<'_>]) -> Option<Sentence> {
        offers_all(seen).then(|| words::update_all(self.language))
    }

    /// With which computers ticked the sheet would open now. `None` if there's no button for it.
    fn sheet_would_tick(&self, seen: &[Seen<'_>], time: Now) -> Option<Vec<ComputerKey>> {
        // Or the button would come and go while one computer after the other says what it has.
        if !(self.all.iter()).all(|one| one.is_known() || one.was_asked) {
            return None;
        }
        let only = match self.can_confirm(time)? {
            // The question whether it goes on stands there, and a second button beside it would make that harder.
            Joins::TheRun(_) if self.updating.question.is_some() => return None,
            Joins::TheRun(ids) => ids.filter(|_| !self.updating.is_hidden),
            Joins::ANewRun => None,
        };
        if only.is_none() {
            self.button_for_all(seen)?;
        }
        let all: Vec<Tick> = ticks(seen);
        let ready = all.iter().filter(|one| one.plan_digest.is_some());
        let ready = ready.filter(|one| only.as_ref().is_none_or(|ids| ids.contains(&one.id)));
        Some(ready.take(MOST).map(|one| one.id.as_str().into()).collect())
    }

    fn opens_the_sheet(&mut self, time: Now) {
        if self.at != Some(At::Updates) || self.updating.sheet.is_some() {
            return;
        }
        let names: Vec<String> = self.all.iter().map(|one| called(&one.its)).collect();
        let seen = self.seen_in_the_sheet(&names);
        if let Some(ticked) = self.sheet_would_tick(&seen, time) {
            let (id, stamp) = (self.updating.number(), self.updating.number());
            self.updating.sheet = Some(SheetIs {
                id,
                stamp,
                ticked,
                signs: Vec::new(),
                couldnt_sign: false,
            });
        }
    }

    /// What a press would sign now: each ticked computer with the plan that it has told of in this session.
    fn would_sign(&self, ticked: &[ComputerKey]) -> Vec<Row> {
        let names: Vec<String> = self.all.iter().map(|one| called(&one.its)).collect();
        let seen = self.seen_in_the_sheet(&names);
        let all = ticks(&seen).into_iter().filter_map(|tick| {
            let one = self
                .all
                .iter()
                .find(|one| one.its.key.as_str() == tick.id)?;
            let signs = one.signs()?;
            one.update_session()?;
            ticked.contains(&one.its.key).then_some(())?;
            Some(Row {
                signs: Signs {
                    computer: one.its.key.clone(),
                    pairing_id: signs.pairing_id.clone(),
                    plan: tick.plan_digest?,
                },
                key: signs.key.clone(),
                pairing: one.its.pairing,
                state: RowIs::Waits,
                was_refused: false,
                awaits_permission: false,
                tries: 0,
                again_at: 0,
            })
        });
        all.collect()
    }

    /// What the sheet shows follows the computers. While Android checks the person it stays as it was, unless what they sign can't count any more.
    fn looks_at_the_sheet(&mut self, time: Now, orders: &mut Vec<Order>) {
        if let Some(press) = self
            .updating
            .presses
            .last()
            .filter(|press| !press.is_signed)
        {
            // One that is another computer by now gets nothing, and the others get what was signed all the same.
            let fits = |row: &Row| {
                let one = (self.all.iter()).find(|one| {
                    one.its.key == row.signs.computer && one.its.pairing == row.pairing
                });
                one.is_some_and(|one| row.still_fits(one) != Some(false))
            };
            if !press.rows.iter().any(fits) {
                self.ends_the_check(orders);
            }
        }
        let Some(sheet) = &self.updating.sheet else {
            return;
        };
        if self.updating.is_signing() {
            return;
        }
        // A computer that has just come back hasn't said yet how it is. A moment later the sheet can go on, and until then it has no button.
        if self.can_confirm(time).is_none() && !self.only_waits_for_an_answer(time) {
            self.updating.sheet = None;
            return;
        }
        let signs = self.would_sign(&sheet.ticked);
        if signs != sheet.signs {
            let stamp = self.updating.number();
            if let Some(sheet) = &mut self.updating.sheet {
                (sheet.signs, sheet.stamp) = (signs, stamp);
            }
        }
    }

    /// The person has pressed. **Only what stood there then is signed,** and the number that comes with the press says what that was.
    fn signs(&mut self, sheet: u64, stamp: u64, time: Now, orders: &mut Vec<Order>) {
        let language = self.language;
        if self.can_confirm(time).is_none() {
            return;
        }
        let id = SignId(self.updating.number());
        let updating = &mut self.updating;
        let is_signing = updating.is_signing();
        let its = updating.sheet.as_mut();
        let Some(its) = its.filter(|its| its.id == sheet && its.stamp == stamp) else {
            return;
        };
        let may_press = !is_signing
            && updating.me.is_some()
            && self.app_is_in_front
            && (1..=MOST).contains(&its.signs.len());
        if !may_press {
            return;
        }
        its.couldnt_sign = false;
        let rows = its.signs.clone();
        let computers = rows.iter().filter_map(|row| {
            let mut all = self.all.iter();
            all.find(|one| one.its.key == row.signs.computer)
        });
        let computers: Vec<ComputerName> = computers.map(computer_name).collect();
        let Some(title) = words::update_ticked(language, &computers) else {
            return;
        };
        // A new press replaces the old yes for those it names. Only computers already waiting for permission keep a yes from an earlier press.
        for press in &mut updating.presses {
            press.rows.retain(|row| {
                let is_replaced = rows
                    .iter()
                    .any(|new| new.signs.computer == row.signs.computer);
                if row.awaits_permission
                    && row.needs_signature()
                    && !is_replaced
                    && !press.is_forgotten
                {
                    return true;
                }
                if let RowIs::Out(id) = row.state {
                    orders.push(Order::TakeBack(id));
                }
                let its = |one: &&mut One| one.its.key == row.signs.computer;
                if row.state != RowIs::Settled
                    && let Some(one) = self.all.iter_mut().find(its)
                {
                    one.needs_news(self.last_question, time.steady);
                }
                false
            });
            if press.rows.is_empty() {
                press.forgets_signature(orders);
            }
        }
        updating.presses.retain(|press| !press.rows.is_empty());
        orders.push(Order::Sign {
            id,
            computers: rows.iter().map(|row| row.signs.clone()).collect(),
            issued_at_ms: time.real,
            title,
            names: names(language, &computers),
        });
        updating.presses.push(Press {
            id,
            rows,
            issued_at_ms: time.real,
            signed_at: time.steady,
            until: time.steady + SIGNED_COUNTS,
            is_signed: false,
            is_forgotten: false,
        });
    }

    pub(super) fn was_signed(
        &mut self,
        id: SignId,
        signed: Signed,
        time: Now,
        orders: &mut Vec<Order>,
    ) {
        let is_it = |press: &Press| press.id == id && !press.is_signed;
        if !self.updating.presses.last().is_some_and(is_it) {
            return;
        }
        // While the person was being checked, a computer can have come back and got its turn.
        let joins = self.can_confirm(time);
        let updating = &mut self.updating;
        let (Signed::Yes, Some(me)) = (signed, updating.me.clone()) else {
            if let Some(sheet) = &mut updating.sheet {
                sheet.couldnt_sign = signed == Signed::NotPossible;
            }
            updating.presses.pop();
            return;
        };
        let (Some(joins), Some(press)) = (joins, updating.presses.last_mut()) else {
            orders.push(Order::ForgetSigned(id));
            updating.presses.pop();
            updating.sheet = None;
            return;
        };
        press.is_signed = true;
        press.signed_at = time.steady;
        let rows = press.rows.clone();
        let confirmed: Vec<(&str, &str)> = (rows.iter())
            .map(|row| (row.signs.computer.as_str(), row.signs.plan.as_str()))
            .collect();
        let at = press.issued_at_ms;
        for one in &mut self.all {
            if confirmed.iter().any(|(id, _)| *id == one.its.key.as_str()) {
                one.quiet_since = time.steady;
            }
        }
        match joins {
            // One that hasn't come back must go on standing in the way.
            Joins::TheRun(_) => {
                updating.happens(|run| run.confirmed_again(at, &confirmed));
            }
            Joins::ANewRun => {
                updating.forgets_the_run();
                updating.run = Some(Mine {
                    run: Run::new(&me, at, &confirmed),
                    by: me,
                });
            }
        }
        updating.is_asking = true;
        (updating.is_hidden, updating.is_left) = (false, false);
        (updating.sheet, updating.question) = (None, None);
        updating.not_stored = None;
        updating.stores(orders);
    }

    // What the computers say to it

    pub(super) fn has_changed(
        &mut self,
        id: ChangeId,
        became: Became<'_>,
        time: Now,
        orders: &mut Vec<Order>,
    ) {
        let is_start = |its: &StartIs| its.out.as_ref().is_some_and(|out| out.id == id);
        let mut starts = self.updating.starts.iter();
        if let Some((computer, _)) = starts.find(|(_, its)| is_start(its)) {
            return self.start_has_ended(&computer.clone(), became, time, orders);
        }
        let last = self.last_question;
        let updating = &mut self.updating;
        let is_it = |row: &&mut Row| row.state == RowIs::Out(id);
        let mut rows = updating
            .presses
            .iter_mut()
            .flat_map(|press| &mut press.rows);
        let Some(row) = rows.find(is_it) else {
            return;
        };
        let computer = row.signs.computer.clone();
        let one = self.all.iter_mut().find(|one| one.its.key == computer);
        let mut refusal = None;
        let is_over = match became {
            Became::Done(body) if is_taken(body, &row.signs.plan) => {
                row.awaits_permission = false;
                row.was_refused = false;
                true
            }
            Became::Done(_) => false,
            Became::Refused(NOT_READY) | Became::NotKnown | Became::NotSent => false,
            Became::Refused(code) => {
                let code = known(code);
                let then = refused(code).then();
                refusal = Some((code, then));
                row.was_refused = true;
                row.awaits_permission = then == Then::SendAgain;
                !row.awaits_permission
            }
            Became::NotStored { is_full } => {
                updating.not_stored = Some(not_stored(is_full));
                false
            }
        };
        if let Some(one) = one {
            if let Some((_, then)) = refusal {
                one.takes_no_yes = then == Then::Stop;
            }
            if is_over || row.awaits_permission {
                one.needs_news(last, time.steady);
            }
        }
        if is_over {
            row.state = RowIs::AwaitsNews;
        } else {
            row.state = RowIs::Waits;
            let delay = if row.awaits_permission {
                ALLOW_PAUSE
            } else {
                pause(row.tries)
            };
            row.again_at = time.steady + delay;
        }
        if let Some((code, _)) = refusal {
            self.updating
                .changes_the_run(orders, |run| run.accept_refused(computer.as_str(), code));
        }
    }

    fn start_has_ended(
        &mut self,
        computer: &ComputerKey,
        became: Became<'_>,
        time: Now,
        orders: &mut Vec<Order>,
    ) {
        let last = self.last_question;
        let updating = &mut self.updating;
        let Some(start) = updating.starts.get_mut(computer) else {
            return;
        };
        let Some(out) = start.out.take() else { return };
        (start.ended_at, start.after) = (Some(time.steady), last);
        if let Became::NotStored { is_full } = became {
            updating.not_stored = Some(not_stored(is_full));
        }
        let has_never_left = matches!(became, Became::NotSent | Became::NotStored { .. });
        let is_alone = updating.starts.values().all(|its| its.out.is_none());
        if has_never_left && is_alone {
            if let Some(mine) = &mut updating.run {
                mine.run = out.before;
            }
            return updating.stores(orders);
        }
        let end = match became {
            // It's under way. The computer shows it itself, and only then it counts as begun.
            Became::Done(_) => StartEnd::Accepted,
            Became::Refused(code) => StartEnd::Refused(known(code)),
            // With a second start on its way, the run from before this one doesn't fit any more. That it may have arrived is the careful answer.
            Became::NotKnown | Became::NotSent | Became::NotStored { .. } => StartEnd::Lost,
        };
        updating.changes_the_run(orders, |run| run.start_ended(computer.as_str(), end));
        if let Some(one) = self.all.iter_mut().find(|one| one.its.key == *computer) {
            one.needs_news(last, time.steady);
        }
    }

    // Where the run stands

    /// What the shared rules say now. `None` without a run, and as long as the computers are being asked whether they have taken the yes: before
    /// that, one doesn't show yet that it keeps it.
    fn stand(&self, time: Now) -> Option<Stands> {
        let run = self.updating.run().filter(|_| !self.updating.is_asking)?;
        self.stand_of(run, time)
    }

    /// `None` as long as the computers and what is kept of them aren't known.
    fn stand_of(&self, run: &Run, time: Now) -> Option<Stands> {
        let is_found = |one: &One| one.was_found;
        if self.all.is_empty() || !self.all.iter().all(is_found) {
            return None;
        }
        let names: Vec<String> = self.all.iter().map(|one| called(&one.its)).collect();
        let mut seen = self.seen(&names);
        for (its, one) in seen.iter_mut().zip(&self.all) {
            its.reach = one.reach_in_a_run(time);
            its.is_current &= !one.is_settling(time.steady)
                && time.steady.saturating_sub(one.quiet_since) < IS_CURRENT;
            // It hasn't said yet whether it takes the yes. So it counts as off, and the others needn't wait for it. But how it is itself they have to
            // know, as of every other one that's there.
            let row = self.updating.row(&one.its.key);
            let is_open = row.is_some_and(|row| row.state != RowIs::Settled && !row.was_refused);
            if is_open && its.is_current && its.reach == Reach::Connected {
                its.reach = Reach::Off { since_ms: None };
            }
        }
        let lost = &self.updating.lost;
        seen.retain(|its| !lost.iter().any(|one| one.as_str() == its.id));
        let is_silent = |its: &&Seen<'_>| {
            let mut all = run.computers();
            its.reach == Reach::Connected && !its.is_current && all.any(|(id, _)| id == its.id)
        };
        Some(Stands {
            is_known: !seen.iter().any(|its| is_silent(&its)),
            stand: where_it_stands(&seen, run, time.real),
        })
    }

    /// Nothing is under way as far as anybody knows, and a computer that is there hasn't said yet how it is now.
    fn only_waits_for_an_answer(&self, time: Now) -> bool {
        let is_resting = self.updating.is_idle && !self.updating.is_asking;
        is_resting && self.stand(time).is_some_and(|stands| !stands.is_known)
    }

    // What follows

    pub(super) fn updates_go_on(&mut self, time: Now, orders: &mut Vec<Order>) {
        self.updating.forgets_what_is_unreadable(time.real, orders);
        if self.is_running() {
            self.all.iter_mut().for_each(One::unpacks);
        }
        self.hands_out_the_signature(time, orders);
        if self.updating.is_asking && self.all_have_answered(time.steady) {
            self.updating.is_asking = false;
        }
        self.looks_at_the_run(time, orders);
        self.looks_at_the_sheet(time, orders);
    }

    /// Each computer gets the same signed bytes until it has answered, unless it asks for permission, or until the signature expires.
    fn hands_out_the_signature(&mut self, time: Now, orders: &mut Vec<Order>) {
        let now = time.steady;
        let last_question = self.last_question;
        let may_leave = self.app_is_in_front && self.updating.not_stored.is_none();
        let has_retry = self.updating.presses.iter().any(|press| {
            press.is_signed
                && !press.is_forgotten
                && now < press.until
                && press.rows.iter().any(|row| {
                    row.awaits_permission && row.state == RowIs::Waits && row.again_at <= now
                })
        });
        let stand = (may_leave && has_retry)
            .then(|| self.updating.run().and_then(|run| self.stand_of(run, time)))
            .flatten();
        let updating = &mut self.updating;
        let mut kept = None;
        let all = &mut self.all;
        for press in updating.presses.iter_mut().filter(|press| press.is_signed) {
            if now >= press.until {
                press.forgets_signature(orders);
            }
            press.rows.retain_mut(|row| {
                let Some(one) = all.iter_mut().find(|one| {
                    one.its.key == row.signs.computer && one.its.pairing == row.pairing
                }) else {
                    return false;
                };
                if row.state == RowIs::AwaitsNews && one.news_after.is_none() {
                    row.state = RowIs::Settled;
                }
                if row.state != RowIs::Waits {
                    return true;
                }
                let fits = row.still_fits(one);
                if press.is_forgotten || fits == Some(false) {
                    row.state = RowIs::AwaitsNews;
                    one.needs_news(last_question, now);
                } else if may_leave
                    && fits == Some(true)
                    && row.again_at <= now
                    && one.update_session().is_some()
                    && (!row.awaits_permission
                        || stand
                            .as_ref()
                            .is_some_and(|stand| stand.waits_for_permission(&one.its.key)))
                {
                    updating.last += 1;
                    let id = ChangeId(updating.last);
                    row.state = RowIs::Out(id);
                    row.tries += 1;
                    let kept = kept.get_or_insert_with(|| {
                        updating.run.as_ref().and_then(|mine| mine.kept(time.real))
                    });
                    orders.push(Order::KeepRun(kept.clone()));
                    orders.push(Order::Accept {
                        id,
                        signed: press.id,
                        computer: row.signs.computer.clone(),
                        plan: row.signs.plan.clone(),
                    });
                }
                true
            });
            if !press.rows.iter().any(Row::needs_signature) {
                press.forgets_signature(orders);
            }
        }
        updating.presses.retain(|press| {
            !press.is_signed || press.rows.iter().any(|row| row.state != RowIs::Settled)
        });
    }

    /// Whether each computer has said something to what was signed and was read anew, or is gone. One that is there and silent holds the others up only
    /// for a moment.
    fn all_have_answered(&self, now: Millis) -> bool {
        let Some(press) = self.updating.presses.last() else {
            return true;
        };
        press.rows.iter().all(|row| {
            let one = self
                .all
                .iter()
                .find(|one| one.its.key == row.signs.computer);
            let is_gone = one.is_none_or(|one| one.its.can_tell().is_none());
            row.state == RowIs::Settled
                || row.awaits_permission
                || is_gone
                || now >= press.signed_at + HOLDS_UP
        })
    }

    fn is_asked_for_the_main_one(&self) -> bool {
        let mut out = self.all.iter().filter_map(|one| one.out.as_ref());
        out.any(|out| out.about == About::Main)
    }

    /// The main computer is updated last, so nothing begins as long as somebody can still say which one that is. Whoever is asked for it always
    /// says something in the end.
    fn knows_the_order(&mut self) -> bool {
        if self.main.fingerprint.is_some() {
            return true;
        }
        if !self.main.is_wanted && self.main.asked.is_empty() {
            self.wants_the_main_one();
        }
        self.can_name_the_main_one().next().is_none() && !self.is_asked_for_the_main_one()
    }

    /// Does what the run wants now: begins the next update, asks the person, or ends.
    fn looks_at_the_run(&mut self, time: Now, orders: &mut Vec<Order>) {
        let Some(Stands { stand, is_known }) = self.stand(time) else {
            self.updating.is_left &= self.updating.run.is_some();
            return;
        };
        let updating = &mut self.updating;
        // Who hasn't got yet what was signed can still get its turn.
        let has_signature = updating.presses.iter().any(|press| press.is_signed);
        if stand.next == Next::Over && !has_signature {
            return updating.ends_the_run(stand.lines, orders);
        }
        if is_known {
            let is_idle = matches!(stand.next, Next::Done | Next::AskAgain { .. } | Next::Over);
            updating.is_hidden = is_idle && (updating.is_hidden || updating.is_left);
            (updating.is_left, updating.is_idle) = (false, is_idle);
            updating.asks(&stand);
        }
        if let Next::Start(id) = &stand.next {
            let at = self.all.iter().position(|one| one.its.key.as_str() == *id);
            if let Some(at) = at.filter(|_| self.app_is_in_front && self.knows_the_order()) {
                self.starts(at, time, orders);
            }
        }
    }

    fn starts(&mut self, at: usize, time: Now, orders: &mut Vec<Order>) {
        let Some(one) = self.all.get(at) else { return };
        let key = one.its.key.clone();
        let plan = self.updating.in_run(&key).map(str::to_owned);
        let before = self.updating.starts.get(&key);
        let is_too_soon = before.is_some_and(|before| {
            let ended_at = before.ended_at;
            before.out.is_some() || ended_at.is_some_and(|at| time.steady < at + START_AGAIN)
        });
        let may_start =
            one.update_session().is_some() && self.updating.not_stored.is_none() && !is_too_soon;
        let (Some(plan), true) = (plan, may_start) else {
            return;
        };
        // With what they say now, the next start of the app knows that they keep the yes.
        for at in 0..self.all.len() {
            if self.is_in_the_run(&self.all[at]) {
                orders.extend(self.all[at].keeps(time.steady));
            }
        }
        let id = ChangeId(self.updating.number());
        let Some(before) = self.updating.run().cloned() else {
            return;
        };
        self.updating.happens(|run| run.starts(key.as_str()));
        self.updating.stores(orders);
        let start = self.updating.starts.entry(key.clone()).or_default();
        start.after = self.last_question;
        start.out = Some(StartOut {
            id,
            plan: plan.clone(),
            before,
        });
        orders.push(Order::Start {
            id,
            computer: key,
            plan,
        });
    }

    /// The last look before a change leaves the phone, and in which session it may. Between the order and this moment the app can have gone to the
    /// back, and the computer can have been paired anew.
    pub fn may_leave(&self, id: ChangeId, time: Now) -> Option<u64> {
        let mut starts = self.updating.starts.iter();
        let start = starts.find_map(|(computer, its)| {
            let out = its.out.as_ref().filter(|out| out.id == id)?;
            Some((computer, out))
        });
        if let Some((computer, out)) = start {
            let stand = self.stand_of(&out.before, time)?.stand;
            let is_its_turn = stand.next == Next::Start(computer.as_str().to_owned())
                && self.updating.in_run(computer) == Some(out.plan.as_str());
            let may_start = self.app_is_in_front && is_its_turn && !self.updating.is_asking;
            let one = self.all.iter().find(|one| one.its.key == *computer)?;
            return one.update_session().filter(|_| may_start);
        }
        let presses =
            self.updating.presses.iter().filter(|press| {
                press.is_signed && !press.is_forgotten && time.steady < press.until
            });
        let row = presses
            .flat_map(|press| &press.rows)
            .find(|row| row.state == RowIs::Out(id))?;
        if !self.app_is_in_front
            || row.awaits_permission
                && !self
                    .stand_of(self.updating.run()?, time)?
                    .waits_for_permission(&row.signs.computer)
        {
            return None;
        }
        let is_it =
            |one: &&One| one.its.key == row.signs.computer && one.its.pairing == row.pairing;
        let one = self.all.iter().find(is_it)?;
        one.update_session()
            .filter(|_| row.still_fits(one) == Some(true))
    }

    /// When something of this has to go on by itself. It lies behind the last look.
    pub(super) fn updates_wake_at(&self) -> Option<Millis> {
        let updating = &self.updating;
        if !self.app_is_in_front {
            return None;
        }
        let press = updating.presses.iter().filter(|press| press.is_signed);
        let press = press.flat_map(|press| {
            let needs = press.rows.iter().filter(|row| row.needs_signature());
            let again = needs.map(|row| row.again_at);
            again.chain([press.signed_at + HOLDS_UP, press.until])
        });
        let ended = updating.starts.values().filter_map(|its| its.ended_at);
        let starts = ended.map(|at| at + START_AGAIN);
        let members = || self.all.iter().filter(|one| self.is_in_the_run(one));
        let silent = members().flat_map(|one| {
            [
                one.quiet_since + IS_CURRENT,
                one.quiet_since + SILENT,
                one.session_since + SILENT,
            ]
        });
        // A connection that is gone for five minutes says something else than one that was lost just now.
        let is_gone = |one: &One| match one.reach_in_a_run(updating.last_look()) {
            Reach::Off { since_ms } => since_ms.is_some_and(|since| {
                updating.looked_at_real.saturating_sub(since) <= STILL_RESTARTS
            }),
            _ => false,
        };
        let gone = members()
            .any(is_gone)
            .then_some(updating.looked_at + SECOND);
        // A run that nobody hears of any more ends by itself after some hours, and only the shared rules know when.
        let looks = self.is_running().then_some(updating.looked_at + MINUTE);
        let run = starts.filter(|_| self.is_running()).chain(silent);
        let all = press.chain(run).chain(gone).chain(looks);
        all.filter(|at| *at > updating.looked_at).min()
    }

    // The page

    /// Lays the run, the button and the sheet onto the page with the updates.
    pub(super) fn with_the_run(&self, mut page: UpdatesPage) -> UpdatesPage {
        let names: Vec<String> = self.all.iter().map(|one| called(&one.its)).collect();
        let seen = &self.seen_in_the_sheet(&names);
        let language = self.language;
        let time = self.updating.last_look();
        let is_shown = !self.updating.is_hidden;
        // Each computer's own line is right also while the others are still being asked.
        let run = self.updating.run().filter(|_| is_shown);
        let lines = run.and_then(|run| self.stand_of(run, time));
        let lines = lines.map_or_else(|| self.updating.ended.clone(), |stands| stands.stand.lines);
        for its in &mut page.computers {
            let Some(one) = self.all.iter().find(|one| one.its.key == its.computer) else {
                continue;
            };
            let id = its.computer.as_str();
            let line = lines.iter().find(|line| line.id == id);
            let row = self.updating.row(&its.computer);
            // Nothing is decided before all have answered, so those that have said yes wait, too.
            let is_open = row.is_some_and(|row| {
                !row.was_refused && (row.state != RowIs::Settled || self.updating.is_asking)
            });
            if is_open && one.its.can_tell().is_some() {
                (its.end, its.below, its.served) = (None, None, None);
                its.is_asked = true;
                continue;
            }
            let Some(line) = line else { continue };
            (its.end, its.below, its.served) = (None, None, None);
            let refusal = line.refusal.as_ref();
            its.refusal = refusal.map(|why| words::refused(language, why, id, &line.name));
            let words = Some(words::run_line(language, line));
            let (is_short, needs_attention, says) = match &line.state {
                RunState::Starts
                | RunState::Working(_)
                | RunState::Restarting
                | RunState::Updated => (true, false, None),
                RunState::Waits(_)
                | RunState::OffNow
                | RunState::Busy
                | RunState::NotStarted
                | RunState::AllowThere => (false, false, None),
                RunState::Away { .. } | RunState::DoesntStart | RunState::Trouble { .. } => {
                    (false, true, None)
                }
                RunState::NothingChanged { says } | RunState::NotFinished { says } => {
                    (false, true, says.as_ref())
                }
            };
            match is_short {
                true => its.end = words,
                false => its.below = words,
            }
            its.needs_attention = needs_attention;
            its.served = says.map(served);
        }
        let stands = self.stand(time).filter(|_| is_shown);
        page.for_all = self.below_the_computers(stands.as_ref(), seen);
        page.not_stored = self.updating.not_stored;
        page.sheet = self
            .updating
            .sheet
            .as_ref()
            .map(|sheet| self.sheet(sheet, seen));
        page
    }

    fn below_the_computers(&self, stands: Option<&Stands>, seen: &[Seen<'_>]) -> UpdatesAll {
        let language = self.language;
        let time = self.updating.last_look();
        let named = |id: &String| {
            let mut all = self.all.iter();
            all.find(|one| one.its.key.as_str() == *id)
                .map(computer_name)
        };
        // Also while the sheet is open, so that nothing below it moves.
        let button = || {
            let is_offered = self.sheet_would_tick(seen, time).is_some();
            let button = self.button_for_all(seen).filter(|_| is_offered);
            button.map_or(UpdatesAll::Nothing, |button| UpdatesAll::Offered { button })
        };
        let Some(Stands { stand, is_known }) = stands else {
            return button();
        };
        match &stand.next {
            // Nothing is under way there. A computer has come back, and in a moment it says how it is.
            Next::Wait if !is_known && self.updating.is_idle => UpdatesAll::Nothing,
            Next::Start(_) | Next::Wait => UpdatesAll::GoesOn {
                may_close: words::may_close(language, words::Device::Phone),
            },
            Next::AskToGoOn { about, then } => {
                let stamp = self.updating.question.as_ref().map(|its| its.stamp);
                let question = words::go_on(language, stand);
                let next = named(then).map(|then| words::update_one(language, &then));
                match (question, next, stamp) {
                    (Some(question), Some(button), Some(stamp)) => UpdatesAll::AsksToGoOn {
                        question,
                        button,
                        about: about.as_str().into(),
                        then: then.as_str().into(),
                        stamp,
                    },
                    _ => UpdatesAll::Nothing,
                }
            }
            Next::AskAgain { ids, .. } => {
                let computers: Vec<ComputerName> = ids.iter().filter_map(named).collect();
                let question = words::ask_again(language, stand);
                let button = (self.sheet_would_tick(seen, time))
                    .and_then(|_| words::update_ticked(language, &computers));
                match (question, button) {
                    (Some(question), Some(button)) => UpdatesAll::AsksAgain { question, button },
                    _ => UpdatesAll::Nothing,
                }
            }
            Next::Done | Next::Over => button(),
        }
    }

    fn sheet(&self, sheet: &SheetIs, seen: &[Seen<'_>]) -> UpdateSheet {
        let language = self.language;
        let signs = match self
            .updating
            .presses
            .last()
            .filter(|press| !press.is_signed)
        {
            Some(press) => &press.rows,
            None => &sheet.signs,
        };
        let is_signed = |id: &str| signs.iter().any(|row| row.signs.computer.as_str() == id);
        let all = ticks(seen);
        let can_press =
            self.updating.is_signing() || self.can_confirm(self.updating.last_look()).is_some();
        let computers: Vec<ComputerName> = (all.iter())
            .filter(|tick| is_signed(&tick.id))
            .map(|tick| ComputerName {
                id: tick.id.clone(),
                name: tick.name.clone(),
            })
            .collect();
        let rows = all.iter().map(|tick| {
            let why = match &tick.offer {
                Offer::Not(all_computers::Why::Other(Some(words))) => Some(served(words)),
                _ => None,
            };
            let computer: ComputerKey = tick.id.as_str().into();
            let can_sign = (self.all.iter()).any(|one| {
                one.its.key == computer && one.signs().is_some() && one.update_session().is_some()
            });
            TickRow {
                can_be_ticked: tick.plan_digest.is_some() && can_sign,
                is_ticked: is_signed(&tick.id),
                words: words::tick(language, tick),
                asks_first: words::asks_first(language, tick),
                served: why,
                computer,
            }
        });
        UpdateSheet {
            id: sheet.id,
            stamp: sheet.stamp,
            title: words::update_all_title(language),
            what_happens: words::what_happens(language, &computers, None),
            computers: rows.collect(),
            button: words::update_ticked(language, &computers)
                .filter(|_| can_press && computers.len() <= MOST),
            is_checking: self.updating.is_signing(),
            couldnt_sign: sheet.couldnt_sign,
        }
    }
}

fn not_stored(is_full: bool) -> NotStored {
    match is_full {
        true => NotStored::Full,
        false => NotStored::Refused,
    }
}

/// Whether this answer says that the computer has taken the yes for this plan. Everything else counts as no answer at all.
fn is_taken(body: &[u8], plan: &str) -> bool {
    #[derive(Deserialize)]
    struct Answer {
        accepted: bool,
        plan_digest: String,
    }
    let answer = serde_json::from_slice::<Answer>(body);
    answer.is_ok_and(|answer| answer.accepted && answer.plan_digest == plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RUN;
    use all_computers::{RunLine, TroubledPart};

    /// As many computers as one signature is for, and for each of them everything that a run can know: a refusal with the longest code, and that the
    /// person went on although five of its parts were broken.
    #[test]
    fn the_largest_run_has_room() {
        let ids: Vec<String> = (0..MOST).map(|at| format!("{at:064x}")).collect();
        let confirmed: Vec<(&str, &str)> = ids.iter().map(|id| (id.as_str(), &*ids[0])).collect();
        let me = "75877bb41d393b5fb8455ce60ecd8dda";
        let mut run = Run::new(me, 1_798_800_000_000, &confirmed);
        let code = "c".repeat(LONGEST_CODE);
        let parts = (0..5).map(|at| TroubledPart {
            id: format!("a-part-with-a-long-name-{at}"),
            name: String::new(),
            not_running: true,
        });
        let state = RunState::Trouble {
            parts: parts.collect(),
        };
        for id in &ids {
            run = run.starts(id).start_ended(id, StartEnd::Refused(&code));
            run = run.goes_on(&RunLine {
                id: id.clone(),
                name: String::new(),
                state: state.clone(),
                refusal: None,
            });
        }
        let by = me.into();
        let kept = Mine { by, run }.kept(1_798_800_000_000);
        let kept = kept.expect("it can be written");
        assert!(kept.len() <= RUN, "{} bytes", kept.len());
        assert!(kept.len() > RUN / 2, "{} bytes", kept.len());
    }
}
