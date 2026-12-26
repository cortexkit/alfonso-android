//! Taking this phone off its account.
//!
//! The library asks the account's service for what has to be signed, has it signed, and sends it. No token goes along, so one that
//! has run out changes nothing. **A phone that has registered an approval key signs with that one,** and the person is asked for it
//! once. Any other phone signs with its own key, and nobody is asked. The service takes no other choice.

use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;
use cortexkit_fed_client::CredentialStore as _;
use cortexkit_fed_client::approvals::{
    ApprovalError, ApprovalKey, ApprovalSigner, OwnRemoval, P256PublicKey, SignerError,
};
use phone_core::{Leaving, Report};
use phone_devices::Private;
use tokio::sync::oneshot;

use crate::account::end_for;
use crate::computer::Shared;
use crate::enrolling::read_pending;
use crate::meanings;
use crate::record::{JoiningLine, Line};
use crate::signatures::small_and_right;

type Signed = Result<Vec<u8>, SignerError>;

/// The question for the signature, while the library waits for the answer.
#[derive(Default)]
pub(crate) struct ToSign(Mutex<Option<oneshot::Sender<Signed>>>);

impl ToSign {
    /// Hands over the end of Android's prompt. When nobody waits for one, it's thrown away.
    pub fn give(&self, end: Signed) {
        if let Some(asks) = self.replace(None) {
            let _ = asks.send(end);
        }
    }

    fn replace(&self, asks: Option<oneshot::Sender<Signed>>) -> Option<oneshot::Sender<Signed>> {
        let mut open = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::replace(&mut open, asks)
    }
}

/// Takes the phone off its account, and tells once how that has ended. Nothing on the phone is changed.
pub(crate) async fn leave(shared: &Shared) {
    let end = remove(shared).await;
    if let Err(ApprovalError::AppTooOld) = end {
        shared.was_answered(true);
    }
    // A signature that comes now belongs to nothing any more, least of all to the next try.
    shared.to_sign.replace(None);
    // An account that is being deleted is over for the phone, too, whatever it has asked for.
    let (Err(why) | Ok(OwnRemoval::Unconfirmed { cause: why })) = &end else {
        shared.note(Line::Joining(JoiningLine::Done("leave")));
        return shared.outlet.tell(Report::Left(Leaving::Gone));
    };
    // The library's texts are its own, and a refusal has a code of its own table.
    let word = why.to_string();
    shared.note(Line::Joining(JoiningLine::NotDone("leave", word)));
    if let ApprovalError::Terminal(reason) = why
        && let Some(end) = end_for(reason)
    {
        shared.account_over(end);
    }
    shared.outlet.tell(Report::Left(meanings::left(end)));
}

async fn remove(shared: &Shared) -> Result<OwnRemoval, ApprovalError> {
    let read = shared.with_store(|store| {
        if let Some((account, _)) = store.account_pin().map_err(|_| ())? {
            return Ok(Some((account, store.approval_key().map_err(|_| ())?)));
        }
        // An approved enrollment may not have installed an account pin. Its device key is enough to leave.
        let pending = read_pending(store).map_err(|_| ())?;
        Ok::<_, ()>(pending.map(|pending| (pending.enrollment.account, None)))
    });
    let Some(Ok(target)) = read.await else {
        // Which key has to sign can't be read just now. Nothing was asked, and trying again is right.
        return Err(ApprovalError::Transport);
    };
    let Some((account, registration)) = target else {
        // There's no account to leave.
        return Ok(OwnRemoval::Removed);
    };
    let keys = shared.keys().await.ok_or(ApprovalError::DeviceKey)?;
    let client = shared.approvals.client(&shared.service, keys)?;
    let Some(registration) = registration else {
        return client.remove_this_device(&account, &*keys.pair, None).await;
    };
    let key = (registration.validate()).map_err(|_| ApprovalError::InvalidRegistration)?;
    let approval = ApprovalKey {
        registration: &registration,
        signer: &Signer { shared, key },
    };
    client
        .remove_this_device(&account, &*keys.pair, Some(approval))
        .await
}

/// Asks Android for the signature, by way of the work loop.
struct Signer<'a> {
    shared: &'a Shared,
    key: P256PublicKey,
}

#[async_trait]
impl ApprovalSigner for Signer<'_> {
    async fn sign(&self, message: &[u8]) -> Signed {
        let (give, given) = oneshot::channel();
        self.shared.to_sign.replace(Some(give));
        let message_to_sign = Private(message.to_vec());
        (self.shared.outlet).tell(Report::LeavingToSign(message_to_sign));
        let signature = given.await.unwrap_or(Err(SignerError::Cancelled))?;
        // A wrong one would only be refused, by the library or by the service. Here it doesn't get as far.
        small_and_right(&signature, message, &self.key).ok_or(SignerError::Failed)
    }
}
