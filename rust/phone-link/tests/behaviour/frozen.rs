//! Android stops the app at any moment and lets it go on later. No timer runs meanwhile, and everything that has come
//! is handled at once.

use phone_link::{ComputerId, Standing, Thing, WatchEnd};

use crate::links::ONE;
use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::{Conduct, GOOD, OnRead, OnWatch, World};

/// Stops the app for an hour and brings the person back. The timer that is long over comes first or last.
fn stopped_for_an_hour(world: &mut World, timer_first: bool) {
    world.stop();
    world.run(HOUR);
    world.forget_the_past();
    let timer_after = if timer_first { 0 } else { usize::MAX };
    world.go_on(Some(usize::MAX), timer_after);
}

#[test]
fn the_return_wins_over_the_timer_that_should_have_closed_everything() {
    for timer_first in [true, false] {
        for before in [0, SECOND, 15 * SECOND, 29 * SECOND] {
            let mut world = World::at_rest();
            world.back();
            world.run(before);
            stopped_for_an_hour(&mut world, timer_first);
            world.run(MINUTE);
            assert_eq!(world.tally.checks, 1);
            assert_eq!(world.tally.account_checks, 1);
            assert_eq!(world.tally.accounts, 0, "it was never closed");
            assert_eq!(world.tally.requests(), 0, "the session has survived");
            assert_eq!(world.tally.links, 0);
            let told: Vec<Standing> = world.told.iter().map(|(.., told)| *told).collect();
            assert_eq!(told, [Standing::Connecting, Standing::Answering]);
            assert_eq!(world.wake_at(), None);
        }
    }
}

#[test]
fn everything_is_closed_a_second_later_when_nobody_returns() {
    let mut world = World::at_rest();
    world.back();
    world.run(10 * SECOND);
    world.stop();
    world.run(HOUR);
    world.go_on(None, 0);
    assert_eq!(world.links(), 1);
    assert!(world.has_account());
    world.run(SECOND);
    assert_eq!(world.links(), 0);
    assert!(!world.has_account());
    assert_eq!(world.wake_at(), None);
}

#[test]
fn a_session_that_died_meanwhile_is_found_and_replaced() {
    let mut world = World::at_rest();
    world.back();
    world.run(SECOND);
    world.stop();
    world.break_session(ONE, HOUR + MINUTE);
    stopped_for_an_hour(&mut world, true);
    world.run(10 * SECOND);
    assert_eq!(world.behind(), []);
    assert_eq!(world.tally.requests(), 8);
}

#[test]
fn a_reading_survives_a_stop_at_every_point() {
    for timer_first in [true, false] {
        for point in 0..35 {
            let mut world = World::at_rest();
            let slow = Conduct {
                read: OnRead::Answer(SECOND),
                ..GOOD
            };
            world.behave(ONE, slow);
            world.change(ONE, Thing::Names);
            world.back();
            world.run(point * 50);
            stopped_for_an_hour(&mut world, timer_first);
            world.run(10 * SECOND);
            assert_eq!(world.behind(), [], "stopped after {} ms", point * 50);
            assert_eq!(world.standing(ONE), Standing::Answering);
            assert_eq!(world.wake_at(), None);
        }
    }
}

#[test]
fn a_rest_survives_a_stop_at_every_point() {
    for timer_first in [true, false] {
        for point in 0..30 {
            let mut world = World::at_rest();
            let bad = Conduct {
                watch: OnWatch::Refuse(WatchEnd::NotNow),
                ..GOOD
            };
            for thing in [Thing::Fleet, Thing::Names] {
                world.behave_for(ONE, thing, bad);
                world.end_watch(ONE, thing, WatchEnd::NotNow);
            }
            world.run(MINUTE);
            world.back();
            world.run(point * SECOND);
            world.stop();
            world.behave(ONE, GOOD);
            world.change(ONE, Thing::Fleet);
            stopped_for_an_hour(&mut world, timer_first);
            world.run(SECOND);
            assert_eq!(world.behind(), [], "stopped after {point} s");
            assert!(world.tally.requests() <= 3, "the rests end once");
        }
    }
}

#[test]
fn the_closing_survives_a_stop_at_every_point() {
    for timer_first in [true, false] {
        for point in 0..12 {
            let mut world = World::at_rest();
            world.back();
            world.run(29 * SECOND + point * 200);
            stopped_for_an_hour(&mut world, timer_first);
            world.run(10 * SECOND);
            assert_eq!(world.behind(), []);
            assert!(world.tally.requests() <= 8);
            assert_eq!(world.wake_at(), None);
        }
    }
}

#[test]
fn a_short_stop_never_makes_a_computer_silent() {
    let mut world = World::at_rest();
    world.behave(
        ONE,
        Conduct {
            read: OnRead::Answer(3 * SECOND),
            ..GOOD
        },
    );
    world.change(ONE, Thing::Names);
    world.run(SECOND);
    world.back();
    world.stop();
    world.run(25 * SECOND);
    world.forget_the_past();
    world.go_on(Some(0), 0);
    world.run(MINUTE);
    assert_eq!(world.told, []);
    assert_eq!(world.behind(), []);
}

#[test]
fn all_computers_come_back_after_a_night() {
    let mut world = World::new(3, 1);
    world.front();
    world.run(MINUTE);
    world.back();
    world.run(20 * SECOND);
    world.stop();
    world.break_sessions(0);
    world.vanish(ComputerId(2), 0);
    world.run(8 * HOUR);
    world.go_on(Some(1), 2);
    world.run(20 * SECOND);
    let standings = [1, 2, 3].map(|computer| world.standing(ComputerId(computer)));
    let expected = [Standing::Answering, Standing::Silent, Standing::Answering];
    assert_eq!(standings, expected);
}
