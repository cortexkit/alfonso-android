//! The commands of the Fonsos in the toy world.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use phone_all::shells::{OnShells, OpenShells, Part, Shells, ShellsPage};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, Computer, ComputerId, ComputerKey, Event, Facts, Feature, Millis, Now, Number, Order,
    Random, Session,
};
use phone_shells::{Choice, ListState, StopButton};
use serde_json::{Value, json};

use crate::by_hand::{PAGE, Phone, computer, facts, fonso};

struct Command {
    fonso: String,
    is_worker: bool,
    began: Millis,
    lines: usize,
    ended: Option<Millis>,
    was_stopped: bool,
}

impl Command {
    fn row(&self, task: &str) -> Value {
        let holder = match self.is_worker {
            true => json!({"kind": "worker", "agent_id": self.fonso, "execution_id": "w1"}),
            false => json!({"kind": "agent", "agent_id": self.fonso}),
        };
        let mut row = json!({"task_id": task, "revision": self.lines, "holder": holder, "session": "s", "command": task,
            "kind": "background", "state": "running", "started_at_ms": self.began,
            "output_bytes": {"stdout": self.lines, "stderr": 0}});
        if let Some(at) = self.ended {
            row["state"] = "ended".into();
            row["ended_at_ms"] = at.into();
            row["end_reason"] = if self.was_stopped { "killed" } else { "exited" }.into();
            if self.was_stopped {
                row["stopped_by"] = "person".into();
            }
            row["exit"] = json!({"code": 0});
        }
        row
    }
}

/// How often the lives of this test have got to what matters. A page that shows nothing would keep every promise, too.
#[derive(Default)]
struct Reached {
    right_lists: AtomicUsize,
    right_shells: AtomicUsize,
    stopped: AtomicUsize,
}

/// What the computers have. One tells a watch what it runs, and another one has only the older list.
#[derive(Default)]
struct Computers {
    now: Millis,
    last: usize,
    commands: BTreeMap<ComputerKey, BTreeMap<String, Command>>,
    /// What the person has held "Stop" on.
    held: Vec<String>,
    with_workers: bool,
    is_hidden: bool,
    was_wrong: bool,
    reached: Arc<Reached>,
}

fn has_no_watch(computer: &ComputerKey) -> bool {
    computer.as_str().ends_with('2')
}

impl Computers {
    fn listed(&self, computer: &ComputerKey, fonso: &str, with_workers: bool) -> Vec<Value> {
        let all = self.commands.get(computer).into_iter().flatten();
        let its = all.filter(|(_, its)| its.fonso == fonso && (with_workers || !its.is_worker));
        its.map(|(task, its)| its.row(task)).collect()
    }

    /// A command begins, prints something or ends.
    fn goes_on(&mut self, dice: &mut Dice) {
        let computer = format!("{:064x}", dice.below(3) + 1).into();
        let now = self.now;
        let commands = self.commands.entry(computer).or_default();
        let nth = dice.below(commands.len() + 2);
        if let Some(its) = commands.values_mut().nth(nth) {
            match dice.below(6) {
                0 if its.ended.is_none() => its.ended = Some(now),
                _ if its.ended.is_none() => its.lines += 1,
                _ => {}
            }
            return;
        }
        self.last += 1;
        let command = Command {
            fonso: format!("fonso-{}", dice.below(4)),
            is_worker: dice.once_in(3),
            began: now,
            lines: 0,
            ended: None,
            was_stopped: false,
        };
        commands.insert(format!("task-{}", self.last), command);
    }

    fn asked_for(&self, computer: &ComputerKey, call: &Call) -> Vec<Value> {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        let fonso = params["agent_ids"][0].as_str().expect("a Fonso");
        self.listed(computer, fonso, params["include_workers"] == true)
    }
}

impl Toy for Computers {
    type Feature = Shells;

