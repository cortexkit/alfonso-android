//! The question for the proof that this is a genuine app, and its answer.

use std::time::Duration;

use p256::ecdsa::signature::Signer as _;
use p256::ecdsa::{Signature, SigningKey};
use phone_core::{LinkId, Order, ProofAnswer, ProofNumber, Report};
use phone_net::fakes::{FakeComputer, Seen};

use crate::scene::*;

const SECOND: Duration = Duration::from_secs(1);

/// A computer that was paired with a key for the proof, and a link to it that waits for the signature.
fn asked(scene: &mut Scene) -> (FakeComputer, LinkId, ProofNumber) {
    let computer = scene.computer();
    let key = scene.phone.pairs(&computer);
    let store = &scene.phone.store;
    let name = store.offer_proof_key(computer.key(), &[7; 32]).unwrap();
    let link = scene.connect(&key);
    match scene.next() {
        Report::ProofWanted {
            proof,
            key,
            challenge,
        } => {
            assert_eq!(key, name);
            assert_ne!(challenge, [0; 32]);
            (computer, link, proof)
        }
        other => panic!("{other:?} instead of the question"),
    }
}

fn proofs(computer: &FakeComputer) -> Vec<Vec<u8>> {
    let log = computer.log().into_iter();
    log.filter_map(|line| match line {
        Seen::Proof(_, signature) => Some(signature),
        _ => None,
    })
    .collect()
}

/// A signature in the form of Android's Keystore. The number `s` in it can be the large one of two, and is the small one otherwise.
pub fn signed(large: bool) -> Vec<u8> {
    let key = SigningKey::from_slice(&[7; 32]).unwrap();
    let signature: Signature = key.sign(b"a challenge");
    let small = signature.normalize_s().unwrap_or(signature);
    let other = Signature::from_scalars(small.r().to_bytes(), (-*small.s()).to_bytes()).unwrap();
    let signature = if large { other } else { small };
    signature.to_der().as_bytes().to_vec()
}

/// What isn't a signature would only be refused there.
#[test]
fn a_session_goes_on_without_what_isnt_a_signature() {
    let mut scene = Scene::still();
    let (computer, link, proof) = asked(&mut scene);
    scene.order(Order::Proof {
        proof,
        answer: Some(ProofAnswer::Signature(b"signed".to_vec())),
    });
    scene.up(link);
    assert_eq!(proofs(&computer), Vec::<Vec<u8>>::new());
}

#[test]
fn the_signature_goes_to_the_computer_with_the_session() {
    let mut scene = Scene::still();
    let (computer, link, proof) = asked(&mut scene);
    scene.nothing();
    scene.order(Order::Proof {
        proof,
        answer: Some(ProofAnswer::Signature(signed(true))),
    });
    scene.up(link);
    // The session can be there before the computer has looked at the proof.
    scene.sees(&computer, |log| {
        log.iter().any(|line| matches!(line, Seen::Proof(..)))
    });
    // Both forms are the same signature, and a computer takes only the one with the small `s`.
    assert_eq!(proofs(&computer), [signed(false)]);
    // Each session has a question of its own.
    computer.rotates();
    assert_eq!(scene.next(), Report::SessionDown(link));
    assert!(matches!(scene.next(), Report::ProofWanted { proof: its, .. } if its > proof));
}

#[test]
fn a_session_goes_on_without_a_signature_and_a_late_one_is_thrown_away() {
    let mut scene = Scene::still();
    let (computer, link, proof) = asked(&mut scene);
    scene.order(Order::Proof {
        proof,
        answer: None,
    });
    scene.up(link);

    computer.rotates();
    assert_eq!(scene.next(), Report::SessionDown(link));
    let Report::ProofWanted { proof, .. } = scene.next() else {
        panic!("each session asks");
    };
    scene.pass(3 * SECOND);
    scene.up(link);
    scene.order(Order::Proof {
        proof,
        answer: Some(ProofAnswer::Signature(signed(false))),
    });
    scene.nothing();
    assert_eq!(proofs(&computer), Vec::<Vec<u8>>::new());
}
