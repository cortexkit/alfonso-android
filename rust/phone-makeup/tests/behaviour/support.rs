//! Small helpers for the tests: one page, one computer that answers at once, and rows by name.

use std::sync::Arc;

use std::collections::BTreeMap;

pub use phone_makeup::*;

use crate::computer;
pub use serde_json::{Value, json};

/// The time of day at the beginning of each test.
pub const NOW: Millis = 1_800_000_000_000;

/// The computer of the page and another one, by the ids of their machines.
pub const STUDIO: &str = "0000000000000000000000000000000a";
pub const LAPTOP: &str = "0000000000000000000000000000000b";

pub fn names() -> SheetNames {
    names_for(&fonso().id)
}

/// This phone knows only the Fonso with this id.
pub fn names_for(ada: &str) -> SheetNames {
    SheetNames {
        computer: Arc::new(ComputerName {
            key: "studio".into(),
            name: "studio".into(),
            mark: None,
        }),
        fonso: Some("Ada".into()),
        place: phone_signed::Place {
            this_computer: phone_signed::ThisComputer::Known(STUDIO.into()),
            this_vault: None,
            own_names: Vec::new(),
            own_fonsos: vec![phone_signed::OwnFonso {
                agent_id: ada.into(),
                name: "Ada".into(),
            }],
        },
    }
}

/// The key of this phone.
pub fn key() -> computer::Phone {
    computer::Phone::new(7)
}

pub fn public(key: &computer::Phone) -> phone_signed::PublicKey {
    phone_signed::PublicKey::new(&key.public()).expect("a key")
}

pub fn only_here() -> Value {
    json!({"records": [], "reason": "this_computer_only"})
}

/// What the computer prepares when the plugin can count on both computers. The label stands in the line.
pub fn on_both(id: &str, name: &str, label: &str, now: Millis) -> Value {
    let computers = [(STUDIO, "Studio"), (LAPTOP, "Laptop")];
    let computers = computers.map(|(id, name)| (id.to_owned(), name.to_owned()));
    let package = format!("@example/{name}");
    computer::prepare_plugin(
        id,
        ("agent_1", &package),
        label,
        &BTreeMap::from(computers),
        now,
    )
}

pub fn fonso() -> Fonso {
    Fonso {
        id: "agent_1".into(),
        computer: "studio".into(),
        project: InProject::One("project-1".into()),
        chat: Some(Chat {
            runner: "broca".into(),
            harness: "opencode2".into(),
            session: "ses_1".into(),
        }),
    }
}

/// What the computer answers to each question.
#[derive(Clone, Debug)]
pub struct Answers {
    pub configuration: Value,
    pub plugins: Value,
    pub abilities: Value,
    pub choices: Value,
    /// By the name of the plugin. Without one it only counts on this computer.
    pub prepared: BTreeMap<String, Value>,
}

pub fn tool(tag: &str, checked: bool) -> Value {
    json!({"tag": tag, "title": tag.to_uppercase(), "summary": "It works.", "checked": checked, "locked": false,
    "need": "optional", "state": "served", "delivery": "direct", "deliveries": ["direct", "pinned", "search"],
    "served_by": "one", "candidates": ["one", "two", "three"],
    "tools": [{"name": format!("{tag}_a"), "unticked": false}, {"name": format!("{tag}_b"), "unticked": false}],
    "candidate_tools": {
        "one": [{"name": format!("{tag}_a"), "unticked": false}, {"name": format!("{tag}_b"), "unticked": false}],
        "two": [{"name": "grep", "unticked": false}],
    }})
}

pub fn flow(package: &str, checked: bool) -> Value {
    json!({"package": package, "title": package.to_uppercase(), "checked": checked, "locked": false,
        "need": "optional", "state": "served", "runs": "automatic", "requires": {"modules": []},
        "can_turn_on": !checked, "can_turn_off": checked})
}

pub fn skill(id: &str, chosen: Option<&str>) -> Value {
    json!({"id": id, "title": id.to_uppercase(), "source": {"kind": "shared", "label": "Shared folder"},
        "personaNeed": null, "effective": chosen.unwrap_or("search"), "default": "search",
        "allowed": ["off", "search", "pinned"], "override": chosen, "reasonCode": null, "pinState": "absent"})
}

pub fn plugin(name: &str, permission: Option<&str>) -> Value {
    let state = if permission.is_some() {
        "granted"
    } else {
        "none"
    };
    let mut row = json!({"package": format!("@example/{name}"), "title": name, "state": state});
    if let Some(permission) = permission {
        row["permission_id"] = permission.into();
    }
    row
}

