//! A computer in the random world, by the rules that the contracts give: its plans, its moves and who is quiet there.

use std::collections::{BTreeMap, BTreeSet};

use phone_changes::{Answer, Call};
use phone_setup::Millis;
use serde_json::{Value, json};

use crate::support::FAY;

/// A move to another harness.
#[derive(Clone, Debug)]
pub struct Switch {
    pub id: String,
    from: String,
    pub to: String,
    model: Value,
    pub state: &'static str,
    pub cancellable: bool,
    pub is_cancelled: bool,
    pub steps: usize,
}

impl Switch {
    pub fn is_open(&self) -> bool {
        matches!(self.state, "running" | "stuck")
    }

    fn json(&self) -> Value {
        let model = json!({"provider": "anthropic", "model": "claude"});
        let steps: Vec<Value> = (0..=self.steps)
            .map(|step| json!({"name": format!("step {step}"), "state": if step < self.steps { "done" } else { "running" }}))
            .collect();
        let mut json = json!({"switchId": self.id, "agentId": FAY, "state": self.state, "steps": steps,
            "cancellable": self.cancellable, "from": {"harness": self.from, "model": model},
            "to": {"harness": self.to, "model": self.model}});
        if self.is_cancelled {
            json["stopped"] = json!({"code": "cancelled"});
        }
        json
    }
}

/// A plan that waits.
#[derive(Clone, Debug, PartialEq)]
pub struct Waits {
    pub generation: u64,
    pub mode: &'static str,
    /// What changes with it. Another plan has other words, and the same one keeps them under a new number.
    pub words: String,
    pub can_wait: bool,
}

#[derive(Debug)]
pub struct Server {
    pub name: &'static str,
    /// Fay runs here.
    pub has_fay: bool,
    /// She's just leaving.
    pub is_leaving: bool,
    pub harness: String,
    pub plan: Option<Waits>,
    pub last_plan: u64,
    applied: u64,
    pub switch: Option<Switch>,
    switches: u32,
    /// The notice of each harness, if it has one.
    pub notices: BTreeMap<&'static str, Option<String>>,
    /// The harnesses that can't be moved to.
    pub closed: BTreeSet<&'static str>,
    /// Do not disturb and Sleep, by whoever has set them. The inner value is the end.
    pub quiet: Option<Option<Millis>>,
    pub asleep: Option<Option<Millis>>,
    pub all_quiet: bool,
    pub is_restarting: bool,
    // What has really happened, for the rules.
    /// The words of every number that a plan had here.
    pub plans: BTreeMap<u64, String>,
    /// Every state that a move had here.
    pub states: BTreeSet<(String, &'static str)>,
    /// Moves that couldn't be stopped at some moment.
    pub past_the_point: BTreeSet<String>,
    /// At some moment no plan waited.
    pub was_without_a_plan: bool,
}

pub const HARNESSES: [&str; 4] = ["opencode2", "claude-code", "pi", "broca"];

fn refuse(code: &str) -> Answer {
    Answer::Refused {
        code: code.to_owned(),
        detail: None,
        message: None,
    }
}

impl Server {
    pub fn new(name: &'static str, has_fay: bool) -> Self {
        Self {
            name,
            has_fay,
            is_leaving: false,
            harness: "opencode2".into(),
            plan: None,
            last_plan: 0,
            applied: 0,
            switch: None,
            switches: 0,
            notices: HARNESSES.map(|harness| (harness, None)).into(),
            closed: BTreeSet::new(),
            quiet: None,
            asleep: None,
            all_quiet: false,
            is_restarting: false,
            plans: BTreeMap::new(),
            states: BTreeSet::new(),
            past_the_point: BTreeSet::new(),
            was_without_a_plan: true,
        }
    }

    /// Writes down what is true now.
    pub fn remember(&mut self) {
        match &self.plan {
            Some(plan) => {
                self.plans.insert(plan.generation, plan.words.clone());
            }
            None => self.was_without_a_plan = true,
        }
        if let Some(switch) = &self.switch {
            self.states.insert((switch.id.clone(), switch.state));
            if !switch.cancellable {
                self.past_the_point.insert(switch.id.clone());
            }
        }
    }

    pub fn another_plan(&mut self, can_wait: bool) {
        self.last_plan += 1;
        self.plan = Some(Waits {
            generation: self.last_plan,
            mode: "free_points",
            words: format!("{} {}", self.name, self.last_plan),
            can_wait,
        });
    }

