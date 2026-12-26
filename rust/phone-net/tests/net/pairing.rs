//! Pairing by a code, over the real protocol.

use std::time::Duration;

use cortexkit_fed_client::ClientStore as _;
use phone_core::{ComputerKey, Order, ProofAnswer, Report};
use phone_join::{
    Action, CodeRead, Event, Page, PairedAlready, PairingEnd, PairingResult, Phase, Progress,
    Secret,
};
use phone_net::fakes::{Code, Device, FakeComputer, Seen, ServiceSeen};
use phone_store::{Standing, computer_key};

use crate::person::{Android, Person, chain, of_the_account};
use crate::scene::*;

/// A phone that belongs to the account, a computer of the same account, and the list of both.
fn at_home() -> (Scene, Person, FakeComputer) {
    let mut scene = Scene::still();
    let computer = of_the_account(&scene);
    let person = Person::new(&mut scene);
    (scene, person, computer)
}

fn is_saved(scene: &Scene, computer: &FakeComputer) -> bool {
    scene.phone.store.is_pinned(computer.key()).unwrap()
}

/// How the keys for the proof stand.
fn standings(scene: &Scene) -> Vec<Standing> {
    let keys = scene.phone.store.proof_keys().unwrap();
    keys.into_iter().map(|key| key.standing).collect()
}

/// What was told about the pairing, one word for each.
fn story(person: &Person, computer: &ComputerKey) -> Vec<&'static str> {
    let words = person.heard.iter().filter_map(|report| {
        Some(match report {
            Report::PairingWith(_, its) if its == computer => "with",
            Report::Joining(Event::Pairing(_, progress)) => match progress {
                Progress::Connecting { name } if name == "studio" => "connecting",
                Progress::Connecting { .. } => "another name",
                Progress::GettingReady => "getting ready",
                Progress::Words(_) => "words",
                Progress::Granted => "granted",
            },
            Report::NewProofKeyWanted { .. } => "key",
            Report::Membership(membership) => {
                if membership.computers.iter().any(|its| its.key == *computer) {
                    "member"
                } else {
                    "not a member"
                }
            }
            Report::Joining(Event::PairingEnded(..)) => "ended",
            Report::ProofKeysAreOver => "keys are over",
            _ => return None,
        })
    });
    words.collect()
}

#[test]
fn from_the_code_to_the_first_session() {
    let (mut scene, mut person, computer) = at_home();
    let key = computer_key(computer.key());
    person.scans(&mut scene, &computer);
    person.is_asked(&mut scene, &computer);
    assert!(!is_saved(&scene, &computer), "nobody has said yes yet");
    person.does(&mut scene, Event::Accepted(true));
    assert_eq!(person.result(&mut scene), PairingResult::Paired);
    let told = [
        "with",
        "connecting",
        "getting ready",
        "key",
        "words",
        "granted",
        "member",
        "ended",
    ];
    assert_eq!(story(&person, &key), told);
    assert_eq!(person.membership.computers[0].name, "studio");
    // The certificates come to the computer as Android has given them.
    let log = computer.log();
    assert!(log.contains(&Seen::Pairing(scene.phone.key())));
    assert!(log.contains(&Seen::Certificates(chain())));

    // The address that has answered is known, so the first session is there without the account's list and its relay.
    let saved = scene.phone.store.computers().unwrap();
    assert_eq!(saved[0].addresses, [computer.address()]);
    assert_eq!(standings(&scene), [Standing::Kept]);
    let name = scene.phone.store.proof_key(computer.key()).unwrap();
    let link = scene.connect(&key);
    match scene.next() {
        Report::ProofWanted { proof, key, .. } => {
            assert_eq!(Some(key), name);
            scene.order(Order::Proof {
                proof,
                answer: None,
            });
        }
        other => panic!("{other:?} instead of the question for the signature"),
    }
    scene.up(link);
}

