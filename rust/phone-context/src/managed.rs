//! What Magic Context says of a chat: what fills its context, the summary under way, and why it has rebuilt the history.
//!
//! It names a chat by its runner, too, which only Fonsos and Projects knows. So that is asked first, once for the tab and the
//! panel.

use std::sync::Arc;

use phone_merge::FonsoId;

use crate::{
    events::{Address, Failure, Millis},
    held::Steps,
    rows::{Bar, Breakdown, Fills, PanelFills, StepKey, Summary, Tokens},
    turn::{OFTEN, Pause, SECOND, Turn, What, is_not_offered},
    wire::{self, Filling},
};

/// Such a session is never recorded, and always runs at the runner of the same name.
const OWN: &str = "broca";

/// A watch that has stood for so long was a good one, whatever ended it.
const STOOD: Millis = 10 * SECOND;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Watching {
    /// It isn't open, and is opened from this moment on.
    Closed(Option<Millis>),
    Opening,
    Stands(Millis),
    /// Things are read from time to time instead.
    GivenUp,
}

/// What is held of the last answer about what fills the context.
#[derive(Clone, Debug, Default)]
enum Known {
    #[default]
    Nothing,
    Measured(Arc<Breakdown>),
    NotManaged(Option<Tokens>),
    CannotBreakDown,
    StartsWithNextMessage,
}

/// The newest step that was here when Magic Context was asked. The outer `None` says that the steps weren't read yet.
type Newest = Option<Option<StepKey>>;

/// What a refusal of Magic Context means for asking again.
enum Refused {
    /// The computer doesn't have it, or doesn't let this phone use it.
    NotOffered,
    /// The runner isn't the right one, or not any more.
    OtherRunner,
    /// It can't do this for this chat.
    ThisChat,
    /// There's nothing to say before the chat's next message, and nothing is loading. So only something new in the chat, or the
    /// person, is a reason to ask again.
    NextMessage,
    /// Asking again can help.
    Passes,
}

impl Refused {
    fn of(failure: &Failure) -> Self {
        let Failure::Refused { code, detail } = failure else {
            // Without an answer there is no code, and asking again can help.
            return Self::Passes;
        };
        match code.as_str() {
            code if wire::starts_with_next_message(code, detail.as_deref()) => Self::NextMessage,
            "session_runner_mismatch" | "session_ambiguous" => Self::OtherRunner,
            // An older version says the first one also when a reading has failed for a moment. So it doesn't count for longer than
            // the tab is in front.
            "app_op_unavailable" | "invalid_params" | "session_not_found" | "reply_too_large"
            | "fed_body_too_large" => Self::ThisChat,
            code if is_not_offered(code) => Self::NotOffered,
            _ => Self::Passes,
        }
    }
}

#[derive(Debug)]
pub(crate) struct Managed {
    runner: Option<Arc<str>>,
    runner_at: Option<Millis>,
    runner_pause: Pause,
    /// The runner was asked for once more, because Magic Context didn't accept it, and nothing has worked since.
    was_other_runner: bool,

    known: Known,
    /// Names the breakdown that is held, so that the same one isn't sent again.
    version: Option<Arc<str>>,
    is_due: bool,
    /// The panel waits for its one reading.
    pub panel_waits: bool,
    asked_at: Option<Millis>,
    again_at: Option<Millis>,
    pause: Pause,
    pub has_failed: bool,
    is_stopped: bool,
    /// The computer doesn't show steps, so none of them tells of a change.
    is_without_steps: bool,
    /// How many [news](Steps::news) of the steps there were when the breakdown was last asked for.
    seen: u64,
    /// The newest step at that time.
    newest: Newest,
    /// Magic Context has said that it starts with the chat's next message.
    waits_for_message: bool,
    /// Something was told of the chat since that question. Its answer can be from before.
    was_noticed: bool,

    watch: Watching,
    watch_pause: Pause,
    /// A watch has ended since the tab came to the front. What has happened until the next one stands wasn't told.
    had_a_break: bool,

    pub summary: Option<Summary>,
    summary_is_due: bool,
    summary_asked_at: Option<Millis>,
    summary_again_at: Option<Millis>,
    summary_is_stopped: bool,

    /// The views that were asked about.
    views: Vec<u64>,
    why_at: Option<Millis>,
    why_pause: Pause,
    why_is_stopped: bool,
    /// The reasons aren't there before the chat's next message either.
    why_waits_for_message: bool,
}

