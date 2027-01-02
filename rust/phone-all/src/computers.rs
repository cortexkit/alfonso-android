//! Joins [`phone_computers`] to the core: which version of each part of CortexKit runs on which computer, and which updates there are.
//!
//! **One feature for all computers, and one page for all four places that show it.** Every line compares a computer with the others, and
//! an answer that came for the list of the computers counts on the page of one of them, too. So the screens open it once for as long as
//! one of these places is open, and say which of them is in front.
//!
//! # Updating them
//!
//! What the person signs for an update lies only here, in the memory of the phone: the statement, which `cortexkit-approval-statement` writes,
//! and its signature. The rules know it by a number. They say who gets it and when it's forgotten, and they look once more when it's handed to the
//! connection.

use std::sync::Arc;

use approval_words::{CheckTitle, CheckWords};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use cortexkit_approval_statement::update::{Computer as InStatement, Statement};
use phone_computers::{
    ACCEPT, At, Became, Came, ChangeId, Computer as Told, Computers as Rules, Event as Its, Link,
    MAIN, NOTES, Offered, OnUpdate, Order as Wants, Page, QuestionId, READ, STANDING, START,
    SignId, Signed, Signs, SignsAs, What,
};
use phone_feature::causes::Language;
use phone_feature::{
    Call, Change, Computer, ComputerKey, Dispatch, Event, Facts, Failure, Feature, Found, Key,
    Lane, Millis, Now, Number, Numbers, Offer, Order, PageNumber, Patience, Random, SignAbout,
    SignEnd, SigningHere, Tap, TapEnd,
};
use phone_signed::PublicKey;
use phone_wire::services::CALLOSUM;
use serde_json::json;
use zeroize::Zeroizing;

/// The last answers of some dozen computers. Hardly any has more than a quarter of what one may have.
const KEEPS: usize = 1_536 * 1_024;

/// The run, and the name under which it's kept.
const LASTS: usize = phone_computers::RUN + RUN.len();

/// The service on the computer waits up to a minute for the first line of the update before it answers.
const BEGINNING: Millis = 65_000;

/// The run of updates that goes on.
const RUN: &str = "run";

type Orders = Vec<Order<(), Page>>;

/// What the person does on these pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnAllComputers {
    /// This page is in front of them now.
    Comes(At),
    /// It isn't any more, because another one lies over it or because they have left it.
    Leaves(At),
    /// They have pulled the page down.
    Refresh,
    /// They have tapped the row of a part that can be updated.
    Unfold {
        /// The part's [id](phone_computers::NewPart::part).
        part: String,
        /// Whether they want it open.
        is_open: bool,
    },
    /// They update several computers.
    Update(OnUpdate),
}

/// Something that the rules have ordered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ordered {
    Question(QuestionId),
    Sign(SignId),
    Change(ChangeId),
}

/// What the person has signed, or signs just now.
struct Statements {
    id: SignId,
    statement: Zeroizing<Vec<u8>>,
    /// The key that has to have signed it.
    key: PublicKey,
    signature: Option<Zeroizing<Vec<u8>>>,
}

/// Nothing of what is in it.
impl std::fmt::Debug for Statements {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Statements({:?})", self.id)
    }
}

/// The rules, and what they needn't know.
#[derive(Debug, Default)]
pub struct AllComputers {
    rules: Rules,
    numbers: Numbers<Ordered>,
    signed: Option<Statements>,
    own_device: Option<Arc<str>>,
    /// When each question was ordered that is under way.
    asked: Vec<(QuestionId, Millis)>,
    patience: Patience,
    page: Option<PageNumber>,
    shown: Option<Page>,
    /// The facts as the rules were told of them last.
    told: Vec<Told>,
    language: Option<Language>,
    is_in_front: bool,
    /// Something has happened that can have changed the page.
    is_news: bool,
}

fn kept_of(computer: &ComputerKey) -> Key {
    Key::passing(format!("computer-{}", computer.as_str()))
}