/// The computer has only addresses that the phone can't reach, and both are connected to the account.
#[test]
fn a_computer_in_another_network_is_paired_over_the_account() {
    let (mut scene, mut person, computer) = at_home();
    person.waits(&mut scene, 1);
    scene.service.relays_to(&computer);
    let code = computer.shows_code();
    person.scans_text(&mut scene, &code);
    person.is_asked(&mut scene, &computer);
    person.does(&mut scene, Event::Accepted(true));
    assert_eq!(person.result(&mut scene), PairingResult::Paired);
    let relayed = ServiceSeen::OnRelay(computer.key());
    assert!(scene.service.log().contains(&relayed));
    // The relay is no address. Kept as one, it would be dialled each time.
    let saved = scene.phone.store.computers().unwrap();
    assert_eq!(saved[0].addresses, [] as [String; 0]);

    // The first session goes the same way.
    person.android = Android::HasNone;
    let link = scene.connect(&computer_key(computer.key()));
    if let Report::ProofWanted { proof, .. } = scene.next() {
        let answer = None;
        scene.order(Order::Proof { proof, answer });
    }
    scene.up(link);
}

/// Something at the only address takes the connection and says nothing, for example another device that has the address by now. A code
/// works once, so the way over the account waits until that handshake is over. Two at once could use up the code for the one that is
/// thrown away.
#[test]
fn a_slow_address_and_the_relay_never_shake_hands_at_the_same_time() {
    let (mut scene, mut person, computer) = at_home();
    person.waits(&mut scene, 1);
    scene.service.relays_to(&computer);
    let silent = scene.computer();
    silent.is_mute(true);
    scene.phone.finds(&silent);
    let code = computer.shows_code();
    person.scans_text(&mut scene, &code);
    person.dials(&mut scene);
    person.waits(&mut scene, 5);
    let log = computer.log();
    assert!(log.contains(&Seen::Knock), "the relay is ready meanwhile");
    assert!(!log.contains(&Seen::Pairing(scene.phone.key())), "{log:?}");
    person.waits(&mut scene, 10);
    person.is_asked(&mut scene, &computer);
    person.does(&mut scene, Event::Accepted(true));
    assert_eq!(person.result(&mut scene), PairingResult::Paired);
}

#[test]
fn without_the_yes_nothing_is_saved() {
    // The person says no.
    let (mut scene, mut person, computer) = at_home();
    let key = computer_key(computer.key());
    person.scans(&mut scene, &computer);
    person.is_asked(&mut scene, &computer);
    person.does(&mut scene, Event::Accepted(false));
    assert_eq!(person.result(&mut scene), PairingResult::NotConfirmed);
    assert!(!is_saved(&scene, &computer));
    assert_eq!(standings(&scene), [Standing::ToDelete]);
    let story = story(&person, &key);
    assert_eq!(
        story[story.len() - 3..],
        ["granted", "keys are over", "ended"]
    );

    // A stranger's computer grants whatever anybody types. The person's own one never asked for words.
    let (mut scene, mut person, computer) = at_home();
    person.scans(&mut scene, &computer);
    person.words(&mut scene);
    computer.grants();
    person.until(&mut scene, |page| {
        matches!(
            page,
            Page::Pairing {
                phase: Phase::DidItAccept,
                ..
            }
        )
    });
    // Nobody waits for the person with a clock.
    person.waits(&mut scene, 3_600);
    assert!(!is_saved(&scene, &computer));
    person.does(&mut scene, Event::Close);
    person.waits(&mut scene, 1);
    assert!(!is_saved(&scene, &computer));
}

