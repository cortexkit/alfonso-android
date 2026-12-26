//! The app ends in the middle of joining and pairing, and is opened again. Android does that all the time.
//!
//! Each run ends the driver after another report, so that there's an end between any two steps. The driver has its own thread here,
//! and what it does at the same time goes on until its end.

use cortexkit_fed_client::enrollment::PushSealProvider as _;
use phone_core::{Report, Told};
use phone_join::{Account, Event, Page, PairingEnd, PairingResult, Phase, Trouble};
use phone_net::fakes::FakeComputer;
use phone_net::{JoiningLine, Line};
use phone_store::Standing;

use crate::person::{Person, of_the_account};
use crate::scene::Scene;

/// Lets the driver tell something until this is so, at most this many times. Says whether it is.
fn goes_on(
    scene: &mut Scene,
    person: &mut Person,
    steps: &mut usize,
    is_so: impl Fn(&Page) -> bool,
) -> bool {
    while !is_so(&person.page()) {
        if *steps == 0 {
            return false;
        }
        *steps -= 1;
        person.hears(scene);
    }
    true
}

/// Signs in and joins as far as the steps go. Says whether it's done.
fn joins(scene: &mut Scene, person: &mut Person, steps: &mut usize) -> bool {
    use phone_join::{Address, Secret, SignInWith};
    while person.page() != (Page::NoComputer { after_all: false }) {
        match person.page() {
            // After a start the page may be there already, with a code that still works.
            Page::EmailCode {
                checking: false, ..
            } => {
                let code = Secret::new(phone_net::fakes::MAILED);
                person.does(scene, Event::EnterCode(code));
            }
            Page::SignIn {
                under_way: None, ..
            } => {
                let address = Address::new("somebody@example.test");
                person.does(scene, Event::SignIn(SignInWith::Email(address)));
            }
            Page::WaitingForApproval { .. } => {
                assert_eq!(scene.service.enrollments().len(), 1);
                scene.service.approves();
                // The next question comes after a while, and time can't be hurried here. A return to the app asks at once.
                person.does(scene, Event::Back);
                person.does(scene, Event::Front);
            }
            _ => {}
        }
        let page = person.page();
        if !goes_on(scene, person, steps, |now| *now != page) {
            return false;
        }
    }
    true
}

#[test]
fn an_end_at_any_step_of_joining_never_leads_to_two_requests() {
    for needs_approval in [false, true] {
        let mut ends_at = 0;
        loop {
            let mut scene = Scene::real_and_empty();
            scene.service.wants_approval(needs_approval);
            let mut person = Person::new(&mut scene);
            let is_done = joins(&mut scene, &mut person, &mut { ends_at });
            scene.starts_again();
            let mut person = Person::new(&mut scene);
            let known = scene.service.enrollments();
            assert!(known.len() <= 1, "{ends_at}: {known:?}");
            match &person.stood {
                // Whatever the service has, the phone doesn't know of it. Signing in again finds it.
                Account::None => assert!(!is_done, "{ends_at}: it has forgotten the account"),
                Account::GivenUp(why) => panic!("{ends_at}: nothing was lost, {why:?}"),
                // It may have been approved meanwhile. The next question finds that out.
                Account::Waiting { .. } => assert_ne!(known[0].1, "cancelled", "{ends_at}"),
                Account::Joined { .. } => assert_eq!(known[0].1, "active", "{ends_at}"),
            }
            assert!(joins(&mut scene, &mut person, &mut 100), "{ends_at}");
            let known = scene.service.enrollments();
            assert_eq!(known.len(), 1, "{ends_at}: {known:?}");
            assert_eq!(known[0].1, "active");
            assert!(scene.phone.store.active().unwrap().is_some());
            if is_done {
                break;
            }
            ends_at += 1;
        }
        // The mail, the code, and the account were three of the ends.
        assert!(ends_at >= 3, "{ends_at}");
    }
}

/// Pairs as far as the steps go. Says whether it's done, and whether the person has said yes.
fn pairs(
    scene: &mut Scene,
    person: &mut Person,
    computer: &FakeComputer,
    code: &str,
    steps: &mut usize,
) -> (bool, bool) {
    let phase = |page: &Page| match page {
        Page::Pairing { phase, .. } => Some(phase.clone()),
        _ => None,
    };
    person.scans_text(scene, code);
    if !goes_on(scene, person, steps, |page| {
        matches!(phase(page), Some(Phase::Words(_)))
    }) {
        return (false, false);
    }
    assert!(computer.types(&person.words(scene)));
    if !goes_on(scene, person, steps, |page| {
        phase(page) == Some(Phase::DidItAccept)
    }) {
        return (false, false);
    }
    person.does(scene, Event::Accepted(true));
    while !matches!(
        person.heard.last(),
        Some(Report::Joining(Event::PairingEnded(..)))
    ) {
        if *steps == 0 {
            return (false, true);
        }
        *steps -= 1;
        person.hears(scene);
    }
    assert_eq!(person.result(scene), PairingResult::Paired);
    (true, true)
}

