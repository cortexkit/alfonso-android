//! Two computers with copies of one profile that hear of each other a little later, another device that changes the same lines, and
//! answers that get lost.
//!
//! After every step: the lines on the page are those of one answer of a computer, except the one that is being saved, which is marked.
//! When everything is quiet, the page says what the computers say.

use std::collections::{BTreeMap, BTreeSet};

use phone_profile::*;
use serde_json::{Map, Value as Json, json};

use crate::support::*;

/// The lines of a profile, by their names on the wire. For what somebody knows the name is that of the place.
type State = BTreeMap<String, Json>;

#[derive(Default)]
struct Studio {
    session: Option<Session>,
    state: State,
    /// When each line was changed there. The later change wins.
    at: BTreeMap<String, u64>,
    projects: BTreeSet<String>,
    /// The keys of the requests that were done.
    done: BTreeSet<String>,
}

impl Studio {
    fn set(&mut self, line: &str, value: Json, at: u64) {
        self.at.insert(line.into(), at);
        match value {
            Json::Null => self.state.remove(line),
            value => self.state.insert(line.into(), value),
        };
    }

    fn hears_of(&mut self, state: &State, at: &BTreeMap<String, u64>) {
        for (line, at) in at {
            if self.at.get(line) < Some(at) {
                self.set(line, state.get(line).cloned().unwrap_or_default(), *at);
            }
        }
    }
}

fn token(state: &State) -> String {
    format!("u1:{}", serde_json::to_string(state).unwrap())
}

fn answer(state: &State) -> Json {
    let (knows, user): (Vec<_>, Vec<_>) =
        state.iter().partition(|(line, _)| line.starts_with("pj-"));
    let user: Map<String, Json> = user
        .into_iter()
        .map(|(line, it)| (line.clone(), it.clone()))
        .collect();
    let knows = knows
        .into_iter()
        .map(|(id, it)| json!({"scope": {"kind": "project", "id": id}, "text": it}));
    let knows: Vec<Json> = knows.collect();
    json!({"token": token(state), "unchanged": false, "user": user, "expertise": knows})
}

const COMPUTERS: [&str; 2] = ["studio", "home"];

enum Flight {
    Ask(Asked),
    Answer(AskId, Option<String>),
    Call(Call),
    /// With the answer, or the code of a refusal.
    End(SaveId, Result<String, &'static str>),
    NotSent(SaveId),
}

struct World {
    random: Random,
    phone: Phone,
    computers: [Studio; 2],
    flights: Vec<Flight>,
    time: u64,
    sessions: u64,
    saves: u64,
    /// Every profile that has come to the phone in an answer.
    said: BTreeSet<String>,
    /// The save that is under way: its line, and what the person wants there.
    wish: Option<(SaveId, String, Json)>,
    reached: BTreeSet<String>,
}

impl World {
    fn new(seed: u64) -> Self {
        let mut world = Self {
            random: Random(seed),
            phone: Phone::with(&[]),
            computers: Default::default(),
            flights: Vec::new(),
            time: 0,
            sessions: 0,
            saves: 0,
            said: BTreeSet::new(),
            wish: None,
            reached: BTreeSet::new(),
        };
        for (at, projects) in [["pj-both", "pj-studio"], ["pj-both", "pj-home"]]
            .iter()
            .enumerate()
        {
            world.computers[at].projects = projects.iter().map(|id| (*id).into()).collect();
        }
        world.connects(0);
        world.phone.event(Event::Look);
        world.after();
        world
    }

    fn connects(&mut self, which: usize) {
        self.sessions += 1;
        self.computers[which].session = Some(Session {
            number: self.sessions,
            reads: !self.random.once_in(12),
            saves: !self.random.once_in(6),
            lists: true,
        });
        self.tells_computers();
    }

    fn tells_computers(&mut self) {
        let all = [0, 1].map(|at| (COMPUTERS[at], self.computers[at].session));
        self.phone.computers(&all);
    }