impl Managed {
    pub fn new() -> Self {
        Self {
            runner: None,
            runner_at: None,
            runner_pause: Pause::new(SECOND),
            was_other_runner: false,
            known: Known::Nothing,
            version: None,
            is_due: true,
            panel_waits: false,
            asked_at: None,
            again_at: None,
            pause: Pause::new(OFTEN),
            has_failed: false,
            is_stopped: false,
            is_without_steps: false,
            seen: 0,
            newest: None,
            waits_for_message: false,
            was_noticed: false,
            watch: Watching::Closed(None),
            watch_pause: Pause::new(SECOND),
            had_a_break: false,
            summary: None,
            summary_is_due: true,
            summary_asked_at: None,
            summary_again_at: None,
            summary_is_stopped: false,
            views: Vec::new(),
            why_at: None,
            why_pause: Pause::new(SECOND),
            why_is_stopped: false,
            why_waits_for_message: false,
        }
    }

    /// The tab has come to the front, or there is a new session. Nothing is open.
    pub fn begin(&mut self) {
        let before = std::mem::replace(self, Self::new());
        self.runner = before.runner;
        self.known = before.known;
        self.version = before.version;
        self.panel_waits = before.panel_waits;
        self.summary = before.summary;
    }

    /// Whether a reading has ever said something of this chat.
    pub fn knows(&self) -> bool {
        !matches!(self.known, Known::Nothing)
    }

    /// The panel wants one reading.
    pub fn panel_opens(&mut self, tab_is_in_front: bool) {
        self.panel_waits = true;
        // Without the tab, a failure is that of an earlier panel.
        self.has_failed &= tab_is_in_front;
    }

    /// The person wants to know it now, whatever the last answer was. The answer to a question that `is_out` is new enough.
    pub fn pulled(&mut self, is_out: bool) {
        if !is_out {
            self.is_due = true;
            self.asked_at = None;
            self.again_at = None;
        }
        self.summary_is_due = true;
        self.summary_again_at = None;
        self.why_at = None;
        self.why_waits_for_message = false;
    }

    /// Does what is due for the tab, and with `is_in_front` false only what the panel waits for.
    pub fn pursue(
        &mut self,
        fonso: &FonsoId,
        at: &Address,
        steps: &mut Steps,
        is_whole: bool,
        is_in_front: bool,
        turn: &mut Turn,
    ) {
        let has_sections = turn.is_offered(at, What::Filling);
        if !has_sections {
            self.panel_waits = false;
        }
        let has_reasons = turn.is_offered(at, What::Why) && !self.why_is_stopped;
        let wants_reasons = is_in_front && has_reasons;
        if !self.panel_waits && !(is_in_front && has_sections) && !wants_reasons {
            return;
        }
        let Some(runner) = self.find_runner(fonso, at, turn) else {
            return;
        };
        if self.panel_waits && !turn.is_open(fonso, What::Filling) {
            self.ask_what_fills(fonso, at, &runner, steps, is_whole, turn);
        }
        if !is_in_front {
            return;
        }
        if has_sections && !(self.is_stopped && self.summary_is_stopped) {
            self.watch(fonso, at, &runner, turn);
        } else {
            // Nobody would do anything with its notices.
            turn.give_up(fonso, |what| what == What::ContextWatch);
        }
        if has_sections {
            self.read_what_fills(fonso, at, &runner, steps, is_whole, turn);
            self.read_summary(fonso, at, &runner, turn);
        }
        if wants_reasons
            && is_whole
            && !self.why_waits_for_message
            && !turn.is_open(fonso, What::Why)
            && turn.has_come(self.why_at)
        {
            let views = steps.views_to_explain(wire::VIEWS);
            if !views.is_empty() {
                turn.ask(fonso, at, What::Why, wire::why(at, &runner, &views));
                self.views = views;
            }
        }
    }

    /* ------------------------------------------------------- the runner */

    fn find_runner(&mut self, fonso: &FonsoId, at: &Address, turn: &mut Turn) -> Option<Arc<str>> {
        if self.runner.is_none() && &*at.harness == OWN {
            self.runner = Some(at.harness.clone());
        }
        if self.runner.is_none() && !turn.is_open(fonso, What::Runner) {
            if !turn.is_offered(at, What::Runner) {
                self.panel_waits = false;
                self.has_failed = true;
            } else if turn.has_come(self.runner_at) {
                turn.ask(fonso, at, What::Runner, wire::chat(at));
            }
        }
        self.runner.clone()
    }