pub fn ability(id: &str, on: bool) -> Value {
    json!({"ability": id, "title": id.to_uppercase(), "version": "1.0.0", "acts": false,
        "state": if on { "granted" } else { "none" }})
}

/// The choices of a calendar: Work, Home and "All".
pub fn choices(picks: Option<&[&str]>) -> Value {
    let mut choices = json!({"reach_digest": "sha256:1", "sections": [{"key": "calendar", "label": "Calendars",
        "item_noun": "calendar", "min": 0, "max": 2, "exclusive": ["all"], "options": [{"id": "all", "label": "All"},
        {"id": "work", "label": "Work"}, {"id": "home", "label": "Home", "detail": "Zoë"}]}]});
    if let Some(picks) = picks {
        choices["picks"] = json!({ "calendar": picks });
    }
    choices
}

impl Default for Answers {
    fn default() -> Self {
        let mut mandatory = tool("board", true);
        mandatory["need"] = "mandatory".into();
        let mut extra = flow("extra", false);
        extra["template_id"] = "extra--1".into();
        let mut other = tool("web", false);
        other["served_by"] = "two".into();
        Self {
            configuration: json!({"revision": 1, "persona": {"id": "swe"}, "capabilities": [mandatory, tool("code", true)],
                "flows": [flow("tidy", true), flow("sort", false)], "other": {"capabilities": [other], "flows": [extra, flow("more", false)]},
                "skillInventory": {"revision": "s1", "unavailableSources": [], "items": [skill("notes", None), skill("review", Some("pinned"))]}}),
            plugins: json!({"plugins": [plugin("drive", None), plugin("notion", Some("plx_1"))]}),
            abilities: json!({"abilities": [ability("calendar", false), ability("mail", true), ability("contacts", false)],
                "grant_items": {"max": 2}}),
            choices: choices(Some(&["work"])),
            prepared: BTreeMap::new(),
        }
    }
}

/// One page, and everything that it has said.
pub struct Phone {
    pub makeup: Makeup,
    pub answers: Answers,
    pub now: Millis,
    /// The readings that nobody has answered.
    pub reads: Vec<Read>,
    /// The steps of the save, as they went.
    pub steps: Vec<(StepId, Do)>,
    pub updates: Vec<Update>,
    pub watches: Vec<bool>,
    pub flows_asked: usize,
    saves: u128,
    pub bar: Bar,
    pub frame: Option<Frame>,
    pub sheet: Option<SignSheet>,
    /// What Android asks the person to sign, as it came.
    pub signs: Vec<(SigningId, Vec<u8>)>,
    pub ended_signs: Vec<SigningId>,
    pub pauses: Vec<Millis>,
}

impl Phone {
    pub fn closed(answers: Answers) -> Self {
        Self::with(answers, None)
    }

    pub fn with(answers: Answers, kept: Option<&[u8]>) -> Self {
        let mut makeup = Makeup::new(fonso(), kept);
        assert_eq!(makeup.handle(Event::Names(names()), NOW), []);
        Self {
            makeup,
            answers,
            now: NOW,
            reads: Vec::new(),
            steps: Vec::new(),
            updates: Vec::new(),
            watches: Vec::new(),
            flows_asked: 0,
            saves: 0,
            bar: Bar::default(),
            frame: None,
            sheet: None,
            signs: Vec::new(),
            ended_signs: Vec::new(),
            pauses: Vec::new(),
        }
    }

    /// A page with this tab in front that has read everything.
    pub fn open(tab: Tab) -> Self {
        Self::opens(Answers::default(), tab)
    }

    pub fn opens(answers: Answers, tab: Tab) -> Self {
        let mut phone = Self::closed(answers);
        phone.event(Event::Opens(tab));
        phone.answer_all();
        phone
    }

    /// Hands on an event. What comes out is sorted into the lists.
    pub fn event(&mut self, event: Event<'_>) -> &[Update] {
        for order in self.makeup.handle(event, self.now) {
            match order {
                Order::Read(read) => self.reads.push(read),
                Order::Watch(on) => self.watches.push(on),
                Order::ReadFlows => self.flows_asked += 1,
                Order::Do(id, what) => self.steps.push((id, what)),
                Order::Sign(id, bytes) => self.signs.push((id, bytes.0)),
                Order::EndSign(id) => self.ended_signs.push(id),
                Order::Wait(pause) => self.pauses.push(pause),
            }
        }
        self.updates = self.makeup.updates();
        for update in &self.updates {
            match update {
                Update::Bar(bar) => self.bar = bar.clone(),
                Update::Frame(frame) => self.frame = Some(frame.clone()),
                Update::Sheet(sheet) => self.sheet = sheet.clone(),
                _ => {}
            }
        }
        &self.updates
    }

