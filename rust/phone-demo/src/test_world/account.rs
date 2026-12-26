//! The account's service, as far as it's about approvals: no device ever wants to join and none is removed, but "Set up approvals"
//! works.

use cortexkit_fed_client::approvals::ApprovalError;
use phone_core::phone_devices::{
    Action, CallId, Event, P256PublicKey, PhoneRegistration, Private, SignerError,
};
use phone_core::{LibraryStore, Report};

use crate::account::nothing_waits;

/// The account's own names, which nobody sees.
const ACCOUNT: &str = "01ARZ3NDEKTSV4RRFFQ69G5FA1";
const KEY: &str = "01ARZ3NDEKTSV4RRFFQ69G5FA2";

/// What is under way at the service.
#[derive(Default)]
pub(crate) struct AccountService {
    /// The key that the phone wants to register, until its signature is there.
    registering: Option<(CallId, P256PublicKey)>,
}

impl AccountService {
    /// Does what the core wants, and returns what comes of it.
    pub fn take(&mut self, action: Action, library: Option<&LibraryStore>) -> Option<Report> {
        let event = match action {
            Action::Register(call, key) => {
                self.registering = Some((call, key));
                let message = Private(b"what the service wants signed".to_vec());
                return Some(Report::SignatureWanted { call, message });
            }
            Action::GiveSignature(call, Private(signature)) => {
                let (_, key) = self.registering.take_if(|(its, _)| *its == call)?;
                Event::Registered(call, registration(signature, &key, library))
            }
            Action::Abandon(call) => {
                self.registering.take_if(|(its, _)| *its == call);
                return None;
            }
            other => return nothing_waits(other),
        };
        Some(Report::Devices(event))
    }
}

fn registration(
    signature: Result<Vec<u8>, SignerError>,
    key: &P256PublicKey,
    library: Option<&LibraryStore>,
) -> Result<Box<PhoneRegistration>, ApprovalError> {
    signature.map_err(ApprovalError::Signer)?;
    let device = library.and_then(|library| library.own_device_id().ok().flatten());
    Ok(Box::new(PhoneRegistration {
        account: ACCOUNT.into(),
        lifecycle_generation: "1".into(),
        device_id: device.ok_or(ApprovalError::Transport)?,
        approval_generation: "1".into(),
        phone_key_id: KEY.into(),
        p256_pubkey_hex: key.to_hex(),
    }))
}