    pub fn runner_came(&mut self, result: Result<Vec<u8>, Failure>, at: &Address, turn: &mut Turn) {
        let read = result.map(|body| wire::runner(&body));
        let why = match read {
            Ok(Ok(Some(runner))) => {
                self.runner = Some(runner);
                self.has_failed = false;
                return;
            }
            Ok(Ok(None)) => "no runner".to_owned(),
            Ok(Err(why)) => why.to_string(),
            Err(failure) => {
                if let Failure::Refused { code, .. } = &failure
                    && is_not_offered(code)
                {
                    turn.is_not_offered(at, What::Runner);
                }
                word(&failure)
            }
        };
        turn.log(What::Runner, &why);
        self.panel_waits = false;
        self.has_failed = true;
        self.runner_at = turn.after(self.runner_pause.next());
    }

    /// Magic Context doesn't accept the runner. Says whether another one is asked for.
    fn is_other_runner(&mut self, fonso: &FonsoId, at: &Address, turn: &mut Turn) -> bool {
        if self.was_other_runner || &*at.harness == OWN {
            return false;
        }
        self.was_other_runner = true;
        self.runner = None;
        // Everything that was asked with the old one leads nowhere.
        turn.give_up(fonso, |what| is_ours(what) && what != What::Runner);
        self.watch = Watching::Closed(None);
        self.is_due = true;
        self.asked_at = None;
        self.summary_is_due = true;
        self.summary_again_at = None;
        // What it couldn't do for this chat was said about the old one, too.
        self.is_stopped = false;
        self.summary_is_stopped = false;
        self.why_is_stopped = false;
        true
    }

    /* ------------------------------------------------------- the watch */

    fn watch(&mut self, fonso: &FonsoId, at: &Address, runner: &str, turn: &mut Turn) {
        let Watching::Closed(from) = self.watch else {
            return;
        };
        if !turn.has_come(from) {
            return;
        }
        self.watch = if turn.is_offered(at, What::ContextWatch) {
            let params = wire::context_watch(at, runner);
            turn.ask(fonso, at, What::ContextWatch, params);
            Watching::Opening
        } else {
            Watching::GivenUp
        };
    }

    /// Something may have changed that no notice has told.
    pub fn watch_stands(&mut self, has_no_steps: bool, turn: &Turn) {
        self.watch = Watching::Stands(turn.now.steady);
        self.summary_is_due = true;
        self.is_due |= has_no_steps && !self.waits_for_message;
    }

    pub fn notice(&mut self, body: &[u8], at: &Address, has_no_steps: bool) {
        if wire::is_about(body, at) {
            self.summary_is_due = true;
            // The first word of a watch is about no message, unless one may have come while there was no watch.
            let is_news = self.had_a_break || !wire::is_beginning(body);
            self.is_due |= has_no_steps && !self.waits_for_message;
            self.is_due |= self.waits_for_message && is_news;
            self.was_noticed |= is_news;
        }
    }

    pub fn watch_ended(
        &mut self,
        result: Result<(), Failure>,
        fonso: &FonsoId,
        at: &Address,
        turn: &mut Turn,
    ) {
        if let Watching::Stands(since) = self.watch
            && turn.now.steady - since >= STOOD
        {
            self.watch_pause = Pause::new(SECOND);
        }
        self.watch = Watching::Closed(turn.after(self.watch_pause.next()));
        self.had_a_break = true;
        if let Err(failure @ Failure::Refused { .. }) = &result {
            turn.log(What::ContextWatch, &word(failure));
            match Refused::of(failure) {
                Refused::NotOffered => turn.is_not_offered(at, What::ContextWatch),
                Refused::OtherRunner if self.is_other_runner(fonso, at, turn) => {}
                Refused::OtherRunner | Refused::ThisChat => self.watch = Watching::GivenUp,
                Refused::NextMessage | Refused::Passes => {}
            }
        }
    }

    fn is_told(&self) -> bool {
        matches!(self.watch, Watching::Stands(_))
    }

    /* ------------------------------------------------------- what fills the context */