    /// Any line, and something that could stand there.
    fn any_change(&mut self) -> (String, Json, Change) {
        self.time += 1;
        let word = format!("words {}", self.random.below(4));
        let text = match self.random.once_in(5) {
            true => String::new(),
            false => word,
        };
        let value = match text.is_empty() {
            true => Json::Null,
            false => json!(text),
        };
        match self.random.below(6) {
            0 => ("name".into(), value, Change::Name(text)),
            1 => ("address_as".into(), value, Change::Called(text)),
            2 => {
                let level = self.random.below(3);
                let all = [
                    Technical::Everyday,
                    Technical::ComputerSavvy,
                    Technical::Hacker,
                ];
                (
                    "computer_savviness".into(),
                    json!(level + 1),
                    Change::Technical(all[level]),
                )
            }
            3 => {
                let zone = (!text.is_empty()).then_some(text);
                ("time_zone".into(), value, Change::TimeZone(zone))
            }
            _ => {
                let id = ["pj-both", "pj-studio", "pj-home"][self.random.below(3)];
                let scope = Scope {
                    kind: ScopeKind::Project,
                    id: id.into(),
                };
                (id.into(), value, Change::Knows(scope, text))
            }
        }
    }

    fn step(&mut self) {
        match self.random.below(14) {
            0 => {
                let which = self.random.below(2);
                match self.computers[which].session {
                    Some(_) => {
                        self.computers[which].session = None;
                        self.tells_computers();
                    }
                    None => self.connects(which),
                }
            }
            // Another device, at one of the computers.
            1 | 2 => {
                let (line, value, _) = self.any_change();
                let which = self.random.below(2);
                let computer = &mut self.computers[which];
                if !line.starts_with("pj-") || computer.projects.contains(&line) {
                    computer.set(&line, value, self.time);
                }
            }
            3 => self.computers_talk(),
            4 => self.phone.event(Event::Look),
            5 => {
                let is_shown = !self.random.once_in(3);
                self.phone.event(Event::ListShown(is_shown));
            }
            6 | 7 => {
                let (line, value, change) = self.any_change();
                self.saves += 1;
                let id = SaveId(self.saves);
                let was_free = self.phone.profile.page().saving.is_none();
                self.phone.event(Event::Save(id, change));
                if self.phone.profile.page().saving == Some(id) {
                    assert!(was_free, "one at a time");
                    self.wish = Some((id, line, value));
                } else {
                    assert!(self.phone.calls.is_empty());
                }
            }
            8 if self.random.once_in(6) => {
                // The app ends and starts again. Nobody waits for the old questions any more.
                let kept = self.phone.kept.clone();
                self.phone = Phone {
                    profile: Profile::new(kept.as_deref()),
                    kept,
                    ..Phone::with(&[])
                };
                self.flights
                    .retain(|flight| matches!(flight, Flight::Call(_)));
                self.wish = None;
                self.tells_computers();
                self.phone.event(Event::Look);
            }
            _ => self.something_arrives(false),
        }
        self.after();
    }

    fn computers_talk(&mut self) {
        let [one, other] = &mut self.computers;
        one.hears_of(&other.state, &other.at);
        other.hears_of(&one.state, &one.at);
    }

    /// Takes what the phone wants done, and looks whether the page is right.
    fn after(&mut self) {
        self.flights
            .extend(self.phone.asked.drain(..).map(Flight::Ask));
        let calls = std::mem::take(&mut self.phone.calls);
        for call in calls {
            assert_eq!(self.wish.as_ref().map(|wish| wish.0), Some(call.id));
            let which = COMPUTERS
                .iter()
                .position(|it| *it == call.computer.as_str())
                .unwrap();
            assert!(self.computers[which].session.is_some_and(|it| it.saves));
            self.flights.push(Flight::Call(call));
        }
        self.check();
    }