/// An answer counts only for the question that was asked, whoever gives it.
#[test]
fn a_yes_before_the_question_is_none() {
    let (mut scene, mut person, computer) = at_home();
    person.scans(&mut scene, &computer);
    person.words(&mut scene);
    let pair = person.orders.iter().rev().find_map(|order| match order {
        Action::Pair { pairing, .. } => Some(*pairing),
        _ => None,
    });
    let pairing = pair.expect("it pairs");
    scene.order(Order::Joining(Action::AnswerPairing(pairing, true)));
    scene.all();
    computer.grants();
    person.waits(&mut scene, 60);
    assert!(!is_saved(&scene, &computer));
    let ended = |report: &Report| matches!(report, Report::Joining(Event::PairingEnded(..)));
    assert_eq!(person.heard_times(ended), 0, "it waits for the person");
}

#[test]
fn a_pairing_that_is_given_up_ends_in_silence_and_saves_nothing() {
    // At each step: before anything was dialled, with the words, and at the question.
    for step in 0..3 {
        let (mut scene, mut person, computer) = at_home();
        person.waits(&mut scene, 1);
        person.scans(&mut scene, &computer);
        match step {
            0 => person.until(&mut scene, |page| {
                matches!(
                    page,
                    Page::Pairing {
                        phase: Phase::Connecting,
                        ..
                    }
                )
            }),
            1 => drop(person.words(&mut scene)),
            _ => person.is_asked(&mut scene, &computer),
        }
        person.does(&mut scene, Event::Close);
        person.waits(&mut scene, 200);
        assert!(!is_saved(&scene, &computer), "{step}");
        let ended = |report: &Report| matches!(report, Report::Joining(Event::PairingEnded(..)));
        // Closing the question is a no, and that has an end.
        assert_eq!(person.heard_times(ended), usize::from(step == 2), "{step}");
        assert_eq!(person.page(), Page::NoComputer { after_all: false });
        // The next one works, with a new code.
        person.pairs(&mut scene, &computer);
        assert!(is_saved(&scene, &computer));
    }
}

/// The yes can't be taken back. The computer is saved, and the reports say so.
#[test]
fn given_up_after_the_yes_the_computer_is_saved_all_the_same() {
    let (mut scene, mut person, computer) = at_home();
    person.scans(&mut scene, &computer);
    person.is_asked(&mut scene, &computer);
    person.does(&mut scene, Event::Accepted(true));
    let Some(Action::AnswerPairing(pairing, true)) = person.orders.last() else {
        panic!("it doesn't answer");
    };
    scene.order(Order::Joining(Action::CancelPairing(*pairing)));
    assert_eq!(person.result(&mut scene), PairingResult::Paired);
    assert!(is_saved(&scene, &computer));
    assert_eq!(person.membership.computers.len(), 1);
}

#[test]
fn each_end_of_a_pairing_is_told_as_what_it_is() {
    type Ending = fn(&mut Scene, &mut Person, &FakeComputer);
    let endings: [(PairingResult, Ending); 7] = [
        (PairingResult::Declined, |scene, person, computer| {
            person.words(scene);
            let words = ["these", "are", "other", "words"].map(str::to_owned);
            assert!(!computer.types(&words));
        }),
        (PairingResult::Expired, |scene, person, computer| {
            person.words(scene);
            computer.gives_up_waiting();
        }),
        (PairingResult::NoAnswer, |scene, person, computer| {
            person.words(scene);
            computer.hangs_up();
        }),
        // Nobody types anything, and the computer says nothing.
        (PairingResult::NoAnswer, |scene, person, _| {
            person.words(scene);
            person.waits(scene, 131);
        }),
        (PairingResult::NoAnswer, |_, _, computer| {
            // Its code was used by somebody else.
            computer.shows_code();
        }),
        (PairingResult::ComputerOffline, |_, _, computer| {
            computer.is_off();
        }),
        // There's neither a way to the computer nor one to the account.
        (
            PairingResult::NoNetworkPath {
                local_network_allowed: true,
                account_reached: false,
            },
            |scene, person, computer| {
                computer.is_off();
                scene.service.speaks(&["rdv-v2"]);
                person.dials(scene);
                person.waits(scene, 60);
            },
        ),
    ];
    for (result, ending) in endings {
        let (mut scene, mut person, computer) = at_home();
        person.waits(&mut scene, 1);
        person.scans(&mut scene, &computer);
        ending(&mut scene, &mut person, &computer);
        assert_eq!(person.result(&mut scene), result);
        assert!(!is_saved(&scene, &computer));
        let ended = |report: &Report| matches!(report, Report::Joining(Event::PairingEnded(..)));
        person.waits(&mut scene, 200);
        assert_eq!(person.heard_times(ended), 1, "{result:?}");
        // A key that was never used, or whose pairing was refused, may go. After no answer at all, the computer may have it.
        let kept = |key: &Standing| *key == Standing::Kept;
        assert!(!standings(&scene).iter().any(kept));
    }
}

