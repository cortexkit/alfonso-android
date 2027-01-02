//! What stays in memory of a Fonso, and how far its change is.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId};
use phone_wire::{ImportIs, ImportedRow};

use crate::answers::NotChanged;
use crate::choice::Choice;
use crate::details::Details;
use crate::events::{ChangeFacts, ChangeId, NextModel, Offered, Order, Stands};
use crate::page::{Below, Line, Shown, Speed};
use crate::reading::Reading;
use crate::rows::Names;

/// How far the last change is.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Change {
    /// There's none, or it's done and the details say it.
    #[default]
    None,
    /// It has gone out.
    Out {
        id: ChangeId,
        wish: Choice,
        /// The newest choice since then. It goes out when this one has ended.
        waits: Option<Choice>,
    },
    /// The computer has done it, and the details have to say it.
    Done(Choice),
    /// Its answer was lost, and the details have to say what is so.
    Lost {
        wish: Choice,
        /// The person has read already that nobody knows it, and has opened the panel again to see.
        was_told: bool,
    },
    /// The details have said another model than this one, so nobody knows whether the change still comes.
    NotKnown(Choice),
    Failed(NotChanged),
}

/// What a choice in the list does now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Takes {
    /// The Fonso runs with that model from the next message on.
    Change,
    /// This imported chat, which had stopped, is started again with it.
    Retry(ImportedRow),
    /// Nothing: the imported chat is being started, or nobody can say yet whether this phone may do that.
    Nothing,
}

/// A Fonso as it was known last.
#[derive(Debug)]
pub(crate) struct Held {
    pub fonso: FonsoId,
    pub stands: Stands,
    /// The computer that the details are from.
    pub on: Option<ComputerKey>,
    pub details: Option<Details>,
    pub next: Option<Arc<NextModel>>,
    pub change_facts: Option<Arc<ChangeFacts>>,
    pub change: Change,
    /// Whether its chat was imported and hasn't started yet, by its row.
    pub import: ImportIs,
    /// The imported chat that the last choice was for, as long as nobody knows what came of it. Until then there's no other choice.
    pub retried: Option<ImportedRow>,
    /// The reading that finds that out while this Fonso's panel is closed. While the panel is open, its own reading does.
    pub check: Reading,
}

impl Held {
    pub fn new(fonso: FonsoId) -> Self {
        Self {
            fonso,
            stands: Stands::default(),
            on: None,
            details: None,
            next: None,
            change_facts: None,
            change: Change::None,
            import: ImportIs::NotSaid,
            retried: None,
            check: Reading::default(),
        }
    }

    /// What a choice would do. An import is only started again by what the row says: the details can be older.
    pub fn takes(&self) -> Takes {
        if self.retried.is_some() {
            return Takes::Nothing;
        }
        let in_details = self.details.as_ref().map(|its| &its.import);
        let (said, by_row) = match &self.import {
            ImportIs::NotSaid => (in_details.unwrap_or(&ImportIs::NotSaid), false),
            said => (said, true),
        };
        match (said, self.stands.retry) {
            (ImportIs::NotSaid | ImportIs::No, _) | (ImportIs::Stopped(_), Offered::No) => {
                Takes::Change
            }
            (ImportIs::Stopped(import), Offered::Yes) if by_row => Takes::Retry(import.clone()),
            (ImportIs::Stopped(_) | ImportIs::Starting, _) => Takes::Nothing,
        }
    }

    /// The try to start the imported chat has ended, and how the Fonso stands now has to say what came of it.
    pub fn needs_a_check(&self) -> bool {
        self.retried.is_some() && !matches!(self.change, Change::Out { .. })
    }

    /// The row says something else than the standstill for which the person chose. So what the computer did about it is known.
    pub fn row_has_gone_on(&self) -> bool {
        let stood = self.retried.clone().map(ImportIs::Stopped);
        stood.is_some_and(|stood| self.import != stood)
    }

    /// It's known what came of the last choice, and the card in the chat says it.
    pub fn is_settled(&mut self, orders: &mut Vec<Order>) {
        (self.change, self.retried) = (Change::None, None);
        self.check.ends(orders);
    }

    /// The session in which its details can be read.
    pub fn session_for_details(&self) -> Option<u64> {
        let stands = &self.stands;
        stands.session.filter(|_| stands.details == Offered::Yes)
    }

    /// The model that its computer has named last.
    pub fn model(&self) -> Option<&Choice> {
        self.details.as_ref()?.model.as_ref()
    }

