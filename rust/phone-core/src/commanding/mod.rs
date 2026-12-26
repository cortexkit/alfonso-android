//! Commands with "/" in the message field of the open chat, joined to the rest of the loop.
//!
//! [`phone_commands`] decides everything about them. Here it hears what it needs and gets done what it wants:
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | the page of the chat: which one is open, where it is, whether it has everything | crate `Open`, `Moved`, `Close`, `Quiet` | compared after each turn, so that `chatting` doesn't know of the commands | [`follows`](Commanding::follows) |
//! | the connections, and whether the app is in front | crate `Session`, `Unpaired`, `Front` | only what is new | [`follows`](Commanding::follows) |
//! | the person does something | crate | only with the number of this opening of the chat | [`on_page`](Commanding::on_page) |
//! | crate `Ask` for the details of the chat | `doing`, which asks for them once for the commands and for the files | | [`does`](Commanding::does) |
//! | crate `Ask` for anything else | driver | as a [`Fetch`](Order::Fetch), so it waits for its turn behind the chat's own calls | [`does`](Commanding::does) |
//! | crate `Check` | Android | the app counts as in front meanwhile | [`does`](Commanding::does) |
//! | crate `Keep`, then `Run` | `doing`, as a tap | what has to be known of the run after a start goes into the transaction that writes the line of the tap | [`does`](Commanding::does) |
//! | `doing`: the end of the tap, and whether its answer is lost | crate `Ended`, `InDoubt` | | [`has_ended`](Commanding::has_ended) |
//! | the storage: the runs of the last core | crate, at its start | none is ever sent again | [`start`](Commanding::start) |
//! | crate `Look` | the storage | the client library finds out what became of a run and writes it down, see [`looking`] | [`looking`] |
//! | crate `Unkeep` | the storage, and `phone_changes` as `Told` | only when the screen has taken the page with its end | [`does`](Commanding::does) |
//! | crate `wants_summary` | driver, as a watch and as a `Fetch` | see [`summary`] | [`summary`] |
//!
//! **The chat never waits for any of it.** A question of the commands takes a place at the computer that the chat doesn't need, or
//! waits, and nothing here can hold up a message or a row.
//!
//! `carrying` has the part of the work loop.

mod carrying;
pub(crate) mod looking;
mod page;
mod summary;

use std::collections::{BTreeMap, BTreeSet};

use phone_changes::Answer;
use phone_commands::{
    AskId, Came, Chat, Checked, Commands, Doing as Under, Event, Kept, Now, Order as Wants,
    PressId, Run, RunEnd,
};
use phone_documents::Rank;
use phone_question::DecimalMark;
use phone_store::KeptRun;
use phone_views::{ComputerKey, Millis};

use crate::calls::Call;
use crate::chatting::{ChatReport, OpenIs, SeenComputer};
use crate::clock::Time;
use crate::driver::{LookNumber, Order};
use crate::kotlin::CommandId;
use crate::pages::PageNumber;
use crate::replies::id_of;
use crate::storing::Job;
pub use page::{CommandsFacts, OnCommands};

/// The first number of a call that is made here. The other parts of the loop count from 1, from the highest number down, and from
/// twice this one, so nobody mixes them up.
const FIRST: u64 = 1 << 61;

/// The library gives a question up after this time. The crate has a guard of its own behind it.
const QUESTION: Millis = 25_000;

/// Something that somebody else has to do.
pub(crate) enum ToDo {
    Order(Order),
    Job(Job),
    /// Read the details of this chat, or hand on what is known of them.
    Details(chat_outbox::Address),
    /// Have Android check the person before the command with this title runs.
    Check(PressId, String),
    /// The answer to the last [`Check`](Self::Check) isn't needed any more.
    TakeBack,
    /// Send it, and keep this in the same write as its line.
    Run(Run, Kept),
    /// Something else is known of a run that may not have its line yet.
    IsKeptAs(Kept),
}

/// See the head of this module.
pub(crate) struct Commanding {
    machine: Commands,
    /// The opening of the chat that is shown, and where the crate thinks that it is.
    open: Option<(PageNumber, Option<Chat>)>,
    is_quiet: bool,
    in_front: bool,
    /// How the computers stood the last time.
    computers: Vec<SeenComputer>,
    last: u64,
    /// The questions that are out.
    asked: BTreeMap<LookNumber, AskId>,
    /// Those for the details of a chat, which somebody else has asked.
    details: Vec<(chat_outbox::Address, AskId)>,
    /// What stands in the field, as Kotlin has said it last in this opening. The chat can have a page before anybody knows where it
    /// is.
    draft: Option<(String, bool)>,
    /// The runs that a new start has to know, as they are kept.
    kept: BTreeMap<PressId, Kept>,
    /// Android checks the person for this press.
    checking: Option<PressId>,
    /// These were allowed by such a check.
    checked: BTreeSet<PressId>,
    /// The runs of which nothing has to be known any more, as soon as the screen has the page that says how they have ended.
    seen: Vec<PressId>,
    looking: looking::Looking,
    summary: summary::Following,
    page: page::Told,
    list: Vec<ToDo>,
}