/// Why a computer doesn't offer an operation. Since it knows these two, Connected Devices says so with a word, also when the person has
/// switched them off. When it offers this phone nothing at all, somebody has switched off everything.
fn offered(computer: &Computer, operations: &[&str], is_new_enough: bool) -> Offered {
    let operations: Vec<_> = operations.iter().map(|its| (CALLOSUM, *its)).collect();
    match computer.offers.all_of(&operations) {
        Offer::Yes => Offered::Yes,
        Offer::NotKnownYet => Offered::NotKnownYet,
        Offer::No if is_new_enough => Offered::SwitchedOff,
        Offer::No if !computer.offers.has_any_of(CALLOSUM) => Offered::SwitchedOff,
        Offer::No => Offered::TooOld,
    }
}

/// With what this phone signs there. The key is the one with which it answers changed settings of that computer, too.
fn signs_as(computer: &Computer) -> Option<SignsAs> {
    let SigningHere::Ready(signer) = &computer.signing else {
        return None;
    };
    Some(SignsAs {
        key: signer.key.fingerprint().as_str().into(),
        pairing_id: computer.pairing_id.clone()?,
    })
}

fn told_of(computer: &Computer) -> Told {
    Told {
        key: computer.key.clone(),
        // Its vault is called by the same one.
        fingerprint: (computer.vault.as_deref())
            .and_then(|vault| vault.strip_prefix("fed-computer:"))
            .map(Into::into),
        pairing: computer.id.0,
        name: computer.name.clone(),
        reach: computer.reach,
        link: computer.session.map(|session| Link {
            session,
            read: offered(computer, &[READ], computer.extras.computer_read),
            notes: offered(computer, &[NOTES], computer.extras.computer_read),
            update: offered(computer, &[ACCEPT, START], computer.extras.computer_update),
            standing: offered(computer, &[STANDING], computer.extras.computer_update),
            names_main: computer.offers.of(CALLOSUM, MAIN) == Offer::Yes,
            signs: signs_as(computer),
        }),
    }
}

impl Statements {
    /// What a computer gets. `None` before the person has signed.
    fn params(&self, plan: &str) -> Option<String> {
        let signature = URL_SAFE_NO_PAD.encode(self.signature.as_ref()?);
        let statement = URL_SAFE_NO_PAD.encode(&self.statement);
        let approval = json!({ "statement": statement, "signature": signature });
        Some(json!({ "plan_digest": plan, "approval": approval }).to_string())
    }
}

