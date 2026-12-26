//! The deletion of the account that somebody has asked for: what is known of it, and stopping it.
//!
//! **It's no card.** It has no code and needs no signature, any device of the account may stop it, and it happens by itself. So
//! nothing here goes through the approval key, and a phone that never had one can stop it, too.
//!
//! Three things say something about it, and they can come in any order:
//!
//! - **A notice** says that it was asked for, or that it was cancelled. It has the state of that moment, so its time and its hold
//!   aren't shown.
//! - **A reading** says how it stands. It's as old as the moment at which it was asked for.
//! - **The answer to a cancelling.**
//!
//! Which of two is newer is decided by the version of the deletion, and never by which one has come later. One that was cancelled
//! never comes back: a new wish has a new id.

use cortexkit_fed_client::account_deletion::{DeletionError, DeletionHold, DeletionView};

use crate::calls::account_ended;
use crate::events::{Action, CallId, KeptDeletion, Millis};
use crate::facts::{Cancelled, CardId, Deletion, DeletionStands, Hold, Kind, Line, SignIn, Start};
use crate::limits::{AFTER_ITS_TIME, SENDING};
use crate::machine::Known;
use crate::turn::Turn;

/// What is known about deletions of this account.
#[derive(Default)]
pub(crate) struct Deletions {
    pending: Option<Pending>,
    /// Those that were cancelled, by their ids. There are hardly ever two of them in one run of the app.
    over: Vec<String>,
    /// The one that was asked for last, of all that were told. The account has only one at a time, so every older one is over, also when
    /// nobody has said so.
    newest: Option<(Millis, String)>,
    /// The last one that has ended, until the person has seen how.
    ended: Option<Ended>,
    /// What the store has.
    kept: Option<KeptDeletion>,
}

struct Pending {
    view: DeletionView,
    /// The view is from a reading and not from a notice, so its time and its hold may be shown.
    is_read: bool,
    /// The event since which it's known. An older reading that doesn't have it says nothing.
    as_of: u64,
    /// The account was asked for this time of its own.
    was_read_for: Option<Millis>,
    stopping: Stopping,
    line: Option<Line>,
}

struct Ended {
    facts: Deletion,
    /// The cancelling whose answer may still come and say more.
    call: Option<CallId>,
}

/// How far this phone is with stopping it.
#[derive(Clone, Copy)]
enum Stopping {
    No,
    Sent {
        call: CallId,
        until: Millis,
        is_with_new_token: bool,
    },
    /// The token wasn't taken, so nothing has happened yet. It's sent once more with a new one.
    Renews,
    /// The answer doesn't say what has become of it. Only a reading that was begun since this event does.
    Looks {
        why: Why,
        since: u64,
        has_failed: bool,
    },
}

/// Why the account has to be asked after a cancelling.
#[derive(Clone, Copy, PartialEq)]
enum Why {
    AnswerLost,
    /// "There's nothing to cancel."
    NothingThere,
}

fn millis(text: &str) -> Millis {
    text.parse().unwrap_or(Millis::MAX)
}

/// The types of the library take only whole numbers, but as long ones as they like.
fn version(view: &DeletionView) -> u64 {
    view.state_version.parse().unwrap_or(u64::MAX)
}

fn id_of(view: &DeletionView) -> CardId {
    CardId {
        kind: Kind::Deletion,
        id: view.deletion_id.clone(),
    }
}

/// When it was asked for. The greater one is the later one.
fn age_of(view: &DeletionView) -> (Millis, String) {
    (millis(&view.created_at_ms), view.deletion_id.clone())
}

impl Pending {
    fn new(view: DeletionView, is_read: bool, as_of: u64) -> Self {
        Self {
            view,
            is_read,
            as_of,
            was_read_for: None,
            stopping: Stopping::No,
            line: None,
        }
    }