#[test]
fn only_a_computer_of_the_account_is_dialled() {
    // It isn't in the list.
    let (mut scene, mut person, _) = at_home();
    let stranger = scene.computer();
    person.scans(&mut scene, &stranger);
    assert_eq!(person.result(&mut scene), PairingResult::NotInAccount);
    assert_eq!(stranger.log(), []);

    // There is no list yet, and somebody orders a pairing all the same.
    let mut scene = Scene::still();
    scene.phone.finds(&stranger);
    let mut person = Person::new(&mut scene);
    person.does(&mut scene, Event::ListThere);
    let code = stranger.shows_code();
    person.scans_text(&mut scene, &code);
    // The order for the account's connection was given before, but nothing of it has happened when the pairing looks.
    let result = person.result(&mut scene);
    let expected = [PairingResult::NotReady, PairingResult::NotInAccount];
    assert!(expected.contains(&result), "{result:?}");
    assert_eq!(stranger.log(), []);
}

/// What the phone finds out about a code by itself.
#[test]
fn what_is_known_about_a_code_before_anything_is_dialled() {
    let (mut scene, mut person, computer) = at_home();
    person.waits(&mut scene, 1);
    let mut read = |scene: &mut Scene, code: &str| {
        person.does(scene, Event::Close);
        person.scans_text(scene, code);
        loop {
            person.hears(scene);
            if let Some(Report::Joining(Event::CodeRead(_, read))) = person.heard.last() {
                return read.clone();
            }
        }
    };
    let code = |name: &str, computer: &FakeComputer| {
        computer.shows(Code {
            name: name.to_owned(),
            ..Code::default()
        })
    };
    let paired = |read: CodeRead| match read {
        CodeRead::Code { paired, .. } => paired,
        other => panic!("{other:?}"),
    };
    for text in [
        "",
        "https://example.test",
        "ckpair:1/",
        "ckpair:1/A!",
        "ckpair:0/x",
    ] {
        assert_eq!(read(&mut scene, text), CodeRead::NotAPairingCode, "{text}");
    }
    let long = format!("ckpair:2/{}", "x".repeat(1_000));
    for text in ["ckpair:2/x", "ckpair:17/", &long] {
        assert_eq!(read(&mut scene, text), CodeRead::NewerVersion, "{text}");
    }
    let old = computer.shows(Code {
        good_for: -1,
        ..Code::default()
    });
    assert_eq!(read(&mut scene, &old), CodeRead::Expired);

    // Used before: the text was noted, and nothing else counts.
    let text = computer.shows_code();
    let CodeRead::Code { digest, used, .. } = read(&mut scene, &text) else {
        panic!("it's a good one");
    };
    assert!(!used);
    assert!(scene.phone.sent.use_code(&digest.0, 1).unwrap());
    let again = read(&mut scene, &text);
    assert!(matches!(again, CodeRead::Code { used: true, .. }));
    let next = computer.shows_code();
    assert!(matches!(
        read(&mut scene, &next),
        CodeRead::Code { used: false, .. }
    ));

    // A paired computer, and others that are called the same as somebody reads it.
    let other = scene.computer();
    scene.phone.pairs(&other);
    scene.service.lists(&[
        Device::new(other.key(), "Work Mac"),
        Device::new(computer.key(), "studio"),
    ]);
    scene.pass(Duration::from_secs(1));
    let text = code("anything", &other);
    assert_eq!(paired(read(&mut scene, &text)), PairedAlready::SameComputer);
    // The list knows better than the code.
    let text = code("Work Mac", &computer);
    assert_eq!(paired(read(&mut scene, &text)), PairedAlready::No);
    let unlisted = scene.computer();
    for name in ["Work Mac", " work mac ", "WORK\u{200b} MAC"] {
        let text = code(name, &unlisted);
        let same = PairedAlready::SameName("Work Mac".to_owned());
        assert_eq!(paired(read(&mut scene, &text)), same, "{name}");
    }
    // The list has an accent as a part of its letter, and a code can have it as a character of its own.
    let accented = Device::new(other.key(), "Caf\u{e9}");
    let studio = Device::new(computer.key(), "studio");
    scene.service.lists(&[accented, studio]);
    scene.pass(Duration::from_secs(1));
    let text = code("Cafe\u{301}", &unlisted);
    let same = PairedAlready::SameName("Caf\u{e9}".to_owned());
    assert_eq!(paired(read(&mut scene, &text)), same);
    for name in ["Work Mac 2", "", "WorkMac"] {
        let text = code(name, &unlisted);
        assert_eq!(paired(read(&mut scene, &text)), PairedAlready::No, "{name}");
    }
}

