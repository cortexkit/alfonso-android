//! A reading ends without an answer, and the app is put away before the next one.
//!
//! The keeper owes itself what a reading should have brought. But when everything is closed, or the computer has refused for the
//! rest of the session, it can come to the next watch without that debt. The watch goes on from its cursor at the return, and
//! says nothing when nothing has changed. So the pages must know that the list was never read. They ask for it only if they
//! have heard that the answer won't come. The list of rooms shows it best: no other thing asks for it.

use phone_core::{Part, Refusal, View, WatchEnd};

use crate::computer::Service;
use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::{Conduct, World, at_rest};

/// A world whose person looks at the rooms from the start on, so that they are read before most other things. The computer has one.
fn at_the_rooms(conduct: Conduct) -> World {
    let mut world = World::new(1, 1);
    world.change_truth(|truth| {
        truth.hire(0);
        truth.rooms.insert((0, "rm_1".into()), 1);
    });
    world.behave(0, Service::Rooms, conduct);
    world.open();
    world.show(View::Rooms);
    world
}

/// The app is in the back for an hour, and then the person looks at the rooms again. Now the computer is well.
fn goes_away_and_returns(world: &mut World) {
    world.go_back();
    world.run(HOUR);
    for service in crate::computer::EVERY {
        world.is_good_at(0, service);
    }
    world.forget_the_past();
    world.go_front();
    world.show(View::Rooms);
    world.run(MINUTE);
    assert_eq!(world.tally.watches[&Service::Rooms], 1);
}

/// What was read of the rooms is kept.
fn has_the_rooms(world: &mut World) -> bool {
    world.go_back();
    world.run(MINUTE);
    world.end_core();
    let store = phone_store::open(phone_store::Opening {
        folder: world.folder.path(),
        app_version: "1.0",
        fresh_cache: false,
    });
    let restored = store.expect("the files are good").restored;
    restored.iter().any(|input| {
        let phone_views::Input::Restored { part, body, .. } = input else {
            return false;
        };
        *part == Part::Rooms && String::from_utf8_lossy(body).contains("rm_1")
    })
}

#[test]
fn a_list_whose_reading_was_under_way_when_everything_was_closed_is_read_after_the_return() {
    let mut world = at_the_rooms(Conduct::Slow(10 * MINUTE));
    world.run(2 * SECOND);
    assert_eq!(world.tally.readings[&Service::Rooms], 1);
    goes_away_and_returns(&mut world);
    assert_eq!(world.tally.readings.get(&Service::Rooms), Some(&1));
    assert!(has_the_rooms(&mut world));
}

#[test]
fn a_list_whose_reading_was_refused_or_lost_is_read_after_the_return() {
    for conduct in [
        Conduct::RefusesReadings(Refusal::TooLarge),
        Conduct::LosesReadings,
    ] {
        let mut world = at_the_rooms(conduct);
        world.run(MINUTE);
        // The next try is due in half a minute, or in the next session. The app is closed before.
        goes_away_and_returns(&mut world);
        assert_eq!(
            world.tally.readings.get(&Service::Rooms),
            Some(&1),
            "{conduct:?}"
        );
        assert!(has_the_rooms(&mut world), "{conduct:?}");
    }
}

/// The keeper has given the reading up, and the next one waits in the queue behind others when the app is closed.
#[test]
fn a_list_whose_reading_took_too_long_is_read_after_the_return() {
    let mut world = at_the_rooms(Conduct::Slow(10 * MINUTE));
    for service in [Service::Questions, Service::Approvals, Service::Names] {
        world.behave(0, service, Conduct::Slow(10 * MINUTE));
    }
    world.run(2 * SECOND);
    assert_eq!(world.tally.readings[&Service::Rooms], 1);
    // Nobody looks at the rooms any more, so the three others are more urgent, and there's no place for a fourth.
    world.show(View::Home);
    world.run(23 * SECOND);
    assert_eq!(
        world.tally.readings[&Service::Questions],
        2,
        "all were given up"
    );
    assert_eq!(world.tally.readings[&Service::Rooms], 1, "it waits");
    goes_away_and_returns(&mut world);
    assert_eq!(world.tally.readings.get(&Service::Rooms), Some(&1));
    assert!(has_the_rooms(&mut world));
}

/// The fleet is the exception. Its reading is given up because its new watch has begun to bring everything. If the pages
/// asked for the fleet because of the lost answer, that would close the watch and open yet another one.
#[test]
fn a_reading_of_the_fleet_that_its_watch_makes_needless_opens_no_second_watch() {
    let mut world = at_rest(3);
    // The watch rests for longer and longer, and the fleet is read meanwhile.
    world.behave(0, Service::Fleet, Conduct::EndsWatches(0, WatchEnd::NotNow));
    world.end_watch(0, Service::Fleet, WatchEnd::NotNow);
    world.run(3 * MINUTE);
    // The next watch is served, and the readings before it take longer than that.
    world.behave(0, Service::Fleet, Conduct::Slow(2 * MINUTE));
    world.forget_the_past();
    world.run(3 * MINUTE);
    world.check_pages();
    assert!(
        world.tally.readings[&Service::Fleet] >= 1,
        "one was under way"
    );
    assert_eq!(world.tally.watches[&Service::Fleet], 1);
}

/// Before the first list, whoever looks at the rooms has to know whether one is on its way or only comes with a computer that comes back.
#[test]
fn whether_a_first_list_may_come_follows_the_computers() {
    let mut world = World::new(1, 1);
    world.change_truth(|truth| {
        truth.hire(0);
        truth.rooms.insert((0, "rm_1".into()), 1);
    });
    world.vanish(0, 0);
    world.open();
    world.show(View::Rooms);
    world.run(MINUTE);
    let facts = |world: &World| world.screens.room_list.facts.expect("the page is there");
    assert!(!facts(&world).is_read && !facts(&world).may_come);

    world.come_back(0);
    world.run(MINUTE);
    assert!(facts(&world).is_read && facts(&world).may_come);
}
