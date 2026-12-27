//! The object that holds the pages: what happens goes in, and what is to be done and shown comes out.

use std::collections::BTreeMap;

use phone_merge::FonsoId;

use crate::{
    events::{Address, ComputerId, Event, Failure, Millis, Now, Number, Output},
    follow::Follow,
    managed::Managed,
    rows::{Batch, Facts, Fills, PanelFills, StepsStand},
    turn::{Computer, Open, Turn, What},
};

/// The pages of so many Fonsos stay in memory.
const KEPT: usize = 3;

/// The tabs "Context" of the last Fonsos, and what the panel of a creature shows of them.
///
/// Each event goes to [`handle`](Self::handle), which says what is to be done. After it, [`wake_at`](Self::wake_at) names the
/// moment of the next [`Tick`](Event::Tick), and [`take`](Self::take) and [`take_panel`](Self::take_panel) give what the screen
/// has to change, whenever the screen has time for it.
#[derive(Debug, Default)]
pub struct Contexts {
    /// The one that was looked at last is at the end.
    pages: Vec<Page>,
    in_front: Option<FonsoId>,
    panel: Option<FonsoId>,
    panel_taken: Option<PanelFills>,
    computers: BTreeMap<ComputerId, Computer>,
    open: BTreeMap<Number, Open>,
    last_number: u64,
    /// Goes up with each batch, whichever page it's for.
    revision: u64,
    wake: Option<Millis>,
}

#[derive(Debug)]
struct Page {
    fonso: FonsoId,
    /// Where its chat is now.
    at: Option<Address>,
    /// The chat that the contents are of.
    of: Option<Address>,
    follow: Follow,
    managed: Managed,
    heard_at: Option<i64>,
    facts_taken: Option<Facts>,
}

impl Page {
    fn new(fonso: FonsoId) -> Self {
        Self {
            fonso,
            at: None,
            of: None,
            follow: Follow::new(),
            managed: Managed::new(),
            heard_at: None,
            facts_taken: None,
        }
    }

    /// Nothing of what is held belongs to the chat any more.
    fn empty(&mut self) {
        let waits = self.managed.panel_waits;
        let fonso = self.fonso.clone();
        *self = Self::new(fonso);
        self.managed.panel_waits = waits;
    }

    /// Goes on from what is held. Nothing is open.
    fn begin(&mut self) {
        self.follow.begin();
        self.managed.begin();
    }

    fn fills(&self, computers: &BTreeMap<ComputerId, Computer>) -> Fills {
        let last = self.follow.steps.last_prompt();
        let known = self.at.as_ref().and_then(|at| computers.get(&at.computer));
        let is_offered = known.is_none_or(|known| known.offers(What::Filling));
        self.managed.fills(last, is_offered)
    }

    fn facts(&self, computers: &BTreeMap<ComputerId, Computer>) -> Facts {
        let known = self.at.as_ref().and_then(|at| computers.get(&at.computer));
        let steps = &self.follow.steps;
        Facts {
            steps: match known.filter(|known| known.session.is_some()) {
                None => StepsStand::Resting,
                Some(known) => {
                    (known.no_steps).map_or_else(|| self.follow.stands(), StepsStand::Unavailable)
                }
            },
            older: self.follow.older(known.zip(self.at.as_ref()).is_none_or(
                // Without a session nobody knows what the next one can do.
                |(known, at)| known.no_steps.is_none() && known.goes_back(at),
            )),
            whole_down_to: steps.whole_down_to(),
            undated: steps.undated,
            unreadable: steps.unreadable(),
            cache: steps.cache(),
            fills: self.fills(computers),
            fills_failed: self.managed.has_failed,
            summary: self.managed.summary.clone(),
        }
    }
}

