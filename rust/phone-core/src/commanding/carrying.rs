//! The part of the work loop: carries between the commands of the open chat and everybody else.

use phone_approval::Checked as ByAndroid;
use phone_commands::{Checked, PressId};

use super::{Commanding, ToDo};
use crate::clock::Time;
use crate::joining::AskedFor;
use crate::kotlin::{Answer, Ask, Batch, CommandId, Content, View};
use crate::pages::PageNumber;
use crate::replies::text_of;
use crate::storing::Job;
use crate::work::Work;

use super::OnCommands;

impl Work {
    pub(crate) fn commanding(&mut self, tell: impl FnOnce(&mut Commanding)) {
        if let Some(commanding) = &mut self.commanding {
            tell(commanding);
        }
    }

    pub(crate) fn on_commands(
        &mut self,
        page: PageNumber,
        input: OnCommands,
        id: CommandId,
        now: Time,
    ) {
        if matches!(input, OnCommands::Press { .. }) && self.is_leaving() {
            // The person has read what would be lost, and this isn't in it.
            return;
        }
        self.commanding(|commanding| commanding.on_page(page, input, id, now));
    }

    /// Android has checked the person before a run. Only its own word for it counts as a yes, and every other answer as a no.
    pub(crate) fn run_was_checked(&mut self, press: PressId, answer: &Answer, now: Time) {
        let checked = match answer {
            Answer::Checked(ByAndroid::Verified) => Checked::Yes,
            Answer::Checked(ByAndroid::NotPossible(_)) => Checked::NotPossible,
            _ => Checked::No,
        };
        self.commanding(|commanding| commanding.was_checked(press, checked, now));
    }

    /// The phone was locked. A run that was allowed behind a check, and of which nothing has left yet, doesn't leave any more.
    pub(crate) fn runs_nothing_when_locked(&mut self) {
        let Some((commanding, doing)) = self.commanding.as_ref().zip(self.doing.as_mut()) else {
            return;
        };
        for id in commanding.allowed_by_a_check() {
            doing.voids_a_run(id);
        }
    }

    /// Carries what the commands and everybody else have to say to each other, until nobody has anything more.
    ///
    /// It comes behind everything of the chat itself.
    pub(crate) fn look_at_commands(&mut self, now: Time) {
        let in_front = self.counts_as_front();
        self.forgets_what_was_seen(now);
        loop {
            let Some((commanding, chatting)) =
                self.commanding.as_mut().zip(self.chats.chatting.as_ref())
            else {
                return;
            };
            let had_a_page = commanding.has_a_page();
            commanding.follows(chatting.open_is(), chatting.computers(), in_front, now);
            if had_a_page != commanding.has_a_page() {
                // What waits is of a chat that isn't open any more.
                self.shared.forget(&View::Commands);
            }
            let list = commanding.take();
            if list.is_empty() {
                return;
            }
            for to_do in list {
                self.does_for_a_command(to_do, now);
            }
            self.carry(now);
        }
    }

    /// Android can end the app between the moment at which a page is made and the one at which the screen takes it. So a run is forgotten
    /// only behind the second one. Otherwise nobody would ever hear how it has ended.
    fn forgets_what_was_seen(&mut self, now: Time) {
        let Some(commanding) = &mut self.commanding else {
            return;
        };
        if commanding.seen.is_empty()
            || commanding.may_have_news()
            || !self.shared.has_room(&View::Commands)
        {
            return;
        }
        for press in std::mem::take(&mut commanding.seen) {
            self.job(Job::ForgetRun(text_of(press.0)));
            self.doing(|doing| doing.told(press.0, now.now()));
        }
        self.carry(now);
    }

    fn does_for_a_command(&mut self, to_do: ToDo, now: Time) {
        match to_do {
            ToDo::Order(order) => self.order_for_a_command(order, now),
            ToDo::Job(job) => self.job(job),
            ToDo::Details(chat) => self.doing(|doing| doing.commands_want_the_details(chat)),
            ToDo::Check(press, title) => {
                self.ask_for(AskedFor::CheckToRun(press), Ask::CheckToRun(title));
            }
            ToDo::TakeBack => {
                self.take_back_all(|asked| matches!(asked, AskedFor::CheckToRun(_)));
            }
            ToDo::Run(run, kept) => self.doing(|doing| doing.runs(run, &kept, now.now())),
            ToDo::IsKeptAs(kept) => {
                self.doing(|doing| doing.run_is_kept_as(&kept));
                let record = super::record_of(&kept);
                self.job(Job::ChangeRun(text_of(kept.press.0), record));
            }
        }
    }

    /// Before there's a driver nobody can be asked, and then each question has its end here.
    fn order_for_a_command(&mut self, order: crate::driver::Order, now: Time) {
        let look = match &order {
            crate::driver::Order::Fetch { look, .. } => Some(*look),
            _ => None,
        };
        let is_taken = (self.meeting.as_mut()).is_some_and(|meeting| meeting.hand_on(order));
        if let Some(look) = look.filter(|_| !is_taken) {
            self.commanding(|commanding| commanding.looked(look, None, now));
        }
    }

    /// The page, if it's another one than the app has.
    pub(crate) fn hand_out_the_commands(&mut self) {
        let Some(commanding) = &mut self.commanding else {
            return;
        };
        if commanding.may_have_news()
            && self.shared.has_room(&View::Commands)
            && let Some((number, page)) = commanding.take_page()
        {
            self.chats.revision += 1;
            self.shared.tell(Batch {
                view: View::Commands,
                revision: self.chats.revision,
                content: Content::Commands(number, Box::new(page)),
            });
        }
        if !commanding.seen.is_empty() {
            // The loop turns again when the screen has taken it.
            self.shared.has_room(&View::Commands);
        }
    }
}
