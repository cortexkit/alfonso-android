//! The demo's workers change their own details, so reopening the sheet shows what was done.

use phone_core::{Call, Millis};
use phone_wire::services::PREFRONTAL;
use serde_json::{Value, json};

const CONTROL: &str = "worker.control";
const STATE: &str = "worker.control_state";
const EXECUTION: &str = "bg_demo_lower_loop";
const SLICE: &str = "bg_demo_plan_step";
const DETAILS: &str = "agent.details agent_9286c435908858b7";
pub(crate) const OPERATIONS: [(&str, &str); 2] = [(PREFRONTAL, CONTROL), (PREFRONTAL, STATE)];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stands {
    Running,
    Paused(Millis),
    Stopped(Millis),
}

pub(crate) struct Worker {
    began: Millis,
    stands: Stands,
}

impl Worker {
    pub fn new(now: Millis) -> Self {
        Self {
            began: now - 12 * 60_000,
            stands: Stands::Running,
        }
    }

    pub fn call(&mut self, call: &Call, now: Millis) -> Option<Vec<u8>> {
        if call.service != PREFRONTAL || !matches!(call.operation, CONTROL | STATE) {
            return None;
        }
        let params: Value = serde_json::from_str(&call.params).ok()?;
        let execution = params.get("worker")?.as_str()?;
        let body = match (execution, call.operation) {
            (EXECUTION, CONTROL) => {
                self.stands = match params.get("action")?.as_str()? {
                    _ if matches!(self.stands, Stands::Stopped(_)) => self.stands,
                    "pause" if self.stands == Stands::Running => Stands::Paused(now),
                    "resume" => Stands::Running,
                    "cancel" => Stands::Stopped(now),
                    "pause" => self.stands,
                    _ => return None,
                };
                json!({"result": {"worker": execution, "state": self.word()}})
            }
            (EXECUTION, STATE) => {
                let mut result = json!({"worker": execution, "state": self.word()});
                result["actions"] = match self.stands {
                    Stands::Running => json!(["pause", "cancel"]),
                    Stands::Paused(_) => json!(["resume", "cancel"]),
                    Stands::Stopped(_) => json!([]),
                };
                if !matches!(self.stands, Stands::Stopped(_)) {
                    result["cancel_loses"] = json!({"commits": 1, "uncommitted": true});
                }
                if matches!(self.stands, Stands::Paused(_)) {
                    result["paused_by"] = json!("person");
                }
                json!({"result": result})
            }
            (SLICE, STATE) => {
                json!({"result": {"worker": execution, "state": "running", "actions": [],
                "refusal": {"code": "campaign_worker", "message": "This execution belongs to a campaign."}}})
            }
            _ => return None,
        };
        Some(body.to_string().into_bytes())
    }

    fn word(&self) -> &'static str {
        match self.stands {
            Stands::Running => "running",
            Stands::Paused(_) => "paused",
            Stands::Stopped(_) => "cancelled",
        }
    }

    pub fn add_to_details(&self, call: &str, body: &mut Vec<u8>) {
        if call != DETAILS {
            return;
        }
        let Ok(mut answer) = serde_json::from_slice::<Value>(body) else {
            return;
        };
        let details = &mut answer["result"];
        let row = |id, title, prompt, execution| {
            json!({
                "id": id, "kind": "mason", "title": title, "prompt": prompt,
                "startedAtMs": self.began, "status": "running", "model": "claude-opus-4-6", "variant": "high",
                "session": {"runner": "ckdesk", "harness": "ckdesk", "session": "ses_c49a8846fb39f7302994"},
                "executions": [{"executionId": execution}]
            })
        };
        let mut mason = row(
            "wi_demo_lower_loop",
            "Measure the lower loop again",
            "Walk the lower loop on the map again and measure it. Take the way behind the boathouse, which is open since Monday, and note where the path gets steeper than six percent.",
            EXECUTION,
        );
        let mut slice = row(
            "wi_demo_plan_step",
            "Walk the upper loop",
            "Check where the upper loop joins the road.",
            SLICE,
        );
        slice["parent"] = json!({"kind": "spec_campaign", "id": "wi_demo_plan"});
        mason["status"] = json!(self.word());
        match self.stands {
            Stands::Running => details["running"] = json!([mason, slice]),
            Stands::Paused(at) => {
                mason["pausedAtMs"] = json!(at);
                details["running"] = json!([slice]);
                details["paused"] = json!([mason]);
                details["pausedCounts"] = json!({"mason": 1});
            }
            Stands::Stopped(at) => {
                mason["endedAtMs"] = json!(at);
                details["running"] = json!([slice]);
                details["work"] = json!([mason]);
            }
        }
        details["runningCounts"] =
            json!({"mason": if self.stands == Stands::Running { 2 } else { 1 }});
        details["workCounts"] = json!({"mason": 2});
        *body = answer.to_string().into_bytes();
    }
}
