//! Two computers, a phone, and a second device. Commands begin, print, end and disappear, watches break in the middle of their first
//! answer, a Fonso changes its computer, two devices stop the same command, and the answers of stops are lost. After every step
//! the phone says nothing that nobody has said, and once everything is quiet it has what the computer has.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use phone_shells::{
    Choice, Commands, ComputerId, Event, Failure, How, ListState, News, Number, Order, StopButton,
    StopEnd, StopSaid,
};

use crate::support::*;

/// Random numbers that are the same in every run (SplitMix64).
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }
}

#[derive(Clone, Debug, PartialEq)]
enum State {
    Queued,
    Runs,
    /// With the reason, and whether the person has stopped it.
    Ended(&'static str, bool),
}

#[derive(Clone, Debug)]
struct Shell {
    is_worker: bool,
    is_remote: bool,
    /// The person has stopped it, and the build server hasn't said yet that it has ended.
    is_being_stopped: bool,
    revision: u64,
    state: State,
    began: i64,
    printed_at: Option<i64>,
    ended_at: i64,
    printed: String,
}

impl Shell {
    fn row(&self, task: &str) -> Value {
        let holder = if self.is_worker {
            json!({"kind": "worker", "agent_id": FONSO, "execution_id": "w1"})
        } else {
            json!({"kind": "agent", "agent_id": FONSO})
        };
        let mut row = json!({"task_id": task, "revision": self.revision, "holder": holder, "session": "s", "command": task,
            "kind": if self.is_remote { "remote" } else { "background" }, "started_at_ms": self.began,
            "output_bytes": {"stdout": self.printed.len(), "stderr": 0}});
        if let Some(at) = self.printed_at {
            row["last_output_at_ms"] = at.into();
        }
        row["state"] = match &self.state {
            State::Queued => "queued",
            State::Runs => "running",
            State::Ended(why, by_person) => {
                row["end_reason"] = (*why).into();
                row["ended_at_ms"] = self.ended_at.into();
                if *why == "exited" {
                    row["exit"] = json!({"code": 0});
                }
                if *by_person {
                    row["stopped_by"] = "person".into();
                }
                "ended"
            }
        }
        .into();
        row
    }

    /// What a person should read of it at this time of day.
    fn how(&self, now: i64) -> How {
        let last = self.printed_at.unwrap_or(self.began);
        match &self.state {
            State::Queued => How::Waiting,
            State::Runs if now - last >= 60_000 => How::Quiet { since: last },
            State::Runs => How::Running { since: self.began },
            State::Ended("lost", _) => How::Lost,
            State::Ended(_, true) => How::StoppedByYou,
            State::Ended("exited", _) => How::Exit(0),
            State::Ended(..) => How::Stopped,
        }
    }
}

/// What a computer has open for the phone.
#[derive(Debug)]
enum Open {
    List {
        with_workers: bool,
    },
    /// The output of this command, up to this byte.
    Output(String, usize),
}

struct Computer {
    id: ComputerId,
    letter: char,
    session: Option<u64>,
    shells: BTreeMap<String, Shell>,
    /// All commands that there ever were, as they were last.
    ever: BTreeMap<String, Shell>,
    begun: usize,
    has_watch: bool,
    only_looks: bool,
    open: BTreeMap<Number, Open>,
    /// Lists that are being read in pages, as they were when the first page was asked for.
    cursors: BTreeMap<String, Vec<Value>>,
    /// What is on its way to the phone, in this order.
    line: VecDeque<Event>,
    /// Each list that it ever had, for either choice.
    history: BTreeSet<(bool, BTreeSet<String>)>,
}

impl Computer {
    fn new(id: ComputerId, letter: char, random: &mut Random) -> Self {
        let mut computer = Self {
            id,
            letter,
            session: None,
            shells: BTreeMap::new(),
            ever: BTreeMap::new(),
            begun: 0,
            has_watch: !random.once_in(4),
            only_looks: random.once_in(6),
            open: BTreeMap::new(),
            cursors: BTreeMap::new(),
            line: VecDeque::new(),
            history: BTreeSet::new(),
        };
        computer.remember();
        computer
    }

    fn listed(&self, with_workers: bool) -> Vec<(&String, &Shell)> {
        let all = self.shells.iter();
        all.filter(|(_, shell)| with_workers || !shell.is_worker)
            .collect()
    }

