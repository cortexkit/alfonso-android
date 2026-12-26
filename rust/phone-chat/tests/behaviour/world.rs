//! Phone and computers with a network between them, in simulated time.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap};

use phone_chat::{Aim, ComputerId, Event, Failure, Number, Order, Request, Service};
use serde_json::{Value, json};

use crate::drawn::Questions;
use crate::phone::{Phone, STUDIO, address};
use phone_chat::fakes::{Computer, Key, Sent};

/// How a computer is reached.
pub struct Link {
    pub computer: Computer,
    pub session: Option<u64>,
    /// The chats' service takes calls and watches and says nothing. What it has to tell it tells when it wakes; the calls
    /// are lost.
    hangs: bool,
    /// Watches that have come meanwhile.
    held: Vec<(u64, &'static str, Value)>,
    /// How long anything takes in one direction.
    pub delay: i64,
    /// When the last piece of each watch arrives. Pieces of one watch never overtake each other.
    arrives: HashMap<u64, i64>,
}

enum What {
    /// A call reaches its computer.
    Reaches(ComputerId, u64, u64, Request),
    /// Something reaches the phone, if the session is still the one.
    Comes(ComputerId, u64, Event),
    /// The time of a call is over.
    Over(ComputerId, u64, u64),
    /// A message reaches its computer, in this session.
    Sent(ComputerId, u64, chat_outbox::Request),
    /// What became of it.
    Took(
        ComputerId,
        u64,
        chat_outbox::RequestId,
        chat_outbox::Outcome,
    ),
}

pub struct World {
    pub phone: Phone,
    pub links: BTreeMap<ComputerId, Link>,
    queue: BinaryHeap<Reverse<(i64, u64)>>,
    waiting: BTreeMap<u64, What>,
    /// The calls that haven't been answered, with their session.
    open: BTreeMap<u64, u64>,
    /// The watches that the phone has open, by their numbers, with what they watch.
    pub watches: BTreeMap<u64, (ComputerId, &'static str)>,
    next: u64,
    sessions: u64,
    /// Called with each thing that arrives, for a network with moods.
    pub mood: Option<Box<dyn FnMut() -> i64>>,
    /// Every request that went out: its operation and its parameters.
    pub asked: Vec<(String, Value)>,
    /// The operations that the outbox has sent, in their order.
    pub sent: Vec<String>,
    /// The answer to the next message that is sent gets lost.
    pub loses_an_answer: bool,
    /// How many bytes have come in answers and notices.
    pub bytes: usize,
    /// When the watches next say that they still stand.
    signs_at: i64,
    /// Notices of the chats' watches that get lost, so many of the next ones.
    pub loses_notices: usize,
    /// Until then the phone may lack what nobody can have told it.
    pub unsure_until: i64,
    /// The questions about cards that are on their way.
    pub cards_open: Questions,
    /// The questions of Fonsos that are being read.
    questions_open: BTreeSet<u64>,
}

/// A quiet watch says so often that it still stands.
const SIGNS: i64 = 20_000;

impl World {
    pub fn new(computer: Computer) -> Self {
        let mut world = Self {
            phone: Phone::new(),
            links: BTreeMap::new(),
            queue: BinaryHeap::new(),
            waiting: BTreeMap::new(),
            open: BTreeMap::new(),
            watches: BTreeMap::new(),
            next: 0,
            sessions: 0,
            mood: None,
            asked: Vec::new(),
            sent: Vec::new(),
            loses_an_answer: false,
            bytes: 0,
            signs_at: SIGNS,
            loses_notices: 0,
            unsure_until: 0,
            cards_open: Questions::default(),
            questions_open: BTreeSet::new(),
        };
        world.add(STUDIO, computer);
        world
    }

    pub fn add(&mut self, id: ComputerId, computer: Computer) {
        let link = Link {
            computer,
            session: None,
            hangs: false,
            held: Vec::new(),
            delay: 40,
            arrives: HashMap::new(),
        };
        self.links.insert(id, link);
        self.connect(id);
    }