impl Contexts {
    /// Nothing is known yet, and nothing is in front.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes in what has happened, and says what is to be done.
    pub fn handle(&mut self, now: Now, event: Event) -> Output {
        let mut out = Output::default();
        self.wake = None;
        let mut turn = Turn {
            now,
            computers: &mut self.computers,
            open: &mut self.open,
            last_number: &mut self.last_number,
            wake: &mut self.wake,
            out: &mut out,
        };
        match event {
            Event::Open { fonso, at } => {
                if self.in_front.as_ref() != Some(&fonso) {
                    leave(&mut self.in_front, &mut self.pages, &mut turn);
                    // The panel's reading is one of the tab now.
                    turn.give_up(&fonso, |_| true);
                    let page = page(&mut self.pages, &fonso);
                    page.begin();
                    self.in_front = Some(fonso.clone());
                }
                let page = page(&mut self.pages, &fonso);
                page.follow.steps.is_lost();
                is_at(page, at, &mut turn);
            }
            Event::Left => leave(&mut self.in_front, &mut self.pages, &mut turn),
            Event::NearTheEnd(fonso) => {
                if self.in_front.as_ref() == Some(&fonso)
                    && let Some(page) = find(&mut self.pages, &fonso)
                    && (page.at.as_ref()).is_some_and(|at| turn.session(at).is_some())
                {
                    page.follow.near_the_end();
                }
            }
            Event::Pulled(fonso) => {
                if self.in_front.as_ref() == Some(&fonso)
                    && let Some(page) = find(&mut self.pages, &fonso)
                {
                    page.managed.pulled(turn.is_open(&fonso, What::Filling));
                }
            }
            Event::PanelOpened { fonso, at } => {
                let in_front = self.in_front.as_ref();
                close_panel(&mut self.panel, in_front, &mut self.pages, &mut turn);
                let page = page(&mut self.pages, &fonso);
                is_at(page, at, &mut turn);
                page.managed
                    .panel_opens(self.in_front.as_ref() == Some(&fonso));
                self.panel = Some(fonso);
                self.panel_taken = None;
            }
            Event::PanelClosed => {
                let in_front = self.in_front.as_ref();
                close_panel(&mut self.panel, in_front, &mut self.pages, &mut turn);
            }
            Event::Moved { fonso, at } => {
                if let Some(page) = find(&mut self.pages, &fonso) {
                    is_at(page, at, &mut turn);
                }
            }
            Event::Session {
                computer,
                session,
                steps_summary,
            } => {
                turn.new_session(computer, session, steps_summary);
                for page in &mut self.pages {
                    if (page.at.as_ref()).is_some_and(|at| at.computer == computer) {
                        page.begin();
                        // Its one reading has failed in the last session, or it would know something. Without another one it would say
                        // "Reading" for as long as it's open.
                        page.managed.panel_waits |=
                            self.panel.as_ref() == Some(&page.fonso) && !page.managed.knows();
                    }
                }
            }
            Event::Answer { number, result } => {
                if let Some(open) = turn.is_over(number, false) {
                    answered(&mut self.pages, &open, result, &mut turn);
                }
            }
            Event::TooSlow(number) => {
                if let Some(open) = turn.is_over(number, true) {
                    let result = Err(Failure::WayLost);
                    answered(&mut self.pages, &open, result, &mut turn);
                }
            }
            Event::WatchStands(number) => {
                let its = turn.open.get(&number).cloned();
                if let Some((page, at, what)) = its_page(&mut self.pages, its.as_ref()) {
                    match what {
                        What::FeedWatch => page.follow.watch_stands(&turn),
                        _ => {
                            let has_no_steps = turn.no_steps(&at).is_some();
                            page.managed.watch_stands(has_no_steps, &turn);
                        }
                    }
                }
            }
            Event::Notice { number, body } => {
                let its = turn.open.get(&number).cloned();
                if let Some((page, at, what)) = its_page(&mut self.pages, its.as_ref()) {
                    match what {
                        What::FeedWatch => {
                            let is_reading = turn.is_open(&page.fonso, What::Feed);
                            let snapshot_is_open = turn.is_open(&page.fonso, What::NewestSnapshot);
                            page.follow
                                .notice(&body, is_reading, snapshot_is_open, &mut turn);
                        }
                        _ => {
                            let has_no_steps = turn.no_steps(&at).is_some();
                            page.managed.notice(&body, &at, has_no_steps);
                        }
                    }
                }
            }
            Event::WatchEnded { number, result } => {
                let its = turn.is_over(number, false);
                if let Some((page, at, what)) = its_page(&mut self.pages, its.as_ref()) {
                    let Page {
                        fonso,
                        follow,
                        managed,
                        ..
                    } = page;
                    match what {
                        What::FeedWatch => follow.watch_ended(result, &at, &mut turn),
                        _ => managed.watch_ended(result, fonso, &at, &mut turn),
                    }
                }
            }
            Event::Lost(fonso) => {
                if let Some(page) = find(&mut self.pages, &fonso) {
                    page.follow.steps.is_lost();
                }
                if self.panel.as_ref() == Some(&fonso) {
                    self.panel_taken = None;
                }
            }
            Event::Unpaired(computer) => {
                turn.new_session(computer, None, false);
                turn.computers.remove(&computer);
                let is_there =
                    |at: &Option<Address>| (at.as_ref()).is_some_and(|at| at.computer == computer);
                for page in &mut self.pages {
                    if is_there(&page.of) || is_there(&page.at) {
                        page.empty();
                    }
                }
            }
            Event::Tick => {}
        }
        for page in &mut self.pages {
            let is_in_front = self.in_front.as_ref() == Some(&page.fonso);
            pursue(page, is_in_front, &mut turn);
        }
        let (in_front, panel) = (&self.in_front, &self.panel);
        let is_looked_at = |page: &Page| {
            let fonso = Some(&page.fonso);
            in_front.as_ref() == fonso || panel.as_ref() == fonso
        };
        while self.pages.len() > KEPT {
            // At most two are looked at, so there is another one.
            let Some(oldest) = self.pages.iter().position(|page| !is_looked_at(page)) else {
                break;
            };
            self.pages.remove(oldest);
        }
        out
    }

