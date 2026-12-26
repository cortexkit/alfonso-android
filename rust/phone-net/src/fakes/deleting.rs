//! The deletion of the account at the [`FakeService`]: who has asked for it, who stops it, and the notices about both.
//!
//! It keeps to the rules of the service's contract that a phone can feel: there's one that waits at most, only one of two who cancel at
//! once succeeds, each change makes the version higher, and a notice without a receipt comes again with the next connection.

use std::collections::HashSet;

use cortexkit_fed_client::account_deletion::{DeletionHold, DeletionState, DeletionView};
use serde_json::{Value, json};

use super::account::{Asked, Refused, Said};
use super::service::{ACCOUNT, FakeService, State};
use crate::computer::lock;

/// The word with which a phone says that it stores the notices about it.
const HEARS_OF_IT: &str = "account-deletion-v1";
/// When each was asked for, in Unix milliseconds: a day in December 2026.
const ASKED_AT: u64 = 1_798_020_000_000;
const HOUR: u64 = 3_600_000;

/// The one that waits, or the last one that was cancelled.
#[derive(Default)]
pub(super) struct Deletion {
    pub view: Option<DeletionView>,
    /// The newest notice, and whether its receipt has come.
    notice: Option<(String, Value)>,
    has_receipt: bool,
    /// The way to ask for it isn't open to this account.
    is_shut: bool,
    /// It begins at once, because the account has never had a device.
    begins_at_once: bool,
    /// The account has a sign-in with Apple, and whether the service has what it needs to end that.
    has_apple: bool,
    is_apple_ready: bool,
    /// The proof with which the one that waits was asked for, and all that were taken.
    proof: Option<String>,
    spent: HashSet<String>,
    /// Every request to delete that has arrived with a good token and a good proof.
    asked: Vec<String>,
}

impl FakeService {
    /// Somebody asks on another device for the deletion of the account. Returns the ids of the deletion and of its notice.
    pub fn somebody_deletes(&self) -> (String, String) {
        lock(&self.0.state).is_asked_to_delete("email")
    }

    /// Somebody cancels it on another device. Returns the id of the notice.
    pub fn somebody_cancels(&self) -> String {
        lock(&self.0.state).cancels().expect("one waits")
    }

    /// Nothing holds the deletion back any more, so it begins later. No notice says so.
    pub fn lets_the_deletion_go(&self) {
        let state = &mut *lock(&self.0.state);
        let view = state.deletion.view.as_mut().expect("one waits");
        view.automatic_hold = None;
        view.execute_after_ms = (ASKED_AT + 50 * HOUR).to_string();
        view.state_version = next(&view.state_version);
    }

    /// It takes such a wish from this account, or it doesn't.
    pub fn takes_deletions(&self, takes: bool) {
        lock(&self.0.state).deletion.is_shut = !takes;
    }

    /// The next deletion begins as soon as it's asked for.
    pub fn deletes_at_once(&self) {
        lock(&self.0.state).deletion.begins_at_once = true;
    }

    /// The account has a sign-in with Apple.
    pub fn has_apple(&self) {
        lock(&self.0.state).deletion.has_apple = true;
    }

    /// The proofs of all requests to delete the account that have arrived, in their order. A repeated one has the same as before.
    pub fn deletions_asked(&self) -> Vec<String> {
        lock(&self.0.state).deletion.asked.clone()
    }

    /// The deletion that waits, or the last one that was cancelled.
    pub fn deletion(&self) -> Option<DeletionView> {
        lock(&self.0.state).deletion.view.clone()
    }
}

fn next(version: &str) -> String {
    (version.parse::<u64>().expect("it's a number") + 1).to_string()
}

impl Deletion {
    pub fn waits(&self) -> bool {
        (self.view.as_ref()).is_some_and(|view| view.state == DeletionState::Pending)
    }
}

impl State {
    /// Asked for with this way to sign in. One that waits already stays as it is.
    pub fn is_asked_to_delete(&mut self, method: &str) -> (String, String) {
        if self.deletion.waits() {
            let id = self
                .deletion
                .view
                .as_ref()
                .map(|view| view.deletion_id.clone());
            let notice = self
                .deletion
                .notice
                .as_ref()
                .map(|(notice, _)| notice.clone());
            return (id.unwrap_or_default(), notice.unwrap_or_default());
        }
        let view = DeletionView {
            deletion_id: self.approvals.id("DEE"),
            account: ACCOUNT.to_owned(),
            state: DeletionState::Pending,
            state_version: "1".to_owned(),
            created_at_ms: ASKED_AT.to_string(),
            execute_after_ms: (ASKED_AT + 48 * HOUR).to_string(),
            automatic_hold: Some(DeletionHold::CoverageIncomplete),
            requested_method: method.to_owned(),
            cancel_reason: None,
        };
        let id = view.deletion_id.clone();
        let notice = self.approvals.id("NTC");
        let payload = json!({
            "type": "account_deletion_pending", "notice_id": notice, "deletion": view,
        });
        self.deletion.view = Some(view);
        self.deletion.is_apple_ready = false;
        self.deletion.proof = None;
        self.tells_of_the_deletion(&notice, payload);
        (id, notice)
    }