#[test]
fn an_end_at_any_step_of_pairing_saves_only_what_the_person_has_said_yes_to() {
    let mut ends_at = 0;
    let mut were_saved = 0;
    loop {
        let mut scene = Scene::real();
        let computer = of_the_account(&scene);
        let mut person = Person::new(&mut scene);
        scene.phone.finds(&computer);
        while person.heard_times(|its| *its == Report::Joining(Event::ListThere)) == 0 {
            person.hears(&mut scene);
        }
        let code = computer.shows_code();
        let (is_done, has_yes) = pairs(&mut scene, &mut person, &computer, &code, &mut { ends_at });
        scene.starts_again();
        let is_saved = !scene.phone.store.computers().unwrap().is_empty();
        assert!(!is_saved || has_yes, "{ends_at}: saved without a yes");
        // With the yes, the driver has finished it on its way out.
        assert_eq!(is_saved, has_yes, "{ends_at}");
        were_saved += usize::from(is_saved);

        let mut person = Person::new(&mut scene);
        let has_computers = is_saved;
        assert_eq!(person.stood, Account::Joined { has_computers });
        let keys = scene.phone.store.proof_keys().unwrap();
        let kept = keys.iter().filter(|key| key.standing == Standing::Kept);
        assert_eq!(kept.count(), usize::from(is_saved), "{ends_at}: {keys:?}");
        if is_saved {
            let saved = scene.phone.store.computers().unwrap();
            assert_eq!(saved[0].addresses, [computer.address()], "{ends_at}");
        } else {
            // Once a computer may have seen it, a code is never tried again.
            let was_seen = !computer.log().is_empty();
            let page = person.page();
            person.does(&mut scene, Event::Close);
            person.scans_text(&mut scene, &code);
            while !matches!(
                person.heard.last(),
                Some(Report::Joining(Event::CodeRead(..)))
            ) {
                person.hears(&mut scene);
            }
            let is_used = matches!(
                person.page(),
                Page::PairingEnded {
                    why: PairingEnd::AlreadyUsed,
                    ..
                }
            );
            let is_told = matches!(
                page,
                Page::PairingEnded {
                    why: PairingEnd::DidntFinish,
                    ..
                }
            );
            assert_eq!(is_used, is_told, "{ends_at}: {page:?}");
            assert!(was_seen || !is_used, "{ends_at}: nobody has seen it");
        }
        if is_done {
            break;
        }
        ends_at += 1;
    }
    assert!(ends_at > 5, "{ends_at}");
    assert!(were_saved > 1, "only the last run had a yes");
}

/// A panic in one of the new tasks is heard, too, and the next start goes on.
#[test]
fn a_panic_while_joining_or_pairing_stops_the_driver() {
    type Which = fn(&Line) -> bool;
    let deaths: [(&str, Which); 5] = [
        ("a request", |line| {
            matches!(line, Line::Joining(JoiningLine::Asked(..)))
        }),
        ("joining", |line| {
            matches!(line, Line::Joining(JoiningLine::Done("join")))
        }),
        ("the beginning of a pairing", |line| {
            *line == Line::Joining(JoiningLine::PairingBegun)
        }),
        ("the words", |line| {
            *line == Line::Joining(JoiningLine::Pairing("words"))
        }),
        ("the end of a pairing", |line| {
            matches!(line, Line::Joining(JoiningLine::PairingEnded(_)))
        }),
    ];
    for (name, which) in deaths {
        let mut scene = Scene::dying_and_empty(which);
        let computer = of_the_account(&scene);
        let mut person = Person::new(&mut scene);
        let address = phone_join::Address::new("somebody@example.test");
        let with = phone_join::SignInWith::Email(address);
        person.does(&mut scene, Event::SignIn(with));
        let mut has_scanned = false;
        loop {
            match scene.told() {
                Told::DriverGone => break,
                Told::Report(report) => person.takes(&mut scene, report),
            }
            match person.page() {
                Page::EmailCode {
                    checking: false,
                    trouble: None,
                    ..
                } => {
                    let code = phone_join::Secret::new(phone_net::fakes::MAILED);
                    person.does(&mut scene, Event::EnterCode(code));
                }
                Page::NoComputer { .. } if !has_scanned => {
                    has_scanned = true;
                    person.scans(&mut scene, &computer);
                }
                Page::Pairing {
                    phase: Phase::Words(words),
                    ..
                } => {
                    computer.types(&words);
                }
                Page::Pairing {
                    phase: Phase::DidItAccept,
                    ..
                } => person.does(&mut scene, Event::Accepted(true)),
                _ => {}
            }
        }
        let died = |line: &Line| matches!(line, Line::Died(why) if why == "this one dies");
        assert!(scene.record().iter().any(died), "{name}");
        scene.starts_again();
        let person = Person::new(&mut scene);
        let interrupted = Page::SignIn {
            under_way: None,
            address: None,
            trouble: Some(Trouble::Interrupted),
            phone_name: crate::scene::NAME.to_owned(),
            name_is_empty: false,
        };
        // Whatever it was, there is a page with a way on.
        let page = person.page();
        assert!(
            page == interrupted
                || matches!(
                    page,
                    Page::SignIn { .. }
                        | Page::EmailCode { .. }
                        | Page::NoComputer { .. }
                        | Page::Done
                        | Page::PairingEnded { .. }
                ),
            "{name}: {page:?}"
        );
    }
}