    fn facts(&self, stands: DeletionStands, real: Millis) -> Deletion {
        let at = millis(&self.view.execute_after_ms);
        Deletion {
            id: id_of(&self.view),
            asked: millis(&self.view.created_at_ms),
            sign_in: match self.view.requested_method.as_str() {
                "email" => SignIn::Email,
                "github" => SignIn::GitHub,
                "passkey" => SignIn::Passkey,
                "apple" => SignIn::Apple,
                "google" => SignIn::Google,
                _ => SignIn::NotRecorded,
            },
            starts: self.is_read.then(|| Start {
                at,
                hold: self.view.automatic_hold.map(|hold| match hold {
                    DeletionHold::CoverageIncomplete => Hold::NotAllDevicesKnow,
                    DeletionHold::SecurityEmailUnavailable => Hold::MailNotAccepted,
                    // A later version of the library may know more of them. That there is one counts.
                    _ => Hold::Other,
                }),
                is_due: at <= real,
            }),
            stands,
            line: self.line,
        }
    }

    fn stands(&self) -> DeletionStands {
        match self.stopping {
            Stopping::No => DeletionStands::Waits,
            Stopping::Looks {
                has_failed: true, ..
            } => DeletionStands::Unsure,
            _ => DeletionStands::BeingCancelled,
        }
    }

    /// Who has cancelled it, now that it's known to be over.
    fn cancelled_by(&self, reason: Option<&str>) -> Cancelled {
        if reason == Some("org_admin_required") {
            return Cancelled::OnlyAdmin;
        }
        match self.stopping {
            Stopping::Sent { .. }
            | Stopping::Looks {
                why: Why::AnswerLost,
                ..
            } => Cancelled::ByThisPhone,
            Stopping::Looks {
                why: Why::NothingThere,
                ..
            } => Cancelled::Already,
            Stopping::No | Stopping::Renews => Cancelled::Elsewhere,
        }
    }
}

impl Deletions {
    pub fn with(kept: Option<KeptDeletion>, turn: &Turn) -> Self {
        let pending = (kept.clone()).map(|kept| Pending::new(kept.view, kept.is_read, turn.count));
        Self {
            newest: kept.as_ref().map(|kept| age_of(&kept.view)),
            pending,
            kept,
            ..Self::default()
        }
    }

    /// The deletion that waits.
    pub fn waits(&self) -> Option<CardId> {
        self.pending.as_ref().map(|its| id_of(&its.view))
    }

    /// What is shown of the one that waits, or else of the one whose end nobody has seen yet.
    pub fn facts(&self, real: Millis) -> Option<Deletion> {
        match &self.pending {
            Some(pending) => Some(pending.facts(pending.stands(), real)),
            None => self.ended.as_ref().map(|its| its.facts.clone()),
        }
    }

    pub fn end_was_seen(&mut self) {
        self.ended = None;
    }

    /// Whether no later one is known.
    fn is_the_newest(&mut self, view: &DeletionView) -> bool {
        let age = Some(age_of(view));
        let is_it = age >= self.newest;
        if is_it {
            self.newest = age;
        }
        is_it
    }

    /// Takes in one that waits. What is older than what is known, or was cancelled before, changes nothing.
    fn takes(&mut self, view: DeletionView, is_read: bool, as_of: u64) {
        if self.over.contains(&view.deletion_id) || !self.is_the_newest(&view) {
            return;
        }
        match &mut self.pending {
            Some(known) if known.view.deletion_id == view.deletion_id => {
                let (new, old) = (version(&view), version(&known.view));
                if new > old || new == old && is_read {
                    known.is_read = is_read;
                    known.view = view;
                    known.as_of = known.as_of.max(as_of);
                }
            }
            pending => {
                self.ended = None;
                *pending = Some(Pending::new(view, is_read, as_of));
            }
        }
    }

    /// The one with this id was cancelled. `reason` is the account's own word for why, if it's known.
    fn is_over(&mut self, id: &str, reason: Option<&str>, real: Millis) {
        if !self.over.iter().any(|over| over == id) {
            self.over.push(id.to_owned());
        }
        if let Some(pending) = self.pending.take_if(|its| its.view.deletion_id == id) {
            let by = pending.cancelled_by(reason);
            let call = match pending.stopping {
                Stopping::Sent { call, .. } => Some(call),
                _ => None,
            };
            self.ended = Some(Ended {
                facts: Deletion {
                    line: None,
                    ..pending.facts(DeletionStands::Cancelled(by), real)
                },
                call,
            });
        }
    }

