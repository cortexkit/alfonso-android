//! With nothing to do, nothing happens.

use phone_core::View;

use crate::support::{DAY, MINUTE};
use crate::world::{Tally, at_rest};

#[test]
fn at_rest_nothing_happens_for_a_day() {
    for view in [View::Home, View::Bell, View::Rooms] {
        for front in [true, false] {
            let mut world = at_rest(5);
            world.show(view.clone());
            if !front {
                world.go_back();
            }
            world.run(2 * MINUTE);
            assert_eq!(world.account, front);
            world.forget_the_past();
            let (turns, jobs) = (world.core_turns(), world.jobs);
            world.run(DAY);
            assert_eq!(world.core_turns(), turns, "the loop was woken for nothing");
            assert_eq!(world.jobs, jobs, "something was written");
            assert_eq!(world.tally, Tally::default());
            assert!(world.screens.batches.is_empty());
        }
    }
}