    fn rows(&self, with_workers: bool) -> Vec<Value> {
        let listed = self.listed(with_workers).into_iter();
        listed.map(|(task, shell)| shell.row(task)).collect()
    }

    fn remember(&mut self) {
        for with_workers in [false, true] {
            let listed = self.listed(with_workers);
            let tasks = listed.into_iter().map(|(task, _)| task.clone()).collect();
            self.history.insert((with_workers, tasks));
        }
    }

    fn tell(&mut self, number: Number, body: &Value) {
        let body = body.to_string().into_bytes();
        self.line.push_back(Event::Notice { number, body });
    }

    /// The command is another one now. Whoever watches it hears of it.
    fn changed(&mut self, task: &str) {
        let Some(shell) = self.shells.get_mut(task) else {
            return;
        };
        shell.revision += 1;
        let shell = shell.clone();
        self.ever.insert(task.to_owned(), shell.clone());
        self.remember();
        let mut news = Vec::new();
        for (number, open) in &mut self.open {
            match open {
                Open::List { with_workers } if *with_workers || !shell.is_worker => {
                    news.push((*number, upsert(&shell.row(task))));
                }
                Open::Output(its, to) if its == task => {
                    if let Some(chunk) = chunk(&shell, to) {
                        news.push((*number, chunk));
                    }
                    if matches!(shell.state, State::Ended(..)) {
                        news.push((*number, json!({"type": "end", "row": shell.row(task)})));
                    }
                }
                _ => {}
            }
        }
        for (number, body) in news {
            self.tell(number, &body);
        }
    }

    fn begins(&mut self, now: i64, random: &mut Random) {
        let task = format!("{}{}", self.letter, self.begun);
        self.begun += 1;
        let is_remote = random.once_in(3);
        let is_queued = is_remote && random.once_in(2);
        let shell = Shell {
            is_worker: random.once_in(2),
            is_remote,
            is_being_stopped: false,
            revision: 0,
            state: if is_queued {
                State::Queued
            } else {
                State::Runs
            },
            began: now,
            printed_at: None,
            ended_at: 0,
            printed: String::new(),
        };
        self.shells.insert(task.clone(), shell);
        self.changed(&task);
    }

    /// Something happens to a command.
    fn goes_on(&mut self, now: i64, random: &mut Random) {
        if self.shells.is_empty() || random.once_in(6) {
            return self.begins(now, random);
        }
        let nth = random.below(self.shells.len());
        let task = self.shells.keys().nth(nth).expect("one").clone();
        let shell = self.shells.get_mut(&task).expect("one");
        match shell.state {
            State::Queued => shell.state = State::Runs,
            State::Runs if shell.is_being_stopped => shell.ends("cancelled", true, now),
            State::Runs if random.once_in(6) => shell.ends("exited", false, now),
            State::Runs if random.once_in(12) => {
                // The computer has forgotten it.
                return self.removes(&task);
            }
            State::Runs => {
                shell
                    .printed
                    .push_str(&format!("line {}\n", shell.revision));
                shell.printed_at = Some(now);
            }
            State::Ended(..) => return self.removes(&task),
        }
        self.changed(&task);
    }

    fn removes(&mut self, task: &str) {
        self.shells.remove(task);
        self.remember();
        let lists = self.open.iter();
        let lists = lists.filter(|(_, open)| matches!(open, Open::List { .. }));
        let numbers: Vec<Number> = lists.map(|(number, _)| *number).collect();
        for number in numbers {
            self.tell(number, &json!({"type": "remove", "task_id": task}));
        }
    }

    /// Somebody stops a command. Gives the answer.
    fn stop(&mut self, task: &str, now: i64, random: &mut Random) -> Value {
        let Some(shell) = self.shells.get_mut(task) else {
            return json!({"result": "not_found", "task_id": task});
        };
        let result = match shell.state {
            State::Ended(..) => "already_finished",
            _ if shell.is_remote => {
                shell.is_being_stopped = true;
                shell.state = State::Runs;
                self.changed(task);
                "stop_pending"
            }
            _ => {
                let is_confirmed = !random.once_in(5);
                shell.ends(if is_confirmed { "killed" } else { "lost" }, true, now);
                self.changed(task);
                if is_confirmed {
                    "stopped"
                } else {
                    "stop_unconfirmed"
                }
            }
        };
        json!({"result": result, "row": self.shells[task].row(task)})
    }