    /// What the store has to have now, if that is something else than it has.
    fn news_for_the_store(&mut self) -> Option<Option<KeptDeletion>> {
        let now = self.pending.as_ref().map(|its| KeptDeletion {
            view: its.view.clone(),
            is_read: its.is_read,
        });
        if self.kept == now {
            return None;
        }
        self.kept.clone_from(&now);
        Some(now)
    }
}

impl Known {
    // ---- What the account says ----

    /// A notice says that this one was asked for.
    pub fn deletion_was_asked_for(&mut self, view: DeletionView, turn: &Turn) {
        self.deletions.takes(view, false, turn.count);
    }

    /// The account has taken the wish of this phone.
    pub fn deletion_was_taken(&mut self, view: DeletionView, turn: &Turn) {
        self.deletions.takes(view, true, turn.count);
    }

    pub fn deletion_isnt_pending(&mut self, id: &str, last: Option<&DeletionView>, turn: &Turn) {
        let real = turn.now.real;
        if let Some(view) = last {
            self.deletions.is_the_newest(view);
            self.deletions
                .is_over(&view.deletion_id, view.cancel_reason.as_deref(), real);
        }
        // A newer pending notice may have arrived while the lookup was on its way.
        self.deletions.is_over(id, None, real);
    }

    /// A notice says that one was cancelled. The lower version of something that still waits can't be right: every change makes it
    /// higher.
    pub fn deletion_was_cancelled(&mut self, id: &str, its: u64, turn: &Turn) {
        let pending = self.deletions.pending.as_ref();
        let known = pending.filter(|pending| pending.view.deletion_id == id);
        if known.is_none_or(|known| its > version(&known.view)) {
            self.deletions.is_over(id, None, turn.now.real);
        }
    }

    /// The account has said how it stands, to a question that was asked at the event `begun`.
    pub fn deletion_was_read(&mut self, view: Option<DeletionView>, begun: u64, turn: &Turn) {
        let real = turn.now.real;
        match view {
            Some(view) if view.cancel_reason.is_none() => self.deletions.takes(view, true, begun),
            view => {
                // It names one that was cancelled only when none waits.
                if let Some(view) = &view {
                    self.deletions.is_the_newest(view);
                    let reason = view.cancel_reason.as_deref();
                    self.deletions.is_over(&view.deletion_id, reason, real);
                }
                match &self.deletions.pending {
                    Some(pending) if pending.as_of <= begun => {
                        let id = pending.view.deletion_id.clone();
                        self.deletions.is_over(&id, None, real);
                    }
                    // It was heard of while this answer was on its way.
                    Some(_) => self.reads.want(false),
                    None => {}
                }
            }
        }
        if let Some(pending) = &mut self.deletions.pending
            && let Stopping::Looks { since, .. } = pending.stopping
            && since <= begun
        {
            pending.stopping = Stopping::No;
            pending.line = Some(Line::NotArrived);
        }
    }

    /// The account couldn't be asked. So what has become of a cancelling isn't known.
    pub fn deletion_wasnt_read(&mut self) {
        if let Some(pending) = &mut self.deletions.pending
            && let Stopping::Looks { has_failed, .. } = &mut pending.stopping
        {
            *has_failed = true;
        }
    }

    // ---- Stopping it ----

    /// The person has pressed "Cancel deletion" on this one.
    pub fn cancel_deletion(&mut self, id: &CardId, turn: &mut Turn) {
        if let Some(pending) = &self.deletions.pending
            && id_of(&pending.view) == *id
            && matches!(
                pending.stands(),
                DeletionStands::Waits | DeletionStands::Unsure
            )
        {
            self.sends_cancelling(false, turn);
        }
    }

    fn sends_cancelling(&mut self, is_with_new_token: bool, turn: &mut Turn) {
        if let Some(pending) = &mut self.deletions.pending {
            let call = CallId(turn.number());
            pending.line = None;
            pending.stopping = Stopping::Sent {
                call,
                until: turn.after(SENDING),
                is_with_new_token,
            };
            turn.act(Action::CancelDeletion(call));
        }
    }

