//! The hires that the person has pressed for. `phone_changes` decides when one goes out, again and again with the same bytes; here are its
//! lines on the storage, and how each stands for the facts of the features.

use phone_changes::{ComputerId, Event, Hire, HireLine, StorageTrouble};
use phone_feature::{HireRequest, OpenHires};
use phone_store::{Error, KeptHire};
use phone_views::{ComputerKey, Now};

use super::{Do, Doing, TapNumber};
use crate::kotlin::CommandId;
use crate::storing::Job;

impl Doing {
    /// See [`Facts::hires`](phone_feature::Facts::hires).
    pub fn hires(&self) -> &OpenHires {
        &self.hires
    }

    pub fn hires_a_fonso(&mut self, hire: HireRequest, now: Now) {
        // The page of a computer that has just gone ends without it.
        let Some(number) = self.number_of(&hire.computer) else {
            return;
        };
        let id = TapNumber(self.ids.next());
        self.hires.begins(id.0, hire.clone());
        let hire = Hire {
            key: hire.key,
            computer: ComputerId(number),
            params: hire.params,
            standing: hire.standing,
            instead_of: hire.instead_of,
        };
        let again = false;
        self.tell_changes(Event::Hire { id, again, hire }, None, now);
    }

    /// The person is signing out, so nothing goes any more. If they stay after all, the page says that nothing has left.
    pub fn hires_nobody(&mut self, hire: &HireRequest) {
        self.hires.not_stored(hire);
    }

    pub fn hires_again(&mut self, key: String, now: Now) {
        self.tell_changes(Event::HireAgain(key), None, now);
    }

    pub fn hire_was_seen(&mut self, key: String, now: Now) {
        self.hires.was_seen(&key);
        self.tell_changes(Event::HireSeen(key), None, now);
    }

    // The storage

    /// `command` waits for the word that it's written.
    pub(super) fn keeps_a_hire(
        &mut self,
        command: Option<CommandId>,
        line: HireLine,
        instead_of: Option<String>,
        now: Now,
    ) {
        if let Some(old) = &instead_of {
            self.hires.is_gone(old);
        }
        match (self.key_of(line.computer.0), command) {
            (Some(computer), _) => self.act(Do::Job(Job::KeepHire {
                command,
                key: line.key,
                computer,
                content: line.content.into_bytes().into(),
                instead_of,
            })),
            (None, Some(command)) => {
                let trouble = StorageTrouble::Other;
                let event = Event::HireNotStored(TapNumber(command), trouble);
                self.tell_changes(event, None, now);
            }
            (None, None) => {}
        }
    }

    pub fn hire_was_kept(&mut self, command: CommandId, kept: Result<(), Error>, now: Now) {
        let command = TapNumber(command);
        let event = match kept {
            Ok(()) => Event::HireStored(command),
            Err(Error::Full) => Event::HireNotStored(command, StorageTrouble::Full),
            Err(_) => Event::HireNotStored(command, StorageTrouble::Other),
        };
        self.tell_changes(event, None, now);
    }

    /// Always asked of the storage, also for a computer that isn't paired any more: the line may have been written after the storage had
    /// deleted everything of that one.
    pub(super) fn forgets_a_hire(&mut self, key: String) {
        self.hires.is_gone(&key);
        self.act(Do::Job(Job::ForgetHire(key)));
    }

    /// These lines were on the storage when the app started. From here on the features may hire.
    pub(super) fn hires_were_found(&mut self, found: Vec<KeptHire>, now: Now) {
        let mut lines = Vec::new();
        for kept in found {
            let content = kept.content.as_ref();
            let content = content.and_then(|its| std::str::from_utf8(its).ok());
            match self.number_of(&kept.computer) {
                Some(number) => lines.push(HireLine {
                    key: kept.key,
                    computer: ComputerId(number),
                    // One that can't be read any more can't go out either, so `phone_changes` deletes it.
                    content: content.unwrap_or_default().to_owned(),
                }),
                None => self.forgets_a_hire(kept.key),
            }
        }
        self.tell_changes(Event::HiresFound(lines), None, now);
        self.hires.are_known();
    }

    pub(super) fn hires_lose_a_computer(&mut self) {
        let computers = &self.computers;
        let is_paired = |key: &ComputerKey| computers.iter().any(|(_, its)| its == key);
        self.hires.are_paired(is_paired);
    }
}
