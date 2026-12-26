//! One phone with a page, two paired computers, and small helpers.

use std::collections::BTreeMap;
use std::sync::Arc;

pub use phone_journey::*;
pub use phone_views::{ComputerKey, ComputerName, Millis, Now, OnTheWay, Reach, WhereNow};
pub use serde_json::{Value, json};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;

/// The time of day at the beginning of each test.
pub const REAL: Millis = 1_800_000_000_000;

/// The Fonso of the recordings, and what their computers call themselves. The third one is none that this phone is paired with.
pub const JUNIPER: &str = "agent_0000000000000042";
pub const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
pub const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
pub const C: &str = "cccccccccccccccccccccccccccccccc";
pub const CUT: &str = "00000000000000000000000000000001";

pub const AWAY: Reach = Reach::Silent {
    last_answer: Some(REAL - 180 * MINUTE),
};

pub fn name(name: &str) -> Arc<ComputerName> {
    let (name, mark) = (name.into(), None);
    Arc::new(ComputerName { name, mark })
}

/// One that answers and offers everything.
pub fn computer(its_name: &str, member: &str) -> Computer {
    Computer {
        key: its_name.into(),
        name: name(its_name),
        member: Some(member.into()),
        reach: Reach::Answering,
        session: Some(1),
        moves: Some(true),
        stops: true,
    }
}

pub fn silent(computer: Computer) -> Computer {
    Computer {
        reach: AWAY,
        session: None,
        moves: None,
        stops: false,
        ..computer
    }
}

/// A move of Juniper from studio to home-pc, as a list names it.
pub fn way(cut: &str) -> OnTheWay {
    OnTheWay {
        cut: cut.into(),
        from: Some(A.into()),
        to: Some(B.into()),
        to_name: Some(name("home-pc")),
    }
}

/// What studio has written down about a move.
pub fn record(cut: &str, step: &str, more: &Value) -> Value {
    let mut record = json!({
        "cut_id": cut, "agent_id": JUNIPER, "side": "source", "step": step, "peer": B, "peer_name": "Computer B",
        "request_key": "of another device", "abort_requested": null, "hold": null, "detail": null, "reason": null,
        "attempts": 0, "created_at_ms": 700, "updated_at_ms": 700, "record_version": 0, "seal_sent": false,
    });
    for (name, value) in more.as_object().expect("an object") {
        record[name] = value.clone();
    }
    record
}

pub fn moves(records: &[Value]) -> Value {
    json!({ "moves": records })
}

pub fn member(member: &str, name: &str, more: &Value) -> Value {
    let mut target = json!({"box": member, "name": name, "can_take": true, "reasons": []});
    for (name, value) in more.as_object().expect("an object") {
        target[name] = value.clone();
    }
    target
}

/// studio itself, and these.
pub fn targets(others: &[Value]) -> Value {
    let own = [member(A, "studio", &json!({}))];
    let all: Vec<&Value> = own.iter().chain(others).collect();
    json!({ "agent_id": JUNIPER, "targets": all })
}

pub fn both() -> Value {
    targets(&[member(B, "Computer B", &json!({}))])
}

pub fn refused(code: &str, detail: &Value) -> End {
    End::Refused {
        code: code.to_owned(),
        detail: (!detail.is_null()).then(|| detail.to_string().into()),
        message: Some("The computer says why.".to_owned()),
    }
}

pub fn done(body: &Value) -> End {
    End::Done(body.to_string().into())
}

pub fn begun(cut: &str) -> End {
    done(&json!({"cut_id": cut, "step": "preparing"}))
}

/// A question that nobody has answered yet.
#[derive(Clone, Debug)]
pub struct Asked {
    pub id: AskId,
    pub computer: ComputerKey,
    pub operation: &'static str,
    pub params: Value,
}

/// A change that has left.
#[derive(Clone, Debug)]
pub struct Left {
    pub id: TapId,
    pub operation: &'static str,
    pub params: Value,
}

impl Left {
    pub fn key(&self) -> &str {
        self.params["request_key"].as_str().expect("a key")
    }
}

