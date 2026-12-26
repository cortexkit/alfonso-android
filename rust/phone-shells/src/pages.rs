//! The object that holds the list of a Fonso's commands and the page of one of them, and hands each event to the part it's for.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::body::{Copied, StepLines};
use crate::events::{Choice, ComputerId, Event, Millis, Now, Number, Order, Session, StopEnd};
use crate::list::{Commands, ListState, Listing};
use crate::page::{Entry, Page, ShellPage};
use crate::shell::{Shell, Told};
use crate::stops::{StopButton, Stops};
use crate::turn::{Link, Turn};

/// What is known of a computer.
#[derive(Debug, Default)]
struct Computer {
    session: Option<Session>,
    answers: bool,
    /// It has refused to stop something for this phone, in this session.
    only_looks: bool,
}

/// The tab with the commands of one Fonso.
#[derive(Debug)]
struct Tab {
    fonso: Arc<str>,
    /// Where the Fonso is. None while nobody knows.
    at: Option<ComputerId>,
    /// The computer that everything here is from.
    from: Option<ComputerId>,
    is_in_front: bool,
    list: Listing,
    page: Option<Page>,
    stops: Stops,
    /// What the screen has heard of the list beside its rows.
    said: Option<Facts>,
}

/// What stands beside the rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Facts {
    state: ListState,
    is_silent: bool,
    cut: Option<u32>,
    computer: Option<ComputerId>,
    choice: Choice,
}

/// What is new for the screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct News {
    /// The list, if something that it shows has changed.
    pub list: Option<Commands>,
    /// The open page of a command, if something on it has changed.
    pub shell: Option<ShellPage>,
}

/// The commands of the Fonso whose page is open. See the crate's own page for how it's used.
#[derive(Debug)]
pub struct Pages {
    choice: Choice,
    computers: BTreeMap<ComputerId, Computer>,
    tab: Option<Tab>,
    /// The app is in the back.
    is_resting: bool,
    last_number: u64,
    /// The last number that an output has got.
    last_text: u64,
    /// The time of the last event.
    now: Now,
}

impl Pages {
    /// Nothing is open. The choice is the one that the person has made last, in this or an earlier run of the app.
    pub fn new(choice: Choice) -> Self {
        Self {
            choice,
            computers: BTreeMap::new(),
            tab: None,
            is_resting: false,
            last_number: 0,
            last_text: 0,
            now: Now { steady: 0, real: 0 },
        }
    }

    /// Whose commands the list has.
    pub fn choice(&self) -> Choice {
        self.choice
    }

