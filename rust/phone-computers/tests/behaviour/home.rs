//! Computers that can be updated from a phone: the same rules as in the service, without its programs.

use std::collections::BTreeSet;

use phone_computers::{
    At, Became, Came, ChangeId, Computer, Event, Link, Offered, OnUpdate, QuestionId, SignId,
    Signed, Signs, SignsAs, UpdatesAll, UpdatesPage, What,
};
use phone_views::{Millis, Reach};
use sentences::text;
use serde_json::{Value, json};

use crate::phone::{MINUTE, Phone, REAL, SECOND, Sent, key, off, on_with, part, row};

pub const ME: &str = "75877bb41d393b5fb8455ce60ecd8dda";
pub const MY_KEY: &str = "256b1be32745d1d1c9d49121cc87bc451c4f2dfa756d89b4c910afaeb6258ae0";
const HOUR: Millis = 60 * MINUTE;

/// How an update ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    Well,
    /// This part ran before and doesn't now.
    Worse,
    Failed,
    NothingChanged,
    /// Before it has changed anything, because the computer has found a newer release.
    FoundAnotherList,
}

#[derive(Clone, Debug)]
pub struct Update {
    pub plan: String,
    by: &'static str,
    issued_at_ms: Millis,
    /// The start has arrived, and from then on the computer shows that it's at work.
    pub shows_at: Millis,
    pub ended: Option<Ends>,
}

/// What is true of a computer.
#[derive(Clone, Debug)]
pub struct Service {
    pub name: &'static str,
    pub pairing: u32,
    pub is_paired: bool,
    /// Without a session: the phone is still looking for it.
    pub is_looked_for: bool,
    pub session: Option<u64>,
    pub offered: Offered,
    /// What the person confirms on the phone counts here.
    pub standing: &'static str,
    can_ask_to_allow: bool,
    /// Which updates it has, as a number. 0 for none.
    pub updates: u32,
    /// The yes that it keeps: its plan, when it was signed and when it was taken.
    pub kept: Option<(String, Millis, Millis)>,
    /// Each delivery, including a retry of the same signature.
    pub accepts_at: Vec<(Millis, SignId)>,
    /// The question stays open on the computer even when the phone tries again.
    pub allowance_questions: u32,
    taken: BTreeSet<SignId>,
    pub update: Option<Update>,
    pub clock: Millis,
    /// When the phone has lost it last, by the time of day.
    pub gone_at: Millis,
    /// How often an update has begun.
    pub begun: u32,
    /// How many updates the newest release has, if the computer doesn't know that one yet. It finds it when its update begins.
    pub newer: Option<u32>,
}

