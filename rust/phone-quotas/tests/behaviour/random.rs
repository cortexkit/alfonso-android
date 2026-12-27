//! Everything at once: random worlds, with the promises of [`World`] looked at after every event.

use std::collections::BTreeSet;
use std::sync::Mutex;

use crate::support::{MINUTE, SECOND, cases};
use crate::world::World;

/// One thing that happens in the world or that the person does.
fn anything(world: &mut World) {
    let paired = world.paired();
    let place = paired[world.random.below(paired.len())];
    match world.random.below(47) {
        0..11 => _ = world.holds_a_button(false),
        11..17 => world.open_or_close(),
        17..21 => world.is_read_anew(place),
        21..24 => world.somebody_works(),
        24..26 => world.has_other_accounts(place),
        26 | 27 => world.goes_away(place),
        28..32 => world.comes_back(place),
        32 => world.a_watch_breaks(place),
        33 => world.show(false),
        34 => world.show(true),
        35 => world.touch(true),
        36 | 37 => world.touch(false),
        38 if world.random.once_in(6) && paired.len() > 1 => {
            world.unpair(place);
            world.pair();
        }
        39 if world.random.once_in(3) => world.start_anew(),
        40 if world.random.once_in(3) => world.forgets(place),
        41 if world.random.once_in(3) => a_day_goes_by(world),
        42 | 43 => they_ask_again_later(world),
        44 | 45 => world.is_locked_or_opened(place),
        46 if world.random.once_in(4) => world.updates(place),
        _ => {}
    }
    world.notes_the_outcomes();
}

/// The phone lies there, or the app is closed, or somebody looks at the page all the time.
fn a_day_goes_by(world: &mut World) {
    let span = world.random.between(12 * 60 * MINUTE, 30 * 60 * MINUTE);
    match world.random.below(8) {
        0..3 => world.is_closed_for(span),
        3 => world.run(span),
        _ => {
            world.show(false);
            world.run(span);
            world.show(true);
        }
    }
}

/// The person holds again some time after a lost answer, and then the computer of that request can't be asked any more. How long the other
/// computers have to wait depends on this second hold, and not on the first one. Without a step of its own, a random world seldom has a
/// second hold and the loss of its computer one after the other.
fn they_ask_again_later(world: &mut World) {
    let span = world.random.between(0, 90 * MINUTE);
    world.run(span);
    let Some(place) = world.asks_again() else {
        return;
    };
    let span = world.random.between(0, 2 * MINUTE);
    world.run(span);
    if world.random.once_in(3) {
        world.start_anew();
    }
    if world.random.once_in(2) {
        world.signs_everybody_out(place);
        world.asks_again();
    } else if world.paired().contains(&place) && world.paired().len() > 1 {
        world.unpair(place);
        world.pair();
    }
}

fn step(world: &mut World) {
    anything(world);
    let span = match world.random.below(20) {
        0..6 => 0,
        6..12 => world.random.between(0, 5 * SECOND),
        12..18 => world.random.between(0, 50 * SECOND),
        18 => world.random.between(0, 10 * MINUTE),
        _ => world.random.between(0, 60 * MINUTE),
    };
    world.run(span);
    world.notes_the_outcomes();
}

#[test]
fn whatever_happens_the_promises_hold() {
    let seen = Mutex::new((BTreeSet::new(), 0, 0));
    cases("whatever_happens", 480, |case| {
        let mut world = World::new(1 + (case % 3) as usize, case);
        for _ in 0..150 {
            step(&mut world);
        }
        world.comes_to_rest();
        let mut seen = seen.lock().expect("no other thread panicked");
        seen.0.extend(world.outcomes.iter().copied());
        seen.1 += world.uses();
        seen.2 += world.forgotten;
    });
    // A world in which something never happens proves nothing about it.
    if std::env::var("PHONE_QUOTAS_CASE").is_err() {
        let (seen, uses, forgotten) = seen.into_inner().expect("no thread panicked");
        assert_eq!(seen.len(), 12, "{seen:?}");
        assert!(uses > 400, "only {uses} resets were used");
        assert!(forgotten > 0, "no computer has forgotten anything");
    }
}

#[test]
fn the_app_can_end_at_every_single_step() {
    cases("the_app_can_end", 16, |case| {
        let play = |ends_at: Option<u64>| {
            let mut world = World::new(2, case);
            world.ends_at = ends_at.map(|step| world.handled + step);
            let before = world.handled;
            for _ in 0..25 {
                world.open_or_close();
                world.holds_a_button(false);
                let span = world.random.between(0, 40 * SECOND);
                world.run(span);
            }
            let handled = world.handled - before;
            world.comes_to_rest();
            handled
        };
        for step in 1..=play(None) {
            play(Some(step));
        }
    });
}
