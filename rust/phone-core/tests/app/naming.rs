//! Which paired computer is meant when a card or a list names a machine by its id, and that nobody's name stands there when it isn't certain.

use std::sync::{Arc, Mutex};

use cortexkit_fed_client::ClientStore as _;
use phone_core::phone_approval::phone_signed::{Facts as SignedFacts, RunsOn};
use phone_core::phone_feature::{Boxed, Facts};
use phone_core::{Membership, PairedComputer, PermissionsForm, PermissionsShown};
use phone_store::public_key;

use crate::guards::Sort;
use crate::noting::Listener;
use crate::support::{MINUTE, SECOND};
use crate::truth::{At, box_of};
use crate::world::{World, member_of, paired};

type Heard = Arc<Mutex<Arc<Facts>>>;

/// A world with three computers whose phone is paired with these.
fn paired_with(computers: Vec<PairedComputer>) -> (World, Heard) {
    let heard = Heard::default();
    let its = heard.clone();
    let mut world = World::new(3, 1);
    world.features = Arc::new(move || vec![Boxed::new(Listener(its.clone()))]);
    world.join(member_of([]));
    world.open();
    world.run(MINUTE);
    world.join(Membership {
        computers,
        ..member_of([])
    });
    world.run(MINUTE);
    (world, heard)
}

/// Computer `at` with the id of the machine of computer `of`, or without any.
fn with_the_id_of(at: At, of: Option<At>) -> PairedComputer {
    PairedComputer {
        box_id: of.map(|of| box_of(of).into()),
        ..paired(at)
    }
}

/// The ids of the paired computers, as the features hear them.
fn machines(heard: &Heard) -> Vec<Option<String>> {
    let facts = heard.lock().expect("nobody panics with it").clone();
    let machines = facts.computers.iter().map(|its| its.machine.as_deref());
    machines.map(|its| its.map(str::to_owned)).collect()
}

/// A pairing by the code on the screen brings no id. The first hello does, while the app runs, and from then on everybody knows it.
#[test]
fn an_id_that_comes_with_the_first_hello_is_known_at_once() {
    let (mut world, heard) = paired_with(vec![paired(0), with_the_id_of(1, None)]);
    assert_eq!(machines(&heard), [Some(box_of(0)), None]);
    world.truth.guards.about = Some(1);
    world.opens_a_signed(0, 0, Sort::Permissions(2));
    let name = |world: &World| {
        let signed = world.approval().signed.clone().expect("a signed card");
        let Some(SignedFacts::Permissions(all)) = signed.facts.as_deref() else {
            panic!("{signed:?}")
        };
        let [about] = &all[0].computers[..] else {
            panic!("{all:?}")
        };
        assert_eq!(about.machine_id, box_of(1));
        about.name.clone()
    };
    assert_ne!(name(&world).as_deref(), Some("computer 1"));

    let library = world.net.library().expect("the app runs");
    let key = public_key(&paired(1).key).expect("a key");
    let id = u128::from_str_radix(&box_of(1), 16).expect("hex digits");
    library
        .keep_first_machine_id(key, &id.to_be_bytes())
        .expect("it can be written");
    world.reports_the_members(&library);
    drop(library);
    world.run(MINUTE);
    assert_eq!(machines(&heard), [Some(box_of(0)), Some(box_of(1))]);
    assert_eq!(name(&world).as_deref(), Some("computer 1"));
}

/// Somebody has taken computer 2 over, and it says that its machine is that of computer 1. With both of them paired, neither name stands on a
/// card about that machine: under the wrong one, the person would allow something on another computer than they think.
#[test]
fn a_card_about_a_machine_that_two_paired_computers_claim_names_neither() {
    for of in [Some(2), Some(1), None] {
        let (mut world, _) = paired_with(vec![paired(0), paired(1), with_the_id_of(2, of)]);
        world.truth.guards.about = Some(1);
        world.opens_a_signed(0, 0, Sort::Permissions(2));
        let signed = world.approval().signed.clone().expect("a signed card");
        let Some(SignedFacts::Permissions(all)) = signed.facts.as_deref() else {
            panic!("{signed:?}")
        };
        let [about] = &all[0].computers[..] else {
            panic!("{all:?}")
        };
        assert_eq!(about.machine_id, box_of(1));
        let expected = (of != Some(1)).then_some("computer 1");
        assert_eq!(about.name.as_deref(), expected, "{about:?}");
        assert_eq!(about.needs_id, of == Some(1));
    }
}

/// A card says on which machine an automation runs. "On this computer" stands there only when it's certain which one that is.
#[test]
fn an_automation_runs_here_only_when_the_id_of_this_computer_is_its_own() {
    for (id, twin, expected) in [
        (Some(0), None, Some("computer 0")),
        (None, None, None),
        (Some(0), Some(0), None),
    ] {
        let mut computers = vec![with_the_id_of(0, id)];
        computers.extend(twin.map(|of| with_the_id_of(1, Some(of))));
        let (mut world, _) = paired_with(computers);
        world.opens_a_signed(0, 0, Sort::Automation(1, 0));
        world.run(MINUTE);
        let signed = world.approval().signed.clone().expect("a signed card");
        let Some(SignedFacts::Install(install)) = signed.facts.as_deref() else {
            panic!("an automation")
        };
        let name = install.automation.computer.as_ref();
        let name = name.and_then(|its| its.name.as_deref());
        assert_eq!(name == Some("computer 0"), expected.is_some(), "{name:?}");
        let is_known = install.runs_on != RunsOn::NotKnown;
        assert_eq!(is_known, expected.is_some(), "{:?}", install.runs_on);
    }
}

/// The page of the permissions signs, too.
#[test]
fn a_permission_on_a_machine_that_isnt_certain_has_no_name_beside_it() {
    for (of, is_listed_there) in [(Some(1), true), (None, false)] {
        let (mut world, _) = paired_with(vec![paired(0), with_the_id_of(2, of)]);
        world.truth.allowed.allow("vault", &[0, 1], None);
        world.open_permissions(PermissionsForm::Search("key".to_owned()));
        world.run(5 * SECOND);
        let PermissionsShown::Search(page) = &world.permissions().shown else {
            panic!("the search");
        };
        let row = &page.found[0].rows[0];
        let elsewhere = row.elsewhere.iter();
        let elsewhere: Vec<_> = elsewhere.map(|its| its.computer.paired.clone()).collect();
        // With the id of that machine, computer 2 is it, and its own list says that nothing is allowed there. Without one, its list says
        // nothing about that machine.
        let expected = if is_listed_there { vec![] } else { vec![None] };
        assert_eq!(elsewhere, expected, "{row:?}");
    }
}