fn now_of(now: Time) -> Now {
    Now {
        steady: now.steady,
        real: now.real,
    }
}

fn address_of(chat: &Chat) -> chat_outbox::Address {
    chat_outbox::Address {
        computer: chat_outbox::ComputerId::new(&*chat.computer),
        harness: chat.harness.clone(),
        session: chat.session.clone(),
    }
}

/// What an answer to a question means to the crate.
fn came(answer: Option<Answer>) -> Came {
    match answer {
        Some(Answer::Body(body)) => Came::Answer(body),
        Some(Answer::Refused { code, detail, .. }) => Came::Refused { code, detail },
        None => Came::Nothing,
    }
}

impl Commanding {
    /// `found` are the runs that the last core has kept. One that can't be read is one of another version of the app, and nobody can
    /// say anything about it.
    pub fn start(found: Vec<KeptRun>, decimal: DecimalMark, now: Time) -> Self {
        let mut kept = BTreeMap::new();
        let mut list = Vec::new();
        let mut looking = looking::Looking::default();
        for run in found {
            let read = serde_json::from_str::<Kept>(&run.record).ok();
            match read.filter(|its| Some(its.press.0) == id_of(&run.id)) {
                Some(its) => {
                    looking.is_from(its.press, run.computer);
                    kept.insert(its.press, its);
                }
                None => list.push(ToDo::Job(Job::ForgetRun(run.id))),
            }
        }
        let decimal = match decimal {
            DecimalMark::Point => '.',
            DecimalMark::Comma => ',',
        };
        let (machine, orders) =
            Commands::start(kept.values().cloned().collect(), decimal, now_of(now));
        let mut its = Self {
            machine,
            open: None,
            is_quiet: false,
            in_front: true,
            computers: Vec::new(),
            last: FIRST,
            asked: BTreeMap::new(),
            details: Vec::new(),
            draft: None,
            kept,
            checking: None,
            checked: BTreeSet::new(),
            seen: Vec::new(),
            looking,
            summary: summary::Following::default(),
            page: page::Told::default(),
            list,
        };
        its.do_all(orders, now);
        its
    }

    /// What has to be done since the last call.
    pub fn take(&mut self) -> Vec<ToDo> {
        std::mem::take(&mut self.list)
    }

    fn act(&mut self, what: ToDo) {
        self.list.push(what);
    }