    fn cancels(&mut self) -> Option<String> {
        if !self.deletion.waits() {
            return None;
        }
        let view = self.deletion.view.as_mut()?;
        view.state = DeletionState::Cancelled;
        view.state_version = next(&view.state_version);
        view.cancel_reason = Some("requested".to_owned());
        let (id, version) = (view.deletion_id.clone(), view.state_version.clone());
        let notice = self.approvals.id("NTC");
        let payload = json!({
            "type": "account_deletion_resolved", "notice_id": notice, "deletion_id": id,
            "state": "cancelled", "state_version": version,
        });
        self.tells_of_the_deletion(&notice, payload);
        Some(notice)
    }

    fn tells_of_the_deletion(&mut self, notice: &str, payload: Value) {
        self.tell_those_who_know(HEARS_OF_IT, &payload);
        self.deletion.notice = Some((notice.to_owned(), payload));
        self.deletion.has_receipt = false;
    }

    /// What a phone gets with each new connection until its receipt has come.
    pub fn open_deletion_notice(&self, phone: &str) -> Option<Value> {
        let (_, payload) = self.deletion.notice.as_ref()?;
        let is_open = !self.deletion.has_receipt && self.approvals.knows(phone, HEARS_OF_IT);
        is_open.then(|| payload.clone())
    }

    /// Whether the newest notice has this id. Its receipt has come.
    pub fn deletion_has_its_receipt(&mut self, notice: &str) -> bool {
        let is_it = (self.deletion.notice.as_ref()).is_some_and(|(its, _)| its == notice);
        self.deletion.has_receipt |= is_it;
        is_it
    }

    /// Answers what somebody asks who has signed in for this alone.
    pub fn is_asked_for_the_deletion(
        &mut self,
        method: &str,
        asked: &Asked,
    ) -> Result<Said, Refused> {
        if self.is_deleted() {
            return Err((403, "account_deleted"));
        }
        if !self.accounts.deleting_tokens.contains(&asked.bearer) {
            return Err((401, "unauthorized"));
        }
        if method == "GET" {
            let said = json!({ "deletion": self.deletion.view, "apple_revocation": self.apple() });
            return Ok((200, said.to_string()));
        }
        if self.deletion.is_shut {
            return Err((404, "not_found"));
        }
        let proof = asked.proof.clone().unwrap_or_default();
        let way = self.accounts.proofs.get(&proof).copied();
        let way = way.ok_or((403, "step_up_required"))?;
        self.deletion.asked.push(proof.clone());
        let body: Value = serde_json::from_slice(&asked.body).map_err(|_| (400, "bad_request"))?;
        let body = body.as_object().ok_or((400, "bad_request"))?;
        if let Some(id) = body.get("attach_to") {
            let id = id.as_str().ok_or((400, "bad_request"))?;
            if way != "apple" {
                return Err((403, "step_up_required"));
            }
            if !self.deletion.waits()
                || !self
                    .deletion
                    .view
                    .as_ref()
                    .is_some_and(|view| view.deletion_id == id)
            {
                return Err((409, "deletion_not_pending"));
            }
            self.deletion.is_apple_ready = true;
            let said = json!({"status": "pending", "deletion": self.deletion.view, "apple_revocation": self.apple()});
            return Ok((200, said.to_string()));
        }
        let is_repeated = self.deletion.waits() && self.deletion.proof.as_ref() == Some(&proof);
        if !is_repeated && !self.deletion.spent.insert(proof.clone()) {
            return Err((403, "step_up_required"));
        }
        if !self.deletion.waits() {
            self.is_asked_to_delete(way);
            self.deletion.proof = Some(proof);
        }
        self.deletion.is_apple_ready |= way == "apple";
        let mut view = json!(self.deletion.view);
        let status = if self.deletion.begins_at_once {
            view["state"] = json!("erasing");
            self.is_over();
            "erasing"
        } else {
            "pending"
        };
        let said = json!({ "status": status, "deletion": view, "apple_revocation": self.apple() });
        Ok((200, said.to_string()))
    }

    fn apple(&self) -> &'static str {
        let its = &self.deletion;
        match (
            its.waits() && !self.is_deleted(),
            its.is_apple_ready,
            its.has_apple,
        ) {
            (true, true, _) => "ready",
            (true, false, true) => "offered",
            _ => "none",
        }
    }

    /// Answers what a phone asks with its own pass.
    pub fn answers_about_the_deletion(&mut self, asked: &Asked) -> Result<Said, Refused> {
        match asked.route.as_str() {
            "device/deletion" => {}
            "device/deletion/cancel" => {
                self.cancels().ok_or((404, "deletion_not_found"))?;
            }
            _ => return Err((404, "not_found")),
        }
        Ok((200, json!({ "deletion": self.deletion.view }).to_string()))
    }
}