    fn take(&mut self, order: Order, random: &mut Random) {
        match order {
            Order::Watch {
                number,
                operation: "shells.watch",
                params,
                ..
            } => {
                if !self.has_watch {
                    let result = Err(Failure::Refused("unknown_method".into()));
                    return self.line.push_back(Event::WatchEnded { number, result });
                }
                let with_workers = params["include_workers"] == true;
                self.open.insert(number, Open::List { with_workers });
                let rows = self.rows(with_workers);
                let size = 1 + random.below(3);
                let parts = rows.len().div_ceil(size).max(1);
                for nth in 0..parts {
                    let rows: Vec<Value> =
                        rows.iter().skip(nth * size).take(size).cloned().collect();
                    self.tell(number, &part(nth as u64, nth + 1 == parts, &rows));
                }
            }
            Order::Watch { number, params, .. } => {
                let task = params["task_id"].as_str().unwrap().to_owned();
                let Some(shell) = self.shells.get(&task).cloned() else {
                    let result = Err(Failure::Refused("shell_not_found".into()));
                    return self.line.push_back(Event::WatchEnded { number, result });
                };
                let mut to = params["from_offset"]["stdout"].as_u64().unwrap_or(0) as usize;
                self.tell(
                    number,
                    &json!({"type": "start", "task_id": task, "ansi": "strip"}),
                );
                if let Some(chunk) = chunk(&shell, &mut to) {
                    self.tell(number, &chunk);
                }
                if matches!(shell.state, State::Ended(..)) {
                    self.tell(number, &json!({"type": "end", "row": shell.row(&task)}));
                }
                self.open.insert(number, Open::Output(task, to));
            }
            Order::Ask { number, params, .. } => {
                let (cursor, rows) = match params["cursor"].as_str() {
                    None => {
                        let cursor = format!("c{}", number.0);
                        let rows = self.rows(params["include_workers"] == true);
                        (cursor, rows)
                    }
                    Some(cursor) => (
                        cursor.to_owned(),
                        self.cursors.remove(cursor).expect("known"),
                    ),
                };
                let size = 1 + random.below(4);
                let mut reply = json!({"rows": rows.iter().take(size).collect::<Vec<_>>()});
                if rows.len() > size {
                    reply["next_cursor"] = cursor.clone().into();
                    self.cursors.insert(cursor, rows[size..].to_vec());
                }
                let result = Ok(reply.to_string().into_bytes());
                self.line.push_back(Event::Answer { number, result });
            }
            Order::Close(number) => {
                self.open.remove(&number);
            }
            Order::Forget(_) | Order::Stop { .. } => {}
        }
    }
}

impl Shell {
    fn ends(&mut self, why: &'static str, by_person: bool, now: i64) {
        self.state = State::Ended(why, by_person);
        self.ended_at = now;
    }
}

fn chunk(shell: &Shell, to: &mut usize) -> Option<Value> {
    let from = std::mem::replace(to, shell.printed.len());
    (from < *to).then(|| {
        json!({"type": "chunk", "stream": "stdout", "offset": from, "end_offset": *to, "text": shell.printed[from..]})
    })
}

struct World {
    random: Random,
    phone: Phone,
    computers: [Computer; 2],
    /// Which one has the Fonso.
    home: usize,
    /// Where the phone believes it.
    known_home: Option<usize>,
    sessions: u64,
    /// The ends of stops that are on their way, each at its time.
    ends: Vec<(i64, Number, StopEnd)>,
    /// The open numbers, with the operation and the computer.
    watches: BTreeMap<Number, (&'static str, ComputerId)>,
    presses: usize,
    stops: usize,
    list: Option<Commands>,
    /// How often the interesting things have happened, so that a world that has become too tame is noticed.
    seen: BTreeMap<&'static str, usize>,
}

impl World {
    fn new(seed: u64) -> Self {
        let mut random = Random(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93));
        let computers = [
            Computer::new(STUDIO, 'a', &mut random),
            Computer::new(LAPTOP, 'b', &mut random),
        ];
        let choice = if random.once_in(2) {
            Choice::Own
        } else {
            Choice::WithWorkers
        };
        let mut world = Self {
            random,
            phone: Phone::before(choice),
            computers,
            home: 0,
            known_home: Some(0),
            sessions: 0,
            ends: Vec::new(),
            watches: BTreeMap::new(),
            presses: 0,
            stops: 0,
            list: None,
            seen: BTreeMap::new(),
        };
        for which in 0..2 {
            for _ in 0..6 {
                let now = world.phone.now.real;
                world.computers[which].goes_on(now, &mut world.random);
            }
            world.connects(which);
        }
        world.opens();
        world
    }