    /// Takes in what has happened, and gives what is to be done, in this order.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Order> {
        self.now = now;
        let mut out = Vec::new();
        match event {
            Event::Opened { fonso, at } => self.opened(fonso, at, &mut out),
            Event::Hidden => {
                self.with(&mut out, |tab, _, turn| {
                    tab.close_page(turn);
                    tab.list.rest(turn);
                    tab.is_in_front = false;
                });
            }
            Event::Left => self.left(&mut out),
            Event::Moved { fonso, at } => {
                if self.tab.as_ref().is_some_and(|tab| tab.fonso == fonso) {
                    self.is_at(at, &mut out);
                }
            }
            Event::Chosen(choice) => {
                if self.choice != choice {
                    self.choice = choice;
                    self.with(&mut out, |tab, _, turn| {
                        tab.close_page(turn);
                        tab.begin_anew(turn);
                    });
                }
            }
            Event::OpenShell(task) => {
                self.with(&mut out, |tab, last_text, turn| {
                    if let Some(shell) = tab.list.get(&task).cloned() {
                        tab.close_page(turn);
                        tab.page = Some(Page::new(&shell, tab.from, *last_text, turn.now));
                    }
                });
            }
            Event::CloseShell => self.with(&mut out, |tab, _, turn| tab.close_page(turn)),
            Event::Stop => self.stop(&mut out),
            Event::Session { computer, session } => self.session(computer, session, &mut out),
            Event::Answers { computer, answers } => {
                self.computers.entry(computer).or_default().answers = answers;
            }
            Event::Answer { number, result } => {
                let choice = self.choice;
                self.with(&mut out, |tab, _, turn| {
                    let whose = (&*tab.fonso, choice);
                    if let Some(told) = tab.list.answer(number, &result, whose, turn) {
                        tab.page_hears(&told, turn.now);
                    }
                });
            }
            Event::TooSlow(number) => {
                self.with(&mut out, |tab, _, turn| tab.list.too_slow(number, turn.now));
            }
            Event::Notice { number, body } => {
                self.with(&mut out, |tab, _, turn| tab.notice(number, &body, turn));
            }
            Event::WatchEnded { number, result } => {
                self.with(&mut out, |tab, _, turn| {
                    tab.list.watch_ended(number, &result, turn.now);
                    if let Some(page) = &mut tab.page {
                        page.watch_ended(number, &result, turn.now);
                    }
                });
            }
            Event::StopEnded { number, end } => self.stop_ended(number, &end),
            Event::Front => self.is_resting = false,
            Event::Back => {
                self.is_resting = true;
                self.with(&mut out, |tab, _, turn| tab.rest(turn));
            }
            Event::Tick => {}
        }
        self.settle(&mut out);
        out
    }

    /// Does something for the open tab, if there is one, with the way to the computer that has its Fonso.
    fn with(&mut self, out: &mut Vec<Order>, does: impl FnOnce(&mut Tab, &mut u64, &mut Turn)) {
        let Some(tab) = &mut self.tab else { return };
        let session = tab.at.and_then(|at| self.computers.get(&at)?.session);
        let link = tab.at.zip(session);
        let mut turn = Turn {
            now: self.now,
            link: link.map(|(computer, session)| Link { computer, session }),
            last_number: &mut self.last_number,
            out,
        };
        does(tab, &mut self.last_text, &mut turn);
        // Every page leaves the last number that it has used, for the next one.
        if let Some(page) = &tab.page {
            self.last_text = self.last_text.max(page.last_text());
        }
    }

    fn opened(&mut self, fonso: Arc<str>, at: Option<ComputerId>, out: &mut Vec<Order>) {
        if self.tab.as_ref().is_none_or(|tab| tab.fonso != fonso) {
            self.left(out);
            self.tab = Some(Tab::new(fonso, at));
        }
        self.is_at(at, out);
        if let Some(tab) = &mut self.tab {
            tab.is_in_front = true;
        }
    }

    fn left(&mut self, out: &mut Vec<Order>) {
        self.with(out, |tab, _, turn| {
            tab.close_page(turn);
            tab.list.rest(turn);
        });
        self.tab = None;
    }

    fn is_at(&mut self, at: Option<ComputerId>, out: &mut Vec<Order>) {
        if self.tab.as_ref().is_none_or(|tab| tab.at == at) {
            return;
        }
        self.with(out, |tab, _, turn| {
            // What is open is closed at the old computer.
            tab.rest(turn);
            tab.at = at;
            if at.is_none() || tab.from == at {
                return;
            }
            // No command of the old computer may stand beside one of the new.
            if tab.from.is_some() {
                tab.list = Listing::default();
                tab.list.is_new = true;
                tab.stops = Stops::default();
                if let Some(page) = &mut tab.page {
                    page.moved(at);
                }
            }
            tab.from = at;
        });
    }

    fn session(&mut self, computer: ComputerId, session: Option<Session>, out: &mut Vec<Order>) {
        let known = self.computers.entry(computer).or_default();
        if known.session == session {
            return;
        }
        known.session = session;
        if session.is_some() {
            known.answers = true;
            known.only_looks = false;
        }
        if self
            .tab
            .as_ref()
            .is_some_and(|tab| tab.at == Some(computer))
        {
            // Whatever was open is over with the last session, so nothing has to be closed.
            self.with(out, |tab, _, turn| {
                tab.rest(turn);
                tab.list.new_session();
                if let Some(page) = &mut tab.page {
                    page.new_session();
                }
            });
        }
    }

    fn stop(&mut self, out: &mut Vec<Order>) {
        let is_offered = self.stop_of_the_page().0 == StopButton::Offered;
        self.with(out, |tab, _, turn| {
            if let Some(page) = tab.page.as_ref().filter(|_| is_offered) {
                tab.stops.press(&page.shell.task, turn);
            }
        });
    }

    fn stop_ended(&mut self, number: Number, end: &StopEnd) {
        let Some(tab) = &mut self.tab else { return };
        let brought = tab.stops.ended(number, end);
        if let Some(shell) = brought.shell {
            tab.learn(&shell, self.now);
        }
        if let Some(link) = brought.only_looks
            && let Some(computer) = self.computers.get_mut(&link.computer)
            && computer.session == Some(link.session)
        {
            computer.only_looks = true;
        }
    }

    /// Whether the computer of the tab doesn't answer, and whether this phone may only look there.
    fn computer(&self) -> (bool, bool) {
        let at = self.tab.as_ref().and_then(|tab| tab.at);
        let computer = at.and_then(|at| self.computers.get(&at));
        computer.map_or((true, false), |computer| {
            let is_silent = computer.session.is_none() || !computer.answers;
            (is_silent, computer.only_looks)
        })
    }

    fn stop_of_the_page(&self) -> (StopButton, Option<crate::StopSaid>) {
        let (is_silent, only_looks) = self.computer();
        let page = self
            .tab
            .as_ref()
            .and_then(|tab| Some((tab, tab.page.as_ref()?)));
        page.map_or((StopButton::Nothing, None), |(tab, page)| {
            (tab.stops).view(&page.shell, page.is_gone(), only_looks, is_silent)
        })
    }

    /// The last thing after each event: asks for what is missing now, and notes what the time alone has changed.
    fn settle(&mut self, out: &mut Vec<Order>) {
        let (choice, is_resting) = (self.choice, self.is_resting);
        self.with(out, |tab, _, turn| {
            tab.stops.tick(turn.now);
            if let Some(page) = &mut tab.page {
                page.tick(turn.now);
            }
            if tab.is_in_front && !is_resting {
                tab.list.follow(&tab.fonso, choice, turn);
                if let Some(page) = &mut tab.page {
                    page.follow(turn);
                }
            }
        });
        let (is_silent, _) = self.computer();
        let stop = self.stop_of_the_page();
        let now = self.now;
        let Some(tab) = &mut self.tab else { return };
        tab.list.settle(!is_silent, now);
        let facts = Facts {
            state: tab.list.state(!is_silent),
            is_silent,
            cut: tab.list.cut(),
            computer: tab.at,
            choice,
        };
        if tab.said != Some(facts) {
            tab.said = Some(facts);
            tab.list.is_new = true;
        }
        let is_current = tab.list.is_current(!is_silent);
        if let Some(page) = &mut tab.page {
            page.settle(is_current, stop, now);
        }
    }

    /// When the next [`Event::Tick`] is due at the latest, on the steady clock. None while nothing changes by the time alone.
    pub fn wake_at(&self) -> Option<Millis> {
        let tab = self.tab.as_ref()?;
        if self.is_resting {
            return None;
        }
        let is_current = tab.list.is_current(!self.computer().0);
        let page = tab.page.as_ref();
        let page = page.and_then(|page| page.wake_at(is_current, self.now));
        [tab.list.wake_at(), page, tab.stops.wake_at()]
            .into_iter()
            .flatten()
            .min()
    }

    /* ------------------------------------------------------------- the screen */

    /// Whether [`take_news`](Self::take_news) has something.
    pub fn has_news(&self) -> bool {
        self.tab
            .as_ref()
            .is_some_and(|tab| tab.list.is_new || tab.page.as_ref().is_some_and(|page| page.is_new))
    }

    /// What is new since the last time. A row that nobody would see change isn't.
    pub fn take_news(&mut self) -> News {
        let Some(tab) = &mut self.tab else {
            return News::default();
        };
        let list = std::mem::take(&mut tab.list.is_new)
            .then_some(tab.said)
            .flatten()
            .map(|facts| Commands {
                fonso: tab.fonso.clone(),
                computer: facts.computer,
                choice: facts.choice,
                state: facts.state,
                is_silent: facts.is_silent,
                runs: tab.list.runs(),
                rows: tab.list.rows(),
                cut: facts.cut,
            });
        let page = tab.page.as_mut().filter(|page| page.is_new);
        let shell = page.map(Page::view);
        if let Some(page) = &tab.page {
            self.last_text = self.last_text.max(page.last_text());
        }
        News { list, shell }
    }

    /// The screen has lost what it had, and needs all of it.
    pub fn start_over(&mut self) {
        if let Some(tab) = &mut self.tab {
            tab.list.is_new = true;
            if let Some(page) = &mut tab.page {
                page.is_new = true;
            }
        }
    }

    fn page(&self) -> Option<&Page> {
        self.tab.as_ref()?.page.as_ref()
    }

    /// The lines of the open page's output from this one on, at most 200 of them and at most 64 KB.
    pub fn lines_from(&self, first: u64) -> Option<StepLines> {
        Some(self.page()?.lines_from(first))
    }

    /// As many lines right before this one.
    pub fn lines_before(&self, end: u64) -> Option<StepLines> {
        Some(self.page()?.lines_before(end))
    }

    /// Whether the open page still has the output that the screen knows by this number.
    pub fn has_output(&self, number: u64) -> bool {
        self.page().is_some_and(|page| page.body().name == number)
    }

    /// "Copy": all of the output that is here, if it isn't too large for that.
    pub fn copy(&self) -> Option<Copied> {
        Some(self.page()?.copy())
    }

    /// "Share": all of the output that is here, for a file.
    pub fn whole_output(&self) -> Option<&str> {
        Some(&self.page()?.body().text)
    }
}