    fn next(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    fn tell(&mut self, event: Event, now: Time) {
        let orders = self.machine.handle(event, now_of(now));
        self.do_all(orders, now);
    }

    fn do_all(&mut self, orders: Vec<Wants>, now: Time) {
        for order in orders {
            self.does(order);
        }
        let is_checking = || {
            let page = self.machine.page();
            page.card
                .is_some_and(|card| card.doing == Some(Under::Checks))
        };
        if self.checking.is_some() && !is_checking() {
            // The command has gone from the field, or its chat from the screen.
            self.checking = None;
            self.act(ToDo::TakeBack);
        }
        let machine = &self.machine;
        self.looking.goes_on_with(|press| machine.is_looking(press));
        self.summary_follows(now);
        self.page.may_differ();
    }

    fn does(&mut self, order: Wants) {
        match order {
            Wants::Ask(ask) => {
                let (is_details, chat) = (ask.operation == "session.details", self.chat());
                if let Some(chat) = chat.filter(|_| is_details) {
                    let chat = address_of(chat);
                    self.details.push((chat.clone(), ask.id));
                    return self.act(ToDo::Details(chat));
                }
                let look = LookNumber(self.next());
                self.asked.insert(look, ask.id);
                // Somebody waits for a preview, and for the list once they have typed the "/". Before that nobody knows of it.
                let is_awaited = self.draft.is_some() || ask.operation != "commands.list";
                self.act(ToDo::Order(Order::Fetch {
                    look,
                    computer: ask.computer.as_str().into(),
                    call: Call {
                        service: ask.service,
                        operation: ask.operation,
                        params: ask.params,
                    },
                    time: QUESTION,
                    rank: match is_awaited {
                        true => Rank::Opened,
                        false => Rank::Link,
                    },
                }));
            }
            Wants::Forget(id) => {
                self.details.retain(|(_, its)| *its != id);
                let look = self.asked.iter().find(|(_, its)| **its == id);
                if let Some(look) = look.map(|(look, _)| *look) {
                    self.asked.remove(&look);
                    self.act(ToDo::Order(Order::ForgetLook(look)));
                }
            }
            Wants::EmptyField => {
                self.draft = None;
                self.page.empties_the_field();
            }
            Wants::Check(press) => {
                let title = self.machine.page().card.map(|card| card.title);
                self.checking = Some(press);
                self.act(ToDo::Check(press, title.unwrap_or_default()));
            }
            Wants::Keep(kept) => {
                if self.kept.insert(kept.press, kept.clone()).is_some() {
                    self.act(ToDo::IsKeptAs(kept));
                }
            }
            Wants::Unkeep(press) => {
                self.checked.remove(&press);
                if self.kept.remove(&press).is_some() {
                    self.seen.push(press);
                }
            }
            Wants::Run(run) => {
                // It was told to be kept a moment ago.
                if let Some(kept) = self.kept.get(&run.press) {
                    let kept = kept.clone();
                    self.act(ToDo::Run(run, kept));
                }
            }
            Wants::Look(press) => {
                self.looking.begins(press);
                self.act(ToDo::Job(Job::LookAtRun(press.0)));
            }
        }
    }

    fn chat(&self) -> Option<&Chat> {
        self.open.as_ref()?.1.as_ref()
    }

    /// The session with this computer, if there's one.
    fn session_with(&self, computer: &str) -> Option<crate::driver::SessionId> {
        let its = self
            .computers
            .iter()
            .find(|its| its.key.as_str() == computer);
        its.and_then(|its| its.session)
    }

    // What the others know

    /// Compares what the crate knows with how things are. It's called after each turn of the loop, also after each word that a Fonso
    /// writes, and then it finds nothing.
    pub fn follows(
        &mut self,
        open: Option<OpenIs<'_>>,
        computers: &[SeenComputer],
        in_front: bool,
        now: Time,
    ) {
        if self.computers != computers {
            self.sees(computers, now);
        }
        if self.in_front != in_front {
            self.in_front = in_front;
            self.tell(Event::Front(in_front), now);
        }
        let number = open.as_ref().map(|open| open.number);
        if self.open.as_ref().map(|(number, _)| *number) != number {
            if self.chat().is_some() {
                self.tell(Event::Close, now);
            }
            self.open = number.map(|number| (number, None));
            self.is_quiet = false;
            self.draft = None;
            self.page.is_of(number);
        }
        let Some(open) = open else {
            return;
        };
        self.is_at(&open, now);
        if !self.is_quiet && self.chat().is_some() && open.is_complete() {
            self.is_quiet = true;
            self.tell(Event::Quiet, now);
        }
    }

    /// While nobody can say where the chat is, it stays where it was.
    fn is_at(&mut self, open: &OpenIs<'_>, now: Time) {
        let Some((computer, at)) = &open.at else {
            return;
        };
        let is_there = |chat: &Chat| {
            chat.computer == computer.as_str()
                && chat.harness == at.harness
                && chat.session == at.session
        };
        let Some((_, known)) = &mut self.open else {
            return;
        };
        if known.as_ref().is_some_and(is_there) {
            return;
        }
        let chat = Chat {
            computer: computer.as_str().to_owned(),
            harness: at.harness.clone(),
            session: at.session.clone(),
        };
        if known.replace(chat.clone()).is_some() {
            return self.tell(Event::Moved(chat), now);
        }
        self.tell(Event::Open(chat), now);
        if let Some((text, has_more)) = self.draft.clone() {
            self.tell(Event::Draft { text, has_more }, now);
        }
    }

    fn sees(&mut self, computers: &[SeenComputer], now: Time) {
        let before = std::mem::replace(&mut self.computers, computers.to_vec());
        for gone in &before {
            // One that was paired once more has another number, and nothing of the old pairing counts.
            if !computers.iter().any(|its| its.id == gone.id) {
                self.tell(Event::Unpaired(gone.key.as_str().to_owned()), now);
            }
        }
        for its in computers {
            let known = before.iter().find(|known| known.id == its.id);
            let session = known.and_then(|known| known.session);
            if session == its.session {
                continue;
            }
            let key = || its.key.as_str().to_owned();
            if session.is_some() && its.session.is_some() {
                // What was open in the old one is over.
                self.tell(Event::Session(key(), false), now);
            }
            self.tell(Event::Session(key(), its.session.is_some()), now);
            if its.session.is_some() {
                self.looks_there(&its.key, now);
            }
        }
    }

    // The person

    /// `id` is the number that the app has given to what they have done. An input for another opening than the present one was made on
    /// what the screen still showed, and does nothing.
    pub fn on_page(&mut self, number: PageNumber, input: OnCommands, id: CommandId, now: Time) {
        if self.open.as_ref().is_none_or(|(its, _)| *its != number) {
            return;
        }
        let event = match input {
            OnCommands::Field { text, has_more } => {
                self.draft = text.starts_with('/').then(|| (text.clone(), has_more));
                Event::Draft { text, has_more }
            }
            OnCommands::Pick(command) => Event::Pick(command),
            OnCommands::Drop => Event::Drop,
            OnCommands::Set { key, given } => Event::Set { key, given },
            OnCommands::Press { seen, held } => Event::Press {
                id: PressId(id),
                seen,
                held,
            },
            OnCommands::Dismiss => Event::Dismiss,
        };
        self.tell(event, now);
    }

    /// The opening of the chat that the page is about.
    pub fn has_a_page(&self) -> Option<PageNumber> {
        self.open.as_ref().map(|(number, _)| *number)
    }

    /// Whether Android checks the person just now. Its page may take the app out of the front.
    pub fn is_checking(&self) -> bool {
        self.checking.is_some()
    }

    /// Android has checked the person.
    pub fn was_checked(&mut self, press: PressId, checked: Checked, now: Time) {
        self.checking = None;
        if checked == Checked::Yes {
            self.checked.insert(press);
        }
        self.tell(Event::Checked(press, checked), now);
    }

    /// The runs that somebody has allowed with a check of themselves, and whose end isn't known.
    pub fn allowed_by_a_check(&self) -> impl Iterator<Item = CommandId> {
        self.checked.iter().map(|press| press.0)
    }

    // What comes back

    pub fn has_asked(&self, look: LookNumber) -> bool {
        (FIRST..=self.last).contains(&look.0)
    }

    /// The same for something that a chat has asked for.
    pub fn is_its_watch(&self, report: &ChatReport) -> bool {
        (FIRST..=self.last).contains(&report.number().0)
    }

    pub fn looked(&mut self, look: LookNumber, answer: Option<Answer>, now: Time) {
        if let Some(ask) = self.asked.remove(&look) {
            self.tell(Event::Heard(ask, came(answer)), now);
        } else {
            self.summary_was_read(look, answer, now);
        }
    }

    /// What this chat's computer has said about it, or that it has said nothing.
    pub fn details_came(&mut self, chat: &chat_outbox::Address, answer: Option<Answer>, now: Time) {
        let asks: Vec<_> = (self.details.extract_if(.., |(its, _)| its == chat)).collect();
        for (_, ask) in asks {
            self.tell(Event::Heard(ask, came(answer.clone())), now);
        }
    }

    pub fn is_in_doubt(&mut self, id: CommandId, is: bool, now: Time) {
        self.tell(Event::InDoubt(PressId(id), is), now);
    }

    pub fn has_ended(&mut self, id: CommandId, end: RunEnd, now: Time) {
        self.checked.remove(&PressId(id));
        self.tell(Event::Ended(PressId(id), end), now);
    }

    // The time

    /// When [`tick`](Self::tick) is due.
    pub fn wake_at(&self) -> Option<Millis> {
        let its = [
            self.machine.wake_at(),
            self.looking.wake_at(),
            self.summary.wake_at(),
        ];
        its.into_iter().flatten().min()
    }

    /// Nothing but the time has come.
    pub fn tick(&mut self, now: Time) {
        for press in self.looking.is_due(now.steady) {
            self.act(ToDo::Job(Job::LookAtRun(press.0)));
        }
        if self.summary.wake_at().is_some_and(|at| at <= now.steady) {
            self.summary_follows(now);
        }
        if self.machine.wake_at().is_some_and(|at| at <= now.steady) {
            self.tell(Event::Tick, now);
        }
    }

    // Runs of the last core

    /// The library writes down what it learns in the first moments of a session.
    fn looks_there(&mut self, computer: &ComputerKey, now: Time) {
        self.looking.has_a_session(computer, now.steady);
    }

    /// The storage has said what became of a run. `None` when nobody knows it yet.
    pub fn was_looked_at(&mut self, id: CommandId, end: Option<RunEnd>, now: Time) {
        let press = PressId(id);
        let Some(computer) = self.looking.computer_of(press) else {
            return;
        };
        match end {
            Some(end) => self.tell(Event::Ended(press, end), now),
            None => {
                let is_here = self.session_with(computer.as_str()).is_some();
                self.looking.is_still_open(press, is_here, now.steady);
            }
        }
    }
}

/// What is kept of a run, in the form in which a new start reads it.
pub(crate) fn record_of(kept: &Kept) -> String {
    serde_json::to_string(kept).expect("it's texts and numbers")
}