pub struct Phone {
    pub journey: Journey,
    pub now: Now,
    pub computers: Vec<Computer>,
    pub fonso: Option<Fonso>,
    pub asked: Vec<Asked>,
    /// Everything that has left, the newest last.
    pub left: Vec<Left>,
    pub kept: BTreeMap<ComputerKey, Vec<u8>>,
    keys: usize,
}

impl Phone {
    /// Juniper lives on studio, and its page is in front of the person.
    pub fn new() -> Self {
        Self::with(vec![computer("studio", A), computer("home-pc", B)])
    }

    pub fn with(computers: Vec<Computer>) -> Self {
        let mut phone = Self {
            journey: Journey::new(),
            now: Now {
                steady: 1_000_000,
                real: REAL,
            },
            computers,
            fonso: Some(Fonso {
                on: Some("studio".into()),
                now: WhereNow {
                    on: Some(A.into()),
                    moves: None,
                },
                changes_harness: false,
            }),
            asked: Vec::new(),
            left: Vec::new(),
            kept: BTreeMap::new(),
            keys: 0,
        };
        phone.event(Event::Computers(phone.computers.clone()));
        phone.opens();
        phone
    }

    pub fn opens(&mut self) {
        self.event(Event::Open(JUNIPER.into()));
        self.event(Event::Fonso(self.fonso.clone()));
        self.event(Event::Shown(true));
    }

    /// The app ends and starts, and the screen opens the page again.
    pub fn starts_anew(&mut self) {
        self.journey = Journey::new();
        self.asked.clear();
        self.event(Event::Computers(self.computers.clone()));
        self.opens();
    }

    pub fn event(&mut self, event: Event) {
        for order in self.journey.handle(event, self.now) {
            match order {
                Order::Find(key) => {
                    let value = self.kept.get(&key).cloned();
                    self.event(Event::Kept(key, value));
                }
                Order::Keep(key, Some(value)) => {
                    self.kept.insert(key, value);
                }
                Order::Keep(key, None) => {
                    self.kept.remove(&key);
                }
                Order::Ask { id, computer, call } => self.asked.push(Asked {
                    id,
                    computer,
                    operation: call.operation,
                    params: serde_json::from_str(&call.params).expect("JSON"),
                }),
                Order::Forget(id) => {
                    let before = self.asked.len();
                    self.asked.retain(|asked| asked.id != id);
                    assert_eq!(before, self.asked.len() + 1, "it was asked");
                }
                Order::Tap { id, call, .. } => {
                    assert!(
                        self.kept.values().any(|line| {
                            let params: Value = serde_json::from_str(&call.params).expect("JSON");
                            let key = params["request_key"].as_str().expect("a key");
                            String::from_utf8_lossy(line).contains(key)
                        }),
                        "it's written down before it leaves"
                    );
                    self.left.push(Left {
                        id,
                        operation: call.operation,
                        params: serde_json::from_str(&call.params).expect("JSON"),
                    });
                }
                Order::Unreadable(operation) => panic!("{operation} can be read"),
            }
        }
    }

    /// Lets the time go on, with a tick whenever one was asked for.
    pub fn wait(&mut self, span: Millis) {
        let end = self.now.steady + span;
        while let Some(at) = self.journey.wake_at().filter(|at| *at <= end) {
            let at = at.max(self.now.steady);
            self.now.real += at - self.now.steady;
            self.now.steady = at;
            self.event(Event::Tick);
            let next = self.journey.wake_at();
            assert!(next.is_none_or(|next| next > at), "it wants a later moment");
        }
        self.now.real += end - self.now.steady;
        self.now.steady = end;
    }

    pub fn is_now(&mut self, change: impl FnOnce(&mut Fonso)) {
        change(self.fonso.as_mut().expect("it's known"));
        self.event(Event::Fonso(self.fonso.clone()));
    }

    /// The Fonso is there for sure, on its way or not.
    pub fn place(&mut self, on: Option<&str>, moves: Option<OnTheWay>) {
        let on = on.map(Into::into);
        self.is_now(|fonso| fonso.now = WhereNow { on, moves });
    }

    pub fn computer_is(&mut self, at: usize, computer: Computer) {
        self.computers[at] = computer;
        self.event(Event::Computers(self.computers.clone()));
    }

