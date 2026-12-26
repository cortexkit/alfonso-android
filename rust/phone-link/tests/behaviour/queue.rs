//! The readings of one computer: how many at once, and in which order.

use phone_link::{Action, Millis, Refusal, Thing, WatchEnd};

use crate::links::ONE;
use crate::support::{MINUTE, SECOND};
use crate::world::{Conduct, GOOD, OnRead, OnWatch, WATCHED, World, board, on_screen};

const SLOW: Conduct = Conduct {
    read: OnRead::Answer(8 * SECOND),
    ..GOOD
};

/// The things that were read since the last look, in this order.
fn read(world: &mut World) -> Vec<Thing> {
    let things = world.log.iter().filter_map(|(_, action)| match action {
        Action::Read { thing, .. } => Some(*thing),
        _ => None,
    });
    let things = things.collect();
    world.forget_the_past();
    things
}

#[test]
fn four_slow_readings_and_then_a_tap_whose_reading_begins_at_once() {
    let mut world = World::at_rest();
    world.behave(ONE, SLOW);
    for thing in [Thing::Names, Thing::Places] {
        world.change(ONE, thing);
    }
    world.break_session(ONE, 0);
    for thing in [Thing::Questions, Thing::Approvals] {
        world.behave_for(
            ONE,
            thing,
            Conduct {
                garbled: true,
                ..SLOW
            },
        );
        world.change(ONE, thing);
    }
    world.run(SECOND);
    assert_eq!(world.open_readings().len(), 3, "one of them waits");
    world.forget_the_past();
    world.show(vec![on_screen(ONE, board(1))]);
    world.run(200);
    assert_eq!(read(&mut world), [board(1)]);
}

#[test]
fn at_most_four_at_once_and_the_most_urgent_first() {
    let mut world = World::at_rest();
    world.behave(ONE, SLOW);
    let pages = (1..=6).map(board);
    world.show(pages.map(|page| on_screen(ONE, page)).collect());
    world.run(300);
    assert_eq!(read(&mut world), (1..=4).map(board).collect::<Vec<_>>());

    // These come first, then the page that is still waited for, then the ones that nobody looks at.
    world.change(ONE, Thing::Names);
    world.run(300);
    world.show(vec![
        on_screen(ONE, board(6)),
        on_screen(ONE, Thing::Places),
    ]);
    world.change(ONE, Thing::Places);
    world.run(9 * SECOND);
    let order = [board(6), Thing::Places, Thing::Names, board(5)];
    assert_eq!(read(&mut world), order);
}

#[test]
fn among_equally_urgent_things_the_one_that_waits_longest_comes_first() {
    let mut world = World::at_rest();
    world.behave(ONE, SLOW);
    world.show((1..=4).map(|page| on_screen(ONE, board(page))).collect());
    world.run(300);
    read(&mut world);
    world.change(ONE, Thing::Places);
    world.run(SECOND);
    world.change(ONE, Thing::Names);
    world.run(9 * SECOND);
    assert_eq!(read(&mut world), [Thing::Places, Thing::Names]);
}

#[test]
fn what_nobody_wants_any_more_leaves_the_queue() {
    let mut world = World::at_rest();
    world.behave(
        ONE,
        Conduct {
            read: OnRead::Hang,
            ..GOOD
        },
    );
    world.show((1..=6).map(|page| on_screen(ONE, board(page))).collect());
    world.run(300);
    assert_eq!(read(&mut world).len(), 4);
    world.show(vec![]);
    world.run(15 * SECOND);
    assert_eq!(world.open_readings(), []);
    world.run(MINUTE);
    assert_eq!(read(&mut world), []);
}

#[test]
fn a_reading_without_an_answer_begins_again_after_twenty_seconds() {
    let mut world = World::at_rest();
    // It answers after its successor has begun, and the first answer must not count for the second.
    let late = Conduct {
        read: OnRead::Answer(25 * SECOND),
        ..GOOD
    };
    world.behave_for(ONE, Thing::Names, late);
    world.change(ONE, Thing::Names);
    world.run(20 * SECOND);
    assert_eq!(read(&mut world), [Thing::Names]);
    world.behave(ONE, GOOD);
    world.change(ONE, Thing::Names);
    world.run(300);
    assert_eq!(read(&mut world), [Thing::Names]);
    world.run(MINUTE);
    assert_eq!(world.behind(), []);
    assert_eq!(world.wake_at(), None);
}