impl AllComputers {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its<'_>, facts: &Facts, now: Now, orders: &mut Orders) {
        self.is_news = true;
        for want in self.rules.handle(event, now) {
            self.does(want, facts, now, orders);
        }
    }

    fn does(&mut self, want: Wants, facts: &Facts, now: Now, orders: &mut Orders) {
        match want {
            Wants::Ask { id, computer, what } => {
                // The rules know these facts, and ask only where there's a session.
                let its = facts.computer_with_key(&computer);
                let Some(session) = its.and_then(|its| its.session) else {
                    return;
                };
                self.asked.push((id, now.steady));
                let (operation, params) = match what {
                    What::Itself => (READ, "{}".to_owned()),
                    What::Notes(part) => (NOTES, json!({ "part": part }).to_string()),
                    What::Standing => (STANDING, "{}".to_owned()),
                    What::Main => (MAIN, "{}".to_owned()),
                };
                orders.push(Order::Ask {
                    number: self.numbers.give(Ordered::Question(id)),
                    session,
                    call: Call {
                        service: CALLOSUM,
                        operation,
                        params,
                    },
                    patience: self.patience.millis(),
                });
            }
            Wants::Forget(id) => {
                self.asked.retain(|(one, _)| *one != id);
                let number = self.numbers.take_its(&Ordered::Question(id));
                orders.extend(number.map(Order::Forget));
            }
            Wants::Find(computer) => orders.push(Order::Find(kept_of(&computer))),
            Wants::Keep { computer, answer } => {
                if let Some(its) = facts.computer_with_key(&computer) {
                    orders.push(Order::Keep {
                        key: kept_of(&computer),
                        about: Some(its.id),
                        value: Some(answer),
                    });
                }
            }
            Wants::Sign {
                id,
                computers,
                issued_at_ms,
                title,
                names,
            } => {
                let words = CheckWords {
                    title: CheckTitle::App(title),
                    line: names,
                };
                match self.statement(id, &computers, issued_at_ms, facts) {
                    Some(signs) => {
                        orders.push(Order::SignAbout(SignAbout {
                            number: self.numbers.give(Ordered::Sign(id)),
                            bytes: signs.statement.to_vec(),
                            words,
                        }));
                        self.signed = Some(signs);
                    }
                    None => self.tells(Its::Signed(id, Signed::NotPossible), facts, now, orders),
                }
            }
            Wants::EndSign(id) => {
                self.signed.take_if(|signed| signed.id == id);
                let number = self.numbers.take_its(&Ordered::Sign(id));
                orders.extend(number.map(Order::Forget));
            }
            Wants::ForgetSigned(id) => {
                self.signed.take_if(|signed| signed.id == id);
            }
            Wants::Accept {
                id,
                signed,
                computer,
                plan,
            } => {
                let params = self.signed.as_ref().filter(|its| its.id == signed);
                let params = params.and_then(|its| its.params(&plan));
                self.changes(id, &computer, (ACCEPT, params), None, (facts, now), orders);
            }
            Wants::Start { id, computer, plan } => {
                let params = Some(json!({ "plan_digest": plan }).to_string());
                let call = (START, params);
                self.changes(id, &computer, call, Some(BEGINNING), (facts, now), orders);
            }
            Wants::TakeBack(id) => {
                orders.extend(
                    self.numbers
                        .number_of(&Ordered::Change(id))
                        .map(Order::TakeBack),
                );
            }
            Wants::KeepRun(value) => orders.push(Order::Keep {
                key: Key::lasting(RUN),
                about: None,
                value,
            }),
            Wants::FindRun => orders.push(Order::Find(Key::lasting(RUN))),
            Wants::Note(text) => orders.push(Order::Note(text)),
        }
    }

    /// What the person signs, or `None` when nobody could check it: without the name by which the computers know this phone, or when a key or a plan
    /// isn't one.
    fn statement(
        &self,
        id: SignId,
        computers: &[Signs],
        issued_at_ms: Millis,
        facts: &Facts,
    ) -> Option<Statements> {
        let rows = computers.iter().map(|its| {
            InStatement::new(
                its.computer.as_str(),
                its.pairing_id.as_ref(),
                its.plan.as_str(),
            )
        });
        let own_device = facts.own_device.as_deref()?;
        let issued_at_ms = issued_at_ms.try_into().ok()?;
        let statement = Statement::new(rows.collect::<Option<_>>()?, own_device, issued_at_ms)?;
        // The phone has one approval key, and it's the one that each of these computers knows.
        let mut keys =
            computers.iter().map(
                |its| match &facts.computer_with_key(&its.computer)?.signing {
                    SigningHere::Ready(signer) => Some(&signer.key),
                    SigningHere::Not(_) => None,
                },
            );
        let key = keys.next()??.clone();
        keys.all(|its| its == Some(&key)).then_some(())?;
        Some(Statements {
            id,
            statement: Zeroizing::new(statement.to_bytes()),
            key,
            signature: None,
        })
    }

    /// Changes something on a computer, in one attempt. Whether there's another one, the rules decide.
    fn changes(
        &mut self,
        id: ChangeId,
        computer: &ComputerKey,
        (operation, params): (&'static str, Option<String>),
        check: Option<Millis>,
        (facts, now): (&Facts, Now),
        orders: &mut Orders,
    ) {
        let computer = facts.computer_with_key(computer);
        let (Some(computer), Some(params)) = (computer, params) else {
            return self.tells(Its::Changed(id, Became::NotSent), facts, now, orders);
        };
        orders.push(Order::TapOnce(Tap {
            number: self.numbers.give(Ordered::Change(id)),
            computer: computer.id,
            change: Change::Call {
                call: Call {
                    service: CALLOSUM,
                    operation,
                    params,
                },
                lane: Lane::Free,
                check,
                expects: &[],
            },
            until: None,
        }));
    }

    fn was_signed(
        &mut self,
        number: Number,
        end: SignEnd,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        let Some(Ordered::Sign(id)) = self.numbers.take(number) else {
            return;
        };
        let signed = self.signed.as_mut().filter(|signed| signed.id == id);
        let signed = match (signed, end) {
            // The key can have been replaced since. Then no computer could check it.
            (Some(signed), SignEnd::Signature(signature))
                if signed.key.has_signed(&signed.statement, &signature) =>
            {
                signed.signature = Some(Zeroizing::new(signature));
                Signed::Yes
            }
            (_, SignEnd::Cancelled) => Signed::Cancelled,
            _ => Signed::NotPossible,
        };
        if signed != Signed::Yes {
            self.signed.take_if(|signed| signed.id == id);
        }
        self.tells(Its::Signed(id, signed), facts, now, orders);
    }

    fn was_changed(
        &mut self,
        number: Number,
        end: &TapEnd,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        let Some(Ordered::Change(id)) = self.numbers.take(number) else {
            return;
        };
        let became = match end {
            TapEnd::Done(body) => Became::Done(body),
            TapEnd::Refused { code, .. } => Became::Refused(code),
            TapEnd::NotSent => Became::NotSent,
            TapEnd::NotStored { is_full } => Became::NotStored { is_full: *is_full },
            TapEnd::MayHaveRun => Became::NotKnown,
        };
        self.tells(Its::Changed(id, became), facts, now, orders);
    }

    fn found(
        &mut self,
        key: &Key,
        value: Option<&[u8]>,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        if *key == Key::lasting(RUN) {
            return self.tells(Its::FoundRun(value), facts, now, orders);
        }
        let mut told = self.told.iter();
        if let Some(its) = told.find(|its| kept_of(&its.key) == *key) {
            let computer = its.key.clone();
            self.tells(Its::Found(computer, value), facts, now, orders);
        }
    }

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        if self.language != Some(facts.language) {
            self.language = Some(facts.language);
            self.tells(Its::Speaks(facts.language), facts, now, orders);
        }
        if self.own_device != facts.own_device {
            self.own_device = facts.own_device.clone();
            let name = facts.own_device.clone();
            self.tells(Its::IsCalled(name), facts, now, orders);
        }
        // Before the computers: when the app has gone to the back, a computer that connects isn't asked any more.
        if self.is_in_front != facts.in_front {
            self.is_in_front = facts.in_front;
            self.tells(Its::InFront(facts.in_front), facts, now, orders);
        }
        let is_same = |(told, its): (&Told, &Computer)| *told == told_of(its);
        let are_same = self.told.len() == facts.computers.len()
            && self.told.iter().zip(facts.computers.iter()).all(is_same);
        if !are_same {
            self.told = facts.computers.iter().map(told_of).collect();
            self.tells(Its::Computers(self.told.clone()), facts, now, orders);
        }
    }

    fn answered(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        let Some(Ordered::Question(id)) = self.numbers.take(number) else {
            return;
        };
        let at = self.asked.iter().position(|(one, _)| *one == id);
        let asked = at.map_or(now.steady, |at| self.asked.swap_remove(at).1);
        let came = match result {
            Ok(body) => Came::Answer(body),
            Err(Failure::Refused { code, .. }) => Came::Refused(code),
            Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
                Came::Nothing
            }
        };
        match result {
            Ok(_) | Err(Failure::Refused { .. }) => self.patience.learn(asked, now.steady),
            Err(Failure::TooSlow) => self.patience.was_too_short(),
            Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
        }
        self.tells(Its::Ended(id, came), facts, now, orders);
    }

    /// The page goes behind everything else, whole, and only when it's another one.
    fn shows(&mut self, orders: &mut Orders) {
        let Some(number) = self.page else { return };
        if !std::mem::take(&mut self.is_news) {
            return;
        }
        let page = self.rules.page();
        if self.shown.as_ref() != Some(&page) {
            self.shown = Some(page.clone());
            orders.push(Order::Shows(number, page));
        }
    }
}

