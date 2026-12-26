//! `push.sender_keys` and `push.sender_key_ack`: the keys that a computer signs its alerts with.
//!
//! A phone can open an alert only with the key of the computer that has sealed it. So it asks each computer for its keys,
//! keeps them, and says which ones it has. From then on the computer seals for this phone with one of those.
//!
//! In the same acknowledgement the phone names its own key, to which the computer seals. A computer that hasn't heard it asks the
//! account's service, and whoever controlled that could name another key and read every alert.

use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::answer::{Unexpected, body, object};

/// The operation that names a computer's keys. It takes no parameters, so they are `{}`.
pub const SENDER_KEYS: &str = "push.sender_keys";

/// The operation that tells a computer which of its keys this phone has. Its parameters are those of
/// [`acknowledged_keys`].
pub const SENDER_KEY_ACK: &str = "push.sender_key_ack";

/// A key's short id has this many hex digits, and the key itself so many.
const ID_DIGITS: usize = 16;
const KEY_DIGITS: usize = 64;

open_words! {
    /// Where a computer is with one of its keys. It decides nothing here: an alert can come with any key that is named.
    SenderKeyState {
        /// It signs with this one.
        Current => "current",
        /// It doesn't sign with this one any more for a phone that has the current one.
        Retiring => "retiring",
    }
}

open_words! {
    /// The code with which a computer refuses one of the two operations. All of them leave the keys that the phone has
    /// untouched.
    SenderKeyRefusal {
        /// It can't read its own keys at the moment. That doesn't mean that it has none.
        Unavailable => "sender_keys_unavailable",
        /// The phone has named a key that the computer doesn't have any more. The earlier acknowledgement stands, and the
        /// keys have to be read once more.
        UnknownKey => "unknown_sender_key",
    }
}

/// A key that a computer signs its alerts with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SenderKey {
    /// Its short id, which an alert names: 16 hex digits.
    pub id: String,
    /// The public key: 64 hex digits. Whether the id belongs to it is found out where it's kept, in `phone-alerts`.
    pub public_key: String,
    /// Where the computer is with it, if it says so.
    pub state: Option<SenderKeyState>,
}

/// The answer of `push.sender_keys`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedSenderKeys {
    /// The computer's keys. There is one at least.
    pub keys: Vec<SenderKey>,
    /// Whether an acknowledgement may name the phone's own key. An older computer refuses one that does.
    pub takes_seal_key: bool,
    /// Whether it may name the secrets that the phone has. Without that, the computer seals with none.
    pub takes_secret_ids: bool,
}

/// The words in `ack_members` for the phone's own key, and for the secrets.
const SEAL_KEY: &str = "sealKey";
const SECRET_IDS: &str = "secretIds";

/// Reads the answer of `push.sender_keys`.
///
/// It's read as a whole or not at all, unlike the lists of this crate. With half of the keys the phone would acknowledge
/// half of them as if they were all, and nobody would ever see that the others are missing. An empty list counts as one
/// that can't be read, too: a computer always has a key, and says so with a refusal when it can't get at it.
///
/// `ack_members` is different: a word that isn't known there means something that this app can't send, so it says nothing. When
/// `ack_members` is missing or isn't a list, it counts as an empty one.
pub fn read_sender_keys(bytes: &[u8]) -> Result<NamedSenderKeys, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        keys: Vec<&'a RawValue>,
        #[serde(default)]
        ack_members: Value,
    }
    let wire: Wire<'_> = object(body(bytes)?).map_err(Unexpected::new)?;
    if wire.keys.is_empty() {
        return Err(Unexpected::new("no key at all"));
    }
    let keys = (wire.keys.into_iter())
        .map(|key| read_key(key).map_err(Unexpected::new))
        .collect::<Result<_, _>>()?;
    let members = wire.ack_members.as_array();
    let has = |word: &str| members.is_some_and(|all| all.iter().any(|member| member == word));
    Ok(NamedSenderKeys {
        keys,
        takes_seal_key: has(SEAL_KEY),
        takes_secret_ids: has(SECRET_IDS),
    })
}

fn read_key(raw: &RawValue) -> Result<SenderKey, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Wire {
        key_id: String,
        public_key: String,
        state: Option<SenderKeyState>,
    }
    let wire: Wire = object(raw)?;
    if !is_hex(&wire.key_id, ID_DIGITS) {
        return Err("keyId isn't one".to_owned());
    }
    if !is_hex(&wire.public_key, KEY_DIGITS) {
        return Err("publicKey isn't one".to_owned());
    }
    Ok(SenderKey {
        id: wire.key_id,
        public_key: wire.public_key,
        state: wire.state,
    })
}

/// The parameters of `push.sender_key_ack`. What is named takes the place of everything that was acknowledged before.
///
/// `seal_key` is the public half of the phone's own key, for a computer with
/// [`takes_seal_key`](NamedSenderKeys::takes_seal_key). **Without it such a computer forgets the one that it had.**
///
/// `secret_ids` has the secrets that the phone can use, for a computer with
/// [`takes_secret_ids`](NamedSenderKeys::takes_secret_ids): the id of a key, and that of its secret. A key without one is sealed with as
/// before, so nothing is said when there is none at all.
///
/// `None` when there is nothing to name. The computer refuses that, and it would be no news: a phone without any key has to
/// keep quiet. The same goes for a `seal_key` that [isn't one](is_seal_key), for an id that isn't one, and for the secret of a key that
/// isn't among `ids`: the computer would refuse all of it.
pub fn acknowledged_keys<T: AsRef<str>>(
    ids: &[T],
    seal_key: Option<&str>,
    secret_ids: &[(String, String)],
) -> Option<String> {
    let ids: Vec<&str> = ids.iter().map(AsRef::as_ref).collect();
    let is_named = |(key, secret): &(String, String)| ids.contains(&&**key) && is_key_id(secret);
    if ids.is_empty()
        || seal_key.is_some_and(|key| !is_seal_key(key))
        || !secret_ids.iter().all(is_named)
    {
        return None;
    }
    let mut params = json!({ "keyIds": ids });
    if let Some(key) = seal_key {
        params[SEAL_KEY] = key.into();
    }
    for (key, secret) in secret_ids {
        params[SECRET_IDS][key] = secret.as_str().into();
    }
    Some(params.to_string())
}

/// Whether this can be the id of a computer's key, or that of a secret: 16 small hex digits.
pub fn is_key_id(text: &str) -> bool {
    is_hex(text, ID_DIGITS)
}

/// Whether a computer takes this as the phone's own key: 64 small hex digits that aren't all zeros.
pub fn is_seal_key(text: &str) -> bool {
    is_hex(text, KEY_DIGITS) && text.bytes().any(|digit| digit != b'0')
}

/// Reads the answer of `push.sender_key_ack`: the id of the key that the computer seals with for this phone from now on.
pub fn read_sender_key_ack(bytes: &[u8]) -> Result<String, Unexpected> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Wire {
        seal_with: String,
    }
    let wire: Wire = object(body(bytes)?).map_err(Unexpected::new)?;
    if !is_hex(&wire.seal_with, ID_DIGITS) {
        return Err(Unexpected::new("sealWith isn't the id of a key"));
    }
    Ok(wire.seal_with)
}

/// Small digits only: that's how every computer writes them, and an id has to come back as it was sent.
fn is_hex(text: &str, digits: usize) -> bool {
    text.len() == digits && text.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
}
