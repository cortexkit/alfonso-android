//! Removing a computer from the phone, and signing out.
//!
//! **Nothing that the person has written goes before they were told,** except when the account itself has thrown the phone out. Then
//! they read afterwards how much it was. So a yes counts only for what the page has shown: just before it's carried out, the phone
//! looks once more, and when something has joined, the page names it and asks again.
//!
//! # Signing out, step by step
//!
//! | Step | On the storage afterwards | When the app ends here |
//! |---|---|---|
//! | the page asks | everything | nothing has happened |
//! | the driver takes the phone off the account; from here on nothing new goes out. A phone with an approval key asks the person for its signature | everything | the next start finds out that the phone was removed, or nothing has happened |
//! | the driver is dropped, and the loop waits until it's gone, because the store has to be free | everything | the same |
//! | a new, empty `sent.db` takes the place of the old one in one step | the reason and numbers | the phone is signed out |
//! | `cache.db`, `alerts.db` and the Fonsos' pictures are deleted | nothing | the next start deletes them |
//! | Kotlin deletes the alerts on the screen, the keys of the proof and the approval key | nothing | the next start says it once more, without the names |
//! | the core ends, and a new one begins | nothing | |
//!
//! There is a new core in the end instead of a tidied one. Nothing of the old account can stay in a page, a queue or a number,
//! because nothing stays.

use phone_devices::{Private, PromptFor, SignerError};
use phone_notes::{Document, Record};
use phone_store::{Error, Field, Words, WrittenWords};
use phone_views::{ComputerKey, Millis, QuestionId, Whereabouts};

use super::said::{
    Beginning, Leaves, LeavingFacts, LeavingStep, LostAnswer, LostChange, LostDraft, LostNotes,
    OnLeaving, SignedOut, WhySignedOut, WouldBeLost,
};
use super::{AskedFor, Entrance};
use crate::app::Stage;
use crate::clock::Time;
use crate::devices::signed;
use crate::driver::{AccountEnd, AccountTrouble, Leaving, Order};
use crate::kotlin::{Answer, Ask, CommandId, End, Note, Prompt, Refused};
use crate::storing::{Job, Rest, Unpaired, place_of_notes};
use crate::work::{Step, Work};

/// The driver says that it ends within a second and a half. After this time it never will, and the core gives up. The next one
/// begins again with what is true then.
const DRIVER_ENDS: Millis = 5_000;

/// The page that asks, and what the loop is just finding out for it.
pub(crate) struct LeavingNow {
    facts: LeavingFacts,
    /// The phone has looked at least once, so the page can be shown.
    is_shown: bool,
    /// Why the phone is just looking.
    looks: Option<Looks>,
    /// Where the page was before the last yes. A person who closes the prompt is there again.
    before: LeavingStep,
    /// The phone leaves as soon as the approval key is registered or isn't. See [`Work::drops_what_isnt_signed`].
    waits_for_the_key: bool,
    /// The command that has removed the computer. It gets its reply when that's on the storage.
    reply: Option<CommandId>,
}

#[derive(Clone, Copy, PartialEq)]
enum Looks {
    ToAsk,
    /// The person has said yes. It's carried out if nothing has joined.
    ToGo {
        anyway: bool,
    },
}

impl LeavingNow {
    /// Nothing new may go out.
    fn is_under_way(&self) -> bool {
        self.facts.step == LeavingStep::UnderWay
    }
}

/// The phone doesn't belong to its account any more, and this core ends.
pub(crate) struct Ending {
    pub why: WhySignedOut,
    pub open: StillOpen,
    /// Until when the driver has to be gone. `None` when it is.
    pub driver_until: Option<Millis>,
}

/// What was open at the end, as far as only the core knows it. The storage knows the rest.
#[derive(Clone, Debug, Default)]
pub(crate) struct StillOpen {
    /// Posts and messages that surely haven't arrived.
    pub posts: u32,
    /// Posts, messages and approvals of which nobody knows whether they have.
    pub unsure: u32,
    /// Questions whose answer and unfinished command can still be matched by this core.
    pub answers: Vec<(QuestionId, CommandId)>,
    /// Voice messages that aren't text yet.
    pub recordings: u32,
}

impl Work {
    // What the person does

    pub(crate) fn leaves(&mut self, step: OnLeaving, now: Time) {
        if self.entrance.can_leave() {
            self.goes_on_leaving(&Leaves::Phone, step, None, now);
        }
    }