impl Feature for AllComputers {
    const NAME: &'static str = "computers";
    const CHANGES: &'static [(&'static str, &'static str)] =
        &[(CALLOSUM, ACCEPT), (CALLOSUM, START)];
    const KEEPS: usize = KEEPS;
    const LASTS: usize = LASTS;
    type Open = ();
    type Input = OnAllComputers;
    type Page = Page;

    // A computer knows each of its changes by the plan, so it needs no random numbers.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(&mut self, event: Event<(), OnAllComputers>, facts: &Arc<Facts>, now: Now) -> Orders {
        let mut all = Vec::new();
        let orders = &mut all;
        if let Event::Closed(_) = event {
            // First of all, or the new facts could still lead to a question.
            (self.page, self.shown) = (None, None);
            self.tells(Its::Closed, facts, now, orders);
        }
        self.looks_around(facts, now, orders);
        match event {
            Event::Opened(number, ()) => {
                (self.page, self.shown) = (Some(number), None);
                self.tells(Its::Opened, facts, now, orders);
            }
            Event::Input(_, input) => {
                let its = match &input {
                    OnAllComputers::Comes(at) => Its::Comes(at.clone()),
                    OnAllComputers::Leaves(at) => Its::Leaves(at.clone()),
                    OnAllComputers::Refresh => Its::Pulled,
                    OnAllComputers::Unfold { part, is_open } => Its::Unfolds {
                        part,
                        is_open: *is_open,
                    },
                    OnAllComputers::Update(what) => Its::Updates(what.clone()),
                };
                self.tells(its, facts, now, orders);
            }
            Event::Answered(number, result) => self.answered(number, &result, facts, now, orders),
            Event::Found(key, value) => {
                // What nobody can open isn't the same as nothing. The rules take it for a text that they can't read.
                let value = match value {
                    Found::Unreadable => Some(Vec::new()),
                    value => value.value(),
                };
                self.found(&key, value.as_deref(), facts, now, orders);
            }
            Event::Tapped(number, end) => self.was_changed(number, &end, facts, now, orders),
            Event::Signed(number, end) => self.was_signed(number, end, facts, now, orders),
            Event::Locked => self.tells(Its::Locked, facts, now, orders),
            Event::Wakes => self.tells(Its::Tick, facts, now, orders),
            // The rules have seen the facts already, and nothing here is watched.
            Event::Facts
            | Event::Closed(_)
            | Event::Frame(..)
            | Event::WatchStands(..)
            | Event::WatchEnded(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..) => {}
        }
        self.shows(orders);
        all
    }

    /// Between the order and this moment the app can have gone to the back, and another pairing can have begun. What was signed is for the connection
    /// with exactly the pairing that stands in it.
    fn begin_dispatch(&mut self, number: Number, now: Now) -> Dispatch {
        let Some(Ordered::Change(id)) = self.numbers.get(number) else {
            return Dispatch::Refuse;
        };
        match self.rules.may_leave(*id, now) {
            Some(session) => Dispatch::Only(session),
            None => Dispatch::Refuse,
        }
    }

    fn wake_at(&self) -> Option<Millis> {
        self.rules.wake_at()
    }
}
