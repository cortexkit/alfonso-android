//! `push.secrets_read`: the secret that a computer's vault and this phone share for each key that the computer signs alerts with.
//!
//! An alert that is sealed with it as well can't be read by somebody who records it today and breaks its keys in fifteen years. That
//! only holds as long as the secret itself never lies anywhere in the open. So nothing here has a `Debug`, no error says a word of
//! the answer, and every copy is wiped when it's dropped.

use serde::Deserialize;
use serde_json::value::RawValue;
use zeroize::Zeroizing;

use crate::answer::{Unexpected, object};
use crate::sender_keys::is_key_id;
use crate::vault::{self, VaultReply};

/// The operation that names the secrets. It takes no parameters, so they are `{}`.
///
/// **It may only be asked in a session whose own keys a quantum computer can't work out later,** which takes an exchange of keys that was made
/// for that. Whoever has recorded any other session could read the secret there one day, and it would protect nothing.
pub const SECRETS_READ: &str = "push.secrets_read";

/// 32 bytes in base64url are so many letters, without the filling at the end.
const LETTERS: usize = 43;

/// A secret, with the key that it belongs to.
pub struct PushSecret {
    /// The short id of the computer's key: 16 hex digits.
    pub key_id: String,
    /// The secret.
    pub secret: Zeroizing<[u8; 32]>,
}

/// Reads the answer of [`SECRETS_READ`].
///
/// It's read as a whole or not at all. An empty list is an ordinary answer: a key that is older than the secrets has none.
pub fn read_push_secrets(bytes: &[u8]) -> Result<VaultReply<Vec<PushSecret>>, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        secrets: Vec<&'a RawValue>,
    }
    vault::read(bytes, |raw| {
        let wire: Wire<'_> = object(raw)?;
        let mut secrets: Vec<PushSecret> = Vec::with_capacity(wire.secrets.len());
        for raw in wire.secrets {
            let new = read_secret(raw)?;
            if secrets.iter().any(|its| its.key_id == new.key_id) {
                return Err("a key twice".to_owned());
            }
            secrets.push(new);
        }
        Ok(secrets)
    })
}

fn read_secret(raw: &RawValue) -> Result<PushSecret, String> {
    /// Borrowed, so that there's no copy that nobody wipes. A text with an escape in it can't be borrowed and is refused, and none of
    /// the letters ever needs one.
    #[derive(Deserialize)]
    struct Wire<'a> {
        key_id: &'a str,
        psk: &'a str,
    }
    let wire: Wire<'_> = object(raw)?;
    if !is_key_id(wire.key_id) {
        return Err("key_id isn't one".to_owned());
    }
    Ok(PushSecret {
        key_id: wire.key_id.to_owned(),
        secret: from_base64url(wire.psk).ok_or("psk isn't one")?,
    })
}

/// Only the one way in which these bytes can be written. The last letter has two bits too many, and they have to be zero.
fn from_base64url(text: &str) -> Option<Zeroizing<[u8; 32]>> {
    if text.len() != LETTERS {
        return None;
    }
    let mut bytes = Zeroizing::new([0; 32]);
    let mut places = bytes.iter_mut();
    let (mut bits, mut held) = (Zeroizing::new(0_u32), 0);
    for letter in text.bytes() {
        let value = match letter {
            b'A'..=b'Z' => letter - b'A',
            b'a'..=b'z' => letter - b'a' + 26,
            b'0'..=b'9' => letter - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        };
        *bits = *bits << 6 | u32::from(value);
        held += 6;
        if held >= 8 {
            held -= 8;
            *places.next()? = (*bits >> held) as u8;
            *bits &= (1 << held) - 1;
        }
    }
    (*bits == 0).then_some(bytes)
}