    fn check(&mut self) {
        let page = self.phone.profile.page();
        if page.saving.is_none()
            && let Some((id, ..)) = self.wish.take()
        {
            let saved = page.saved.as_ref().expect("its end is there");
            assert_eq!(saved.id, id);
            self.reached.insert(format!("{:?}", saved.end));
        }
        let Some(lines) = page.lines else {
            assert!(self.said.is_empty() || self.phone.kept.is_none());
            return;
        };
        let known = self.phone.profile.known().places;
        for place in &known {
            self.reached.insert(format!("place {:?}", place.locked));
        }
        let mut shown = State::new();
        let mut marked = Vec::new();
        let mut take = |line: &str, value: Option<Json>, is_saving| {
            if is_saving {
                marked.push((line.to_owned(), value.clone().unwrap_or_default()));
            }
            shown.extend(value.map(|value| (line.to_owned(), value)));
        };
        for (name, line) in [
            ("name", &lines.name),
            ("address_as", &lines.called),
            ("pronouns", &lines.pronouns),
            ("time_zone", &lines.time_zone),
        ] {
            take(name, text_of(line), line.is_saving);
        }
        let level = match lines.technical.value {
            Value::Is { value: level } => Some(json!(level as u64 + 1)),
            _ => None,
        };
        take("computer_savviness", level, lines.technical.is_saving);
        for place in &known {
            take(&place.scope.id, text_of(&place.text), place.text.is_saving);
        }
        let wished = self
            .wish
            .iter()
            .map(|(_, line, value)| (line.clone(), value.clone()));
        let wished: Vec<_> = wished.collect();
        // A place that no list and no answer has any more has no row that could be marked.
        let has_row =
            |line: &str| !line.starts_with("pj-") || known.iter().any(|it| *it.scope.id == *line);
        let wished: Vec<_> = wished
            .into_iter()
            .filter(|(line, _)| has_row(line))
            .collect();
        assert_eq!(
            marked, wished,
            "exactly the line that is being saved is marked"
        );
        let is_of = |said: &String| {
            let mut said: State = serde_json::from_str(said).unwrap();
            let mut shown = shown.clone();
            for (line, _) in &wished {
                said.remove(line);
                shown.remove(line);
            }
            said == shown
        };
        assert!(
            self.said.iter().any(is_of),
            "no computer has ever said {shown:?}"
        );
    }

    fn something_arrives(&mut self, is_quiet: bool) {
        if self.flights.is_empty() {
            return;
        }
        let at = match is_quiet {
            true => 0,
            false => self.random.below(self.flights.len()),
        };
        let is_lost = !is_quiet && self.random.once_in(6);
        match self.flights.swap_remove(at) {
            Flight::Ask(asked) => {
                let which = COMPUTERS
                    .iter()
                    .position(|it| *it == asked.computer)
                    .unwrap();
                let computer = &self.computers[which];
                let body = computer.session.map(|_| match asked.question {
                    Question::Places => {
                        let projects = (computer.projects.iter())
                            .map(|id| json!({"projectId": id, "name": id}));
                        json!({"workspaces": [], "projects": projects.collect::<Vec<_>>()})
                    }
                    Question::Profile
                        if asked.params["token"] == token(&computer.state).as_str() =>
                    {
                        json!({"token": token(&computer.state), "unchanged": true})
                    }
                    Question::Profile => answer(&computer.state),
                });
                let body = body.map(|body| body.to_string());
                self.flights.push(Flight::Answer(asked.id, body));
            }
            Flight::Answer(id, body) => match body.filter(|_| !is_lost) {
                Some(body) => {
                    self.is_said(&body);
                    self.phone
                        .event(Event::Heard(id, Came::Answer(body.as_bytes())));
                }
                None => self.phone.event(Event::Heard(id, Came::Nothing)),
            },
            Flight::Call(call) => {
                let which = COMPUTERS
                    .iter()
                    .position(|it| *it == call.computer.as_str())
                    .unwrap();
                let end = match self.computers[which].session {
                    None => Flight::NotSent(call.id),
                    Some(_) => Flight::End(call.id, self.serves(which, &call)),
                };
                self.flights.push(end);
            }
            Flight::NotSent(id) => self.phone.event(Event::Ended(id, End::NotSent)),
            Flight::End(id, _) if is_lost => self.phone.event(Event::Ended(id, End::NotKnown)),
            Flight::End(id, Err(code)) => self.phone.event(Event::Ended(id, End::Refused(code))),
            Flight::End(id, Ok(body)) => {
                self.is_said(&body);
                self.phone
                    .event(Event::Ended(id, End::Answer(body.as_bytes())));
            }
        }
    }

