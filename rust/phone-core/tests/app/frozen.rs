//! Android stops the app in the back at any point and lets it go on an hour later, when the person comes back.

use phone_core::{Reach, Signal};

use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::at_rest;

/// The app has been in the back for some seconds, is stopped at one point after the other of the turns that it still does
/// there, and is in front again when it goes on. Its timer, which would close everything after half a minute, is long
/// over then. The return must be seen first: the session lives, and there's nothing to be opened again.
#[test]
fn the_return_is_seen_before_the_timers_at_every_point_of_a_turn() {
    let mut points = 0;
    for after in 0.. {
        let mut world = at_rest(3);
        world.go_back();
        world.run(20 * SECOND);
        // So that there's more than one turn to be stopped in.
        world.change_truth(|truth| {
            truth.fonsos.values_mut().next().expect("one").words = Some("new".into());
        });
        world.change_truth(|truth| {
            truth.hire(0);
        });
        world.forget_the_past();
        world.stops_and_returns_in_front(after, HOUR);
        world.run(9 * SECOND);
        if world.clock.takes_back_the_stop() {
            // There are no more points before the timer.
            break;
        }
        points += 1;
        world.run(MINUTE);
        world.check_pages();
        assert_eq!(
            world.tally.links, 0,
            "stopped at point {after}, everything was closed"
        );
        assert_eq!(world.tally.checks, 1, "stopped at point {after}");
        assert_eq!(world.tally.account_checks, 1, "stopped at point {after}");
        assert_eq!(world.tally.accounts, 0, "stopped at point {after}");
        assert!(world.tally.watches.is_empty(), "stopped at point {after}");
    }
    assert!(points >= 10, "only {points} points");
}

/// The news of the return comes a moment after the app goes on, and the timer that is over is what the loop finds first.
#[test]
fn a_return_that_is_told_a_moment_late_still_closes_nothing() {
    let mut world = at_rest(3);
    world.go_back();
    world.run(20 * SECOND);
    world.forget_the_past();
    world.stop(true);
    world.run(HOUR);
    world.stop(false);
    world.run(SECOND / 2);
    world.go_front();
    world.run(MINUTE);
    world.check_pages();
    assert_eq!(world.tally.links, 0);
    assert_eq!(world.tally.requests(), 0);
}

/// While the phone sleeps, the time that the pages speak of goes on, and that of the program doesn't.
#[test]
fn what_is_over_after_a_night_is_found_at_the_return() {
    let mut world = at_rest(3);
    world.go_back();
    world.run(20 * SECOND);
    world.break_sessions(0);
    world.clock.sleep_through(8 * HOUR);
    world.go_front();
    world.settle();
    for row in &world.screens.home.rows {
        // Nobody may look as if it had answered just now.
        assert!(
            matches!(row.reach, Some(Reach::Connecting { .. })),
            "{:?}",
            row.reach
        );
    }
    world.run(MINUTE);
    world.check_pages();
}

/// A changed time of day wakes nothing by itself.
#[test]
fn a_changed_time_of_day_shows_when_it_is_told() {
    let mut world = at_rest(1);
    let ends_at = world.real() + 5 * HOUR;
    world.change_truth(|truth| {
        let id = truth.fonsos.keys().next().expect("one").clone();
        truth.file_card(0, &id, Some(ends_at));
    });
    world.run(MINUTE);
    assert_eq!(world.screens.home.rows[0].badge.waiting, 1);
    world.clock.set_real(ends_at + 1);
    world.signal(Signal::TimeChanged);
    world.settle();
    assert_eq!(world.screens.home.rows[0].badge.waiting, 0);
    assert!(world.screens.bell.rows[0].ended);
}