    fn saw(&mut self, what: &'static str) {
        *self.seen.entry(what).or_default() += 1;
    }

    fn opens(&mut self) {
        let at = self.known_home.map(|which| self.computers[which].id);
        let fonso = FONSO.into();
        self.give(Event::Opened { fonso, at });
    }

    fn moved(&mut self, to: Option<usize>) {
        self.known_home = to;
        let at = to.map(|which| self.computers[which].id);
        let fonso = FONSO.into();
        self.give(Event::Moved { fonso, at });
    }

    fn connects(&mut self, which: usize) {
        self.sessions += 1;
        let session = Some(self.sessions);
        self.cuts(which);
        self.computers[which].session = session;
        let computer = self.computers[which].id;
        self.give(Event::Session { computer, session });
    }

    /// Everything that was open or on its way is over.
    fn cuts(&mut self, which: usize) {
        let computer = &mut self.computers[which];
        let id = computer.id;
        computer.session = None;
        let is_middle = computer.line.iter().any(|event| {
            matches!(event, Event::Notice { body, .. } if String::from_utf8_lossy(body).contains("resync"))
        });
        computer.line.clear();
        computer.open.clear();
        self.watches.retain(|_, (_, at)| *at != id);
        if is_middle {
            self.saw("a break in the first answer");
        }
    }

    /// Hands an event to the phone, lets the computers have the orders, and looks at everything that the phone says.
    fn give(&mut self, event: Event) {
        let news = self.phone.give(event);
        for order in std::mem::take(&mut self.phone.orders) {
            self.carries(order);
        }
        self.looks(&news);
    }

    fn carries(&mut self, order: Order) {
        if let Order::Close(number) = &order {
            let at = self.watches.remove(number);
            let (_, at) = at.expect("only what is open is closed");
            let mut computers = self.computers.iter_mut();
            let computer = computers.find(|its| its.id == at).unwrap();
            return computer.take(order, &mut self.random);
        }
        let (computer, session) = match &order {
            Order::Watch {
                computer, session, ..
            }
            | Order::Ask {
                computer, session, ..
            }
            | Order::Stop {
                computer, session, ..
            } => (*computer, *session),
            _ => return,
        };
        if let Order::Watch {
            number, operation, ..
        } = &order
        {
            let mut open = self.watches.values();
            assert!(
                open.all(|(other, _)| other != operation),
                "two watches of the same"
            );
            self.watches.insert(*number, (*operation, computer));
        }
        let which = (self.computers.iter())
            .position(|its| its.id == computer)
            .unwrap();
        assert_eq!(
            self.computers[which].session,
            Some(session),
            "an order for a session that is over"
        );
        if let Order::Stop { number, params, .. } = &order {
            self.stops += 1;
            let task = params["task_id"].as_str().unwrap().to_owned();
            return self.is_stopped(which, *number, &task);
        }
        self.computers[which].take(order, &mut self.random);
    }

    fn is_stopped(&mut self, which: usize, number: Number, task: &str) {
        let now = self.phone.now;
        let soon = now.steady + self.random.below(3_000) as i64;
        if self.computers[which].only_looks {
            let end = StopEnd::Refused("shells_read_only".into());
            return self.ends.push((soon, number, end));
        }
        if self.random.once_in(6) {
            return self.ends.push((soon, number, StopEnd::DidNotRun));
        }
        let answer = self.computers[which].stop(task, now.real, &mut self.random);
        if self.random.once_in(3) {
            self.saw("a lost answer");
            return self
                .ends
                .push((now.steady + 30 * SECOND, number, StopEnd::Unknown));
        }
        let answer = answer.to_string().into_bytes();
        // Now and then it takes longer than the page waits.
        let at = if self.random.once_in(6) {
            soon + 25 * SECOND
        } else {
            soon
        };
        self.ends.push((at, number, StopEnd::Answer(answer)));
    }

    fn ever(&self, task: &str) -> &Shell {
        let which = usize::from(task.starts_with('b'));
        &self.computers[which].ever[task]
    }