    pub fn plan_is_applied(&mut self) {
        if let Some(plan) = self.plan.take() {
            self.applied = plan.generation;
        }
    }

    /// The move gets a step further, fails, or ends.
    pub fn move_goes_on(&mut self, how: usize) {
        let Some(switch) = &mut self.switch else {
            return;
        };
        if switch.state != "running" {
            return;
        }
        match how {
            _ if switch.is_cancelled => switch.state = "aborted",
            0 if !switch.cancellable => switch.state = "stuck",
            0 => {
                switch.state = "aborted";
                switch.cancellable = false;
            }
            1..3 => switch.steps += 1,
            3 if switch.cancellable => switch.cancellable = false,
            _ if !switch.cancellable => {
                switch.state = "done";
                self.harness = switch.to.clone();
            }
            _ => {}
        }
    }

    fn knows_fay(&self, params: &Value) -> bool {
        self.has_fay
            && [
                &params["agentId"],
                &params["agent_id"],
                &params["scope"]["agent_id"],
            ]
            .iter()
            .any(|id| **id == FAY)
    }

    /// Does what a call says, and answers it. The second value says whether it has changed something.
    pub fn serve(&mut self, operation: &str, params: &Value) -> (Answer, bool) {
        if operation == "agent.switch_harness_cancel" {
            let id = params["switchId"].as_str().expect("an id");
            return match self
                .switch
                .as_mut()
                .filter(|its| its.id == id && its.cancellable)
            {
                Some(switch) => {
                    switch.is_cancelled = true;
                    switch.cancellable = false;
                    let body = json!({"switch": switch.json()});
                    self.remember();
                    (Answer::Body(body.to_string().into_bytes()), true)
                }
                None => (refuse("switch_not_cancellable"), false),
            };
        }
        if operation == "fleet.status" {
            let row: Vec<Value> = self.has_fay.then(|| self.row()).into_iter().collect();
            let body = json!({"agents": row, "token": "t"});
            return (Answer::Body(body.to_string().into_bytes()), false);
        }
        if operation == "agent.details" && params["agentId"] != FAY {
            let body = json!({"purpose": format!("purpose of {}", params["agentId"])});
            return (Answer::Body(body.to_string().into_bytes()), false);
        }
        if !self.knows_fay(params) {
            let code = match operation {
                "dnd.set" | "dnd.clear" => "agent_move_released",
                "runner_head.flush" => "runner_head_not_runner_head",
                _ => "agent_unknown",
            };
            return (refuse(code), false);
        }
        if self.is_leaving {
            match operation {
                "dnd.set" | "dnd.clear" => return (refuse("agent_move_frozen"), false),
                "agent.switch_harness" | "runner_head.flush" => {
                    return (refuse("agent_moving"), false);
                }
                _ => {}
            }
        }
        let mut has_changed = false;
        let body = match operation {
            "agent.details" => json!({"purpose": "Walks the harbour.", "runnerModule": "m",
                "runnerHarness": self.harness,
                "runnerHeadModel": {"provider": "anthropic", "model": "claude"}}),
            "runner_head.pending_changes" => match &self.plan {
                Some(plan) => {
                    json!({"agent_id": FAY, "pending": true, "generation": plan.generation,
                    "apply_mode": plan.mode, "next_view_supported": plan.can_wait,
                    "tools_added": [plan.words]})
                }
                None => {
                    json!({"agent_id": FAY, "pending": false, "applied_generation": self.applied})
                }
            },
            "runner_head.flush" => {
                let number = params["pending_generation"].as_u64();
                let Some(plan) = self
                    .plan
                    .as_mut()
                    .filter(|its| Some(its.generation) == number)
                else {
                    return (refuse("pending_changed"), false);
                };
                plan.mode = match params["when"].as_str() {
                    Some("next_view") if !plan.can_wait => {
                        return (refuse("next_view_unsupported"), false);
                    }
                    Some("next_view") => "next_view",
                    _ => "now",
                };
                if plan.generation.is_multiple_of(2) {
                    self.last_plan += 1;
                    plan.generation = self.last_plan;
                }
                has_changed = true;
                json!({"agent_id": FAY, "outcome": "accepted"})
            }
            "agent.switch_targets" => {
                let target = |harness: &&'static str| {
                    let mut target =
                        json!({"harness": harness, "runnerModule": "m", "title": harness});
                    if self.harness == **harness {
                        target["offered"] = false.into();
                        target["reason"] = "same_harness".into();
                    } else if self.closed.contains(*harness) {
                        target["offered"] = false.into();
                        target["reason"] = "harness_unsupported".into();
                    } else {
                        target["offered"] = true.into();
                        target["history"] = "sealed".into();
                        if let Some(notice) = &self.notices[*harness] {
                            target["notice"] = notice.as_str().into();
                        }
                    }
                    target
                };
                json!({"targets": HARNESSES.iter().map(target).collect::<Vec<_>>()})
            }
            "agent.switch_status" => json!({"switch": self.switch.as_ref().map(Switch::json)}),
            "agent.switch_harness" => match self.start(params) {
                Ok(id) => {
                    has_changed = true;
                    json!({"switchId": id})
                }
                Err(code) => return (refuse(code), false),
            },
            "dnd.set" | "dnd.clear" => {
                let until = (operation == "dnd.set").then(|| params["until_ms"].as_i64());
                if params["scope"]["kind"] == "agent_move" {
                    self.asleep = until;
                    self.is_restarting &= until.is_some();
                } else {
                    self.quiet = until;
                }
                has_changed = true;
                json!({"ok": true})
            }
            _ => panic!("nobody has {operation}"),
        };
        self.remember();
        (Answer::Body(body.to_string().into_bytes()), has_changed)
    }

