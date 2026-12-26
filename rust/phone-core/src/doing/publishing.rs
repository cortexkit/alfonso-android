//! What the person has signed on the page of the permissions, on its way to one computer, which passes it on to the others.
//!
//! The page knows what the records mean, and `phone_changes` when they go. **It sends the same bytes until the computer has said
//! something about them,** also after a start of the app. Here the two meet the storage and the numbers of the computers. "The chain"
//! below is that part of `phone_changes`: from the line on the storage to the last word about the records.
//!
//! | From | To | Rule |
//! |---|---|---|
//! | the page: a signature was given | the chain | |
//! | the chain's line | the storage, sealed | it's there before the first byte leaves |
//! | the storage's lines at the start | the chain, and by it the page | |
//! | every state of the chain | the page | also when nobody has it open |

use std::collections::BTreeSet;

use phone_changes::{ComputerId, Event, Records, RecordsLine, RecordsState, StorageTrouble};
use phone_permissions::Publish;
use phone_store::{Error, SignedRecords};
use phone_views::{ComputerKey, Now};

use super::{Do, Doing, Number};
use crate::storing::Job;

/// The records on their way, each with its computer and what the page knows them by.
#[derive(Default)]
pub(super) struct Publishing {
    under_way: BTreeSet<(Number, String)>,
}

impl Publishing {
    /// The computers that have to hear of something.
    pub fn under_way(&self) -> impl Iterator<Item = Number> {
        self.under_way.iter().map(|(number, _)| *number)
    }
}

impl Doing {
    /// The person has signed. From here on the chain has it.
    pub(super) fn publishes(&mut self, publish: Publish, now: Now) {
        let Publish {
            computer,
            ids,
            params,
            about,
            deliver_until_ms,
        } = publish;
        let Some(number) = self.number_of(&computer) else {
            // It was unpaired while the person had the finger on the sensor.
            return self.act(Do::Published(computer, about, RecordsState::NotSent));
        };
        // The moment is one by the computer's clock, and the chain counts on the phone's.
        let clock = self.clock_of(number);
        let ahead = clock.map_or(0, |clock| {
            clock.saturating_add(now.steady).saturating_sub(now.real)
        });
        self.publishing.under_way.insert((number, about.clone()));
        let records = Records {
            computer: ComputerId(number),
            ids,
            params,
            about,
            until: deliver_until_ms.saturating_sub(ahead),
        };
        self.tell_changes(Event::Publish(records), None, now);
    }

    pub(super) fn records_stand(
        &mut self,
        computer: ComputerId,
        about: String,
        state: RecordsState,
    ) {
        let its = (computer.0, about.clone());
        match state {
            RecordsState::UnderWay | RecordsState::Unsure => {
                self.publishing.under_way.insert(its);
            }
            _ => {
                self.publishing.under_way.remove(&its);
            }
        }
        // The page forgets everything of a computer that isn't paired any more.
        if let Some(key) = self.key_of(computer.0) {
            self.act(Do::Published(key, about, state));
        }
    }

    // The storage

    pub(super) fn keeps_records(&mut self, line: RecordsLine, now: Now) {
        let RecordsLine {
            computer,
            key,
            content,
        } = line;
        match self.key_of(computer.0) {
            Some(its) => {
                let content = content.into_bytes().into();
                self.act(Do::Job(Job::KeepRecords(its, key, content)));
            }
            None => {
                let event = Event::RecordsNotStored(computer, key, StorageTrouble::Other);
                self.tell_changes(event, None, now);
            }
        }
    }

    pub fn records_were_kept(
        &mut self,
        computer: &ComputerKey,
        key: String,
        kept: Result<(), Error>,
        now: Now,
    ) {
        // Without the computer nobody waits for it any more.
        let Some(number) = self.number_of(computer).map(ComputerId) else {
            return;
        };
        let event = match kept {
            Ok(()) => Event::RecordsStored(number, key),
            Err(Error::Full) => Event::RecordsNotStored(number, key, StorageTrouble::Full),
            Err(_) => Event::RecordsNotStored(number, key, StorageTrouble::Other),
        };
        self.tell_changes(event, None, now);
    }

    /// Always asked of the storage, also for a computer that isn't paired any more: the line may have been written after the storage
    /// had deleted everything of that one.
    pub(super) fn forgets_records(&mut self, computer: ComputerId, key: String) {
        if let Some(its) = self.vaults.was_paired(computer.0) {
            self.act(Do::Job(Job::ForgetRecords(its.clone(), key)));
        }
    }

    /// These lines were on the storage when the app started. They may have gone out.
    pub(super) fn records_were_found(&mut self, found: Vec<SignedRecords>, now: Now) {
        let lines = found.into_iter().filter_map(|line| {
            let text = line.content.and_then(|content| {
                let text = std::str::from_utf8(&content);
                text.ok().map(str::to_owned)
            });
            Some(RecordsLine {
                computer: ComputerId(self.number_of(&line.computer)?),
                key: line.key,
                content: text.unwrap_or_default(),
            })
        });
        let lines = lines.collect();
        self.tell_changes(Event::RecordsFound(lines), None, now);
    }
}