    pub fn link(&mut self, id: ComputerId) -> &mut Link {
        self.links.get_mut(&id).expect("a computer")
    }

    pub fn studio(&mut self) -> &mut Computer {
        &mut self.link(STUDIO).computer
    }

    pub fn connect(&mut self, id: ComputerId) {
        self.sessions += 1;
        let session = Some(self.sessions);
        self.link(id).session = session;
        for event in [
            Event::Session {
                computer: id,
                session,
            },
            Event::Answers {
                computer: id,
                answers: true,
            },
        ] {
            self.give(event);
        }
        self.stands(id, chat_outbox::Standing::Here);
    }

    /// The outbox hears of a session.
    fn stands(&mut self, id: ComputerId, standing: chat_outbox::Standing) {
        let computer = crate::sender::name(id);
        self.outbox(chat_outbox::Event::Computer(computer, standing));
    }

    /// The person writes something and sends it.
    pub fn send(&mut self, id: &str, text: &str) {
        let letter = chat_outbox::Letter {
            id: chat_outbox::MessageId::new(id),
            to: chat_outbox::To::Fonso {
                fonso: chat_outbox::FonsoId::new(crate::phone::PAGE),
                mode: None,
            },
            text: text.into(),
            files: Vec::new(),
            written: self.phone.now.real,
        };
        self.outbox(chat_outbox::Event::Send(letter));
    }

    /// The outbox hears something, and what it wants to send goes out.
    pub fn outbox(&mut self, event: chat_outbox::Event) {
        let orders = self.phone.tell(event);
        self.carry(orders);
    }

    /// The page hears what the outbox has.
    pub fn tell_own(&mut self) {
        let settled = self.phone.sender.settled();
        self.give(Event::Settled(settled));
        let messages = self.phone.sender.messages(crate::phone::PAGE);
        self.give(Event::Own {
            page: crate::phone::PAGE.into(),
            messages,
        });
    }

    /// Where the Fonso of the first page is.
    pub fn lives(&mut self, id: ComputerId, key: &Key) {
        let at = crate::sender::address(id, key);
        let fonso = chat_outbox::FonsoId::new(crate::phone::PAGE);
        self.outbox(chat_outbox::Event::Fonso(fonso, chat_outbox::Place::At(at)));
    }

    /// Sends what waits for that.
    fn send_out(&mut self) {
        while let Some(request) = self.phone.sender.requests.pop() {
            let id = crate::sender::number(&request.computer);
            match self.links[&id].session {
                Some(session) => {
                    self.sent.push(request.operation.into());
                    let moment = self.now() + self.delay(id);
                    self.at(moment, What::Sent(id, session, request));
                }
                None => {
                    let gone = chat_outbox::Outcome::DidNotRun(chat_outbox::NotRun::NoConnection);
                    self.outbox(chat_outbox::Event::Ended(request.number, gone));
                }
            }
        }
    }

    pub fn disconnect(&mut self, id: ComputerId) {
        let link = self.link(id);
        link.session = None;
        link.computer.disconnected();
        link.held.clear();
        link.arrives.clear();
        self.give(Event::Session {
            computer: id,
            session: None,
        });
        // Whatever hung on that connection is over without a word.
        let sessions: Vec<u64> = self
            .links
            .values()
            .filter_map(|link| link.session)
            .collect();
        self.open.retain(|_, session| sessions.contains(session));
        self.watches.retain(|_, (computer, _)| *computer != id);
        self.stands(id, chat_outbox::Standing::Away);
    }

    pub fn hangs(&self, id: ComputerId) -> bool {
        self.links[&id].hangs
    }

    pub fn hang(&mut self, id: ComputerId, hangs: bool) {
        let link = self.link(id);
        link.hangs = hangs;
        if !hangs {
            for (number, operation, params) in std::mem::take(&mut link.held) {
                link.computer.watch(number, operation, &params);
            }
        }
        self.send_notices(id);
    }

    pub fn open(&mut self, aim: Aim) {
        let key = self.studio().chat().key.clone();
        self.open_at(STUDIO, &key, aim);
    }