    /// The same for one computer. The reply comes at once, except for a yes.
    pub(crate) fn unpairs(
        &mut self,
        id: CommandId,
        computer: &ComputerKey,
        step: OnLeaving,
        now: Time,
    ) {
        let mut paired = self.membership.computers.iter();
        if !paired.any(|its| its.key == *computer) {
            return self.reply(id, End::Refused(Refused::NotPaired));
        }
        let goes = Leaves::Computer(computer.clone());
        if !self.goes_on_leaving(&goes, step, Some(id), now) {
            self.reply(id, End::Done);
        }
    }

    /// Says whether the reply comes later.
    fn goes_on_leaving(
        &mut self,
        what: &Leaves,
        step: OnLeaving,
        reply: Option<CommandId>,
        now: Time,
    ) -> bool {
        if self.is_leaving() {
            return false;
        }
        if step == OnLeaving::Ask {
            self.leaving = Some(LeavingNow {
                facts: LeavingFacts {
                    what: what.clone(),
                    lost: WouldBeLost::default(),
                    step: LeavingStep::Asks,
                },
                is_shown: false,
                looks: Some(Looks::ToAsk),
                before: LeavingStep::Asks,
                waits_for_the_key: false,
                reply: None,
            });
            // The storage is asked next what isn't sent. What was typed a moment ago has to be there by then.
            self.doing(|doing| doing.notes_are_written_now(now.now()));
            self.carry(now);
            self.looks_at_the_rest();
            return false;
        }
        let is_it = |its: &mut LeavingNow| its.facts.what == *what;
        if step == OnLeaving::Keep {
            self.leaving.take_if(is_it);
            return false;
        }
        let anyway = step == OnLeaving::Anyway;
        let Some(leaving) = self.leaving.as_mut().filter(|its| its.facts.what == *what) else {
            return false;
        };
        let is_asked = match leaving.facts.step {
            LeavingStep::Asks => !anyway,
            LeavingStep::Refused(_) | LeavingStep::NotConfirmed => true,
            LeavingStep::UnderWay => false,
        };
        // A yes to a page that nobody has seen yet, or a second one, is none.
        if !is_asked || !leaving.is_shown || leaving.looks.is_some() {
            return false;
        }
        leaving.looks = Some(Looks::ToGo { anyway });
        leaving.reply = reply;
        self.looks_at_the_rest();
        reply.is_some()
    }

    /// The phone or a computer is just being taken off, so nothing new goes out.
    pub(crate) fn is_leaving(&self) -> bool {
        self.leaving.as_ref().is_some_and(LeavingNow::is_under_way) || self.ending.is_some()
    }

    /// What the person has said yes to and what is being carried out now.
    pub(crate) fn leaves_now(&self) -> Option<Leaves> {
        let leaving = self.leaving.as_ref().filter(|its| its.is_under_way());
        leaving.map(|its| its.facts.what.clone())
    }

    /// The page as it is now.
    pub(crate) fn look_at_leaving(&mut self) {
        let shown = self.leaving.as_ref().filter(|its| its.is_shown);
        let facts = shown.map(|its| its.facts.clone());
        if self.page.change().leaving != facts {
            self.page.change().leaving = facts;
        }
    }

    // What would be lost

    /// The storage has said what isn't finished.
    pub(crate) fn rest_was_read(&mut self, rest: Result<Rest, Error>, now: Time) {
        let Some(leaving) = &mut self.leaving else {
            return;
        };
        let Some(looks) = leaving.looks.take() else {
            return;
        };
        let what = leaving.facts.what.clone();
        let reply = leaving.reply.take();
        let rest = match rest {
            Ok(rest) => rest,
            Err(error) => {
                // Without knowing it the phone can't ask, and a yes would be one to nothing.
                if looks == Looks::ToAsk {
                    self.leaving = None;
                }
                self.look_at(&error);
                return self.reply_to(reply, End::Refused(refused_by(&error)));
            }
        };
        let whereabouts = self.whereabouts_without(&what);
        let lost = self.would_be_lost(&what, rest, &whereabouts);
        let Some(leaving) = &mut self.leaving else {
            return;
        };
        let has_more = lost.has_more_than(&leaving.facts.lost);
        leaving.facts.lost = lost;
        leaving.is_shown = true;
        let Looks::ToGo { anyway } = looks else {
            return;
        };
        if has_more {
            leaving.facts.step = std::mem::replace(&mut leaving.before, LeavingStep::Asks);
            return self.reply_to(reply, End::Refused(Refused::Changed));
        }
        if leaving.facts.step != LeavingStep::UnderWay {
            leaving.before = std::mem::replace(&mut leaving.facts.step, LeavingStep::UnderWay);
        }
        leaving.reply = reply;
        match what {
            Leaves::Computer(computer) => self.job(Job::Unpair(computer, whereabouts)),
            Leaves::Phone if anyway => self.ends(WhySignedOut::StillListed, now),
            Leaves::Phone if self.drops_what_isnt_signed(now) => {
                if let Some(leaving) = &mut self.leaving {
                    leaving.waits_for_the_key = true;
                }
            }
            // The driver runs removal after any enrollment call ahead of it. If that call finishes joining, removal uses the
            // account just saved. Once local sign-out begins, the core ignores any reports still on their way from that driver.
            Leaves::Phone => self.order(Order::Leave),
        }
    }

