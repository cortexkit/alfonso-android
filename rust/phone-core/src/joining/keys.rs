//! The keys with which the phone proves to a computer that this is the genuine app. Android makes them, signs with them and deletes
//! them, and the store has the list of them.
//!
//! **A key is deleted only when the store says that this very one is over.** There is no comparison with Android's own list: a key
//! that stays by mistake costs nothing and goes with the app, and one that is deleted by mistake can only be replaced by pairing
//! anew, with somebody at the computer.

use crate::driver::{Order, ProofNumber};
use crate::joining::AskedFor;
use crate::kotlin::{Answer, Ask};
use crate::storing::Job;
use crate::work::Work;

impl Work {
    // The driver says itself how long both may take, and throws away what comes too late. So every answer goes to it: only then it
    // knows of a key that was made in vain.

    /// A session wants a signature.
    pub(crate) fn signature_is_wanted(
        &mut self,
        proof: ProofNumber,
        key: String,
        challenge: [u8; 32],
    ) {
        self.ask_for(AskedFor::Signature(proof), Ask::Sign { key, challenge });
    }

    /// A pairing wants a new key.
    pub(crate) fn key_is_wanted(&mut self, proof: ProofNumber, key: String, challenge: [u8; 32]) {
        let asked = AskedFor::NewKey(proof, key.clone());
        self.ask_for(asked, Ask::NewProofKey { key, challenge });
    }

    /// Android has made a key, or couldn't. The pairing may be over by now, and then the key can go at once.
    pub(crate) fn key_was_made(&mut self, proof: ProofNumber, answer: Answer) {
        self.proof_was_answered(proof, answer);
        self.job(Job::KeysToDelete);
    }

    pub(crate) fn proof_was_answered(&mut self, proof: ProofNumber, answer: Answer) {
        let answer = match answer {
            Answer::Proof(answer) => Some(answer),
            _ => None,
        };
        self.order(Order::Proof { proof, answer });
    }

    /// The store has these keys that Android may delete. One that Android was already asked for isn't asked for again.
    ///
    /// One that Android is still making comes later. Asked now, it would say that there is no such key, and make it afterwards.
    pub(crate) fn keys_are_over(&mut self, names: Vec<String>) {
        for name in names {
            let is_busy_with_it = self.has_asked_for(|asked| match asked {
                AskedFor::KeyToDelete(its) | AskedFor::NewKey(_, its) => *its == name,
                _ => false,
            });
            if !is_busy_with_it {
                self.ask_for(AskedFor::KeyToDelete(name.clone()), Ask::DeleteKey(name));
            }
        }
    }

    /// Only what Android surely doesn't have any more is forgotten. Everything else is asked for again, at the next start at the
    /// latest.
    pub(crate) fn key_was_answered(&mut self, name: String, answer: &Answer) {
        if matches!(answer, Answer::Deleted | Answer::Gone) {
            self.job(Job::KeyIsDeleted(name));
        }
    }
}
