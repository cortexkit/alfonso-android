//! Names from the computer that owns a spending approval. None of these names authorizes a spend.

use std::{collections::BTreeMap, sync::Arc};

use phone_feature::SavedLabels;
use phone_views::{ApprovalKey, ComputerKey};
use phone_wire::services::{CLAUSTRUM, ENTORHINAL};

use crate::calls::Call;

#[derive(Default)]
pub(super) struct NamedSpending {
    pub projects: BTreeMap<ComputerKey, BTreeMap<Arc<str>, Arc<str>>>,
    pub saved: Arc<SavedLabels>,
    /// Opening the same card again doesn't reread its lists, even if a read failed.
    pub asked: BTreeMap<ApprovalKey, [bool; 2]>,
}

#[derive(Clone, Copy)]
pub(super) enum NamesOf {
    Projects,
    Saved,
}

impl NamesOf {
    pub const ALL: [Self; 2] = [Self::Projects, Self::Saved];

    pub fn call(self) -> Call {
        let (service, operation) = match self {
            Self::Projects => (ENTORHINAL, "enumerate"),
            Self::Saved => (CLAUSTRUM, "connectors.list"),
        };
        Call {
            service,
            operation,
            params: "{}".to_owned(),
        }
    }
}

impl NamedSpending {
    pub fn forget(&mut self, computer: &ComputerKey) {
        self.projects.remove(computer);
        if self.saved.contains_key(computer) {
            Arc::make_mut(&mut self.saved).remove(computer);
        }
        self.asked.retain(|card, _| &card.computer != computer);
    }

    pub fn read(&mut self, computer: ComputerKey, which: NamesOf, body: &[u8]) -> bool {
        match which {
            NamesOf::Projects => {
                let Some(places) = phone_budgets::read_places(body) else {
                    return false;
                };
                self.projects.insert(
                    computer,
                    places
                        .projects
                        .into_iter()
                        .map(|one| (one.id, one.name))
                        .collect(),
                );
            }
            NamesOf::Saved => {
                let Some(labels) = phone_signins::saved_labels(body) else {
                    return false;
                };
                Arc::make_mut(&mut self.saved).insert(computer, labels);
            }
        }
        true
    }
}