    /// After each message. The registration has ended for which the leaving has waited. The storage is asked once more, and not only for
    /// what has joined: when it answers, it has kept the key, and the driver looks there which one has to sign.
    pub(crate) fn look_at_what_leaving_waits_for(&mut self) {
        if self.is_setting_up() {
            return;
        }
        if let Some(leaving) = &mut self.leaving
            && std::mem::take(&mut leaving.waits_for_the_key)
        {
            leaving.looks = Some(Looks::ToGo { anyway: false });
            self.looks_at_the_rest();
        }
    }

    // The signature

    /// The account lets the phone go only with a signature of the approval key.
    pub(crate) fn leaving_is_to_be_signed(&mut self, Private(message): Private<Vec<u8>>) {
        let Some(key) = self.approval_key().filter(|_| self.is_leaving()) else {
            // Nobody signs out. An answer is owed all the same, or the driver would wait for it.
            return self.signs_the_leaving(Err(SignerError::Failed));
        };
        let what = PromptFor::Leave;
        let what = Prompt::Account(what);
        let ask = Ask::SignApproval {
            key,
            what,
            words: None,
            message,
        };
        self.ask_for(AskedFor::LeavingSignature, ask);
    }

    pub(crate) fn leaving_was_signed(&mut self, answer: Answer) {
        self.signs_the_leaving(signed(answer));
    }

    fn signs_the_leaving(&mut self, end: Result<Vec<u8>, SignerError>) {
        self.order(Order::SignLeaving(Private(end)));
    }

    fn reply_to(&self, command: Option<CommandId>, end: End) {
        if let Some(id) = command {
            self.reply(id, end);
        }
    }

    fn whereabouts_without(&self, what: &Leaves) -> Whereabouts {
        match (what, &self.meeting) {
            (Leaves::Computer(computer), Some(meeting)) => meeting.whereabouts_without(computer),
            _ => Whereabouts::default(),
        }
    }

    fn would_be_lost(&self, what: &Leaves, rest: Rest, whereabouts: &Whereabouts) -> WouldBeLost {
        let goes = |computer: &ComputerKey| match what {
            Leaves::Phone => true,
            Leaves::Computer(its) => its == computer,
        };
        // Words for something that is on another paired computer by now stay on the phone.
        let is_lost = |written: &WrittenWords| {
            let on = match &written.words {
                Words::Draft(Field::Fonso(fonso)) => whereabouts.fonsos.get(fonso),
                Words::Draft(Field::Room(room)) => whereabouts.rooms.get(room),
                Words::Answer(question) => whereabouts.questions.get(question),
                Words::Notes { document, fonso } => {
                    place_of_notes(document, fonso.as_ref(), whereabouts)
                }
            };
            goes(&written.computer) && on.is_none_or(goes)
        };
        let posts = self.doing.as_ref().map(|its| its.unsent_posts());
        let messages = self.doing.as_ref().map(|its| its.unsent_messages());
        let changes = rest.changes.into_iter().filter_map(|line| {
            let kind = phone_changes::Kind::from_word(&line.kind)?;
            let is_its_own = line.computer.as_ref().map_or(*what == Leaves::Phone, goes);
            is_its_own.then_some(LostChange {
                computer: line.computer,
                kind,
            })
        });
        let mut lost = WouldBeLost {
            posts: posts.unwrap_or_default(),
            messages: messages.unwrap_or_default(),
            changes: changes.collect(),
            recordings: self.unheard(match what {
                Leaves::Phone => None,
                Leaves::Computer(computer) => Some(computer),
            }),
            approvals: (self.doing.as_ref()).map_or(0, |its| its.yeses_on_their_way(goes)),
            ..WouldBeLost::default()
        };
        lost.posts.retain(|post| goes(&post.computer));
        // One to a Fonso that is somewhere else, or nobody knows where, stays on the phone.
        (lost.messages).retain(|message| {
            *what == Leaves::Phone || message.computer.as_ref().is_some_and(goes)
        });
        for written in rest.words.into_iter().filter(is_lost) {
            let computer = written.computer;
            match written.words {
                Words::Draft(field) => lost.drafts.push(LostDraft {
                    computer,
                    files: rest.files.get(&field).copied().unwrap_or_default(),
                    field,
                    words: Beginning::of(&written.text.unwrap_or_default()),
                }),
                Words::Answer(question) => lost.answers.push(LostAnswer { computer, question }),
                Words::Notes { document, fonso } => {
                    let record = Record::new(written.notes.unwrap_or_default());
                    // One that this version can't read is lost all the same.
                    let unsent = record.unsent().unwrap_or_default();
                    lost.notes.push(LostNotes {
                        computer,
                        document: Document::from_key(&document),
                        fonso,
                        drafts: unsent.drafts,
                        on_their_way: unsent.on_their_way,
                    });
                }
            }
        }
        lost
    }