    pub fn deletion_answered(
        &mut self,
        number: CallId,
        end: Result<DeletionView, DeletionError>,
        turn: &mut Turn,
    ) {
        if let Some(ended) = &mut self.deletions.ended
            && ended.call == Some(number)
        {
            // The notice was faster than the answer, and this says who it was.
            if let Err(DeletionError::DeletionNotFound) = end
                && ended.facts.stands == DeletionStands::Cancelled(Cancelled::ByThisPhone)
            {
                ended.facts.stands = DeletionStands::Cancelled(Cancelled::Already);
            }
            return;
        }
        let Some(pending) = &mut self.deletions.pending else {
            return;
        };
        let Stopping::Sent {
            call,
            is_with_new_token,
            ..
        } = pending.stopping
        else {
            return;
        };
        if call != number {
            return;
        }
        let since = turn.count;
        let looks = |why| Stopping::Looks {
            why,
            since,
            has_failed: false,
        };
        let line = match end {
            Ok(view) if view.deletion_id == pending.view.deletion_id => {
                let reason = view.cancel_reason.as_deref();
                (self.deletions).is_over(&view.deletion_id, reason, turn.now.real);
                self.reads.want(true);
                return;
            }
            Err(DeletionError::DeletionNotFound) => {
                pending.stopping = looks(Why::NothingThere);
                self.reads.want(true);
                return;
            }
            Err(DeletionError::Refused { status: 401 }) if !is_with_new_token => {
                pending.stopping = Stopping::Renews;
                self.reads.renew(turn);
                return;
            }
            // Each of these says for sure that nothing has happened.
            Err(DeletionError::Refused { status: 401 }) => Line::SignInAgain,
            Err(DeletionError::Refused { status: 400..=499 }) => Line::Refused,
            Err(DeletionError::ApprovalUnavailable { .. } | DeletionError::RateLimited { .. }) => {
                Line::Busy
            }
            Err(DeletionError::AppTooOld) => Line::AppTooOld,
            Err(DeletionError::Terminal(reason)) => {
                pending.stopping = Stopping::No;
                account_ended(reason, turn);
                return;
            }
            // The answer was lost, or it was about another one than the one on the page.
            _ => {
                pending.stopping = looks(Why::AnswerLost);
                self.reads.want(true);
                return;
            }
        };
        pending.stopping = Stopping::No;
        pending.line = Some(line);
    }

    /// The token was renewed, or it couldn't be.
    pub fn deletion_token_renewed(&mut self, is_new: bool, turn: &mut Turn) {
        if let Some(pending) = &mut self.deletions.pending
            && let Stopping::Renews = pending.stopping
        {
            if is_new {
                self.sends_cancelling(true, turn);
            } else {
                pending.stopping = Stopping::No;
                pending.line = Some(Line::Unreachable);
            }
        }
    }

    // ---- Time ----

    pub fn look_at_deletion(&mut self, turn: &mut Turn) {
        let Some(pending) = &mut self.deletions.pending else {
            return;
        };
        let at = millis(&pending.view.execute_after_ms);
        // At this moment its line changes. A second later the account says what has become of it, because its beginning is told by
        // no notice, and it can also begin later than it says.
        if pending.is_read
            && turn.has_come_by_day(at)
            && turn.has_come_by_day(at.saturating_add(AFTER_ITS_TIME))
            && pending.was_read_for != Some(at)
        {
            pending.was_read_for = Some(at);
            self.reads.want(false);
        }
        if let Stopping::Sent { until, .. } = pending.stopping
            && turn.is_overdue(until)
        {
            pending.stopping = Stopping::Looks {
                why: Why::AnswerLost,
                since: turn.count,
                has_failed: false,
            };
            self.reads.want(true);
        }
    }

    /// What the store has to have stands before everything else that was decided, a receipt for the notice above all.
    pub fn keep_deletion(&mut self, turn: &mut Turn) {
        if let Some(kept) = self.deletions.news_for_the_store() {
            let action = Action::KeepDeletion(kept.map(Box::new));
            turn.actions.insert(0, action);
        }
    }
}