/// Lets the time pass and says when the names were read meanwhile, in seconds after the first of these readings.
fn names_read(world: &mut World, time: Millis) -> Vec<Millis> {
    world.forget_the_past();
    world.run(time);
    let read = world.log.iter().filter_map(|(at, action)| match action {
        Action::Read {
            thing: Thing::Names,
            ..
        } => Some(*at),
        _ => None,
    });
    let read: Vec<Millis> = read.collect();
    read.iter().map(|at| (at - read[0]) / SECOND).collect()
}

fn answers_after(time: Millis) -> Conduct {
    Conduct {
        read: OnRead::Answer(time),
        ..GOOD
    }
}

#[test]
fn a_computer_that_needs_25_seconds_for_each_answer_gets_its_answers_through() {
    let mut world = World::at_rest();
    world.behave(ONE, answers_after(25 * SECOND));
    // Only the first one is given up after 20 seconds. Then it's known how long the computer needs.
    for expected in [vec![0, 20], vec![0], vec![0]] {
        world.change(ONE, Thing::Names);
        assert_eq!(names_read(&mut world, MINUTE), expected);
        assert_eq!(world.behind(), []);
        assert_eq!(world.wake_at(), None);
    }

    // The same from the start on, for everything at once. There are three places for five readings.
    let mut world = World::new(1, 1);
    world.behave(ONE, answers_after(25 * SECOND));
    world.front();
    world.run(2 * MINUTE);
    assert_eq!(world.behind(), []);

    // Also while the watches rest and the readings are all there is.
    world.behave(
        ONE,
        Conduct {
            watch: OnWatch::EndAfter(0, WatchEnd::NotNow),
            ..answers_after(25 * SECOND)
        },
    );
    for thing in WATCHED {
        world.end_watch(ONE, thing, WatchEnd::NotNow);
    }
    world.run(10 * MINUTE);
    world.forget_the_past();
    let begun = world.now;
    for thing in WATCHED {
        world.change(ONE, thing);
    }
    while !world.behind().is_empty() {
        world.run(SECOND);
        assert!(world.now - begun < 3 * MINUTE, "{:?}", world.behind());
    }
}

#[test]
fn the_pages_of_a_slow_computer_come_through() {
    let mut world = World::at_rest();
    let pages = Conduct { pages: 3, ..GOOD };
    world.behave_for(ONE, Thing::Names, pages);
    // Each page takes 25 seconds, there and back.
    world.delay(ONE, 12_500);
    world.change(ONE, Thing::Names);
    // The notice takes half of that, and the first reading is given up after 20 seconds.
    world.run(12_500 + 20 * SECOND + 3 * 25 * SECOND);
    assert_eq!(world.tally.readings[&Thing::Names], 2);
    assert_eq!(world.behind(), []);
}

const HANGS: Conduct = Conduct {
    read: OnRead::Hang,
    ..GOOD
};

#[test]
fn each_reading_after_one_without_an_answer_gets_twice_as_long_up_to_160_seconds() {
    let mut world = World::at_rest();
    world.behave(ONE, HANGS);
    world.change(ONE, Thing::Names);
    let read = names_read(&mut world, 500 * SECOND);
    assert_eq!(read, [0, 20, 60, 140, 300, 460]);
}

#[test]
fn the_person_a_new_network_and_a_new_session_end_the_patience() {
    // In a new session everything begins anew. In the old one the reading that is under way has had more than 20 seconds,
    // so it's forgotten. That says nothing about how long the next one needs.
    let changes: [fn(&mut World); 4] = [
        |world| {
            world.back();
            world.front();
        },
        |world| world.gain_network(),
        |world| world.change_network(MINUTE),
        |world| world.break_session(ONE, 0),
    ];
    for change in changes {
        let mut world = World::at_rest();
        world.behave_for(ONE, Thing::Names, HANGS);
        world.change(ONE, Thing::Names);
        // The second one would still have 15 seconds.
        assert_eq!(names_read(&mut world, 45 * SECOND), [0, 20]);
        let changed = world.now;
        change(&mut world);
        world.run(2 * SECOND);
        assert!(world.open_since() >= Some(changed), "it's read at once");
        assert_eq!(names_read(&mut world, 2 * MINUTE), [0, 40]);
    }
}

