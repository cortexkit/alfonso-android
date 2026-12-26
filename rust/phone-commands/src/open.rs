//! The open chat: which commands it has, what stands in its field, and its card.

use crate::card::{Card, Heard};
use crate::events::{Ask, AskId, Came, Chat, Millis, Order};
use crate::limits::READING;
use crate::list::wanted;
use crate::turn::Turn;
use crate::wire::{
    Command, DETAILS, LIST, SERVICE, Subject, details_params, list_params, read_list,
};

#[derive(Debug)]
pub(crate) struct Open {
    pub chat: Chat,
    /// The chat itself has everything, so something else may be read.
    pub is_quiet: bool,
    pub offers: Offers,
    /// Something has happened since the last try to read the commands, so another one makes sense.
    pub may_ask: bool,
    pub draft: Draft,
    pub card: Option<Card>,
    pub heard: Option<Heard>,
}

#[derive(Debug, Default)]
pub(crate) struct Draft {
    pub text: String,
    pub has_more: bool,
}

/// What the chat offers.
#[derive(Debug)]
pub(crate) enum Offers {
    /// It has to be read, and what it's about may be known already.
    NotKnown(Option<Subject>),
    Asked {
        id: AskId,
        until: Millis,
        /// Without it, this is the question for it.
        subject: Option<Subject>,
    },
    Known(Subject, Vec<Command>),
    /// The computer names nothing that commands could be about.
    Nothing,
}

impl Open {
    pub fn new(chat: Chat) -> Self {
        Self {
            chat,
            is_quiet: false,
            offers: Offers::NotKnown(None),
            may_ask: true,
            draft: Draft::default(),
            card: None,
            heard: None,
        }
    }

    pub fn commands(&self) -> &[Command] {
        match &self.offers {
            Offers::Known(_, commands) => commands,
            _ => &[],
        }
    }

    pub fn forget_question(&mut self, turn: &mut Turn) {
        if let Offers::Asked { id, .. } = self.offers {
            turn.act(Order::Forget(id));
            self.offers = Offers::NotKnown(None);
        }
    }

    pub fn waits_for(&self, ask: AskId) -> bool {
        matches!(self.offers, Offers::Asked { id, .. } if id == ask)
    }

    pub fn heard(&mut self, came: Came) {
        let before = std::mem::replace(&mut self.offers, Offers::NotKnown(None));
        let Offers::Asked { subject, .. } = before else {
            self.offers = before;
            return;
        };
        self.offers = match (came, subject) {
            (Came::Answer(body), None) => match Subject::read(&body) {
                Some(subject) => {
                    self.may_ask = true;
                    Offers::NotKnown(Some(subject))
                }
                None => Offers::Nothing,
            },
            (Came::Answer(body), Some(subject)) => match read_list(&body) {
                Some(commands) => Offers::Known(subject, commands),
                None => Offers::NotKnown(Some(subject)),
            },
            // The next connection or the next `/` tries it again.
            (Came::Refused { .. } | Came::Nothing, subject) => Offers::NotKnown(subject),
        };
    }

    pub fn settle(&mut self, is_here: bool, in_front: bool, turn: &mut Turn) {
        self.asks_when_due(is_here, in_front, turn);
        // Only now, so that what was just asked for has a moment at which it ends, too.
        if let Offers::Asked { id, until, .. } = self.offers
            && turn.is_overdue(until)
        {
            turn.act(Order::Forget(id));
            self.heard(Came::Nothing);
        }
    }

    fn asks_when_due(&mut self, is_here: bool, in_front: bool, turn: &mut Turn) {
        // Whoever types a `/` waits for the list, also while the chat is still coming.
        let is_wanted = self.is_quiet || wanted(&self.draft.text).is_some();
        if !(is_here && in_front && is_wanted && self.may_ask) {
            return;
        }
        let Offers::NotKnown(subject) = &mut self.offers else {
            return;
        };
        let subject = subject.take();
        self.may_ask = false;
        let id = turn.ask_number();
        let (operation, params) = match &subject {
            None => (DETAILS, details_params(&self.chat)),
            Some(subject) => (LIST, list_params(subject)),
        };
        turn.act(Order::Ask(Ask {
            id,
            computer: self.chat.computer.clone(),
            service: SERVICE,
            operation,
            params,
        }));
        self.offers = Offers::Asked {
            id,
            until: turn.after(READING),
            subject,
        };
    }
}
