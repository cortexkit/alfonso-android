//! Which computer is asked, and when again.

use phone_pictures::{Body, Event, Use};
use phone_views::Mood;

use crate::support::{HOUR, Look, MINUTE, SECOND, computer};
use crate::world::{Fate, World};

#[test]
fn two_computers_that_disagree_are_each_asked_once() {
    let mut world = World::good(2, 2);
    world.want();
    // Both have changed the picture since they have named it, each in its own way.
    world.paint(0, 0, Some(Look(40)));
    world.paint(1, 0, Some(Look(41)));
    world.up(0);
    world.up(1);
    world.all_ends();
    let calls = world.work.calls;
    // One had both Fonsos to answer for, the other one only this.
    assert_eq!(calls, 2);
    for minute in 0..60 {
        world.wait(MINUTE);
        world.moods[1] = [Mood::Neutral, Mood::Working][minute % 2];
        world.want();
        world.up(minute % 2);
        world.back();
        world.front();
        world.all_ends();
    }
    assert_eq!(world.work.calls, calls);

    // Its own picture came with the answer, so nobody has to be asked when it's named at last.
    world.names(0);
    world.all_ends();
    assert!(world.shows(0, Use::Dock, Look(40), Mood::Neutral));
    assert_eq!(world.work.calls, calls);
}

#[test]
fn a_computer_that_has_named_its_pictures_anew_is_asked_again() {
    let mut world = World::good(1, 2);
    world.want();
    world.paint(0, 0, None);
    world.up(0);
    world.all_ends();
    assert_eq!(world.work.calls, 1);
    let first = Look::good().next();
    world.paint(0, 0, first);
    world.names(0);
    world.all_ends();
    assert_eq!(world.work.calls, 2);
    assert!(world.face(0, Use::Dock).file.is_some());
}

#[test]
fn an_answer_from_before_the_new_names_says_nothing_about_them() {
    let mut world = World::good(1, 1);
    let look = world.look(0);
    world.want();
    world.paint(0, 0, None);
    world.up(0);
    // The picture is there again, and the computer says so while the old answer is still on its way.
    let (id, asked) = (world.look_now(), world.asks_now());
    assert_eq!(asked, [(computer(0), 1)]);
    world.paint(0, 0, Some(look));
    world.names(0);
    world.loses_a_report();
    let none = Body(br#"{"result":{"avatars":[]}}"#.to_vec());
    world.event(Event::Looked(id, Some(none)));
    world.all_ends();
    assert!(world.shows(0, Use::Dock, look, Mood::Neutral));
    assert_eq!(world.work.calls, 2);
}

#[test]
fn a_computer_that_has_nothing_to_do_is_asked_before_one_that_is_busy() {
    let mut world = World::good(2, 10);
    world.want();
    world.up(0);
    assert_eq!(world.asks_now(), [(computer(0), 4)]);
    world.up(1);
    assert_eq!(world.asks_now(), [(computer(0), 4), (computer(1), 4)]);
    world.all_ends();
    assert_eq!(world.work.calls, 3);
}

#[test]
fn after_a_failure_the_next_one_is_asked_and_the_first_one_later() {
    for fate in [Fate::Nothing, Fate::Nonsense] {
        let mut world = World::good(2, 1);
        world.want();
        world.computers[0].fate = fate;
        world.computers[1].fate = fate;
        world.up(0);
        world.up(1);
        assert_eq!(world.asks_now(), [(computer(0), 1)]);
        world.one_ends();
        assert_eq!(world.asks_now(), [(computer(1), 1)]);
        world.one_ends();
        assert!(world.is_idle());

        // Again after 5 seconds, and then after 30.
        for (number, pause) in [5, 30].into_iter().enumerate() {
            world.wait(pause * SECOND - 1);
            assert!(world.is_idle());
            world.wait(1);
            assert_eq!(world.asks_now(), [(computer(0), 1)]);
            world.one_ends();
            world.one_ends();
            assert_eq!(world.work.calls, 4 + 2 * number);
        }
        // Then a new session has to come.
        assert_eq!(world.pictures.wake_at(), None);
        world.wait(HOUR);
        assert_eq!(world.work.calls, 6);
        world.computers[1].fate = Fate::Good;
        world.up(1);
        world.all_ends();
        assert_eq!(world.work.calls, 7);
        assert!(world.face(0, Use::Dock).file.is_some());
    }
}

#[test]
fn a_broken_row_costs_only_its_own_fonso() {
    let mut world = World::good(1, 8);
    world.want();
    world.computers[0].fate = Fate::OneBroken;
    world.up(0);
    world.one_ends();
    world.computers[0].fate = Fate::Good;
    // The next four are asked for at once, without the broken one.
    world.all_ends();
    assert_eq!((world.work.calls, world.work.drawings), (2, 7));
    world.wait(5 * SECOND);
    world.all_ends();
    assert_eq!((world.work.calls, world.work.drawings), (3, 8));
}

#[test]
fn a_silent_computer_is_not_asked_and_its_call_goes_to_another_one() {
    let mut world = World::good(2, 3);
    world.want();
    assert!(world.is_idle());
    world.up(0);
    world.up(1);
    assert_eq!(world.asks_now(), [(computer(0), 3)]);
    world.down(0);
    assert_eq!(world.asks_now(), [(computer(1), 3)]);
    world.all_ends();
    assert_eq!(world.work.drawings, 3);
}

#[test]
fn a_call_whose_end_is_lost_holds_up_the_computer_for_40_seconds_at_most() {
    let mut world = World::good(1, 1);
    world.want();
    world.up(0);
    world.loses_a_report();
    // An event that isn't a tick ends no wait: the answer may stand behind it in the queue.
    world.now += HOUR;
    world.want_the_same();
    world.event(Event::Front);
    assert_eq!(world.work.calls, 1);
    assert!(world.pictures.wake_at().is_some_and(|at| at <= world.now));
    world.event(Event::Tick);
    world.wait(5 * SECOND);
    world.all_ends();
    assert!(world.face(0, Use::Dock).file.is_some());
}

#[test]
fn what_nobody_needs_any_more_is_kept_all_the_same() {
    let mut world = World::good(1, 100);
    world.want();
    world.up(0);
    world.middle = 0;
    world.want();
    world.one_ends();
    // The four of the middle have come, though the dock is somewhere else by now.
    assert!((world.store).contains_key(&Look::good().nth(50).unwrap().fingerprint()));
}