    fn is_said(&mut self, body: &str) {
        let body: Json = serde_json::from_str(body).unwrap();
        if body.get("user").is_some() {
            let token = body["token"].as_str().unwrap();
            self.said.insert(token["u1:".len()..].to_owned());
        }
    }

    /// What `user.set` does.
    fn serves(&mut self, which: usize, call: &Call) -> Result<String, &'static str> {
        self.time += 1;
        let params: Json = serde_json::from_str(&call.params).unwrap();
        let key = params["request_key"].as_str().unwrap().to_owned();
        let computer = &mut self.computers[which];
        assert!(computer.done.insert(key), "it came twice");
        if self.random.once_in(8) {
            return Err("operator_declined");
        }
        let line = match params["field"].as_str().unwrap() {
            "expertise" => params["scope"]["id"].as_str().unwrap(),
            field => field,
        };
        if line.starts_with("pj-") && !computer.projects.contains(line) {
            return Err("unknown_scope");
        }
        computer.set(line, params["value"].clone(), self.time);
        Ok(answer(&computer.state).to_string())
    }

    fn becomes_quiet(&mut self) {
        for which in [0, 1] {
            self.sessions += 1;
            self.computers[which].session = session(self.sessions);
        }
        self.tells_computers();
        self.after();
        while !self.flights.is_empty() {
            self.something_arrives(true);
            self.after();
        }
        self.computers_talk();
        self.phone.event(Event::Look);
        self.phone.event(Event::ListShown(true));
        self.after();
        while !self.flights.is_empty() {
            self.something_arrives(true);
            self.after();
        }
        let page = self.phone.profile.page();
        assert_eq!((page.locked, page.saving), (None, None));
        let truth = &self.computers[0].state;
        assert_eq!(*truth, self.computers[1].state);
        let lines = page.lines.expect("a computer has said them");
        assert_eq!(text_of(&lines.name).as_ref(), truth.get("name"));
        assert_eq!(text_of(&lines.called).as_ref(), truth.get("address_as"));
        assert_eq!(text_of(&lines.time_zone).as_ref(), truth.get("time_zone"));
        let level = self
            .phone
            .profile
            .technical()
            .map(|level| json!(level as u64 + 1));
        assert_eq!(level.as_ref(), truth.get("computer_savviness"));
        let known = self.phone.profile.known();
        assert!(!known.is_reading);
        let ids: Vec<&str> = known.places.iter().map(|it| &*it.scope.id).collect();
        assert_eq!(ids, ["pj-both", "pj-home", "pj-studio"]);
        for place in &known.places {
            assert_eq!(text_of(&place.text).as_ref(), truth.get(&*place.scope.id));
            assert_eq!(place.locked, None);
        }
    }
}

fn text_of(line: &Line<std::sync::Arc<str>>) -> Option<Json> {
    match &line.value {
        Value::Is { value: text } => Some(json!(&**text)),
        Value::NotSet => None,
        Value::NotKnown => panic!("every value here is known"),
    }
}

#[test]
fn whatever_happens_no_line_says_what_no_computer_has_said() {
    let mut reached = BTreeSet::new();
    for case in 0..2_000 {
        struct Name(u64);
        impl Drop for Name {
            fn drop(&mut self) {
                if std::thread::panicking() {
                    eprintln!("this was case {}", self.0);
                }
            }
        }
        let _name = Name(case);
        let mut world = World::new(case);
        for _ in 0..100 {
            world.step();
        }
        world.becomes_quiet();
        reached.append(&mut world.reached);
    }
    // A world in which something never happens proves nothing about it.
    for what in [
        "Done",
        "NotSaved",
        "NotConfirmed",
        "place None",
        "place Some(NoComputer)",
        "place Some(NoneOfItsComputers)",
        "place Some(Saving)",
    ] {
        assert!(reached.contains(what), "never seen: {what}");
    }
}