    /// When a [`Tick`](Event::Tick) is needed next, on the steady clock.
    pub fn wake_at(&self) -> Option<Millis> {
        self.wake
    }

    /// Gives what is new on the tab that is in front, or `None` if there's nothing.
    pub fn take(&mut self) -> Option<Batch> {
        let fonso = self.in_front.clone()?;
        let page = find(&mut self.pages, &fonso)?;
        let facts = page.facts(&self.computers);
        if !page.follow.steps.has_changes() && page.facts_taken.as_ref() == Some(&facts) {
            return None;
        }
        page.facts_taken = Some(facts.clone());
        self.revision += 1;
        Some(Batch {
            fonso,
            revision: self.revision,
            steps: page.follow.steps.take_changes(),
            facts,
        })
    }

    /// Gives what the open panel shows of what fills the context, if that is new.
    pub fn take_panel(&mut self) -> Option<PanelFills> {
        let fonso = self.panel.clone()?;
        let page = find(&mut self.pages, &fonso)?;
        let fills = PanelFills::from(page.fills(&self.computers));
        if self.panel_taken.as_ref() == Some(&fills) {
            return None;
        }
        self.panel_taken = Some(fills.clone());
        Some(fills)
    }

    /// When a service has last said something of this Fonso's page, in milliseconds since 1970. For a computer that is silent, the
    /// page is as it was then.
    pub fn heard_at(&self, fonso: &FonsoId) -> Option<i64> {
        let page = self.pages.iter().find(|page| page.fonso == *fonso)?;
        page.heard_at
    }

    /// How many rows of steps were changed or handed out so far, for the tests that count work.
    #[doc(hidden)]
    pub fn work(&self) -> u64 {
        self.pages.iter().map(|page| page.follow.steps.work).sum()
    }
}

