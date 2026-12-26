//! Opens the seal, and finds out which computer it comes from.

use cortexkit_push_seal::{
    OpenError, PresharedSecret, SECRET_LEN, VERSION_AUTH, VERSION_AUTH_PSK, envelope_header,
    open_auth, open_auth_psk,
};
use phone_merge::ComputerKey;
use phone_store::{AlertStore, Error, OpenKey, Sender, Zeroizing};
use serde_json::{Map, Value};

use crate::NotOpened;

/// The members of a sealed text.
pub(crate) type Text = Map<String, Value>;

/// Opens an envelope with the phone's keys and those keys of the paired computers that it names.
///
/// What comes back was sealed by one of the computers that come back with it. The key proves that, whatever the text
/// says.
///
/// The envelope says itself whether a secret belongs to it, and it's opened in that way or not at all. **Nothing here changes a key or a
/// secret, whatever arrives:** the account's service hands the envelopes on, and could send anything.
pub(crate) fn open(
    store: &AlertStore,
    envelope: Option<Vec<u8>>,
    key: Option<&OpenKey>,
) -> Result<(Text, Vec<Sender>), NotOpened> {
    let envelope = envelope.ok_or(NotOpened::NoEnvelope)?;
    let header = envelope_header(&envelope).map_err(|error| match error {
        OpenError::UnknownVersion { .. } => NotOpened::OtherEnvelope,
        _ => NotOpened::NoEnvelope,
    })?;
    let with_secret = match header.version {
        VERSION_AUTH => false,
        VERSION_AUTH_PSK => true,
        // The first version proves nothing about who has sealed it: the phone's public key is enough to make one.
        _ => return Err(NotOpened::OtherEnvelope),
    };
    let key_id = header.key_id.ok_or(NotOpened::OtherEnvelope)?;
    // This needs only the public ID, so a locked phone can still drop an alert from a removed sender.
    if store.sender_was_removed(key_id).unwrap_or(false) {
        return Err(NotOpened::RemovedSender);
    }
    let key = key.ok_or(NotOpened::NoKey)?;
    let phone_keys = store.phone_keys(key).map_err(|error| match error {
        Error::SealBroken => NotOpened::NoKey,
        error => NotOpened::File(error),
    })?;
    if phone_keys.is_empty() {
        return Err(NotOpened::NoKey);
    }
    let senders = store.senders(key_id).map_err(NotOpened::File)?;
    if senders.is_empty() {
        return Err(NotOpened::UnknownSender);
    }
    if with_secret {
        return open_with_secret(store, &envelope, key, &phone_keys, senders);
    }
    let mut tried: Vec<[u8; 32]> = Vec::new();
    for sender in &senders {
        if tried.contains(&sender.key) {
            continue;
        }
        let sender_key = sender.key;
        tried.push(sender_key);
        for phone_key in &phone_keys {
            if let Ok(text) = open_auth(phone_key, &sender_key, &envelope) {
                let mut senders = senders;
                senders.retain(|sender| sender.key == sender_key);
                return Ok((read(&Zeroizing::new(text))?, senders));
            }
        }
    }
    Err(NotOpened::Broken)
}

/// The same for an envelope that is sealed with a secret, too.
///
/// Two computers have the same key when one was restored from the other's backup, and each has the secret that it has named to this phone
/// itself. So each is tried with its own, and only those with the one that fits can have sealed it.
fn open_with_secret(
    store: &AlertStore,
    envelope: &[u8],
    key: &OpenKey,
    phone_keys: &[Zeroizing<Vec<u8>>],
    senders: Vec<Sender>,
) -> Result<(Text, Vec<Sender>), NotOpened> {
    let mut with_secrets = Vec::with_capacity(senders.len());
    for sender in senders {
        let secrets = store.secrets_of(key, &sender.computer, &sender.key);
        let secrets = secrets.map_err(NotOpened::File)?;
        let secrets: Vec<PresharedSecret> = secrets.iter().filter_map(|its| shared(its)).collect();
        with_secrets.push((sender, secrets));
    }
    for (sender, secrets) in &with_secrets {
        for secret in secrets {
            for phone_key in phone_keys {
                let Ok(text) = open_auth_psk(phone_key, &sender.key, secret, envelope) else {
                    continue;
                };
                let text = Zeroizing::new(text);
                let fits = |its: &(Sender, Vec<PresharedSecret>)| {
                    its.0.key == sender.key
                        && its.1.iter().any(|its| its.as_bytes() == secret.as_bytes())
                };
                let senders = with_secrets.iter().filter(|its| fits(its));
                return Ok((read(&text)?, senders.map(|(its, _)| its.clone()).collect()));
            }
        }
    }
    match with_secrets.iter().any(|(_, secrets)| secrets.is_empty()) {
        true => Err(NotOpened::NoSecret),
        false => Err(NotOpened::Broken),
    }
}

/// The secret in the form that the seal wants. It's wiped when it's dropped.
pub(crate) fn shared(bytes: &[u8]) -> Option<PresharedSecret> {
    let bytes: &[u8; SECRET_LEN] = bytes.try_into().ok()?;
    Some(PresharedSecret::from_bytes(bytes))
}

fn read(text: &[u8]) -> Result<Text, NotOpened> {
    match serde_json::from_slice(text) {
        Ok(Value::Object(text)) => Ok(text),
        _ => Err(NotOpened::NoText),
    }
}

/// Those of the computers that the text can come from by what it says itself. Usually there's one key for one computer,
/// and then the text can only agree with it. A computer that was restored from another one's backup has the same key.
pub(crate) fn who_agrees(senders: &[Sender], text: &Text) -> Result<Vec<ComputerKey>, NotOpened> {
    let mut agree: Vec<&Sender> = senders.iter().collect();
    if let Some(named) = text.get("machineId").and_then(Value::as_str) {
        let is_named = |sender: &&Sender| {
            (sender.machine.as_deref()).is_some_and(|machine| machine.eq_ignore_ascii_case(named))
        };
        if agree.iter().any(is_named) {
            agree.retain(is_named);
        } else {
            // One whose name isn't known yet can be the one.
            agree.retain(|sender| sender.machine.is_none());
        }
    }
    if let Some(named) = text.get("computer").and_then(Value::as_str) {
        agree.retain(|sender| sender.computer.as_str().eq_ignore_ascii_case(named));
    }
    if agree.is_empty() {
        return Err(NotOpened::OtherComputer);
    }
    Ok(agree.into_iter().map(|it| it.computer.clone()).collect())
}
