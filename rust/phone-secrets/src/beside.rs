//! The lists of the other computers, beside the one of the vault that the page lives from.
//!
//! A secret that is kept on one computer only stands in that computer's list and in no other. Without it the page would lose the
//! secret at the moment at which somebody keeps it there, and there would be no way back. So the page reads the other lists,
//! too, and takes **only what is kept there alone**. Everything else on them is the business of the page's own vault, also when
//! two lists differ for a while.
//!
//! A whole list still says what became of a change at its vault, before the rest of it is put away.

use phone_merge::{ComputerKey, Millis};

use crate::{
    home::{Kept, Said},
    list::List,
    orders::CallId,
    secrets::{For, Heard, Held, Lane, Secrets, empty},
    why::Why,
    wire::Unexpected,
};

/// What is known of one computer's list while the page lives from another one's.
#[derive(Debug, Default)]
pub(crate) struct Beside {
    /// Only what is kept there alone.
    pub held: Option<Held>,
    /// Its last reading has brought nothing.
    pub is_silent: bool,
    /// Somebody looks at the page, and it hasn't been read for that yet.
    pub is_wanted: bool,
    /// The newest reading that has begun, and the newest one that has ended.
    pub asked: u64,
    pub heard: u64,
}

impl Beside {
    /// A reading that was asked for later than this is still out.
    pub fn is_read_after(&self, after: u64) -> bool {
        self.asked > self.heard && self.asked > after
    }

    pub fn was_asked_again(&mut self, id: CallId) {
        self.asked = id.0;
    }
}

impl Secrets {
    /// Whether the page shows what is kept on this computer alone. An older vault only passes on the list of the one that keeps
    /// the secrets for all, so its list says nothing new.
    pub(crate) fn is_beside(&self, lane: &Lane) -> bool {
        matches!(
            self.kept,
            Some(Kept::At {
                everywhere: true,
                ..
            })
        ) && self.vault.as_ref() != Some(&lane.computer.key)
            && lane.computer.keeps_secrets != Some(false)
            && matches!(
                lane.said,
                Some(Said::Everywhere | Said::NoAnswer | Said::CantTell)
            )
    }

    /// Whether it answers.
    pub(crate) fn is_there(&self, lane: &Lane) -> bool {
        lane.is_here && !lane.beside.is_silent && lane.said == Some(Said::Everywhere)
    }

    /// Every other computer whose list is known.
    pub(crate) fn others_with_lists(&self) -> impl Iterator<Item = (&Lane, &Held)> {
        (self.lanes.iter())
            .filter(|lane| self.is_beside(lane))
            .filter_map(|lane| Some((lane, lane.beside.held.as_ref()?)))
    }

    /// The list of a vault from which something stands on the page.
    pub(crate) fn list_of(&self, vault: &ComputerKey) -> Option<(&Lane, &List)> {
        let lane = self.lane(vault)?;
        let held = match self.vault.as_ref() == Some(vault) {
            true => self.held.as_ref(),
            false => (lane.beside.held.as_ref()).filter(|_| self.is_beside(lane)),
        };
        Some((lane, &held?.list))
    }

    /// The same, if something can be changed there now.
    pub(crate) fn changeable_at(&self, vault: &ComputerKey) -> Option<(&Lane, &List)> {
        self.change_list_at(vault).ok()
    }

    /// Re-reading a held list takes nothing away from its cards. A first read matters only if there's no list to act on.
    pub(crate) fn change_list_at(
        &self,
        vault: &ComputerKey,
    ) -> Result<(&Lane, &List), crate::ChangeBlocked> {
        use crate::ChangeBlocked::*;

        let lane = self.lane(vault).ok_or(NotOffered)?;
        if let Some(why) = lane.no_changes {
            return Err(NoChanges(why));
        }
        let is_the_page = self.vault.as_ref() == Some(vault);
        if (is_the_page || self.is_there(lane))
            && let Some(held) = self.list_of(vault)
        {
            return Ok(held);
        }
        if !lane.is_here || lane.beside.is_silent || lane.said == Some(Said::NoAnswer) {
            return Err(NoAnswer);
        }
        let is_first_read = if is_the_page {
            self.held.is_none() && self.is_reading() && self.trouble.is_none()
        } else {
            lane.beside.held.is_none() && lane.beside.is_read_after(0)
        };
        Err(if is_first_read { Reading } else { NotKnownYet })
    }

    /// Reads the list of another computer once more.
    pub(crate) fn ask_beside(&mut self, computer: &ComputerKey) {
        if self.lane(computer).is_none() {
            return;
        }
        let id = self.call(computer, "secret.list", empty(), For::Beside);
        if let Some(lane) = self.lane_mut(computer) {
            lane.beside.asked = id.0;
            lane.beside.is_wanted = false;
        }
    }

    /// Reads all of them for somebody who has just opened the page, each as soon as it's known that it's one of those.
    pub(crate) fn ask_those_beside(&mut self) {
        if !self.is_open {
            return;
        }
        let which: Vec<ComputerKey> = (self.lanes.iter())
            .filter(|lane| lane.beside.is_wanted && lane.is_here)
            .filter(|lane| lane.said == Some(Said::Everywhere) && self.is_beside(lane))
            .map(|lane| lane.computer.key.clone())
            .collect();
        for computer in &which {
            self.ask_beside(computer);
        }
    }

    /// After a change at this vault: its list, and that of the page.
    pub(crate) fn read_after_a_change(&mut self, vault: &ComputerKey) {
        if self.vault.as_ref() != Some(vault) {
            self.ask_beside(vault);
        }
        self.ask_list();
    }

    pub(crate) fn has_list_beside(
        &mut self,
        call: CallId,
        computer: &ComputerKey,
        heard: &Heard<'_>,
        now: Millis,
        unexpected: &mut Option<Unexpected>,
    ) {
        let Some(lane) = self.lane_mut(computer) else {
            return;
        };
        if call.0 <= lane.beside.heard {
            return;
        }
        let list = match heard {
            Heard::Done(raw) => List::read(raw).map_err(|why| {
                *unexpected = Some(why);
                Why::NoAnswer
            }),
            heard => Err(heard.why()),
        };
        // One that has failed says nothing while a later one is out.
        if list.is_err() && call.0 < lane.beside.asked {
            return;
        }
        lane.beside.heard = call.0;
        lane.beside.is_silent = list.is_err();
        match list {
            Err(why) => self.keeps_werent_told(computer, call.0, &why),
            Ok(list) => {
                self.settle(computer, &list, call.0);
                let held = list.is_shared.then(|| Held {
                    list: list.only_here(),
                    checked_at: now,
                });
                if let Some(lane) = self.lane_mut(computer) {
                    lane.beside.held = held;
                }
                self.look_at_sheet();
            }
        }
    }
}
