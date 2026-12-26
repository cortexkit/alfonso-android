//! How much work there is. Counted, because a time says nothing about the phone.

use phone_pictures::{Event, Use};
use phone_views::Mood;

use crate::support::{Look, MINUTE, computer, sizes};
use crate::world::{Work, World};

/// What was done since `before`.
fn since(before: Work, world: &World) -> Work {
    let after = world.work;
    Work {
        calls: after.calls - before.calls,
        drawings: after.drawings - before.drawings,
        colors: after.colors - before.colors,
        reads: after.reads - before.reads,
        shows: after.shows - before.shows,
        deleted: after.deleted - before.deleted,
    }
}

const NOTHING: Work = Work {
    calls: 0,
    drawings: 0,
    colors: 0,
    reads: 0,
    shows: 0,
    deleted: 0,
};

/// A phone with this many Fonsos, after everything has come.
fn at_rest(fonsos: usize) -> World {
    let mut world = World::good(1, fonsos);
    world.want();
    world.up(0);
    world.all_ends();
    world
}

#[test]
fn thirty_new_fonsos_on_one_computer_are_eight_calls_and_thirty_pictures() {
    let world = at_rest(30);
    let whole = Work {
        calls: 8,
        drawings: 30,
        shows: 30,
        ..NOTHING
    };
    assert_eq!(world.work, whole);
}

#[test]
fn a_dock_with_a_thousand_that_nobody_moves_is_61_pictures() {
    let mut world = at_rest(1_000);
    assert_eq!((world.work.drawings, world.work.calls), (61, 16));
    world.wait(60 * MINUTE);
    world.comes_to_rest();
    assert_eq!((world.work.drawings, world.work.calls), (61, 16));
}

#[test]
fn a_changed_mood_is_one_picture_and_one_row() {
    let mut world = at_rest(1_000);
    let (before, worked_out) = (world.work, world.pictures.faces_worked_out());
    world.moods[500] = Mood::Working;
    world.want();
    assert_eq!(world.pictures.faces_worked_out(), worked_out + 1);
    world.all_ends();
    let done = Work {
        drawings: 1,
        reads: 1,
        shows: 1,
        ..NOTHING
    };
    assert_eq!(since(before, &world), done);
    assert_eq!(world.pictures.faces_worked_out(), worked_out + 2);

    // The picture for the old one is still there.
    let before = world.work;
    world.moods[500] = Mood::Neutral;
    world.want();
    assert!(world.is_idle());
    assert_eq!(
        since(before, &world),
        Work {
            shows: 1,
            ..NOTHING
        }
    );

    // Somebody far away in the dock gets nothing drawn.
    let before = world.work;
    world.moods[3] = Mood::Working;
    world.want();
    assert!(world.is_idle());
    assert_eq!(since(before, &world), NOTHING);
}

#[test]
fn the_same_once_more_is_nothing() {
    let mut world = at_rest(1_000);
    let (before, worked_out) = (world.work, world.pictures.faces_worked_out());
    world.want();
    world.change_sizes(sizes(2.0));
    world.event(Event::Tick);
    world.event(Event::NamesChanged(computer(0)));
    world.up(0);
    world.front();
    assert!(world.is_idle());
    assert_eq!(since(before, &world), NOTHING);
    assert_eq!(world.pictures.faces_worked_out(), worked_out);
    assert_eq!(world.pictures.wake_at(), None);
}

#[test]
fn a_dock_that_moves_by_one_makes_one_picture_and_never_one_twice() {
    let mut world = at_rest(1_000);
    let before = world.work;
    world.middle += 1;
    world.want();
    world.all_ends();
    let done = Work {
        calls: 1,
        drawings: 1,
        shows: 1,
        ..NOTHING
    };
    assert_eq!(since(before, &world), done);
    // And back again. The one at the other end has kept its picture.
    let before = world.work;
    world.middle -= 1;
    world.want();
    assert!(world.is_idle());
    assert_eq!(since(before, &world), NOTHING);
}

#[test]
fn two_places_with_the_same_size_share_one_file() {
    let mut world = World::good(1, 1);
    let mut same = sizes(2.0);
    same.sheet = same.dock;
    same.list = same.dock;
    world.change_sizes(same);
    world.page = vec![(0, Use::Sheet), (0, Use::List)];
    world.want();
    world.up(0);
    world.all_ends();
    assert_eq!(world.work.drawings, 1);
    let file = |place| world.face(0, place).file.expect("a file").to_string();
    assert_eq!(file(Use::Sheet), file(Use::Dock));
    assert_eq!(file(Use::List), file(Use::Dock));
}

#[test]
fn a_picture_that_two_fonsos_have_is_fetched_and_drawn_once() {
    let mut world = World::good(1, 9);
    for fonso in 0..9 {
        world.paint(0, fonso, Some(Look(1)));
    }
    world.names(0);
    world.up(0);
    world.all_ends();
    assert_eq!((world.work.calls, world.work.drawings), (1, 1));
    assert!((0..9).all(|fonso| world.shows(fonso, Use::Dock, Look(1), Mood::Neutral)));
}