    pub fn open_at(&mut self, id: ComputerId, key: &Key, aim: Aim) {
        let orders = self.phone.open(address(id, key), aim);
        self.carry(orders);
    }

    pub fn give(&mut self, event: Event) {
        let orders = self.phone.give(event);
        self.carry(orders);
    }

    pub fn sees(&mut self, first: usize, last: usize, is_at_end: bool) {
        let orders = self.phone.sees(first, last, is_at_end);
        self.carry(orders);
    }

    /// Does something in the first chat of the studio, and lets its service tell of it.
    pub fn write<T>(&mut self, what: impl FnOnce(&mut phone_chat::fakes::Chat) -> T) -> T {
        let key = self.studio().chat().key.clone();
        self.write_at(STUDIO, &key, what)
    }

    pub fn write_at<T>(
        &mut self,
        id: ComputerId,
        key: &Key,
        what: impl FnOnce(&mut phone_chat::fakes::Chat) -> T,
    ) -> T {
        let out = self.link(id).computer.change(key, what);
        self.send_notices(id);
        out
    }

    fn at(&mut self, moment: i64, what: What) {
        self.next += 1;
        self.queue.push(Reverse((moment, self.next)));
        self.waiting.insert(self.next, what);
    }

    fn now(&self) -> i64 {
        self.phone.now.display
    }

    fn delay(&mut self, id: ComputerId) -> i64 {
        let more = self.mood.as_mut().map_or(0, |mood| mood());
        self.links[&id].delay + more
    }

    pub fn carry(&mut self, orders: Vec<Order>) {
        for order in orders {
            crate::phone::loud(|| match &order {
                Order::Ask {
                    number, request, ..
                } => format!("-> {number:?} {} {}", request.operation, request.params),
                Order::Watch {
                    number,
                    operation,
                    params,
                    ..
                } => format!("-> watch {number:?} {operation} {params}"),
                other => format!("-> {other:?}"),
            });
            match order {
                Order::Ask {
                    number,
                    computer,
                    session,
                    request,
                    patience,
                } => {
                    assert_eq!(
                        self.links[&computer].session,
                        Some(session),
                        "an order for a session that is over"
                    );
                    assert!(
                        self.open.insert(number.0, session).is_none(),
                        "a number used twice"
                    );
                    let right = match request.operation {
                        "context.search" => Service::MagicContext,
                        "agent.session_for_harness" => Service::Entorhinal,
                        "ask.get" => Service::Prefrontal,
                        _ => Service::Occipital,
                    };
                    assert_eq!(request.service, right);
                    self.asked
                        .push((request.operation.into(), request.params.clone()));
                    if request.operation == "ask.get" {
                        self.questions_open.insert(number.0);
                        self.questions_open
                            .retain(|its| self.open.contains_key(its));
                        assert!(self.questions_open.len() <= 4, "too many at the same time");
                    }
                    let (open, links) = (&self.open, &self.links);
                    self.cards_open.asks(number.0, &request, |number| {
                        let session = open.get(&number).copied();
                        session
                            .is_some_and(|its| links.values().any(|link| link.session == Some(its)))
                    });
                    let moment = self.now() + self.delay(computer);
                    self.at(moment, What::Reaches(computer, session, number.0, request));
                    let over = self.now() + patience;
                    self.at(over, What::Over(computer, session, number.0));
                }
                Order::Forget(number) => {
                    assert!(
                        self.open.remove(&number.0).is_some(),
                        "{number:?} isn't open"
                    );
                }
                Order::Watch {
                    number,
                    computer,
                    session,
                    operation,
                    params,
                    service,
                } => {
                    let is_tools = operation.starts_with("shells.");
                    assert_eq!(is_tools, service == Service::CodeTools);
                    assert_eq!(
                        self.links[&computer].session,
                        Some(session),
                        "an order for a session that is over"
                    );
                    let prints = self.watches.values();
                    let prints = prints.filter(|(_, its)| *its == operation);
                    assert!(
                        operation != "shells.output" || prints.count() == 0,
                        "one watch is enough for a command"
                    );
                    self.watches.insert(number.0, (computer, operation));
                    self.asked.push((operation.into(), params.clone()));
                    let link = self.link(computer);
                    if link.hangs {
                        link.held.push((number.0, operation, params));
                    } else {
                        link.computer.watch(number.0, operation, &params);
                    }
                    let moment = self.now() + self.delay(computer);
                    self.arrive(
                        computer,
                        session,
                        number.0,
                        moment,
                        Event::WatchStands { number },
                    );
                    self.send_notices(computer);
                }
                Order::Close(number) => {
                    assert!(
                        self.watches.remove(&number.0).is_some(),
                        "{number:?} isn't watched"
                    );
                    for link in self.links.values_mut() {
                        link.computer.close(number.0);
                        link.held.retain(|(held, _, _)| *held != number.0);
                    }
                }
                Order::Load { .. } | Order::Keep(_) | Order::Cards(_) => {
                    unreachable!("the phone does it")
                }
            }
        }
        self.send_out();
    }