/// The readings of the names with their patience, and what was forgotten: when each of it happened, in seconds after
/// `begun`.
fn patience(world: &World, begun: Millis) -> Vec<(Millis, Option<Millis>)> {
    let done = world.log.iter().filter_map(|(at, action)| {
        let patience = match action {
            Action::Read { patience, .. } => Some(patience / SECOND),
            Action::ForgetReading(_) => None,
            _ => return None,
        };
        Some(((at - begun) / SECOND, patience))
    });
    done.collect()
}

#[test]
fn a_return_begins_a_reading_anew_that_has_had_twenty_seconds_and_lets_a_younger_one_go_on() {
    let returns = |after| {
        let mut world = World::at_rest();
        world.behave_for(ONE, Thing::Names, HANGS);
        world.change(ONE, Thing::Names);
        let begun = world.now + 100;
        // The second one begins after 20 seconds and has 40.
        world.run(100 + 20 * SECOND + after);
        world.back();
        world.front();
        world.run(41 * SECOND);
        patience(&world, begun)
    };
    let first = [(0, Some(20)), (20, Some(40))];
    let old = [(50, None), (50, Some(20)), (70, Some(40))];
    assert_eq!(returns(30 * SECOND), [&first[..], &old].concat());
    // Its own time can't be changed any more. The next one gets twice as much as any other reading after a return.
    assert_eq!(
        returns(5 * SECOND),
        [&first[..], &[(60, Some(40))]].concat()
    );
    // An answer would still be a quick one.
    assert_eq!(
        returns(20 * SECOND),
        [&first[..], &[(60, Some(40))]].concat()
    );
}

#[test]
fn a_quick_answer_ends_the_patience_with_this_thing_and_a_slow_one_doesnt() {
    // Both answer the second reading. After it, readings that hang are given up after 20 and 40 seconds, or after 40
    // and 80.
    for (time, expected) in [(19, [0, 20, 60]), (21, [0, 40, 120])] {
        let mut world = World::at_rest();
        world.behave_for(ONE, Thing::Names, HANGS);
        world.change(ONE, Thing::Names);
        world.run(10 * SECOND);
        world.behave_for(ONE, Thing::Names, answers_after(time * SECOND));
        world.run(MINUTE);
        assert_eq!(world.behind(), []);
        world.behave_for(ONE, Thing::Names, HANGS);
        world.change(ONE, Thing::Names);
        assert_eq!(names_read(&mut world, 130 * SECOND), expected, "{time}");
    }
}

#[test]
fn the_answers_of_other_things_say_nothing_about_a_slow_one() {
    let mut world = World::at_rest();
    world.behave_for(ONE, Thing::Names, answers_after(25 * SECOND));
    world.change(ONE, Thing::Names);
    for _ in 0..12 {
        world.change(ONE, Thing::Places);
        world.run(4 * SECOND);
    }
    assert_eq!(world.tally.readings[&Thing::Places], 12);
    assert_eq!(world.tally.readings[&Thing::Names], 2);
    assert_eq!(world.behind(), []);
}

#[test]
fn a_refusal_ends_the_patience_and_a_reading_that_didnt_get_through_doesnt() {
    let after = [
        (OnRead::Refuse(Refusal::NotNow), vec![0, 20, 60, 140]),
        (OnRead::Refuse(Refusal::NotAllowed), vec![0, 20, 60, 140]),
        (OnRead::Fail, vec![0, 160]),
    ];
    for (read, expected) in after {
        let mut world = World::at_rest();
        world.behave_for(ONE, Thing::Names, HANGS);
        world.change(ONE, Thing::Names);
        // The third one is under way.
        assert_eq!(names_read(&mut world, 70 * SECOND), [0, 20, 60]);
        world.behave_for(ONE, Thing::Names, Conduct { read, ..GOOD });
        assert_eq!(names_read(&mut world, 71 * SECOND), [0]);
        world.behave_for(ONE, Thing::Names, HANGS);
        world.offer(ONE);
        assert_eq!(names_read(&mut world, 200 * SECOND), expected, "{read:?}");
    }
}

