//! The account's signed notices about devices, links and the deletion of the account.

use cortexkit_fed_client::account_deletion::DeletionView;
use fed_core::rdv::{NoticeFamily, SignedPayload};

use crate::facts::{CardId, Kind};

/// Names one state of one notice. The same notice comes again with a higher version when something has changed.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Mark {
    /// The notice's id.
    pub notice_id: String,
    /// The version of the request that it's about.
    pub version: u64,
}

/// A notice, as much of it as counts here.
///
/// **It's a hint to read the lists, and nothing more:** no card is made of it, and none goes because of it. What it says about
/// an end is kept only to tell *how* a card has ended, once the lists say that it doesn't wait any more.
///
/// The one exception is the deletion of the account. That it waits, and that it was cancelled, counts at once: whoever can't reach the
/// account just then has to know it all the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub(crate) mark: Mark,
    pub(crate) id: CardId,
    pub(crate) says: Says,
}

/// What a notice says about its request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Says {
    Waits,
    /// The account is going to be deleted. This is how that stood when it was asked for.
    Deletes(Box<DeletionView>),
    /// It has ended in this state.
    Ended(String),
}

impl Notice {
    /// Reads a notice that the library has verified. `None` for everything that isn't about a device, a removal, a link or the
    /// deletion of the account.
    pub fn read(payload: &SignedPayload) -> Option<Self> {
        let context = payload.notice_context()?;
        let kind = match context.family {
            NoticeFamily::Approval => Kind::Device,
            NoticeFamily::Removal => Kind::Removal,
            NoticeFamily::Merge => Kind::Link,
            NoticeFamily::AccountDeletion => Kind::Deletion,
        };
        let says = match payload {
            SignedPayload::DeviceApprovalPending(_)
            | SignedPayload::DeviceRemovalPending(_)
            | SignedPayload::DeviceMergePending(_) => Says::Waits,
            SignedPayload::AccountDeletionPending(notice) => {
                Says::Deletes(Box::new(notice.deletion.clone()))
            }
            SignedPayload::AccountDeletionResolved(notice) => Says::Ended(notice.state.clone()),
            SignedPayload::DeviceApprovalResolved(notice) => Says::Ended(notice.state.clone()),
            SignedPayload::DeviceRemovalResolved(notice) => Says::Ended(notice.state.clone()),
            SignedPayload::DeviceMergeResolved(notice) => Says::Ended(notice.state.clone()),
            _ => return None,
        };
        Some(Self {
            mark: Mark {
                notice_id: context.notice_id.to_owned(),
                version: context.state_version.parse().ok()?,
            },
            id: CardId {
                kind,
                id: context.operation_id.to_owned(),
            },
            says,
        })
    }

    /// Its mark.
    pub fn mark(&self) -> &Mark {
        &self.mark
    }
}