/// A computer shows such a code so that a paired phone can prove itself once more.
#[test]
fn a_paired_computer_gets_a_new_proof_and_nothing_else_changes() {
    let (mut scene, mut person, computer) = at_home();
    person.pairs(&mut scene, &computer);
    let before = person.membership.clone();
    person.does(&mut scene, Event::Close);
    let first = scene.phone.store.proof_key(computer.key()).unwrap();
    let heard = person.heard.len();
    person.scans(&mut scene, &computer);
    let words = person.words(&mut scene);
    assert!(computer.types(&words));
    while person.anew == 0 {
        person.hears(&mut scene);
    }
    // Nobody is asked, because only the computer with the known key can answer this.
    let granted = Progress::Granted;
    let asked = |report: &Report| matches!(report, Report::Joining(Event::Pairing(_, its)) if *its == granted);
    assert!(!person.heard[heard..].iter().any(asked));
    let ended = |report: &Report| {
        matches!(
            report,
            Report::Joining(Event::PairingEnded(_, PairingResult::Proved))
        )
    };
    assert_eq!(person.heard_times(ended), 1);
    assert_eq!(person.membership, before);
    // The new key takes the place of the old one, which Android may delete.
    assert_eq!(standings(&scene), [Standing::ToDelete, Standing::Kept]);
    assert_eq!(
        person.heard_times(|its| *its == Report::ProofKeysAreOver),
        1
    );
    assert_ne!(scene.phone.store.proof_key(computer.key()).unwrap(), first);
}

#[test]
fn without_a_proof_the_computer_is_paired_all_the_same() {
    let (mut scene, mut person, computer) = at_home();
    person.android = Android::HasNone;
    person.pairs(&mut scene, &computer);
    let has_one = |line: &Seen| matches!(line, Seen::Certificates(_));
    assert!(!computer.log().iter().any(has_one));
    // The name was given out, and nobody knows whether there's a key with it.
    assert_eq!(standings(&scene), [Standing::ToDelete]);
    assert_eq!(
        person.heard_times(|its| *its == Report::ProofKeysAreOver),
        1
    );
}