    fn arrive(&mut self, id: ComputerId, session: u64, stream: u64, moment: i64, event: Event) {
        let last = self.link(id).arrives.entry(stream).or_default();
        *last = moment.max(*last);
        let moment = *last;
        self.at(moment, What::Comes(id, session, event));
    }

    /// Sends what the services of a computer have to tell.
    pub fn send_notices(&mut self, id: ComputerId) {
        let link = self.link(id);
        let Some(session) = link.session.filter(|_| !link.hangs) else {
            return;
        };
        let notices = std::mem::take(&mut link.computer.notices);
        for (watch, sent) in notices {
            let number = Number(watch);
            let event = match sent {
                Sent::Refused(refusal) => Event::WatchEnded {
                    number,
                    result: Err(refusal),
                },
                // An opening is an answer, and only a notice says what it goes on from.
                Sent::Notice(body) if self.loses_notices > 0 && body.get("after").is_some() => {
                    self.loses_notices -= 1;
                    // The next one shows it, at the latest the sign that the watch stands. Then the watch opens again.
                    self.unsure_until = self.now() + SIGNS + 15_000;
                    continue;
                }
                Sent::Notice(body) => Event::Notice {
                    number,
                    body: serde_json::to_vec(&body).unwrap(),
                },
                Sent::End(is_lost) => Event::WatchEnded {
                    number,
                    result: if is_lost {
                        Err(Failure::RouteDead)
                    } else {
                        Ok(())
                    },
                },
            };
            let moment = self.now() + self.delay(id);
            self.arrive(id, session, watch, moment, event);
        }
    }

    fn happen(&mut self, what: What) {
        match what {
            What::Reaches(id, session, number, request) => {
                let link = self.link(id);
                if link.session != Some(session) || link.hangs {
                    return;
                }
                let result = link.computer.call(request.operation, &request.params);
                // Before an answer goes out, the watch has been told of everything that it knows.
                self.send_notices(id);
                let wrap = |result: Value| serde_json::to_vec(&json!({"result": result})).unwrap();
                let event = Event::Answer {
                    number: Number(number),
                    result: result.map(wrap),
                };
                let moment = self.now() + self.delay(id);
                self.at(moment, What::Comes(id, session, event));
            }
            What::Comes(id, session, event) => {
                if self.links[&id].session != Some(session) {
                    return;
                }
                match &event {
                    Event::Answer { number, .. } => {
                        if self.open.remove(&number.0).is_none() {
                            return;
                        }
                    }
                    Event::WatchEnded { number, .. } => {
                        self.watches.remove(&number.0);
                    }
                    _ => {}
                }
                self.bytes += match &event {
                    Event::Answer {
                        result: Ok(body), ..
                    }
                    | Event::Notice { body, .. } => body.len(),
                    _ => 0,
                };
                self.give(event);
            }
            What::Sent(id, session, request) => {
                let link = self.link(id);
                let outcome = if link.session != Some(session) || link.hangs {
                    chat_outbox::Outcome::Unknown
                } else {
                    let params = serde_json::from_str(&request.params).unwrap();
                    match link.computer.call(request.operation, &params) {
                        Ok(answer) => chat_outbox::Outcome::Answered(answer.to_string()),
                        Err(refusal) => crate::sender::refused(&refusal),
                    }
                };
                let delay = self.delay(id);
                self.send_notices(id);
                let loses = std::mem::take(&mut self.loses_an_answer);
                let outcome = if loses {
                    chat_outbox::Outcome::Unknown
                } else {
                    outcome
                };
                let moment = self.now() + delay;
                self.at(moment, What::Took(id, session, request.number, outcome));
            }
            What::Took(id, session, number, outcome) => {
                let is_there = self.links[&id].session == Some(session);
                let outcome = if is_there {
                    outcome
                } else {
                    chat_outbox::Outcome::Unknown
                };
                self.outbox(chat_outbox::Event::Ended(number, outcome));
            }
            What::Over(id, session, number) => {
                if self.links[&id].session == Some(session) && self.open.remove(&number).is_some() {
                    self.give(Event::TooSlow {
                        number: Number(number),
                    });
                }
            }
        }
    }