impl Service {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            pairing: 1,
            is_paired: true,
            is_looked_for: false,
            session: None,
            offered: Offered::Yes,
            standing: "counts",
            can_ask_to_allow: false,
            updates: 1,
            kept: None,
            accepts_at: Vec::new(),
            allowance_questions: 0,
            taken: BTreeSet::new(),
            update: None,
            clock: 0,
            gone_at: 1,
            begun: 0,
            newer: None,
        }
    }

    pub fn pairing_id(&self) -> String {
        format!("pairing-{}-{}", self.name, self.pairing)
    }

    pub fn requires_permission(&mut self) {
        self.can_ask_to_allow = true;
        self.standing = "waits";
    }

    pub fn plan(&self) -> String {
        let first = self.name.bytes().next().unwrap_or_default();
        format!("{first:02x}{:062x}", self.updates)
    }

    pub fn told(&self) -> Computer {
        let Some(session) = self.session else {
            return Computer {
                pairing: self.pairing,
                reach: match self.is_looked_for {
                    true => Reach::Connecting {
                        last_answer: Some(self.gone_at),
                    },
                    false => Reach::silent(Some(self.gone_at)),
                },
                ..off(self.name)
            };
        };
        let mut its = on_with(self.name, session, Offered::Yes);
        its.pairing = self.pairing;
        its.link = its.link.map(|link| Link {
            update: self.offered,
            standing: Offered::Yes,
            names_main: true,
            signs: Some(SignsAs {
                key: MY_KEY.into(),
                pairing_id: self.pairing_id().into(),
            }),
            ..link
        });
        its
    }

    /// It's at work, or it will be in a moment because of a start that has arrived.
    pub fn is_at_work(&self) -> bool {
        self.update.as_ref().is_some_and(|one| one.ended.is_none())
    }

    /// Whoever reads it now can see that it's at work.
    pub fn shows_work(&self, now: Millis) -> bool {
        let shown = self.update.as_ref().filter(|one| one.shows_at <= now);
        shown.is_some_and(|one| one.ended.is_none())
    }

    /// At work because of what was confirmed on this phone.
    pub fn is_at_work_for_me(&self) -> bool {
        self.is_at_work() && self.update.as_ref().is_some_and(|one| one.by == ME)
    }

    pub fn says(&self, now: Millis) -> Vec<u8> {
        let real = REAL + now + self.clock;
        let shown = self.update.as_ref().filter(|one| one.shows_at <= now);
        let is_broken = shown.is_some_and(|one| one.ended == Some(Ends::Worse));
        let mut aft = part("aft", "1.0.0");
        if is_broken {
            aft["state"] = "failed".into();
        }
        let updates = match self.updates {
            0 => json!([]),
            _ => json!([row("aft", "1.0.0", "2.0.0")]),
        };
        let mut from_here = match (self.updates, shown.filter(|one| one.ended.is_none())) {
            (_, Some(_)) => json!({"possible": false, "code": "update_running"}),
            (0, None) => json!({"possible": false, "code": "nothing_to_update"}),
            (_, None) => json!({"possible": true}),
        };
        if let Some((plan, issued, taken)) = &self.kept
            && (shown.is_none_or(|one| one.ended.is_some()))
        {
            from_here["approvals"] = json!([{
                "plan_digest": plan, "issued_at_ms": issued.to_string(), "by": ME,
                "good_until_ms": REAL + taken + 2 * HOUR + self.clock,
            }]);
        }
        let apply = shown.map(|one| {
            let (state, result) = match one.ended {
                None => ("running", Value::Null),
                Some(Ends::Well | Ends::Worse) => ("succeeded", Value::Null),
                Some(Ends::Failed) => ("failed", json!("error")),
                Some(Ends::NothingChanged) => ("failed", json!("nothing_changed")),
                Some(Ends::FoundAnotherList) => ("failed", json!("failed")),
            };
            let error = (one.ended == Some(Ends::FoundAnotherList))
                .then(|| json!({"code": "plan_stale", "sentence": "The list has changed."}));
            let worse = if is_broken { json!(["aft"]) } else { json!([]) };
            json!({
                "run_id": "run", "plan_digest": one.plan, "state": state, "result": result,
                "error": error, "by": one.by, "issued_at_ms": one.issued_at_ms.to_string(),
                "started_at_ms": REAL + one.shows_at + self.clock, "worse": worse,
            })
        });
        let mut report = json!({
            "schema": "ck.upgrade.check/v1", "index": {"state": "ok"}, "updates": updates,
        });
        if self.updates > 0 {
            report["plan_digest"] = self.plan().into();
        }
        // Both have to be new enough: the one asks its person, and the other one passes on that it does.
        let (version, devices) = match self.can_ask_to_allow {
            true => ("0.25.84", "0.1.26"),
            false => ("0.25.82", "0.1.23"),
        };
        json!({"computer": {
            "schema": "ck.computer/v1", "read_at_ms": real, "cortexkit": {"version": version},
            "parts": [aft, part("callosum", devices)], "updates": {"report": report, "apply": apply},
            "update_from_here": from_here,
        }})
        .to_string()
        .into_bytes()
    }

    pub fn says_who_counts(&self) -> Vec<u8> {
        json!({"approving": self.standing, "fingerprint": MY_KEY})
            .to_string()
            .into_bytes()
    }

    /// `updates.accept`
    pub fn accepts(
        &mut self,
        (id, signed, issued): (SignId, &[Signs], Millis),
        plan: &str,
        now: Millis,
    ) -> Result<Vec<u8>, &'static str> {
        let is_mine = |its: &&Signs| its.computer == key(self.name);
        let its = signed.iter().find(is_mine).ok_or("bad_approval")?;
        if *its.pairing_id != *self.pairing_id() || its.plan != plan {
            return Err("bad_approval");
        }
        self.accepts_at.push((now, id));
        let yes = || {
            let answer = json!({"accepted": true, "plan_digest": plan, "good_until_ms": 1});
            Ok(answer.to_string().into_bytes())
        };
        if self.taken.contains(&id) {
            return yes();
        }
        if REAL + now - issued > 10 * MINUTE {
            return Err("approval_expired");
        }
        match self.standing {
            "counts" => {}
            "waits" if self.can_ask_to_allow => {
                if self.allowance_questions == 0 {
                    self.allowance_questions = 1;
                }
                return Err("approver_waiting");
            }
            _ => return Err("not_an_approver"),
        }
        // By the same state that it tells when it's read.
        if self.shows_work(now) {
            return Err("update_running");
        }
        if self.updates == 0 {
            return Err("nothing_to_update");
        }
        if plan != self.plan() {
            return Err("plan_stale");
        }
        self.taken.insert(id);
        self.kept = Some((plan.to_owned(), issued, now));
        yes()
    }

    /// `updates.start`. It can take a while until the computer shows that it has begun.
    pub fn starts(
        &mut self,
        plan: &str,
        now: Millis,
        takes: Millis,
    ) -> Result<Vec<u8>, &'static str> {
        let yes = || {
            Ok(json!({"run_id": "run", "plan_digest": plan})
                .to_string()
                .into_bytes())
        };
        if let Some(update) = &self.update
            && update.plan == plan
            && update.by == ME
            && self
                .kept
                .as_ref()
                .is_none_or(|(_, issued, _)| *issued == update.issued_at_ms)
        {
            return yes();
        }
        if self.is_at_work() {
            return Err("update_running");
        }
        let (kept, issued, taken) = self.kept.clone().ok_or("not_accepted")?;
        if now - taken > 2 * HOUR {
            return Err("approval_expired");
        }
        if kept != plan || plan != self.plan() {
            return Err("plan_stale");
        }
        self.begun += 1;
        self.update = Some(Update {
            plan: plan.to_owned(),
            by: ME,
            issued_at_ms: issued,
            shows_at: now + takes,
            ended: None,
        });
        if let Some(newer) = self.newer.take() {
            self.ends(Ends::FoundAnotherList);
            self.updates = newer;
        }
        yes()
    }

    pub fn ends(&mut self, how: Ends) {
        if let Some(update) = &mut self.update {
            update.ended = Some(how);
            // Every update ends the yes.
            self.kept = None;
            if matches!(how, Ends::Well | Ends::Worse) {
                self.updates = 0;
            }
        }
    }

    /// Somebody in front of it, or on another device, has begun its update.
    pub fn begins_by_itself(&mut self) {
        self.kept = None;
        self.update = Some(Update {
            plan: self.plan(),
            by: "somebody else",
            issued_at_ms: 1,
            shows_at: 0,
            ended: None,
        });
    }

    /// The computer has found other updates.
    pub fn finds_updates(&mut self, number: u32) {
        self.updates = number;
        self.kept = None;
    }
}

