//! What it costs to be up to date, counted at the driver.

use phone_core::{DockCommand, Kind, View, WatchEnd};

use crate::computer::Service;
use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::{Conduct, World, at_rest};

/// Six watches, a reading of the questions, the approvals, the names, the places, the rooms and the proof. And the questions once
/// more: they were read before the phone knew which Fonsos are on this computer, and only a list that was read after
/// that is certain to have all of theirs.
#[test]
fn a_first_start_costs_thirteen_requests() {
    let mut world = World::new(1, 1);
    world.change_truth(|truth| {
        for _ in 0..5 {
            truth.hire(0);
        }
    });
    world.open();
    world.run(MINUTE);
    world.check_pages();
    println!("{:?}", world.tally);
    assert_eq!(world.tally.readings[&Service::Questions], 2);
    assert_eq!(world.tally.requests(), 13);
}

#[test]
fn a_return_after_an_hour_in_which_nothing_happened_costs_eight_requests() {
    let mut world = at_rest(5);
    world.change_truth(|truth| {
        let id = truth.fonsos.keys().next().expect("there are some").clone();
        truth.file_card(0, &id, None);
    });
    world.run(MINUTE);
    world.go_back();
    world.run(HOUR);
    world.forget_the_past();
    world.go_front();
    world.run(MINUTE);
    world.check_pages();
    println!("{:?}", world.tally);
    assert_eq!(world.tally.requests(), 8);
}

/// The service of the approvals gives a cursor only with a change, never at the beginning of a watch. As long as nothing has changed since the
/// first list, its watch begins anew each time and asks for the list. The answer is only "unchanged".
#[test]
fn without_any_change_of_an_approval_a_return_asks_for_them_once_more() {
    let mut world = at_rest(5);
    world.go_back();
    world.run(HOUR);
    world.forget_the_past();
    world.go_front();
    world.run(MINUTE);
    world.check_pages();
    assert_eq!(world.tally.readings[&Service::Approvals], 1);
    assert_eq!(world.tally.requests(), 9);
}

#[test]
fn a_start_with_pages_from_the_disk_reads_only_what_isnt_kept_there() {
    let mut world = at_rest(5);
    world.go_back();
    world.run(MINUTE);
    world.end_core();
    world.go_front_unopened();
    world.open();
    world.run(MINUTE);
    world.check_pages();
    println!("{:?}", world.tally);
    // The names are the same, so nobody reads them. Questions and approvals are never on the disk, and the rooms that are
    // there have no cursor.
    assert!(!world.tally.readings.contains_key(&Service::Names));
    assert_eq!(world.tally.requests(), 11);
}

#[test]
fn a_return_within_half_a_minute_costs_one_check() {
    let mut world = at_rest(5);
    world.go_back();
    world.run(29 * SECOND);
    world.go_front();
    world.run(MINUTE);
    assert_eq!(world.tally.requests(), 0);
    assert_eq!(world.tally.checks, 1);
    assert_eq!(world.tally.links, 0);
    assert_eq!(world.tally.account_checks, 1);
    assert_eq!(world.tally.accounts, 0);
}

#[test]
fn fifty_notices_at_once_are_one_batch() {
    let mut world = at_rest(60);
    for number in 0..50 {
        world.change_truth(|truth| {
            let fonso = truth.fonsos.values_mut().nth(number).expect("there are 60");
            fonso.words = Some(format!("words {number}"));
        });
    }
    world.run(MINUTE);
    world.check_pages();
    assert_eq!(world.screens.batches.get(&View::Home), Some(&1));
    assert_eq!(world.screens.batches.get(&View::Bell), None);
}

#[test]
fn a_slow_app_finds_one_batch_for_each_page_and_the_end_is_the_same() {
    let mut world = at_rest(5);
    world.is_slow = true;
    for number in 0..30 {
        world.change_truth(|truth| {
            let id = truth.fonsos.keys().next().expect("there are some").clone();
            truth.fonsos.get_mut(&id).expect("it's there").words = Some(format!("{number}"));
            truth.ask(&id);
        });
        world.run(SECOND);
        let batches = world.core().look().batches;
        assert!(batches.len() <= 2, "{batches:?}");
    }
    // The batch that waits is from the first change. Fetching it makes room for one with everything since.
    world.is_slow = false;
    world.run(SECOND);
    world.check_pages();
    assert_eq!(world.screens.batches.get(&View::Home), Some(&2));
    assert_eq!(world.screens.batches.get(&View::Bell), Some(&2));
}

/// The pages name a part again and again until it's there. For the fleet each word of it would close the watch.
#[test]
fn the_fleets_watch_is_opened_once_when_its_list_must_be_read_anew() {
    let mut world = at_rest(5);
    world.computers[0].splits = true;
    // One notice that nobody can read, and then many good ones of everything else before the new watch says anything.
    world.behave(0, Service::Fleet, Conduct::GarbledNotices);
    world.change_truth(|truth| {
        truth.fonsos.values_mut().next().expect("one").words = Some("lost".into());
    });
    world.delay = 3 * SECOND;
    world.run(200);
    world.is_good_at(0, Service::Fleet);
    for _ in 0..20 {
        world.change_truth(|truth| {
            let id = truth.fonsos.keys().next().expect("there are some").clone();
            truth.ask(&id);
        });
        world.command(Kind::Dock(DockCommand::Touched(false)));
        world.run(100);
    }
    world.run(MINUTE);
    world.check_pages();
    assert_eq!(world.tally.watches.get(&Service::Fleet), Some(&1));
    assert_eq!(world.opened, [(Service::Fleet, "{}".to_owned())]);
    assert!(!world.tally.readings.contains_key(&Service::Fleet));
}

/// After a reading of the fleet the phone holds a list that no watch can go on from.
#[test]
fn a_fleet_that_was_read_is_watched_without_a_cursor() {
    let mut world = at_rest(5);
    world.behave(0, Service::Fleet, Conduct::EndsWatches(0, WatchEnd::NotNow));
    world.end_watch(0, Service::Fleet, WatchEnd::NotNow);
    world.run(3 * MINUTE);
    assert!(world.tally.readings[&Service::Fleet] >= 4);
    world.is_good_at(0, Service::Fleet);
    world.change_truth(|truth| {
        truth.fonsos.values_mut().next().expect("one").words = Some("new".into());
    });
    world.run(2 * MINUTE);
    world.check_pages();
    let last = world
        .opened
        .iter()
        .rfind(|(service, _)| *service == Service::Fleet);
    assert_eq!(last, Some(&(Service::Fleet, "{}".to_owned())));
}

/// Which computer is asked first makes no difference to the person. It makes one for whoever looks for a mistake: a run that can't
/// be repeated hides it.
#[test]
fn the_computers_are_asked_in_the_same_order_each_time() {
    let run = || {
        let mut world = World::new(6, 1);
        world.change_truth(|truth| (0..6).for_each(|at| _ = truth.hire(at)));
        world.open();
        world.run(MINUTE);
        world.read_from
    };
    let first = run();
    assert!(first.len() > 30, "{first:?}");
    for _ in 0..5 {
        assert_eq!(run(), first);
    }
}