impl Tab {
    fn new(fonso: Arc<str>, at: Option<ComputerId>) -> Self {
        Self {
            fonso,
            at,
            from: at,
            is_in_front: true,
            list: Listing::default(),
            page: None,
            stops: Stops::default(),
            said: None,
        }
    }

    fn close_page(&mut self, turn: &mut Turn) {
        if let Some(mut page) = self.page.take() {
            page.rest(turn);
        }
    }

    fn rest(&mut self, turn: &mut Turn) {
        self.list.rest(turn);
        if let Some(page) = &mut self.page {
            page.rest(turn);
        }
    }

    fn begin_anew(&mut self, turn: &mut Turn) {
        self.list.rest(turn);
        self.list = Listing::default();
        self.list.is_new = true;
    }

    fn notice(&mut self, number: Number, body: &[u8], turn: &mut Turn) {
        if self.list.is_watch(number) {
            let told = self.list.notice(&self.fonso, body, turn);
            self.page_hears(&told, turn.now);
            return;
        }
        let page = self.page.as_mut();
        let Some(page) = page.filter(|page| page.is_watch(number)) else {
            return;
        };
        if let Entry::End(shell) = page.notice(body, turn.now) {
            self.learn(&shell, turn.now);
        }
    }

    /// The list has changed, and the open page is about one of its commands.
    fn page_hears(&mut self, told: &Told, now: Now) {
        let Some(page) = &mut self.page else { return };
        let is_about_it = match told {
            Told::Nothing => false,
            Told::Whole => true,
            Told::One(task) => *task == page.shell.task,
        };
        if !is_about_it {
            return;
        }
        match self.list.get(&page.shell.task) {
            Some(shell) => page.sees(shell, *told == Told::Whole, now),
            None if self.list.is_whole() => page.is_not_listed(),
            None => {}
        }
    }

    /// An answer beside the list has brought the row of a command.
    fn learn(&mut self, shell: &Shell, now: Now) {
        self.list.learn(shell, now);
        if let Some(page) = &mut self.page
            && page.shell.task == shell.task
        {
            page.sees(shell, false, now);
        }
    }
}