    fn looks(&mut self, news: &News) {
        let phone = &self.phone;
        if let Some(list) = &news.list {
            assert_ne!(
                self.list.as_ref(),
                Some(list),
                "nothing on it is another one"
            );
            self.list = Some(list.clone());
            let letter = match list.computer {
                Some(STUDIO) => Some('a'),
                Some(LAPTOP) => Some('b'),
                _ => None,
            };
            let tasks: BTreeSet<String> =
                list.rows.iter().map(|row| row.task.to_string()).collect();
            let letters: BTreeSet<char> = tasks
                .iter()
                .filter_map(|task| task.chars().next())
                .collect();
            assert!(letters.len() < 2, "rows of two computers: {tasks:?}");
            if let (Some(letter), Some(first)) = (letter, letters.first()) {
                assert_eq!(letter, *first, "rows of the old computer");
            }
            match list.runs {
                None => assert!(tasks.is_empty(), "a part of a list"),
                Some(runs) => {
                    let whole = (list.choice == Choice::WithWorkers, tasks);
                    let mut computers = self.computers.iter();
                    assert!(
                        computers.any(|computer| computer.history.contains(&whole)),
                        "no computer ever had this list: {whole:?}"
                    );
                    let open = list.rows.iter().filter(|row| !row.how.is_over()).count();
                    assert_eq!(runs as usize, open);
                }
            }
            let is_over: Vec<bool> = list.rows.iter().map(|row| row.how.is_over()).collect();
            assert!(is_over.is_sorted(), "what runs stands first");
        }
        let rows = self.list.iter().flat_map(|list| &list.rows);
        let page = phone.shell.as_ref();
        let mut has_stopped = false;
        for row in rows.chain(page.map(|page| &page.row)) {
            let shell = self.ever(&row.task);
            if row.how.is_over() {
                // The phone shows a command as over only if it's over at its computer, and says the same end.
                assert_eq!(row.how, shell.how(0), "{row:?}");
                has_stopped |= row.how == How::StoppedByYou;
            }
        }
        if let Some(page) = page {
            if page.said == Some(StopSaid::NotListed) {
                self.saw("a page whose command is gone");
            } else if page.said == Some(StopSaid::NotConfirmed) {
                self.saw("a stop that nobody confirmed");
            } else if page.said == Some(StopSaid::NoAnswer) {
                self.saw("a stop without an answer");
            } else if page.stop == StopButton::OnlyLooks {
                self.saw("a phone that may only look");
            }
        }
        if has_stopped {
            self.saw("a stopped command");
        }
        assert!(self.stops <= self.presses, "nothing is stopped by itself");
    }

    /// Lets one thing arrive at the phone.
    fn arrives(&mut self, which: usize) -> bool {
        let Some(event) = self.computers[which].line.pop_front() else {
            return false;
        };
        if let Event::WatchEnded { number, .. } = &event {
            self.watches.remove(number);
        }
        self.give(event);
        true
    }

    fn waits(&mut self, time: i64) {
        let until = self.phone.now.steady + time;
        let mut ticks = 0;
        loop {
            let end = self.ends.iter().map(|(at, ..)| *at).min();
            let wake = self.phone.pages.wake_at();
            let Some(at) = end.into_iter().chain(wake).min().filter(|at| *at <= until) else {
                break;
            };
            ticks += 1;
            assert!(ticks < 1_000, "it wakes without an end");
            self.phone.pass((at - self.phone.now.steady).max(0));
            let now = self.phone.now.steady;
            match self.ends.iter().position(|(at, ..)| *at <= now) {
                Some(nth) => {
                    let (_, number, end) = self.ends.remove(nth);
                    self.give(Event::StopEnded { number, end });
                }
                None => self.give(Event::Tick),
            }
        }
        self.phone.pass(until - self.phone.now.steady);
    }