    // Removing one computer

    /// The computer is gone from the storage, with its words. The driver has to hear it, or it would take the same computer for a
    /// known one when it's paired again. It then tells who is still paired.
    pub(crate) fn was_unpaired(&mut self, unpaired: Result<Unpaired, Error>, now: Time) {
        let reply = self.leaving.as_mut().and_then(|its| its.reply.take());
        match unpaired {
            Ok(Unpaired { membership, alerts }) => {
                self.alerts_are_over(alerts);
                self.leaving = None;
                self.reply_to(reply, End::Done);
                if self.has_driver() {
                    self.order(Order::MembersChanged);
                } else {
                    self.join(membership, now);
                }
            }
            Err(error) => {
                if let Some(leaving) = &mut self.leaving {
                    leaving.facts.step = LeavingStep::Asks;
                }
                self.look_at(&error);
                self.reply_to(reply, End::Refused(refused_by(&error)));
            }
        }
    }

    // Signing out

    /// What the account's service has said to it.
    pub(crate) fn left(&mut self, end: Leaving, now: Time) {
        // Nobody needs a signature any more.
        self.take_back_all(|asked| *asked == AskedFor::LeavingSignature);
        let leaving = self.leaving.as_mut();
        let leaving = leaving.filter(|its| its.is_under_way() && its.facts.what == Leaves::Phone);
        let Some(leaving) = leaving else {
            return;
        };
        leaving.facts.step = match end {
            Leaving::Gone => return self.ends(WhySignedOut::ByThePerson, now),
            Leaving::Cancelled => std::mem::replace(&mut leaving.before, LeavingStep::Asks),
            Leaving::Refused(word) => LeavingStep::Refused(word),
            Leaving::NotConfirmed => LeavingStep::NotConfirmed,
        };
    }

    /// The account doesn't have this phone any more. Nobody is asked, because there's nothing left to decide.
    pub(crate) fn account_has_ended(&mut self, end: AccountEnd, now: Time) {
        let why = match end {
            // The person has just taken the phone off themselves. The connection to the account can hear it before the answer comes,
            // or after an answer that got lost.
            AccountEnd::DeviceRemoved if self.wants_to_leave() => WhySignedOut::ByThePerson,
            AccountEnd::DeviceRemoved => WhySignedOut::DeviceRemoved,
            AccountEnd::AccountDeleted => WhySignedOut::AccountDeleted,
            // Somebody who can't be believed mustn't be able to empty a phone.
            AccountEnd::OtherKey => {
                self.page.change().account_trouble = Some(AccountTrouble::OtherKey);
                return;
            }
        };
        self.ends(why, now);
    }

    /// The person has said yes to signing out, and the account may have carried it out.
    fn wants_to_leave(&self) -> bool {
        self.leaving.as_ref().is_some_and(|its| {
            let step = &its.facts.step;
            its.facts.what == Leaves::Phone
                && matches!(step, LeavingStep::UnderWay | LeavingStep::NotConfirmed)
        })
    }