    fn start(&mut self, params: &Value) -> Result<String, &'static str> {
        let to = params["harness"].as_str().expect("a harness");
        let model = params["model"].clone();
        if let Some(switch) = self.switch.as_mut().filter(|its| its.is_open()) {
            if switch.state != "stuck" || switch.to != to {
                return Err("switch_in_progress");
            }
            // It goes on from where it was, under its old id.
            switch.state = "running";
            return Ok(switch.id.clone());
        }
        if self.harness == to {
            return Err("same_harness");
        }
        if self.closed.contains(to) {
            return Err("harness_unsupported");
        }
        if self.notices[to].is_some() && params["noticeShown"] != true {
            return Err("switch_notice_required");
        }
        self.switches += 1;
        let id = format!("{}-{}", self.name, self.switches);
        self.switch = Some(Switch {
            id: id.clone(),
            from: self.harness.clone(),
            to: to.to_owned(),
            model,
            state: "running",
            cancellable: true,
            is_cancelled: false,
            steps: 0,
        });
        Ok(id)
    }

    /// Fay's row in the list.
    pub fn row(&self) -> Value {
        let mut row = json!({"agentId": FAY, "activity": "idle", "project": {"id": "p", "name": "Harbour walk"},
            "residence": {"harness": self.harness, "state": "active"}});
        if let Some(plan) = &self.plan {
            row["plan"] = json!({"pending": 1, "pending_generation": plan.generation, "apply_mode": plan.mode});
        }
        if let Some(switch) = self.switch.as_ref().filter(|its| its.is_open()) {
            row["switch"] =
                json!({"switchId": switch.id, "state": switch.state, "to": {"harness": switch.to}});
        }
        let mut layers = Vec::new();
        if self.all_quiet {
            layers.push(json!({"layer": "user_fleet"}));
        }
        if let Some(until) = self.quiet {
            layers.push(json!({"layer": "user_agent", "until_ms": until}));
        }
        let mut claims = Vec::new();
        if let Some(until) = self.asleep {
            claims.push(json!({"claim": "person", "until_ms": until}));
        }
        if self.is_restarting {
            claims.push(json!({"claim": "restart"}));
        }
        if !claims.is_empty() {
            layers.push(json!({"layer": "move_hold", "held_by": claims}));
        }
        if !layers.is_empty() {
            row["dnd_layers"] = layers.into();
        }
        row
    }

    pub fn call(&mut self, call: &Call) -> (Answer, bool) {
        let params = serde_json::from_str(&call.params).expect("it's JSON");
        self.serve(call.operation, &params)
    }

    /// Fay moves to another computer, with who has set her quiet. Her plans and moves are the computer's own.
    pub fn hands_over(&mut self, to: &mut Self) {
        self.has_fay = false;
        self.is_leaving = false;
        to.has_fay = true;
        to.harness.clone_from(&self.harness);
        to.quiet = self.quiet.take();
        to.asleep = self.asleep.take();
        self.plan = None;
        self.remember();
        to.remember();
    }
}
