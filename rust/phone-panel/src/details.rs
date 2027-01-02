//! What an answer to `agent.details` says about the model. Everything else in it belongs to other pages.

use std::sync::Arc;

use phone_wire::{Held, ImportIs};
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::choice::Choice;
use crate::json::{Unexpected, answer, filled, object};

/// What a computer has said about the model of a Fonso.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Details {
    /// The model that was chosen for it. `None` for a Fonso whose program chooses its model itself.
    pub model: Option<Choice>,
    /// The model that it still runs with, while something about it waits for the next message. It needn't be another one.
    pub applied: Option<Choice>,
    /// The service that runs it.
    pub module: Option<Arc<str>>,
    /// The program that runs it, if its service has several.
    pub harness: Option<Arc<str>>,
    /// Whether its chat was imported and hasn't started yet.
    pub import: ImportIs,
}

impl Details {
    /// Whether another model waits for the next message, whoever has chosen it.
    pub(crate) fn waits(&self) -> bool {
        let both = self.model.as_ref().zip(self.applied.as_ref());
        both.is_some_and(|(model, applied)| !model.is(applied))
    }
}

/// Reads an answer to `agent.details`.
pub fn read_details(body: &[u8]) -> Result<Details, Unexpected> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Wire<'a> {
        #[serde(borrow)]
        runner_head_model: Option<&'a RawValue>,
        #[serde(borrow)]
        applied_runner_head_model: Option<&'a RawValue>,
        runner_module: Option<String>,
        runner_harness: Option<String>,
        #[serde(borrow)]
        status: Option<&'a RawValue>,
    }
    let wire: Wire<'_> = answer(body)?;
    Ok(Details {
        // Without it, the page would say that the model can't be changed. So one that can't be read costs the whole answer.
        model: wire.runner_head_model.map(object::<Choice>).transpose()?,
        applied: (wire.applied_runner_head_model).and_then(|raw| object(raw).ok()),
        module: filled(wire.runner_module.as_deref()).map(Into::into),
        harness: filled(wire.runner_harness.as_deref()).map(Into::into),
        import: match wire.status.map(object::<Held>) {
            Some(Ok(status)) => ImportIs::of(Some(&status)),
            // Something stands there, and nobody here knows what.
            Some(Err(_)) => ImportIs::NotSaid,
            None => ImportIs::No,
        },
    })
}