    pub fn wants(&self) -> Vec<&'static str> {
        self.asked.iter().map(|asked| asked.operation).collect()
    }

    #[track_caller]
    pub fn take(&mut self, operation: &str) -> Asked {
        let mut asked = self.asked.iter();
        let place = asked.position(|asked| asked.operation == operation);
        let place = place.unwrap_or_else(|| panic!("nobody asks for {operation}"));
        self.asked.remove(place)
    }

    #[track_caller]
    pub fn brings(&mut self, operation: &str, came: Came) {
        let asked = self.take(operation);
        self.event(Event::Read(asked.id, came));
    }

    #[track_caller]
    pub fn answers(&mut self, operation: &str, body: &Value) {
        self.brings(operation, Came::Answer(body.to_string().into()));
    }

    /// The next reading of its state brings this.
    #[track_caller]
    pub fn is_said(&mut self, record: &Value) {
        self.says_of_it("studio", record);
    }

    /// The same at one of the two computers.
    #[track_caller]
    pub fn says_of_it(&mut self, computer: &str, record: &Value) {
        let is_it = |its: &Asked| its.operation == STATUS && its.computer.as_str() == computer;
        if !self.asked.iter().any(is_it) {
            self.wait(2 * SECOND);
        }
        let place = self.asked.iter().position(is_it);
        let asked = self.asked.remove(place.expect("it's asked for the move"));
        let body = record.to_string().into();
        self.event(Event::Read(asked.id, Came::Answer(body)));
    }

    pub fn page(&self) -> Page {
        self.journey.page().expect("a page is open")
    }

    #[track_caller]
    pub fn sheet(&self) -> Sheet {
        self.page().sheet.expect("the sheet is open")
    }

    #[track_caller]
    pub fn picked(&self) -> Picked {
        self.sheet().picked.expect("one is chosen")
    }

    #[track_caller]
    pub fn card(&self) -> CardState {
        self.page().card.expect("there's a card").state
    }

    pub fn start(&self) -> Option<StartState> {
        self.page().start.map(|start| start.state)
    }

    #[track_caller]
    pub fn stop_row(&self) -> Stop {
        match self.card() {
            CardState::Moves { stop, .. } => stop,
            card => panic!("nothing moves: {card:?}"),
        }
    }

    /// The marks of the five lines: `x` is done, `>` runs, `~` waits, `!` has failed, and `.` says nothing.
    #[track_caller]
    pub fn marks(&self) -> String {
        let CardState::Moves { steps, .. } = self.card() else {
            panic!("nothing moves: {:?}", self.card());
        };
        let mark = |step: &Step| match step.mark {
            Mark::None => '.',
            Mark::Done => 'x',
            Mark::Runs => '>',
            Mark::Waits => '~',
            Mark::Failed => '!',
        };
        steps.iter().map(mark).collect()
    }

    /// The sheet opens, and this is on the list.
    pub fn at_the_sheet(&mut self, list: &Value) {
        self.event(Event::OpenSheet);
        self.answers(TARGETS, list);
    }

    fn new_key(&mut self) -> String {
        self.keys += 1;
        format!("key {}", self.keys)
    }

    /// The person taps the button that stands there.
    pub fn starts(&mut self) {
        let (stamp, key) = (self.picked().stamp, self.new_key());
        self.event(Event::Start { stamp, key });
    }

    pub fn stops(&mut self) {
        let cut = self.page().card.expect("there's a card").cut;
        let key = self.new_key();
        self.event(Event::Stop { cut, key });
    }

    #[track_caller]
    pub fn last(&self) -> Left {
        self.left.last().expect("something has left").clone()
    }

    pub fn ends(&mut self, end: End) {
        let id = self.last().id;
        self.event(Event::Ended(id, end));
    }

    /// The person has started a move to home-pc, and the computer hasn't answered yet.
    pub fn started() -> Self {
        let mut phone = Self::new();
        phone.at_the_sheet(&both());
        phone.starts();
        phone
    }

    /// A move of another device runs, and studio says this about it.
    pub fn following(step: &str, more: &Value) -> Self {
        let mut phone = Self::new();
        phone.follows(step, more);
        phone
    }

    pub fn follows(&mut self, step: &str, more: &Value) {
        self.place(Some(A), Some(way(CUT)));
        self.answers(MOVES, &moves(&[record(CUT, step, more)]));
    }
}