    fn is_now(&mut self, now: Now) {
        self.now = now.real;
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenShells> {
        self.is_hidden = false;
        let fonso = dice.one_of(&facts.fonsos)?.id.clone();
        Some(OpenShells { fonso })
    }

    fn does(&mut self, page: &ShellsPage, dice: &mut Dice) -> Option<OnShells> {
        if self.is_hidden || dice.once_in(12) {
            self.is_hidden = !self.is_hidden;
            return Some(OnShells::InFront(!self.is_hidden));
        }
        if dice.once_in(6) {
            self.with_workers = dice.once_in(2);
            let choices = [Choice::Own, Choice::WithWorkers];
            return Some(OnShells::Choose(choices[usize::from(self.with_workers)]));
        }
        let Some(shell) = &page.shell else {
            let rows = &page.list.as_ref()?.rows;
            return Some(OnShells::Open(dice.one_of(rows)?.task.clone()));
        };
        let parts = [Part::End, Part::From(1), Part::Before(2)];
        Some(match dice.below(6) {
            0 => OnShells::Close,
            1 => OnShells::LookAt(*dice.one_of(&parts)?),
            2 => OnShells::Copy,
            3 => OnShells::Share,
            _ => {
                if shell.stop != StopButton::Offered {
                    return None;
                }
                self.held.push(shell.row.task.to_string());
                OnShells::Stop
            }
        })
    }

    fn refuses(&self, computer: &ComputerKey, call: &Call) -> Option<&'static str> {
        let is_list = call.operation == "shells.watch";
        (is_list && has_no_watch(computer)).then_some("unknown_method")
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let rows = self.asked_for(computer, call);
        Said::Body(
            json!({"rows": rows, "total": rows.len()})
                .to_string()
                .into(),
        )
    }

    fn frame(&mut self, computer: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        let said = if call.operation == "shells.watch" {
            let rows = self.asked_for(computer, call);
            json!({"type": "resync", "reason": "initial", "part": 0, "final": true, "rows": rows})
        } else {
            let params: Value = serde_json::from_str(&call.params).expect("JSON");
            let task = params["task_id"].as_str().expect("a command");
            let its = self.commands.get(computer)?.get(task)?;
            match its.ended {
                Some(_) => json!({"type": "end", "row": its.row(task)}),
                None => json!({"type": "screen", "lines": vec!["a line"; its.lines]}),
            }
        };
        Some(said.to_string().into())
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        let task = params["task_id"].as_str().expect("a command");
        match self.held.iter().position(|held| held == task) {
            Some(at) => drop(self.held.remove(at)),
            None => self.was_wrong = true,
        }
        let commands = self.commands.get_mut(computer);
        let Some(its) = commands.and_then(|its| its.get_mut(task)) else {
            return Said::Body(
                json!({"result": "not_found", "task_id": task})
                    .to_string()
                    .into(),
            );
        };
        let result = match its.ended {
            Some(_) => "already_finished",
            None => {
                (its.ended, its.was_stopped) = (Some(self.now), true);
                self.reached.stopped.fetch_add(1, Ordering::Relaxed);
                "stopped"
            }
        };
        let answer = json!({"result": result, "row": its.row(task)});
        Said::Body(answer.to_string().into())
    }

    fn moves(&mut self, dice: &mut Dice) {
        for _ in 0..8 {
            self.goes_on(dice);
        }
    }

    fn holds(&self, page: Option<&ShellsPage>, _: &Facts) -> Result<(), String> {
        if self.was_wrong {
            return Err("something was stopped that nobody has held".to_owned());
        }
        let shell = page.and_then(|page| page.shell.as_ref());
        let has_text = shell.is_some_and(|shell| shell.output.is_some());
        match page.is_none_or(|page| page.lines.is_some() == has_text) {
            true => Ok(()),
            false => Err("the lines don't belong to the open command".to_owned()),
        }
    }

