//! What it costs to be up to date, counted for one computer.

use phone_link::{Thing, WatchEnd};

use crate::support::{HOUR, SECOND};
use crate::world::{Conduct, GOOD, OnRead, OnWatch, WATCHED, World};

#[test]
fn a_start_with_nothing_on_the_disk_costs_twelve_requests() {
    let mut world = World::new(1, 1);
    world.front();
    world.run(20 * SECOND);
    assert_eq!(world.behind(), []);
    assert_eq!(world.tally.watches.values().sum::<u32>(), 6);
    let readings: Vec<(Thing, u32)> = world.tally.readings.clone().into_iter().collect();
    let read = [
        (Thing::Questions, 1),
        (Thing::Approvals, 1),
        (Thing::Names, 1),
        (Thing::Places, 1),
        (Thing::OwnProof, 1),
        (Thing::Rooms, 1),
    ];
    assert_eq!(readings, read);
    assert_eq!(world.tally.requests(), 12);
}

#[test]
fn a_return_after_an_hour_in_which_nothing_happened_costs_eight_requests() {
    let mut world = World::at_rest();
    world.back();
    world.run(HOUR);
    world.forget_the_past();
    world.front();
    world.run(20 * SECOND);
    assert_eq!(world.behind(), []);
    assert_eq!(world.tally.watches.values().sum::<u32>(), 6);
    let readings: Vec<(Thing, u32)> = world.tally.readings.clone().into_iter().collect();
    assert_eq!(readings, [(Thing::Places, 1), (Thing::OwnProof, 1)]);
    assert_eq!(world.tally.requests(), 8);
    assert_eq!(world.tally.checks, 0, "a new link needs no check");
}

#[test]
fn a_return_within_half_a_minute_costs_one_check() {
    let mut world = World::at_rest();
    world.back();
    world.run(29 * SECOND);
    world.front();
    world.run(20 * SECOND);
    assert_eq!(world.tally.requests(), 0);
    assert_eq!(world.tally.checks, 1);
    assert_eq!(world.tally.links, 0);
}

#[test]
fn an_open_app_in_which_nothing_happens_does_nothing() {
    let mut world = World::at_rest();
    let handled = world.handled;
    world.run(24 * HOUR);
    assert_eq!(world.log, []);
    assert_eq!(world.handled, handled, "it was woken for nothing");
}

#[test]
fn a_computer_that_ends_every_watch_at_once_gets_about_one_attempt_a_minute() {
    // The most polite word and one that says "wait" lead to the same.
    for end in [WatchEnd::Restarted, WatchEnd::NotNow] {
        let mut world = World::at_rest();
        let bad = Conduct {
            watch: OnWatch::EndAfter(0, end),
            ..GOOD
        };
        world.behave(crate::links::ONE, bad);
        for thing in WATCHED {
            world.end_watch(crate::links::ONE, thing, end);
        }
        world.run(HOUR);
        for thing in WATCHED {
            let watches = world.tally.watches[&thing];
            assert!((60..70).contains(&watches), "{thing:?}: {watches}");
            // It's read every half minute instead, and that comes on top.
            let readings = world.tally.readings[&thing];
            println!("{end:?} {thing:?}: {watches} watches, {readings} readings");
            assert!((115..=185).contains(&readings), "{thing:?}: {readings}");
        }
    }
}

#[test]
fn a_computer_that_refuses_everything_for_now_is_asked_less_and_less() {
    let mut world = World::at_rest();
    let bad = Conduct {
        watch: OnWatch::Refuse(WatchEnd::NotNow),
        read: OnRead::Refuse(phone_link::Refusal::NotNow),
        ..GOOD
    };
    world.behave(crate::links::ONE, bad);
    for thing in WATCHED {
        world.end_watch(crate::links::ONE, thing, WatchEnd::NotNow);
    }
    world.run(HOUR);
    for thing in WATCHED {
        let watches = world.tally.watches[&thing];
        assert!(watches < 70, "{thing:?}: {watches}");
        let readings = world.tally.readings.get(&thing).copied().unwrap_or(0);
        assert!(readings < 135, "{thing:?}: {readings}");
    }
}