#[test]
fn an_answer_in_pages_is_one_reading_and_each_page_has_its_own_time() {
    let mut world = World::at_rest();
    world.behave_for(
        ONE,
        Thing::Approvals,
        Conduct {
            pages: 5,
            garbled: true,
            ..GOOD
        },
    );
    world.delay(ONE, 4 * SECOND);
    world.change(ONE, Thing::Approvals);
    world.run(MINUTE);
    assert_eq!(read(&mut world), [Thing::Approvals]);
    assert_eq!(world.behind(), []);
}

#[test]
fn an_answer_has_fifty_pages_at_most() {
    let mut world = World::at_rest();
    let pages = |pages| Conduct { pages, ..GOOD };
    world.behave_for(ONE, Thing::Names, pages(50));
    world.change(ONE, Thing::Names);
    world.run(MINUTE);
    assert_eq!(world.behind(), []);
    assert_eq!(world.tally.readings[&Thing::Names], 1);
    assert_eq!(world.tally.pages, 49);

    // With more, the reading has failed, and is tried again after the same waits as any other that fails.
    for count in [51, u32::MAX] {
        world.behave_for(ONE, Thing::Names, pages(count));
        world.change(ONE, Thing::Names);
        // Fifty pages take ten seconds. The waits are 1, 2, 4, 8, 16 and then 30 seconds.
        let read = names_read(&mut world, 5 * MINUTE);
        assert!((10..=12).contains(&read.len()), "{read:?}");
        assert_eq!(world.behind(), [(ONE, Thing::Names)]);
        world.behave(ONE, GOOD);
        world.run(MINUTE);
        assert_eq!(world.behind(), []);
        assert_eq!(world.wake_at(), None);
    }
}

#[test]
fn a_reading_that_is_refused_gives_its_place_to_the_next() {
    let mut world = World::at_rest();
    world.behave(
        ONE,
        Conduct {
            read: OnRead::Refuse(Refusal::NotNow),
            ..GOOD
        },
    );
    world.show((1..=6).map(|page| on_screen(ONE, board(page))).collect());
    world.run(600);
    assert_eq!(read(&mut world), (1..=6).map(board).collect::<Vec<_>>());
}

#[test]
fn a_reading_without_anything_to_ask_doesnt_hold_up_the_next_one() {
    let mut world = World::new(1, 1);
    world.knows_no_names(ONE);
    world.front();
    world.run(SECOND);
    assert_eq!(world.tally.empty, 1);
    assert!(!world.tally.readings.contains_key(&Thing::Places));
    // The names have come, and the places are asked for at once and not only after two seconds.
    world.learns_names(ONE);
    assert_eq!(world.tally.readings[&Thing::Places], 1);
}

#[test]
fn nothing_to_ask_is_no_sign_of_life() {
    use phone_link::{Event, Keeper, Standing};
    let mut keeper = Keeper::new(1);
    keeper.handle(Event::SignedIn(true), 0);
    keeper.handle(Event::Paired(vec![ONE]), 0);
    let actions = keeper.handle(Event::Front, 0);
    let [_, Action::Connect(_, link)] = actions[..] else {
        panic!("it connects after the account");
    };
    let mut actions = keeper.handle(Event::SessionUp(link), 100);
    actions.extend(keeper.handle(Event::MustRead(ONE, Thing::Places), 100));
    let reading = actions.iter().find_map(|action| match action {
        Action::Read {
            reading,
            thing: Thing::Places,
            ..
        } => Some(*reading),
        _ => None,
    });
    keeper.handle(Event::NothingToRead(reading.expect("it's read")), 5_000);
    // Another thing, `Thing::OwnProof`, is read since the session began, and nothing has come since then.
    let actions = keeper.handle(Event::Tick, 10_100);
    assert_eq!(actions, [Action::Check(link)]);
    let actions = keeper.handle(Event::SessionDown(link), 10_100);
    assert_eq!(actions, [Action::Stands(ONE, Standing::Silent)]);
}

#[test]
fn while_the_watch_rests_nothing_to_ask_is_looked_at_every_half_minute() {
    let mut world = World::at_rest();
    world.knows_no_names(ONE);
    let resting = Conduct {
        watch: OnWatch::Refuse(WatchEnd::TooLarge),
        ..GOOD
    };
    world.behave_for(ONE, Thing::Places, resting);
    world.break_session(ONE, 0);
    world.forget_the_past();
    world.run(5 * MINUTE);
    let empty = world.tally.empty;
    assert!((9..=11).contains(&empty), "{empty} times in five minutes");
}