    /// The choice that is checked in the list: nothing moves until a change is sent.
    pub fn checked(&self) -> Option<&Choice> {
        match &self.change {
            Change::Out { wish, .. } => Some(wish),
            Change::Done(wish) | Change::Lost { wish, .. } => Some(wish),
            Change::None | Change::NotKnown(_) | Change::Failed(_) => self.model(),
        }
    }

    /// Takes what the computer says now. The question for it has left after the last change had ended.
    pub fn hears(&mut self, details: Details) {
        if self.retried.is_some() {
            return self.hears_of_the_import(details);
        }
        let met = |wish: &Choice| {
            let model = details.model.as_ref();
            model.is_some_and(|model| wish.is_met_by(model))
        };
        self.change = match std::mem::take(&mut self.change) {
            // Somebody else may have chosen another one since. The line says it.
            Change::Done(_) => Change::None,
            Change::Lost { wish, was_told } if !met(&wish) && !was_told => Change::NotKnown(wish),
            Change::Lost { .. } => Change::None,
            Change::NotKnown(wish) if met(&wish) => Change::None,
            change => change,
        };
        self.details = Some(details);
    }

    fn hears_of_the_import(&mut self, details: Details) {
        // The details can be ahead of the row, which still shows the old standstill. Somebody has to go on looking then: after a second
        // failure the row can stay just as it was, and would never say that the person may choose again.
        let is_ahead = matches!(details.import, ImportIs::Starting | ImportIs::No);
        let is_under_way = is_ahead && !self.row_has_gone_on();
        if !matches!(self.change, Change::Out { .. }) && !is_under_way {
            let has_stopped = matches!(details.import, ImportIs::Stopped(_));
            // The speed was never asked for, so the computer can have any.
            let is_met = |wish: &Choice| {
                let model = details.model.as_ref();
                model.is_some_and(|its| {
                    its.is_model(&wish.provider, &wish.model) && its.variant == wish.variant
                })
            };
            self.retried = None;
            self.change = match std::mem::take(&mut self.change) {
                // It still stands there with the old model, and the lost try can still arrive.
                Change::Lost { wish, .. } if has_stopped && !is_met(&wish) => {
                    Change::NotKnown(wish)
                }
                _ => Change::None,
            };
        }
        self.details = Some(details);
    }

    /// The person has seen the panel and closes it. What it has told isn't told again.
    pub fn is_closed(&mut self) {
        self.change = match std::mem::take(&mut self.change) {
            Change::Failed(_) => Change::None,
            Change::NotKnown(wish) => Change::Lost {
                wish,
                was_told: true,
            },
            change => change,
        };
    }

    pub fn line(&self, names: &Names) -> Line {
        let Some(details) = &self.details else {
            return Line::NotKnown;
        };
        let next = self.next.as_deref();
        let Some(model) = &details.model else {
            let shown = next.map(|next| shown(&next.model, next.default_variant.as_ref(), names));
            return Line::Fixed(shown);
        };
        // While another model is on its way, the chat can speak of either.
        let is_settled = !details.waits()
            && !matches!(
                self.change,
                Change::Out { .. } | Change::Done(_) | Change::Lost { .. }
            );
        let next = next
            .filter(|next| is_settled && model.is_model(&next.model.provider, &next.model.model));
        let sent = next.and_then(|next| next.default_variant.as_ref());
        Line::Chosen(shown(model, sent, names))
    }

    /// The quiet line, as far as it isn't about what tells the model apart.
    pub fn below(&self) -> Option<Below> {
        Some(match &self.change {
            Change::Out { .. } | Change::Done(_) => Below::Changing,
            Change::Lost { .. } => Below::Checking,
            Change::NotKnown(_) => Below::NotChanged(NotChanged::NotKnown),
            Change::Failed(why) => Below::NotChanged(*why),
            Change::None if self.details.as_ref().is_some_and(Details::waits) => {
                Below::FromTheNextMessage
            }
            Change::None => return None,
        })
    }
}

/// `sent` is the effort that is sent when none was chosen.
pub(crate) fn shown(model: &Choice, sent: Option<&Arc<str>>, names: &Names) -> Shown {
    let speed = Speed::of(model.speed());
    Shown {
        provider: model.provider.clone(),
        model: model.model.clone(),
        name: names.model(&model.provider, &model.model),
        effort: model.variant.as_ref().or(sent).cloned(),
        speed: Some(speed).filter(|speed| *speed != Speed::Standard),
    }
}