    fn is_right(&self, what: &OpenShells, page: &ShellsPage, facts: &Facts) -> Result<(), String> {
        let at = facts.fonso(&what.fonso).and_then(|fonso| fonso.on);
        let Some(at) = at.and_then(|at| facts.computer(at)) else {
            return Ok(());
        };
        if self.is_hidden {
            return Ok(());
        }
        let list = page.list.as_ref().ok_or("there's no list")?;
        if list.state != ListState::Current || list.computer != Some(at.id) {
            return Err(format!("the list is {:?}", list.state));
        }
        let with_workers = list.choice == Choice::WithWorkers;
        let there = self.listed(&at.key, what.fonso.as_str(), with_workers);
        let its = |row: &Value| {
            (
                row["task_id"].as_str().map(str::to_owned),
                row["state"] == "ended",
            )
        };
        let mut there: Vec<_> = there.iter().map(its).collect();
        let shown = list.rows.iter();
        let mut shown: Vec<_> = (shown)
            .map(|row| (Some(row.task.to_string()), row.how.is_over()))
            .collect();
        there.sort();
        shown.sort();
        if there != shown {
            return Err(format!("{there:?} are there, and the page has {shown:?}"));
        }
        self.reached.right_lists.fetch_add(1, Ordering::Relaxed);
        let Some(shell) = &page.shell else {
            return Ok(());
        };
        let its = self
            .commands
            .get(&at.key)
            .and_then(|its| its.get(&*shell.row.task));
        // One of its old computer stays open, and says that it isn't listed any more.
        let Some(its) = its else { return Ok(()) };
        let lines = shell.output.as_ref().map(|its| its.text.lines);
        let has_all = its.ended.is_some() || lines == Some(its.lines as u64) || its.lines == 0;
        match shell.row.how.is_over() == its.ended.is_some() && has_all {
            true => {
                self.reached.right_shells.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
            false => Err(format!(
                "the open command has {lines:?} lines, and not {}",
                its.lines
            )),
        }
    }
}

#[test]
fn the_shells_keep_every_promise() {
    let reached = Arc::new(Reached::default());
    let computers = |dice: &mut Dice| {
        let mut computers = Computers {
            now: 1_800_000_000_000,
            reached: reached.clone(),
            ..Computers::default()
        };
        (0..30).for_each(|_| computers.goes_on(dice));
        computers
    };
    run(computers, 0..1_000);
    let counts = [
        &reached.right_lists,
        &reached.right_shells,
        &reached.stopped,
    ];
    let counts = counts.map(|count| count.load(Ordering::Relaxed));
    assert!(counts.iter().all(|count| *count > 50), "{counts:?}");
}

/// Its computer is paired anew, and so it has another number. The person sees the same computer and the same command, and must see what it
/// prints from then on, too.
#[test]
fn an_open_command_opens_again_when_its_computer_is_paired_anew() {
    type Orders = Vec<Order<OpenShells, ShellsPage>>;
    let paired = |id: u32, session: Session| {
        let studio = Computer {
            id: ComputerId(id),
            ..computer(1, "studio", Some(session))
        };
        Facts {
            fonsos: Arc::new([fonso("ada", "Ada", Some(studio.id))]),
            ..facts(&[studio])
        }
    };
    let watch = |orders: &Orders, name: &str, its: Session| -> Number {
        let is_it = |order: &Order<_, _>| match order {
            Order::Watch {
                number,
                session,
                call,
            } if call.operation == name && *session == its => Some(*number),
            _ => None,
        };
        let number = orders.iter().find_map(is_it);
        number.unwrap_or_else(|| panic!("{name} in {its}, and not {orders:?}"))
    };
    let command = Command {
        fonso: "ada".into(),
        is_worker: false,
        began: 1,
        lines: 1,
        ended: None,
        was_stopped: false,
    };
    let rows = [command.row("task-1")];
    let list =
        json!({"type": "resync", "reason": "initial", "part": 0, "final": true, "rows": rows});
    let list = || list.to_string().into_bytes();
    let printed = json!({"type": "screen", "lines": ["a line"]}).to_string();

    let mut phone = Phone::new(Shells::new(Random::system()), paired(1, 5));
    let open = OpenShells {
        fonso: "ada".into(),
    };
    let orders = phone.hears(Event::Opened(PAGE, open));
    phone.hears(Event::Frame(watch(&orders, "shells.watch", 5), list()));
    let orders = phone.hears(Event::Input(PAGE, OnShells::Open("task-1".into())));
    watch(&orders, "shells.output", 5);

    phone.learns(facts(&[]));
    assert!(
        phone.page().shell.is_some(),
        "it stays while nobody can ask"
    );
    let orders = phone.learns(paired(7, 9));
    let orders = phone.hears(Event::Frame(watch(&orders, "shells.watch", 9), list()));
    let output = watch(&orders, "shells.output", 9);
    phone.hears(Event::Frame(output, printed.into()));
    let shell = phone.page().shell.as_ref().expect("the command is open");
    assert_eq!(&*shell.row.task, "task-1");
    assert_eq!(shell.output.as_ref().expect("it prints").text.lines, 1);
}