fn find<'a>(pages: &'a mut [Page], fonso: &FonsoId) -> Option<&'a mut Page> {
    pages.iter_mut().find(|page| page.fonso == *fonso)
}

/// The page of this Fonso as the last one, a new one if there is none.
fn page<'a>(pages: &'a mut Vec<Page>, fonso: &FonsoId) -> &'a mut Page {
    let page = match pages.iter().position(|page| page.fonso == *fonso) {
        Some(index) => pages.remove(index),
        None => Page::new(fonso.clone()),
    };
    pages.push(page);
    let last = pages.len() - 1;
    &mut pages[last]
}

fn its_page<'a>(
    pages: &'a mut [Page],
    open: Option<&Open>,
) -> Option<(&'a mut Page, Address, What)> {
    let open = open?;
    let page = find(pages, &open.fonso)?;
    let at = page.at.clone()?;
    Some((page, at, open.what))
}

/// The tab isn't in front any more. In whatever state it was, nothing of it goes on.
fn leave(in_front: &mut Option<FonsoId>, pages: &mut [Page], turn: &mut Turn) {
    let Some(fonso) = in_front.take() else {
        return;
    };
    turn.give_up(&fonso, |_| true);
    if let Some(page) = find(pages, &fonso) {
        page.follow.is_left();
        page.managed.begin();
    }
}

fn close_panel(
    panel: &mut Option<FonsoId>,
    in_front: Option<&FonsoId>,
    pages: &mut [Page],
    turn: &mut Turn,
) {
    let Some(fonso) = panel.take() else {
        return;
    };
    if let Some(page) = find(pages, &fonso) {
        page.managed.panel_waits = false;
    }
    if in_front != Some(&fonso) {
        turn.give_up(&fonso, |_| true);
    }
}

/// The chat is here now. What is held of another chat goes.
fn is_at(page: &mut Page, at: Option<Address>, turn: &mut Turn) {
    if page.at == at {
        return;
    }
    turn.give_up(&page.fonso, |_| true);
    if at.is_some() && page.of.is_some() && page.of != at {
        page.empty();
    } else {
        page.begin();
    }
    if at.is_some() {
        page.of.clone_from(&at);
    }
    page.at = at;
}

fn pursue(page: &mut Page, is_in_front: bool, turn: &mut Turn) {
    let Page {
        fonso,
        at,
        follow,
        managed,
        ..
    } = page;
    let Some(at) = at.as_ref().filter(|at| turn.session(at).is_some()) else {
        return;
    };
    if is_in_front {
        follow.pursue(fonso, at, turn);
    }
    let is_whole = follow.is_whole();
    managed.pursue(fonso, at, &mut follow.steps, is_whole, is_in_front, turn);
}

fn answered(pages: &mut [Page], open: &Open, result: Result<Vec<u8>, Failure>, turn: &mut Turn) {
    let Some((page, at, what)) = its_page(pages, Some(open)) else {
        return;
    };
    let Page {
        fonso,
        follow,
        managed,
        ..
    } = page;
    let at = &at;
    let is_news = match what {
        What::Feed => follow.page_came(result, at, turn),
        What::History => follow.older_came(result, at, turn),
        What::NewestSnapshot => follow.snapshot_came(result, at, turn),
        What::Earlier | What::EarlierSnapshot => follow.page_of_older_came(result, at, what, turn),
        What::Filling => managed.filling_came(result, fonso, at, turn),
        What::Summarizer => managed.summary_came(result, fonso, at, turn),
        What::Why => {
            managed.reasons_came(result, &mut follow.steps, fonso, at, turn);
            false
        }
        What::Runner => {
            managed.runner_came(result, at, turn);
            false
        }
        What::FeedWatch | What::ContextWatch => false,
    };
    if is_news {
        page.heard_at = Some(turn.now.real);
    }
}