/// A phone and its computers, for a test that says what happens.
pub struct Home {
    pub phone: Phone,
    pub all: Vec<Service>,
    sessions: u64,
    pub main: Option<&'static str>,
    /// They get nothing of what the phone asks, or say nothing to it.
    pub silent: BTreeSet<&'static str>,
}

impl Home {
    /// All of them are there, and the page with the updates is open and has been read.
    pub fn new(names: &[&'static str]) -> Self {
        let mut home = Self {
            phone: Phone::new(Vec::new()),
            all: names.iter().map(|name| Service::new(name)).collect(),
            sessions: 0,
            main: None,
            silent: BTreeSet::new(),
        };
        home.phone.hears(Event::IsCalled(Some(ME.into())));
        for name in names {
            home.comes(name);
        }
        home.opens();
        home
    }

    pub fn opens(&mut self) {
        self.phone.opens(At::Updates);
        self.answers_all();
    }

    pub fn at(&mut self, name: &str) -> &mut Service {
        let its = self.all.iter_mut().find(|one| one.name == name);
        its.expect("there's such a computer")
    }

    pub fn says_main(&self) -> Vec<u8> {
        let main = self
            .main
            .map(|name| json!({"fingerprint": name.to_lowercase()}));
        json!({ "main": main }).to_string().into_bytes()
    }

    pub fn told(&self) -> Vec<Computer> {
        let paired = self.all.iter().filter(|one| one.is_paired);
        paired.map(Service::told).collect()
    }

    pub fn facts(&mut self) {
        let told = self.told();
        self.phone.hears(Event::Computers(told));
    }

    pub fn comes(&mut self, name: &str) {
        self.sessions += 1;
        self.at(name).session = Some(self.sessions);
        self.facts();
    }

    /// The connection is gone, and everything that was under way in it ends.
    pub fn goes(&mut self, name: &str) {
        self.at(name).session = None;
        self.at(name).gone_at = REAL + self.phone.now;
        self.facts();
        let its = |computer: &phone_views::ComputerKey| *computer == key(name);
        let out: Vec<_> = (self.phone.out.iter())
            .filter(|(_, computer, _)| its(computer))
            .map(|(id, ..)| *id)
            .collect();
        for id in out {
            self.phone.out.retain(|(one, ..)| *one != id);
            self.phone.hears(Event::Ended(id, Came::Nothing));
        }
        let changes: Vec<_> = (self.phone.changes.iter())
            .filter(|(_, computer, ..)| its(computer))
            .map(|(id, ..)| *id)
            .collect();
        for id in changes {
            self.change_ends(id, Became::NotKnown);
        }
    }

    pub fn change_ends(&mut self, id: ChangeId, became: Became<'_>) {
        self.phone.changes.retain(|(one, ..)| *one != id);
        self.phone.hears(Event::Changed(id, became));
    }

    /// The change arrives, if the phone still lets it go, and the answer comes back unless `is_lost`.
    pub fn arrives(&mut self, id: ChangeId, takes: Millis, is_lost: bool) {
        let its = self.phone.changes.iter().find(|(one, ..)| *one == id);
        let (_, computer, sent, is_refused) = its.expect("it's under way").clone();
        if is_refused {
            return self.change_ends(id, Became::NotStored { is_full: true });
        }
        let time = self.phone.time();
        let session = self.phone.rules.may_leave(id, time);
        let now = self.phone.now;
        let name = self.all.iter().find(|one| key(one.name) == computer);
        let name = name.expect("it's paired").name;
        if session.is_none() || session != self.at(name).session {
            return self.change_ends(id, Became::NotSent);
        }
        let signed = match &sent {
            Sent::Accept { signed, plan } => {
                assert!(
                    has_confirmed(&self.phone, name, plan),
                    "{name} isn't written down"
                );
                let (signs, issued) = self.phone.signed.get(signed).expect("it's signed").clone();
                Some((*signed, signs, issued))
            }
            Sent::Start { .. } => {
                assert_eq!(start_of(&self.phone, name), Some("under_way".to_owned()));
                None
            }
        };
        let its = self.at(name);
        let answer = match &sent {
            Sent::Accept { plan, .. } => {
                let (id, signs, issued) = signed.as_ref().expect("it's an accept");
                its.accepts((*id, signs, *issued), plan, now)
            }
            Sent::Start { plan } => its.starts(plan, now, takes),
        };
        match answer {
            _ if is_lost => self.change_ends(id, Became::NotKnown),
            Ok(body) => self.change_ends(id, Became::Done(&body)),
            Err(code) => self.change_ends(id, Became::Refused(code)),
        }
    }

    /// Everybody who isn't silent answers everything, until nothing is asked any more.
    pub fn answers_all(&mut self) {
        for _ in 0..200 {
            let silent = self.silent.clone();
            let speaks = |computer: &phone_views::ComputerKey| {
                !silent.iter().any(|name| key(name) == *computer)
            };
            let mut out = self.phone.out.iter();
            if let Some((id, computer, what)) = out.find(|(_, one, _)| speaks(one)).cloned() {
                let now = self.phone.now;
                let its = self.all.iter().find(|one| key(one.name) == computer);
                let its = its.expect("it's paired");
                let body = match what {
                    What::Itself => its.says(now),
                    What::Standing => its.says_who_counts(),
                    What::Main => self.says_main(),
                    What::Notes(_) => continue,
                };
                self.phone.out.retain(|(one, ..)| *one != id);
                self.phone.hears(Event::Ended(id, Came::Answer(&body)));
                continue;
            }
            let mut changes = self.phone.changes.iter();
            match changes.find(|(_, one, ..)| speaks(one)).map(|(id, ..)| *id) {
                Some(id) => self.arrives(id, 0, false),
                None => return,
            }
        }
        panic!("it never comes to rest");
    }

    /// The question that this computer is asked just now.
    pub fn question_to(&self, name: &str) -> Option<QuestionId> {
        let mut out = self.phone.out.iter();
        let its = out.find(|(_, one, _)| *one == key(name))?;
        Some(its.0)
    }

    /// This computer answers one question, if it's asked something. What follows from that is still on its way then.
    pub fn one_question_is_answered(&mut self, name: &str) {
        let mut out = self.phone.out.iter();
        let Some((id, _, what)) = out.find(|(_, one, _)| *one == key(name)).cloned() else {
            return;
        };
        let now = self.phone.now;
        let body = match what {
            What::Itself => self.at(name).says(now),
            What::Standing => self.at(name).says_who_counts(),
            What::Main => self.says_main(),
            What::Notes(_) => panic!("nobody has opened a row"),
        };
        self.phone.out.retain(|(one, ..)| *one != id);
        self.phone.hears(Event::Ended(id, Came::Answer(&body)));
    }

    /// The time goes on, and everybody answers at once.
    pub fn waits(&mut self, span: Millis) {
        let until = self.phone.now + span;
        while let Some(at) = self.phone.rules.wake_at().filter(|at| *at <= until) {
            assert!(at > self.phone.now, "it names a moment that has passed");
            self.phone.now = at;
            self.phone.hears(Event::Tick);
            self.answers_all();
        }
        self.phone.now = until;
        self.phone.hears(Event::Tick);
        self.answers_all();
    }

    pub fn does(&mut self, what: OnUpdate) {
        self.phone.hears(Event::Updates(what));
    }

    pub fn page(&self) -> UpdatesPage {
        self.phone.page().updates.expect("some computer has told")
    }

    /// The person opens the sheet and presses its button as it stands.
    pub fn presses(&mut self) {
        self.does(OnUpdate::Opens);
        let sheet = self.page().sheet.expect("the sheet opens");
        self.does(OnUpdate::Presses {
            sheet: sheet.id,
            stamp: sheet.stamp,
        });
    }

    /// Android has found that it's them.
    pub fn signs(&mut self) {
        let (id, signs, issued, _) = self.phone.signs.pop().expect("Android asks");
        self.phone.signed.insert(id, (signs, issued));
        self.phone.hears(Event::Signed(id, Signed::Yes));
    }

    /// From the button to the run.
    pub fn confirms(&mut self) {
        self.presses();
        self.signs();
        self.answers_all();
    }

    /// Who is told to begin just now.
    pub fn starting(&self) -> Vec<&str> {
        let changes = self.phone.changes.iter();
        let starts = changes.filter(|(_, _, sent, _)| matches!(sent, Sent::Start { .. }));
        starts.map(|(_, computer, ..)| computer.as_str()).collect()
    }

    pub fn at_work(&self) -> Vec<&str> {
        let all = self.all.iter().filter(|one| one.is_at_work());
        all.map(|one| one.name).collect()
    }

    /// What each row says, and what stands below all of them.
    pub fn lines(&self) -> Vec<String> {
        let page = self.page();
        let rows = page.computers.iter().map(|one| {
            let words = one.end.iter().chain(&one.below).map(text);
            let words: Vec<String> = words.collect();
            let mark = if one.needs_attention { "! " } else { "" };
            let asked = if one.is_asked { "(asked)" } else { "" };
            let refusal = one.refusal.as_ref().map(text);
            let refusal = refusal.map_or_else(String::new, |why| format!(" || {why}"));
            format!(
                "{}: {mark}{asked}{}{refusal}",
                one.computer,
                words.join(" | ")
            )
        });
        let mut all: Vec<String> = rows.collect();
        all.push(match &page.for_all {
            UpdatesAll::Nothing => "-".to_owned(),
            UpdatesAll::Offered { button } => format!("[{}]", text(button)),
            UpdatesAll::GoesOn { may_close } => text(may_close),
            UpdatesAll::AsksToGoOn {
                question, button, ..
            }
            | UpdatesAll::AsksAgain { question, button } => {
                format!("{} [{}]", text(question), text(button))
            }
        });
        all
    }

    /// The app ends without a word and is opened again on its first page.
    pub fn ends_and_begins(&mut self, is_kept: bool) {
        let phone = std::mem::replace(&mut self.phone, Phone::new(Vec::new()));
        self.phone = phone.next_start(self.told(), is_kept, ME);
    }

    /// This computer's update ends, after the restart that belongs to it.
    pub fn updates(&mut self, name: &str, how: Ends) {
        self.goes(name);
        self.waits(20 * SECOND);
        self.at(name).ends(how);
        self.comes(name);
        self.answers_all();
    }
}

/// The run as it's written down.
pub fn stored(phone: &Phone) -> Option<Value> {
    let value: Value = serde_json::from_str(phone.run.as_ref()?).expect("it's JSON");
    let run = value["run"].as_str().expect("the run is a text");
    Some(serde_json::from_str(run).expect("it's JSON"))
}

/// What is written down about one computer of the run.
fn stored_of(phone: &Phone, name: &str) -> Option<Value> {
    let run = stored(phone)?;
    let mut all = run["computers"].as_array().expect("a list").iter();
    all.find(|one| one["id"] == name).cloned()
}

/// How its start stands by that.
pub fn start_of(phone: &Phone, name: &str) -> Option<String> {
    let start = stored_of(phone, name)?["start"].clone();
    Some(match start.as_str() {
        Some(word) => word.to_owned(),
        None => start.to_string(),
    })
}

pub fn has_confirmed(phone: &Phone, name: &str, plan: &str) -> bool {
    stored_of(phone, name).is_some_and(|one| one["digest"] == plan)
}

/// What lies in the storage never holds what was signed.
pub fn holds_no_secret(phone: &Phone) {
    let Some(value) = &phone.run else { return };
    let value: Value = serde_json::from_str(value).expect("it's JSON");
    let members = |value: &Value| -> Vec<String> {
        let value = value.as_object().expect("it's an object");
        value.keys().cloned().collect()
    };
    assert_eq!(members(&value), ["by", "at_ms", "run"]);
    let run = stored(phone).expect("it's there");
    assert_eq!(members(&run), ["version", "by", "computers"]);
    for one in run["computers"].as_array().expect("a list") {
        assert_eq!(
            members(one),
            [
                "id", "digest", "at_ms", "start", "tries", "turn", "refused", "gone_on"
            ]
        );
    }
}
