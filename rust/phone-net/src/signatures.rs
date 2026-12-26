//! The one form in which a signature leaves this phone.
//!
//! The keys lie in Android's Keystore, and Android signs. A signature has two numbers, `r` and `s`, and for each right `s`
//! there's a second one that is right, too. Android gives either. The computers and the account's service take only the smaller
//! one, so that nobody can make a second signature out of one.

use fed_core::rdv::approval_key::{P256PublicKey, P256Signature};
use p256::ecdsa::Signature;

/// The same signature with the smaller `s`. `None` if it isn't a signature.
pub(crate) fn small(signature: &[u8]) -> Option<Vec<u8>> {
    let signature = Signature::from_der(signature).ok()?;
    let small = signature.normalize_s().unwrap_or(signature);
    Some(small.to_der().as_bytes().to_vec())
}

/// The same, if this key has signed this message with it, and `None` otherwise.
pub(crate) fn small_and_right(
    signature: &[u8],
    message: &[u8],
    key: &P256PublicKey,
) -> Option<Vec<u8>> {
    let small = small(signature)?;
    // What is checked is what leaves the phone, and not what it was made from.
    let read = P256Signature::from_der(&small).ok()?;
    key.verify(message, &read).ok()?;
    Some(small)
}

#[cfg(test)]
mod tests {
    use p256::ecdsa::signature::{Signer as _, Verifier as _};
    use p256::ecdsa::{SigningKey, VerifyingKey};

    use super::*;

    /// Both forms of one signature, as Android could give them.
    fn forms(key: &SigningKey, message: &[u8]) -> [Vec<u8>; 2] {
        let one: Signature = key.sign(message);
        let other = Signature::from_scalars(one.r().to_bytes(), (-*one.s()).to_bytes());
        [one, other.unwrap()].map(|its| its.to_der().as_bytes().to_vec())
    }

    /// Both forms are right, and what leaves the phone is always the small one.
    #[test]
    fn a_signature_leaves_with_the_small_s() {
        let key = SigningKey::from_slice(&[7; 32]).unwrap();
        for message in 0..20_u8 {
            let [from_one, from_other] =
                forms(&key, &[message]).map(|its| small(&its).expect("it's a signature"));
            assert_eq!(from_one, from_other);
            let sent = Signature::from_der(&from_one).unwrap();
            assert!(sent.normalize_s().is_none(), "it isn't the small one");
            VerifyingKey::from(&key).verify(&[message], &sent).unwrap();
        }
        assert_eq!(small(b"signed"), None);
    }

    #[test]
    fn only_a_signature_of_this_key_for_this_message_is_right() {
        let [key, other] = [[7; 32], [8; 32]].map(|its| SigningKey::from_slice(&its).unwrap());
        let public = VerifyingKey::from(&key).to_encoded_point(false);
        let public = P256PublicKey::from_sec1(public.as_bytes()).unwrap();
        for form in forms(&key, b"yes") {
            let right = small_and_right(&form, b"yes", &public);
            assert_eq!(right, small(&form));
            assert_eq!(small_and_right(&form, b"no", &public), None);
        }
        for form in forms(&other, b"yes") {
            assert_eq!(small_and_right(&form, b"yes", &public), None);
        }
        assert_eq!(small_and_right(b"", b"yes", &public), None);
    }
}