    /// The next moment at which something happens.
    fn next_moment(&self) -> Option<i64> {
        let queue = self.queue.peek().map(|Reverse((moment, _))| *moment);
        let ahead = self.phone.now.steady - self.phone.now.display;
        let outbox = self.phone.sender.outbox.wake_at().map(|at| at - ahead);
        let moments = queue.into_iter().chain(self.phone.chats.wake_at());
        let signs = (!self.watches.is_empty()).then_some(self.signs_at);
        moments.chain(outbox).chain(signs).min()
    }

    /// Lets time pass. After everything that happens the screen fetches what is new, and it's checked.
    pub fn run(&mut self, ms: i64) {
        self.pass(ms);
        self.phone.fetch();
    }

    fn happens_until(&mut self, end: i64) {
        let mut steps = 0;
        while let Some(moment) = self.next_moment().filter(|moment| *moment <= end) {
            steps += 1;
            assert!(steps < 20_000, "it never comes to rest");
            let now = self.now();
            self.phone.wait((moment - now).max(0));
            if self
                .queue
                .peek()
                .is_some_and(|Reverse((at, _))| *at <= moment)
            {
                let Reverse((_, number)) = self.queue.pop().unwrap();
                let what = self.waiting.remove(&number).unwrap();
                self.happen(what);
            } else if self.signs_at <= moment && !self.watches.is_empty() {
                self.signs_at = moment + SIGNS;
                for id in self.links.keys().copied().collect::<Vec<_>>() {
                    self.link(id).computer.signs();
                    self.send_notices(id);
                }
            } else {
                if self.phone.chats.wake_at().is_some_and(|at| at <= moment) {
                    self.give(Event::Tick);
                }
                let steady = self.phone.now.steady;
                if (self.phone.sender.outbox.wake_at()).is_some_and(|at| at <= steady) {
                    self.outbox(chat_outbox::Event::Tick);
                }
                let wakes = self.phone.chats.wake_at();
                assert!(
                    wakes.is_none_or(|at| at > moment),
                    "a moment that never passes"
                );
            }
            self.phone.look();
        }
    }

    /// Lets time pass while the screen fetches only what it has time for ([`Phone::is_slow`]), also at the end.
    pub fn pass(&mut self, ms: i64) {
        let end = self.now() + ms;
        self.happens_until(end);
        let now = self.now();
        self.phone.wait(end - now);
    }

    /// Whether anything of the chats is on its way in either direction.
    pub fn is_quiet(&self) -> bool {
        // The time of a call that was answered long ago can still be running out.
        !self.waiting.values().any(|what| match what {
            What::Over(_, _, number) => self.open.contains_key(number),
            _ => true,
        })
    }

    /// The watches of chats that are open, those of commands aside.
    pub fn chats_watched(&self) -> usize {
        let watches = self.watches.values();
        watches
            .filter(|(_, operation)| *operation == "session.chat_watch")
            .count()
    }
}