    fn step(&mut self) {
        let which = self.random.below(2);
        match self.random.below(40) {
            0..=11 => {
                let now = self.phone.now.real;
                self.computers[which].goes_on(now, &mut self.random);
            }
            12..=23 => {
                self.arrives(which);
            }
            24..=27 => {
                let time = [10, 300, 2_000, 6_000, 40_000][self.random.below(5)];
                self.waits(time);
            }
            28 => self.connects(which),
            29 => {
                self.cuts(which);
                let computer = self.computers[which].id;
                let session = None;
                self.give(Event::Session { computer, session });
            }
            30 => {
                let computer = self.computers[which].id;
                let answers = self.random.once_in(2);
                self.give(Event::Answers { computer, answers });
            }
            31 => {
                self.home = 1 - self.home;
                self.saw("a move");
                if self.random.once_in(2) {
                    self.moved(None);
                }
                let home = Some(self.home);
                self.moved(home);
            }
            32 => {
                self.phone.shell = None;
                match self.random.below(4) {
                    0 => self.give(Event::Hidden),
                    1 => {
                        self.phone.list = None;
                        self.list = None;
                        self.give(Event::Left);
                        assert!(self.watches.is_empty(), "nobody looks: {:?}", self.watches);
                    }
                    2 => self.give(Event::Chosen(Choice::Own)),
                    _ => self.give(Event::Chosen(Choice::WithWorkers)),
                }
                if self.phone.shell.is_none() {
                    self.opens();
                }
            }
            33 => {
                self.give(Event::Back);
                assert!(
                    self.watches.is_empty(),
                    "the app is in the back: {:?}",
                    self.watches
                );
                self.waits(90 * SECOND);
                self.give(Event::Front);
            }
            34..=36 => {
                let tasks: Vec<String> = (self.list.iter())
                    .flat_map(|list| &list.rows)
                    .map(|row| row.task.to_string())
                    .collect();
                if !tasks.is_empty() {
                    let task = &tasks[self.random.below(tasks.len())];
                    self.phone.shell = None;
                    self.give(Event::OpenShell(task.as_str().into()));
                }
            }
            37 | 38 => {
                self.presses += 1;
                self.give(Event::Stop);
            }
            _ => {
                // The other device stops the command that this phone shows.
                if let Some(page) = &self.phone.shell {
                    let task = page.row.task.to_string();
                    let which = usize::from(task.starts_with('b'));
                    let now = self.phone.now.real;
                    self.computers[which].stop(&task, now, &mut self.random);
                    self.saw("another device stops it");
                }
            }
        }
    }

    /// Nothing happens any more, and everything arrives.
    fn becomes_quiet(&mut self) {
        for which in 0..2 {
            if self.computers[which].session.is_none() {
                self.connects(which);
            }
            let computer = self.computers[which].id;
            let answers = true;
            self.give(Event::Answers { computer, answers });
        }
        self.moved(Some(self.home));
        for _ in 0..90 {
            while self.arrives(0) || self.arrives(1) {}
            self.waits(SECOND);
        }
        let computer = &self.computers[self.home];
        let list = self.list.as_ref().expect("a list");
        assert_eq!(list.state, ListState::Current);
        let now = self.phone.now.real;
        let expected: BTreeMap<String, How> = (computer
            .listed(list.choice == Choice::WithWorkers)
            .into_iter())
        .map(|(task, shell)| (task.clone(), shell.how(now)))
        .collect();
        let shown = list.rows.iter().map(|row| (row.task.to_string(), row.how));
        assert_eq!(shown.collect::<BTreeMap<_, _>>(), expected);

        let Some(page) = self.phone.shell.clone() else {
            return;
        };
        let task = page.row.task.to_string();
        let is_here = task.starts_with(computer.letter) && computer.shells.contains_key(&task);
        let shell = self.ever(&task).clone();
        if is_here && expected.contains_key(&task) {
            assert_eq!(page.row.how, shell.how(now));
            if !page.has_no_output && page.output.is_some() {
                assert_eq!(self.phone.output(), shell.printed.trim_end());
            }
        } else if !page.row.how.is_over() {
            assert_eq!(
                (page.stop, page.said),
                (StopButton::Nothing, Some(StopSaid::NotListed))
            );
        }
        if page.stop == StopButton::Stopping {
            assert!(shell.is_being_stopped, "nobody is stopping it");
        }
    }
}

#[test]
fn whatever_happens_the_phone_says_only_what_the_computer_has_said() {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    let seeds = match std::env::var("SEEDS") {
        Ok(seeds) => {
            let (from, to) = seeds.split_once("..").expect("from..to");
            from.parse().expect("a number")..to.parse().expect("a number")
        }
        Err(_) => 0..600,
    };
    struct Name(u64);
    impl Drop for Name {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("this was world {}", self.0);
            }
        }
    }
    for seed in seeds {
        let _name = Name(seed);
        let mut world = World::new(seed);
        for _ in 0..250 {
            world.step();
        }
        world.becomes_quiet();
        for (what, times) in world.seen {
            *seen.entry(what).or_default() += times;
        }
    }
    println!("{seen:#?}");
    assert_eq!(seen.len(), 9, "the world is too tame: {seen:?}");
}