    pub fn tap(&mut self, tap: Tap) -> &[Update] {
        self.event(Event::Tap(tap))
    }

    fn body(&self, read: &Read) -> Value {
        match read.operation {
            "agent.configuration" => self.answers.configuration.clone(),
            "plugin_access.list" => self.answers.plugins.clone(),
            "ability_access.list" => self.answers.abilities.clone(),
            "ability_access.choices" => self.answers.choices.clone(),
            "worker.roles" => json!({"contracts": []}),
            "project.get_pack" => json!({"state": "unset"}),
            "session_data.read" => json!({"state": "ready", "row": {"memory_packs": {"project":
                {"state": "chosen", "name": "@cortexkit/memory-swe"}}}}),
            "plugin_access.prepare" => {
                let params: Value = serde_json::from_str(&read.params).expect("it's JSON");
                let package = params["package"].as_str().expect("a package");
                let name = package.trim_start_matches("@example/");
                let prepared = self.answers.prepared.get(name);
                prepared.cloned().unwrap_or_else(only_here)
            }
            other => panic!("nobody answers {other}"),
        }
    }

    pub fn answer(&mut self, read: &Read, body: &Value) {
        let body = json!({ "result": body }).to_string();
        self.event(Event::Heard(read.id, Came::Answer(body.as_bytes())));
    }

    /// Answers every question, also those that an answer leads to.
    pub fn answer_all(&mut self) {
        while !self.reads.is_empty() {
            let read = self.reads.remove(0);
            let body = self.body(&read);
            self.answer(&read, &body);
        }
    }

    /// The only reading of this operation that nobody has answered.
    #[track_caller]
    pub fn takes_read(&mut self, operation: &str) -> Read {
        let place = (self.reads.iter()).position(|read| read.operation == operation);
        let place = place.unwrap_or_else(|| panic!("no {operation} in {:?}", self.reads));
        self.reads.remove(place)
    }

    pub fn fails(&mut self, operation: &str, came: Came<'_>) {
        let read = self.takes_read(operation);
        self.event(Event::Heard(read.id, came));
    }

    /// "Save", and the computer says at once what it would be to turn on the plugins.
    pub fn save(&mut self) {
        self.presses_save();
        self.is_prepared();
    }

    pub fn presses_save(&mut self) {
        self.saves += 1;
        let key = self.saves;
        self.event(Event::Save { key });
    }

    pub fn is_prepared(&mut self) {
        let is_it = |read: &Read| read.operation == "plugin_access.prepare";
        while self.reads.iter().any(is_it) {
            let read = self.takes_read("plugin_access.prepare");
            let body = self.body(&read);
            self.answer(&read, &body);
        }
    }

    /// "Allow" on the sheet that is open. Gives what Android has to have signed.
    #[track_caller]
    pub fn allows(&mut self) -> (SigningId, Vec<u8>) {
        let sheet = self.sheet.as_ref().expect("a sheet").sheet.id;
        let now = phone_signed::Now {
            ms: self.now,
            by: phone_signed::Clock::Computer,
        };
        let key = public(&key());
        self.event(Event::Signs { sheet, key, now });
        self.signs.pop().expect("something to sign")
    }

    /// The person allows it, and it's really them.
    #[track_caller]
    pub fn signs(&mut self) {
        let (id, bytes) = self.allows();
        let signature = key().sign(&bytes);
        self.event(Event::Signed(id, SignEnd::Signature(&signature)));
    }

    #[track_caller]
    pub fn closes_the_sheet(&mut self) {
        let sheet = self.sheet.as_ref().expect("a sheet").sheet.id;
        self.event(Event::ClosesSheet(sheet));
    }

    /// The only step that is out.
    #[track_caller]
    pub fn step(&mut self) -> (StepId, Do) {
        assert_eq!(self.steps.len(), 1, "{:?}", self.steps);
        self.steps.remove(0)
    }

    pub fn ends(&mut self, end: End<'_>) {
        let (id, _) = self.step();
        self.event(Event::Ended(id, end));
    }

    /// The step that is out ends, and its service says that it's done.
    pub fn is_done(&mut self, revision: i64) {
        let (id, what) = self.step();
        self.event(Event::Ended(id, End::Answered(&yes(&what, revision))));
    }

    // What stands there

    pub fn rows(&self, tab: Tab) -> Vec<Line> {
        self.makeup.peek(tab).lines
    }