    fn read_what_fills(
        &mut self,
        fonso: &FonsoId,
        at: &Address,
        runner: &str,
        steps: &Steps,
        is_whole: bool,
        turn: &mut Turn,
    ) {
        if self.is_stopped || turn.is_open(fonso, What::Filling) {
            return;
        }
        let next = self.asked_at.map(|asked| asked + OFTEN);
        let was_without_steps = self.is_without_steps;
        self.is_without_steps = turn.no_steps(at).is_some();
        if self.waits_for_message {
            self.is_due |= self.has_a_new_step(steps, is_whole);
            if self.is_due && turn.has_come(next) {
                self.ask_what_fills(fonso, at, runner, steps, is_whole, turn);
            }
            return;
        }
        // Until now a notice of Magic Context led to no reading, because a step was expected to do it.
        self.is_due |= self.is_without_steps && !was_without_steps;
        if !self.is_without_steps {
            self.is_due |= is_whole && self.seen != steps.news;
        } else if !self.is_told() {
            // Neither a step nor a notice will tell that something has changed.
            self.is_due |= turn.has_come(next);
        }
        if self.is_due && turn.has_come(next) && turn.has_come(self.again_at) {
            self.ask_what_fills(fonso, at, runner, steps, is_whole, turn);
        }
    }

    /// Whether the chat has another newest step than when Magic Context was asked. The steps of before are no new ones only because
    /// they are read now.
    fn has_a_new_step(&mut self, steps: &Steps, is_whole: bool) -> bool {
        if !is_whole {
            return false;
        }
        let newest = steps.newest();
        let before = self.newest.get_or_insert_with(|| newest.cloned());
        before.as_ref() != newest
    }

    fn ask_what_fills(
        &mut self,
        fonso: &FonsoId,
        at: &Address,
        runner: &str,
        steps: &Steps,
        is_whole: bool,
        turn: &mut Turn,
    ) {
        self.is_due = false;
        self.seen = steps.news;
        self.was_noticed = false;
        self.newest = is_whole.then(|| steps.newest().cloned());
        // Whatever leads to this question can have brought the reasons, too.
        self.why_waits_for_message = false;
        self.asked_at = Some(turn.now.steady);
        let params = wire::breakdown(at, runner, self.version.as_deref());
        turn.ask(fonso, at, What::Filling, params);
    }

    pub fn filling_came(
        &mut self,
        result: Result<Vec<u8>, Failure>,
        fonso: &FonsoId,
        at: &Address,
        turn: &mut Turn,
    ) -> bool {
        let why = match result {
            Ok(body) => match wire::filling(&body) {
                Ok(filling) => {
                    self.was_other_runner = false;
                    self.waits_for_message = false;
                    if let Filling::New { version, what } = filling {
                        self.version = version;
                        self.known = match what {
                            Ok(breakdown) => Known::Measured(Arc::new(breakdown)),
                            Err(total) => Known::NotManaged(total),
                        };
                    }
                    self.panel_waits = false;
                    self.has_failed = false;
                    self.again_at = None;
                    self.pause = Pause::new(OFTEN);
                    return true;
                }
                Err(why) => why.to_string(),
            },
            Err(failure) => {
                let code = word(&failure);
                match Refused::of(&failure) {
                    Refused::OtherRunner if self.is_other_runner(fonso, at, turn) => {
                        turn.log(What::Filling, &code);
                        return false;
                    }
                    Refused::NextMessage => {
                        turn.log(What::Filling, &code);
                        self.known = Known::StartsWithNextMessage;
                        self.version = None;
                        self.waits_for_message = true;
                        self.is_due |= self.was_noticed;
                        self.panel_waits = false;
                        self.has_failed = false;
                        self.again_at = None;
                        self.pause = Pause::new(OFTEN);
                        return true;
                    }
                    Refused::NotOffered => {
                        turn.is_not_offered(at, What::Filling);
                        self.cannot();
                    }
                    Refused::ThisChat | Refused::OtherRunner => self.cannot(),
                    Refused::Passes => {}
                }
                code
            }
        };
        turn.log(What::Filling, &why);
        self.panel_waits = false;
        self.waits_for_message = false;
        if !self.is_stopped {
            self.has_failed = true;
            self.is_due = true;
            self.again_at = turn.after(self.pause.next());
        }
        false
    }

    fn cannot(&mut self) {
        self.is_stopped = true;
        self.has_failed = false;
        self.known = Known::CannotBreakDown;
        self.version = None;
    }

    /// What fills the context. `last` is what the provider has counted in the last prompt.
    pub fn fills(&self, last: Option<Tokens>, is_offered: bool) -> Fills {
        match &self.known {
            _ if !is_offered => Fills::CannotBreakDown,
            Known::Measured(breakdown) => Fills::Measured(breakdown.clone()),
            Known::NotManaged(total) => Fills::NotManaged {
                provider: total.filter(|total| total.count > 0).or(last),
            },
            Known::CannotBreakDown => Fills::CannotBreakDown,
            Known::StartsWithNextMessage => Fills::StartsWithNextMessage,
            Known::Nothing if self.has_failed => Fills::NotRead,
            Known::Nothing => Fills::Reading,
        }
    }

