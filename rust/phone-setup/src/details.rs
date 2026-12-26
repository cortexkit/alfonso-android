//! What an answer to `agent.details` says about the Fonso itself. Its work and its history belong to another page.

use std::sync::Arc;

use phone_wire::{PersonaIdentity, PersonaInfo, ReportLink, Seat, Workspace};
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::events::Model;
use crate::json::{Unexpected, answer, filled, object};

/// Everything of an answer that this page needs.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Details {
    pub purpose: Option<Arc<str>>,
    pub persona: Option<PersonaInfo>,
    pub persona_active: Option<PersonaIdentity>,
    pub persona_pending: Option<PersonaIdentity>,
    pub project: Option<Project>,
    pub seat: Option<Seat>,
    pub workspace: Option<Workspace>,
    /// The head of a workspace that it reports to.
    pub reports_to: Option<ReportLink>,
    /// `None` if the computer didn't look.
    pub reports: Option<Vec<ReportLink>>,
    /// The head of the project, for a Fonso that this one has hired.
    pub supervisor: Option<String>,
    /// The program that runs it, if that one is a choice of its service. Some services run only one, and then nothing is said.
    pub harness: Option<String>,
    /// The service that runs it.
    pub module: Option<String>,
    pub model: Option<Model>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub(crate) struct Project {
    pub id: String,
    pub name: Option<String>,
}

pub(crate) fn read(body: &[u8]) -> Result<Details, Unexpected> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Wire<'a> {
        purpose: Option<String>,
        #[serde(borrow)]
        persona: Option<&'a RawValue>,
        #[serde(rename = "persona_pending", borrow)]
        persona_pending: Option<&'a RawValue>,
        project: Option<Project>,
        seat: Option<Seat>,
        workspace: Option<Workspace>,
        #[serde(rename = "reports_to")]
        reports_to: Option<ReportLink>,
        reports: Option<Vec<ReportLink>>,
        supervisor_agent_id: Option<String>,
        runner_harness: Option<String>,
        runner_module: Option<String>,
        /// The model that it runs with by now. The other one can still wait.
        #[serde(borrow)]
        applied_runner_head_model: Option<&'a RawValue>,
        #[serde(borrow)]
        runner_head_model: Option<&'a RawValue>,
    }
    let wire: Wire<'_> = answer(body)?;
    // The page can do without the model.
    let model = |raw: Option<&RawValue>| object::<Model>(raw?).ok();
    Ok(Details {
        purpose: filled(wire.purpose.as_deref()).map(Into::into),
        persona: wire
            .persona
            .and_then(|raw| PersonaInfo::read(&object(raw).ok()?)),
        persona_active: wire
            .persona
            .and_then(|raw| PersonaIdentity::read(&object(raw).ok()?)),
        persona_pending: wire
            .persona_pending
            .and_then(|raw| PersonaIdentity::read(&object(raw).ok()?)),
        project: wire.project,
        seat: wire.seat,
        workspace: wire.workspace,
        reports_to: wire.reports_to,
        reports: wire.reports,
        supervisor: wire.supervisor_agent_id,
        harness: wire.runner_harness,
        module: wire.runner_module,
        model: model(wire.applied_runner_head_model).or_else(|| model(wire.runner_head_model)),
    })
}