    #[track_caller]
    pub fn row(&self, tab: Tab, key: &Key) -> Row {
        let line = self.rows(tab).into_iter().find(|line| line.key == *key);
        line.unwrap_or_else(|| panic!("no {key:?}")).row
    }

    #[track_caller]
    pub fn tool(&self, tag: &str) -> ToolRow {
        match self.row(Tab::Tools, &Key::Tool(tag.into())) {
            Row::Tool(row) => row,
            other => panic!("{other:?}"),
        }
    }

    #[track_caller]
    pub fn flow(&self, package: &str) -> FlowRow {
        match self.row(Tab::Flows, &Key::Flow(package.into())) {
            Row::Flow(row) => row,
            other => panic!("{other:?}"),
        }
    }

    #[track_caller]
    pub fn skill(&self, id: &str) -> SkillRow {
        match self.row(Tab::Skills, &Key::Skill(id.into())) {
            Row::Skill(row) => row,
            other => panic!("{other:?}"),
        }
    }

    #[track_caller]
    pub fn plugin(&self, name: &str) -> PluginRow {
        match self.row(
            Tab::Plugins,
            &Key::Plugin(format!("@example/{name}").into()),
        ) {
            Row::Plugin(row) => row,
            other => panic!("{other:?}"),
        }
    }

    #[track_caller]
    pub fn ability(&self, id: &str) -> AbilityRow {
        match self.row(Tab::Abilities, &Key::Ability(id.into())) {
            Row::Ability(row) => row,
            other => panic!("{other:?}"),
        }
    }

    /// The names of what is chosen in the open choice of an ability.
    pub fn picked(&self, id: &str) -> Vec<Arc<str>> {
        let rows = self.rows(Tab::Abilities).into_iter();
        let picked = rows.filter_map(|line| match (line.key, line.row) {
            (Key::Choice(ability, ..), Row::Choice(row)) if *ability == *id && row.is_picked => {
                Some(row.label)
            }
            _ => None,
        });
        picked.collect()
    }

    pub fn remarks(&self, tab: Tab) -> Vec<Remark> {
        let rows = self.rows(tab).into_iter();
        let remarks = rows.filter_map(|line| match line.row {
            Row::Remark(remark) => Some(remark),
            _ => None,
        });
        remarks.collect()
    }
}

pub fn check(tag: &str, on: bool) -> Tap {
    let tag = tag.into();
    Tap::Tool { tag, on }
}

pub fn turn(package: &str, on: bool) -> Tap {
    let package = package.into();
    Tap::Flow { package, on }
}

pub fn switch(name: &str, on: bool) -> Tap {
    let package = format!("@example/{name}").into();
    Tap::Plugin { package, on }
}

pub fn enable(id: &str, on: bool) -> Tap {
    let id = id.into();
    Tap::Ability { id, on }
}

pub fn choose(id: &str, wish: SkillWish, list: &str) -> Tap {
    let (id, list) = (id.into(), list.into());
    Tap::Skill { id, wish, list }
}

pub fn pick(ability: &str, id: &str) -> Tap {
    let (ability, section, id) = (ability.into(), "calendar".into(), id.into());
    Tap::Pick {
        ability,
        section,
        id,
    }
}

/// What a service says when it has done this. `revision` is the new one of the configuration.
pub fn yes(what: &Do, revision: i64) -> Vec<u8> {
    let sent = params(what);
    let body = match (what.operation, sent["items"].as_array()) {
        ("agent.configure", _) => json!({ "revision": revision }),
        ("fleet.record_publish", _) => {
            let containers = sent["containers_b64url"].as_array().expect("containers");
            let one = |its: &Value| {
                let payload = computer::payload_of(its.as_str().expect("a text"));
                json!({"id": payload["grant_id"], "record_digest": "d", "state": "queued"})
            };
            json!({"records": containers.iter().map(one).collect::<Vec<_>>()})
        }
        ("permissions.revoke", _) => json!({"outcome": "revoked"}),
        ("ability_access.revoke", _) => json!({"state": "none"}),
        (_, None) => json!({"state": "granted"}),
        (_, Some(items)) => {
            let one = |item: &Value| json!({"ability": item["ability"], "state": "granted"});
            json!({"items": items.iter().map(one).collect::<Vec<_>>()})
        }
    };
    json!({ "result": body }).to_string().into_bytes()
}

pub fn refused(code: &str) -> End<'_> {
    End::Refused { code, detail: None }
}

/// The parameters of a step.
pub fn params(what: &Do) -> Value {
    serde_json::from_str(&what.params).expect("it's JSON")
}
