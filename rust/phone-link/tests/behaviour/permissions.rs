//! What may be done without asking: read while its page is shown, at once and then every half minute.

use phone_link::{Refusal, Thing};

use crate::links::ONE;
use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::{Conduct, GOOD, OnRead, World, on_screen};

const LIST: Thing = Thing::Permissions;

/// How often it was read since the last look.
fn readings(world: &mut World) -> u32 {
    let readings = world.tally.readings.get(&LIST).copied();
    world.forget_the_past();
    readings.unwrap_or(0)
}

/// A phone whose page has just been opened.
fn opened() -> World {
    let mut world = World::at_rest();
    world.show(vec![on_screen(ONE, LIST)]);
    world
}

#[test]
fn it_is_read_when_the_page_opens_and_then_every_half_minute() {
    let mut world = opened();
    assert_eq!(readings(&mut world), 1);
    world.run(29 * SECOND);
    assert_eq!(readings(&mut world), 0);
    world.run(SECOND);
    assert_eq!(readings(&mut world), 1);
    world.run(10 * MINUTE);
    assert_eq!(readings(&mut world), 20);
    assert!(!world.open_watches().contains(&LIST));
}

#[test]
fn nothing_is_read_and_nothing_wakes_the_phone_once_the_page_is_left() {
    let mut world = opened();
    world.run(10 * SECOND);
    readings(&mut world);
    world.show(vec![]);
    world.must_read(ONE, LIST);
    world.run(HOUR);
    assert_eq!(readings(&mut world), 0);
    assert_eq!(world.wake_at(), None);
}

#[test]
fn a_page_that_is_opened_again_at_once_is_read_once_more() {
    let mut world = opened();
    world.run(10 * SECOND);
    world.show(vec![]);
    world.run(5 * SECOND);
    readings(&mut world);
    // The caller says that it wants it now, and then that it's shown.
    world.must_read(ONE, LIST);
    world.show(vec![on_screen(ONE, LIST)]);
    assert_eq!(readings(&mut world), 1);
    world.run(29 * SECOND);
    assert_eq!(readings(&mut world), 0);
}

#[test]
fn a_tap_reads_at_once_but_never_beside_a_reading_that_is_under_way() {
    let mut world = opened();
    world.run(SECOND);
    readings(&mut world);
    world.must_read(ONE, LIST);
    assert_eq!(readings(&mut world), 1, "it doesn't keep its distance");

    world.run(SECOND);
    let slow = Conduct {
        read: OnRead::Answer(8 * SECOND),
        ..GOOD
    };
    world.behave(ONE, slow);
    world.must_read(ONE, LIST);
    world.must_read(ONE, LIST);
    assert_eq!(readings(&mut world), 1);
    world.run(7 * SECOND);
    assert_eq!(readings(&mut world), 0);
    world.run(2 * SECOND);
    assert_eq!(
        readings(&mut world),
        1,
        "the one that is owed since the tap"
    );
}

#[test]
fn a_new_session_reads_it() {
    let mut world = opened();
    world.run(5 * SECOND);
    readings(&mut world);
    world.break_session(ONE, 0);
    world.run(5 * SECOND);
    assert_eq!(readings(&mut world), 1);
}

/// Somebody looks at the page, and the way to the permissions may be opened just then.
#[test]
fn no_refusal_ends_it_and_a_tap_does_not_wait_for_the_next_try() {
    for refusal in [
        Refusal::NotAllowed,
        Refusal::TooLarge,
        Refusal::NotNow,
        Refusal::Updating,
    ] {
        let mut world = World::at_rest();
        let refuses = Conduct {
            read: OnRead::Refuse(refusal),
            ..GOOD
        };
        world.behave_for(ONE, LIST, refuses);
        world.show(vec![on_screen(ONE, LIST)]);
        world.run(5 * MINUTE);
        readings(&mut world);
        world.run(5 * MINUTE);
        let tries = readings(&mut world);
        assert!((8..=14).contains(&tries), "{refusal:?}: {tries}");
        world.must_read(ONE, LIST);
        assert_eq!(readings(&mut world), 1, "{refusal:?}");
    }
}