/// Android needs longer than the library waits. The late key belongs to nobody, and never to the pairing after it.
#[test]
fn keys_that_come_late_and_in_any_order_never_cost_the_one_that_is_needed() {
    for first_comes_last in [false, true] {
        let (mut scene, mut person, computer) = at_home();
        person.android = Android::IsSlow;
        person.waits(&mut scene, 1);
        person.scans(&mut scene, &computer);
        while person.keys.is_empty() {
            person.hears(&mut scene);
        }
        person.does(&mut scene, Event::Close);
        // The next pairing with the same computer begins while the first one's key is still being made.
        person.scans(&mut scene, &computer);
        while person.keys.len() < 2 {
            person.hears(&mut scene);
        }
        let [first, second] = person.keys[..] else {
            unreachable!();
        };
        let mut give = |scene: &mut Scene, proof| {
            scene.order(Order::Proof {
                proof,
                answer: Some(ProofAnswer::Chain(chain())),
            });
            for report in scene.all() {
                person.takes(scene, report);
            }
        };
        if !first_comes_last {
            give(&mut scene, first);
        }
        give(&mut scene, second);
        person.is_asked(&mut scene, &computer);
        person.does(&mut scene, Event::Accepted(true));
        assert_eq!(person.result(&mut scene), PairingResult::Paired);
        if first_comes_last {
            scene.order(Order::Proof {
                proof: first,
                answer: Some(ProofAnswer::Chain(chain())),
            });
            person.waits(&mut scene, 1);
        }
        assert_eq!(
            standings(&scene),
            [Standing::ToDelete, Standing::Kept],
            "{first_comes_last}"
        );
    }

    // One that is too late even for its own pairing. That one goes on without a proof.
    let (mut scene, mut person, computer) = at_home();
    person.android = Android::IsSlow;
    person.scans(&mut scene, &computer);
    while person.keys.is_empty() {
        person.hears(&mut scene);
    }
    person.waits(&mut scene, 16);
    person.is_asked(&mut scene, &computer);
    scene.order(Order::Proof {
        proof: person.keys[0],
        answer: Some(ProofAnswer::Chain(chain())),
    });
    person.does(&mut scene, Event::Accepted(true));
    assert_eq!(person.result(&mut scene), PairingResult::Paired);
    person.waits(&mut scene, 1);
    assert_eq!(standings(&scene), [Standing::ToDelete]);
}

/// The account has removed a computer. Its key is of no use any more.
#[test]
fn a_computer_that_is_gone_gives_up_its_key() {
    let (mut scene, mut person, computer) = at_home();
    person.pairs(&mut scene, &computer);
    scene.service.removes(computer.key());
    person.waits(&mut scene, 1);
    assert_eq!(person.membership.computers, []);
    assert_eq!(standings(&scene), [Standing::ToDelete]);
    assert_eq!(
        person.heard_times(|its| *its == Report::ProofKeysAreOver),
        1
    );
}

/// `phone-join` never begins a second one. Should somebody do it, the person is still asked one question at a time.
#[test]
fn two_pairings_at_once_come_one_after_the_other() {
    let (mut scene, mut person, computer) = at_home();
    person.scans(&mut scene, &computer);
    person.words(&mut scene);
    let other = scene.computer();
    scene.phone.finds(&other);
    let code = other.shows_code();
    // A second machine, whose numbers are its own. The first pairing has another one than this.
    let mut second = Person::beside(&mut scene);
    second.does(&mut scene, Event::Scanned(Secret::new("x")));
    second.does(&mut scene, Event::Close);
    second.does(&mut scene, Event::ListThere);
    second.scans_text(&mut scene, &code);
    let mut is_done = [false; 2];
    computer.hangs_up();
    while is_done != [true; 2] {
        let report = scene.next();
        if let Report::Joining(Event::PairingEnded(_, result)) = &report {
            let at = usize::from(is_done[0]);
            let expected = [PairingResult::NoAnswer, PairingResult::NotInAccount];
            assert_eq!(*result, expected[at]);
            is_done[at] = true;
        }
        if let Report::Joining(Event::CodeRead(..)) = &report {
            second.takes(&mut scene, report);
        }
    }
    assert!(!matches!(
        person.page(),
        Page::PairingEnded {
            why: PairingEnd::SameName,
            ..
        }
    ));
}