    /// From here on there is no way back. The driver goes first, because it works with the store.
    fn ends(&mut self, why: WhySignedOut, now: Time) {
        if self.ending.is_some() {
            return;
        }
        self.note(Note::SignsOut(why));
        let open = self.still_open();
        let has_driver = self.has_driver();
        self.ending = Some(Ending {
            why,
            open,
            driver_until: has_driver.then(|| now.steady.saturating_add(DRIVER_ENDS)),
        });
        self.take_back_all(|_| true);
        self.calls_are_over(now);
        // With the first one goes the driver.
        self.meeting = None;
        self.doing = None;
        // The storage empties the folder once more when nobody can write into it any longer.
        self.papers.documenting.signs_out(now.now());
        self.leaving = None;
        self.entrance = Entrance::default();
        self.forget_the_devices(now);
        for (command, _) in std::mem::take(&mut self.waiting) {
            self.reply(command.id, End::NotSent);
        }
        let facts = self.page.change();
        facts.joining = None;
        facts.offer = None;
        facts.unfinished = Vec::new();
        facts.account_computers = None;
        facts.leaving = None;
        facts.stage = Stage::Starting;
        self.step = Step::StartOver;
        self.failures = 0;
        if !has_driver {
            self.try_step();
        }
    }

    fn still_open(&self) -> StillOpen {
        let mut open = StillOpen {
            recordings: count(self.unheard(None)),
            ..StillOpen::default()
        };
        if let Some(doing) = &self.doing {
            open.answers = doing.answers_on_their_way();
            let posts = doing.unsent_posts().into_iter();
            let messages = doing.unsent_messages().into_iter();
            let (unsure, lost): (Vec<bool>, Vec<bool>) = (posts.map(|its| its.may_have_arrived))
                .chain(messages.map(|its| its.may_have_arrived))
                .partition(|may_have_arrived| *may_have_arrived);
            open.posts = count(lost.len());
            open.unsure = count(unsure.len() + doing.yeses_on_their_way(|_| true));
        }
        open
    }

    fn looks_at_the_rest(&self) {
        let answers = self
            .doing
            .as_ref()
            .map_or_else(Vec::new, crate::doing::Doing::answers_on_their_way);
        self.job(Job::LookAtTheRest(answers));
    }

    /// The driver is gone. That's an accident unless it was dropped.
    pub(crate) fn driver_is_gone(&mut self) {
        let ending = self.ending.as_mut();
        if ending.and_then(|its| its.driver_until.take()).is_none() {
            panic!("the driver has died");
        }
        self.try_step();
    }

    pub(crate) fn driver_must_be_gone(&self, now: Time) {
        let until = self.ending.as_ref().and_then(|its| its.driver_until);
        assert!(
            until.is_none_or(|until| now.steady < until),
            "the driver doesn't end"
        );
    }

    /// The new, empty store is there, and nothing of the old one is left but what Kotlin has.
    pub(crate) fn has_started_over(&mut self, over: Result<Vec<String>, Error>, now: Time) {
        match over {
            Ok(keys) => {
                self.shared.start_over(keys);
                // Behind it, because what waited until now is thrown away with that.
                let nobody = self.sharing.nobody_is_left();
                self.shared.tell(nobody);
            }
            Err(error) => {
                self.note(Note::Store(error.clone()));
                self.page.change().storage_full = error == Error::Full;
                self.failed(crate::app::Closed::of(&error), now);
            }
        }
    }
}

/// What the sign-in page says afterwards, with what was still open.
pub(crate) fn signed_out(why: WhySignedOut, open: StillOpen, rest: &Rest) -> SignedOut {
    let answers = (rest.words.iter()).filter(|it| matches!(it.words, Words::Answer(_)));
    let answers = answers.count();
    let notes = (rest.words.iter()).filter(|it| matches!(it.words, Words::Notes { .. }));
    let documents = notes.clone().count();
    let notes = notes.filter_map(|it| Record::new(it.notes.clone()?).unsent());
    let (draft_notes, traveling) = notes.fold((0, 0), |(drafts, traveling), unsent| {
        let on = unsent.on_their_way;
        (
            drafts + unsent.drafts.notes,
            traveling + on.notes + on.answers + on.marks,
        )
    });
    SignedOut {
        why,
        posts: open.posts,
        changes: count(rest.changes.len())
            .saturating_add(open.unsure)
            .saturating_add(count(traveling)),
        answers: count(answers),
        drafts: count(rest.words.len() - answers - documents),
        notes: count(draft_notes),
        recordings: open.recordings,
    }
}

fn count(many: usize) -> u32 {
    u32::try_from(many).unwrap_or(u32::MAX)
}

fn refused_by(error: &Error) -> Refused {
    match error {
        Error::Full => Refused::StorageFull,
        _ => Refused::Storage,
    }
}
