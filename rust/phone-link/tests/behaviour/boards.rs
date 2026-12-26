//! The board of a Fonso: wanted while its page is shown, and read only when the caller doesn't hold what is there.

use phone_link::{Action, FonsoNumber, Refusal, Thing};

use crate::links::ONE;
use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::{Conduct, GOOD, OnRead, World, board, on_screen};

/// How often this thing was watched and read since the last look.
fn asked(world: &mut World, thing: Thing) -> (u32, u32) {
    let watches = world.tally.watches.get(&thing).copied();
    let readings = world.tally.readings.get(&thing).copied();
    world.forget_the_past();
    (watches.unwrap_or(0), readings.unwrap_or(0))
}

#[test]
fn a_page_that_is_opened_again_with_an_unchanged_board_costs_one_watch() {
    let mut world = World::at_rest();
    world.show(vec![on_screen(ONE, board(1))]);
    world.run(MINUTE);
    assert_eq!(asked(&mut world, board(1)), (1, 1));

    world.show(vec![]);
    world.run(MINUTE);
    world.show(vec![on_screen(ONE, board(1))]);
    world.run(MINUTE);
    assert_eq!(asked(&mut world, board(1)), (1, 0));

    // Another version while nobody has looked.
    world.show(vec![]);
    world.run(MINUTE);
    world.change(ONE, board(1));
    world.show(vec![on_screen(ONE, board(1))]);
    world.run(MINUTE);
    assert_eq!(world.behind(), []);
    assert_eq!(asked(&mut world, board(1)), (1, 1));
}

#[test]
fn a_page_after_an_hour_in_the_back_costs_one_watch_and_at_rest_nothing() {
    let mut world = World::at_rest();
    world.show(vec![on_screen(ONE, board(1))]);
    world.run(MINUTE);
    world.back();
    world.run(HOUR);
    world.forget_the_past();
    world.front();
    world.run(MINUTE);
    assert_eq!(asked(&mut world, board(1)), (1, 0));
    world.run(24 * HOUR);
    assert_eq!(world.log, []);
}

/// A board can change and change back. The answer to a reading from in between must not count any more.
#[test]
fn a_notice_that_names_what_is_held_gives_up_the_reading_and_every_debt() {
    use phone_link::{Event, Keeper, Wanted};
    let mut keeper = Keeper::new(1);
    keeper.handle(Event::SignedIn(true), 0);
    keeper.handle(Event::Paired(vec![ONE]), 0);
    let connected = keeper.handle(Event::Front, 0);
    let link = connected.into_iter().find_map(|action| match action {
        Action::Connect(_, link) => Some(link),
        _ => None,
    });
    let wanted: Wanted = on_screen(ONE, board(1));
    keeper.handle(Event::Wanted(vec![wanted]), 0);
    let actions = keeper.handle(Event::SessionUp(link.expect("it connects")), 0);
    let watch = actions.into_iter().find_map(|action| match action {
        Action::OpenWatch { watch, thing, .. } if thing == board(1) => Some(watch),
        _ => None,
    });
    let watch = watch.expect("the board is watched");

    let actions = keeper.handle(Event::Notice(watch), 100);
    let Action::Read { reading, .. } = actions[0] else {
        panic!("the board is read: {actions:?}");
    };
    // One more change during the reading, which is owed now.
    assert_eq!(keeper.handle(Event::Notice(watch), 200), []);
    let actions = keeper.handle(Event::NothingNew(watch), 300);
    assert_eq!(actions, [Action::ForgetReading(reading)]);
    // The proof is still being read, and that is all that there is to wait for.
    let later = keeper.handle(Event::Tick, 5_000);
    assert!(
        !later
            .iter()
            .any(|action| matches!(action, Action::Read { .. })),
        "{later:?}"
    );
}

#[test]
fn the_next_board_is_read_once_and_never_watched() {
    let next = Thing::NextBoard(FonsoNumber(1));
    let mut world = World::at_rest();
    world.show(vec![on_screen(ONE, next)]);
    world.run(HOUR);
    assert_eq!(asked(&mut world, next), (0, 1));
    // The caller has it, and takes it from its list.
    world.show(vec![]);
    world.run(HOUR);
    assert_eq!(asked(&mut world, next), (0, 0));
    assert_eq!(world.wake_at(), None);
}

/// Four slow readings that nobody waits for never keep the shown page waiting.
#[test]
fn the_board_that_is_shown_comes_before_the_next_ones() {
    let mut world = World::at_rest();
    let slow = Conduct {
        read: OnRead::Answer(8 * SECOND),
        ..GOOD
    };
    world.behave(ONE, slow);
    let next = |fonso| phone_link::Wanted {
        rank: phone_link::Rank::Rest,
        ..on_screen(ONE, Thing::NextBoard(FonsoNumber(fonso)))
    };
    world.show((1..=5).map(next).collect());
    world.run(300);
    assert_eq!(world.open_readings().len(), 3);
    world.show(vec![on_screen(ONE, board(9))]);
    world.run(300);
    assert!(world.open_readings().contains(&board(9)));
}

/// A computer that offers no boards isn't asked again and again.
#[test]
fn a_board_that_isnt_offered_is_asked_for_once_in_a_session() {
    let mut world = World::at_rest();
    let refuses = Conduct {
        read: OnRead::Refuse(Refusal::NotAllowed),
        watch: crate::world::OnWatch::Refuse(phone_link::WatchEnd::NotAllowed),
        ..GOOD
    };
    world.behave_for(ONE, board(1), refuses);
    world.show(vec![on_screen(ONE, board(1))]);
    world.run(HOUR);
    assert_eq!(asked(&mut world, board(1)), (1, 0));
}