    /* ------------------------------------------------------- the summary */

    fn read_summary(&mut self, fonso: &FonsoId, at: &Address, runner: &str, turn: &mut Turn) {
        if self.summary_is_stopped || turn.is_open(fonso, What::Summarizer) {
            return;
        }
        if !self.is_told() {
            let next = self.summary_asked_at.map(|asked| asked + OFTEN);
            self.summary_is_due |= turn.has_come(next);
        }
        if self.summary_is_due && turn.has_come(self.summary_again_at) {
            self.summary_is_due = false;
            self.summary_asked_at = Some(turn.now.steady);
            turn.ask(fonso, at, What::Summarizer, wire::summarizer(at, runner));
        }
    }

    pub fn summary_came(
        &mut self,
        result: Result<Vec<u8>, Failure>,
        fonso: &FonsoId,
        at: &Address,
        turn: &mut Turn,
    ) -> bool {
        let why = match result {
            Ok(body) => match wire::summary(&body) {
                Ok(summary) => {
                    self.was_other_runner = false;
                    self.summary = summary;
                    self.summary_again_at = None;
                    return true;
                }
                Err(why) => why.to_string(),
            },
            Err(failure) => {
                let code = word(&failure);
                match Refused::of(&failure) {
                    Refused::OtherRunner if self.is_other_runner(fonso, at, turn) => {
                        turn.log(What::Summarizer, &code);
                        return false;
                    }
                    // The summaries of such a chat work, so Magic Context never says that here.
                    Refused::NextMessage | Refused::Passes => {}
                    refused => {
                        if matches!(refused, Refused::NotOffered) {
                            turn.is_not_offered(at, What::Summarizer);
                        }
                        self.summary = None;
                        self.summary_is_stopped = true;
                    }
                }
                code
            }
        };
        turn.log(What::Summarizer, &why);
        self.summary_is_due = true;
        self.summary_again_at = turn.after(OFTEN);
        false
    }

    /* ------------------------------------------------------- why the history was rebuilt */

    pub fn reasons_came(
        &mut self,
        result: Result<Vec<u8>, Failure>,
        steps: &mut Steps,
        fonso: &FonsoId,
        at: &Address,
        turn: &mut Turn,
    ) {
        let asked = std::mem::take(&mut self.views);
        let why = match result {
            Ok(body) => match wire::reasons(&body) {
                Ok(Some(reasons)) => {
                    self.why_at = None;
                    self.why_pause = Pause::new(SECOND);
                    return steps.explain(&asked, reasons);
                }
                Ok(None) => "not ready".to_owned(),
                Err(why) => why.to_string(),
            },
            Err(failure) => {
                let code = word(&failure);
                match Refused::of(&failure) {
                    Refused::OtherRunner if self.is_other_runner(fonso, at, turn) => {
                        return turn.log(What::Why, &code);
                    }
                    Refused::NextMessage => {
                        self.why_waits_for_message = true;
                        return turn.log(What::Why, &code);
                    }
                    Refused::Passes => {}
                    Refused::NotOffered => turn.is_not_offered(at, What::Why),
                    Refused::OtherRunner | Refused::ThisChat => self.why_is_stopped = true,
                }
                code
            }
        };
        turn.log(What::Why, &why);
        self.why_at = turn.after(self.why_pause.next());
    }
}

/// Whether something was asked for this part.
fn is_ours(what: What) -> bool {
    !crate::follow::is_ours(what)
}

/// For the record.
fn word(failure: &Failure) -> String {
    match failure {
        Failure::Refused { code, .. } => code.clone(),
        Failure::WayLost => "no answer".to_owned(),
    }
}

impl Breakdown {
    /// The same total and the same parts as one bar.
    pub fn bar(&self) -> Bar {
        Bar {
            total: self.total,
            window: self.window,
            used: self.used,
            is_past_the_window: self.is_past_the_window,
            measured_at: self.measured_at,
            stretches: self.stretches.clone(),
        }
    }
}

impl From<Fills> for PanelFills {
    fn from(fills: Fills) -> Self {
        match fills {
            Fills::Reading => Self::Reading,
            Fills::Measured(breakdown) => Self::Bar(breakdown.bar()),
            Fills::NotManaged { provider } => Self::NotManaged { provider },
            Fills::CannotBreakDown => Self::CannotBreakDown,
            Fills::StartsWithNextMessage => Self::StartsWithNextMessage,
            Fills::NotRead => Self::NotRead,
        }
    }
}
