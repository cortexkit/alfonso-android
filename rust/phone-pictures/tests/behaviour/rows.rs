//! What a row shows while the right picture isn't there yet.

use phone_pictures::{Face, Use};
use phone_views::Mood;

use crate::support::{Look, MOODS, name, sizes};
use crate::world::World;

fn at_rest(fonsos: usize) -> World {
    let mut world = World::good(1, fonsos);
    world.want();
    world.up(0);
    world.all_ends();
    world
}

#[test]
fn another_place_shows_the_picture_of_the_dock_until_its_own_is_there() {
    let mut world = at_rest(1);
    world.page = vec![(0, Use::Sheet), (0, Use::List)];
    world.want();
    let docks = world.face(0, Use::Dock);
    assert_eq!(world.face(0, Use::Sheet), docks);
    assert_eq!(world.face(0, Use::List), docks);
    world.all_ends();
    assert!(world.shows(0, Use::Sheet, world.look(0), Mood::Neutral));
    assert!(world.shows(0, Use::List, world.look(0), Mood::Neutral));

    // The page is closed. Its row is told to be empty, and the one in the dock stays.
    world.page.clear();
    world.want();
    assert_eq!(world.face(0, Use::Sheet), Face::default());
    assert_eq!(world.face(0, Use::Dock), docks);
}

#[test]
fn a_new_mood_keeps_the_face_until_the_right_one_is_there() {
    let mut world = at_rest(1);
    let look = world.look(0);
    world.moods[0] = Mood::Waiting;
    world.want();
    assert!(world.shows(0, Use::Dock, look, Mood::Neutral));
    world.all_ends();
    assert!(world.shows(0, Use::Dock, look, Mood::Waiting));
    // From one that isn't calm to another one, it doesn't go through the calm face.
    let shows = world.work.shows;
    world.moods[0] = Mood::Blocked;
    world.want();
    assert!(world.shows(0, Use::Dock, look, Mood::Waiting));
    world.all_ends();
    assert!(world.shows(0, Use::Dock, look, Mood::Blocked));
    assert_eq!(world.work.shows, shows + 1);
}

#[test]
fn a_new_picture_changes_the_face_and_the_color_together() {
    let mut world = at_rest(1);
    let (old, new) = (world.face(0, Use::Dock), Look(40));
    let shows = world.work.shows;
    world.paint(0, 0, Some(new));
    world.names(0);
    while world.work.shows == shows {
        assert_eq!(world.face(0, Use::Dock), old);
        world.one_ends();
    }
    assert!(world.shows(0, Use::Dock, new, Mood::Neutral));
    assert_eq!(world.face(0, Use::Dock).color, Some(new.color()));
    world.all_ends();
    assert_eq!(world.work.shows, shows + 1);
}

#[test]
fn a_page_opened_during_a_change_shows_the_old_face_too() {
    let mut world = at_rest(1);
    let old = world.face(0, Use::Dock);
    world.down(0);
    world.paint(0, 0, Some(Look(40)));
    world.names(0);
    world.page = vec![(0, Use::Sheet)];
    world.want();
    assert_eq!(world.face(0, Use::Sheet), old);
}

#[test]
fn a_swipe_through_a_long_dock_shows_what_lies_on_the_disk() {
    let mut world = at_rest(1_000);
    world.middle = 100;
    world.want();
    world.all_ends();
    let work = world.work;
    // Those around the old middle have kept their faces, though nobody makes them any more.
    assert!((470..=530).all(|fonso| world.shows(
        fonso,
        Use::Dock,
        world.look(fonso),
        Mood::Neutral
    )));
    world.moods[500] = Mood::Working;
    world.want();
    assert!(world.shows(500, Use::Dock, world.look(500), Mood::Neutral));
    assert!(world.is_idle());
    assert_eq!(world.work, work);
}

#[test]
fn other_sizes_cost_no_face() {
    let mut world = at_rest(20);
    let faces = world.rows.clone();
    world.change_sizes(sizes(2.625));
    assert_eq!(world.rows, faces);
    world.all_ends();
    assert_eq!(world.work.drawings, 40);
    assert!((0..20).all(|fonso| world.shows(fonso, Use::Dock, world.look(fonso), Mood::Neutral)));
}

#[test]
fn a_file_that_vanishes_gives_way_to_the_next_best() {
    let mut world = at_rest(1);
    world.moods[0] = Mood::Working;
    world.want();
    world.all_ends();
    let look = world.look(0);
    let file = world.face(0, Use::Dock).file.unwrap();
    world.down(0);
    world.store.clear();
    world.lose(&file);
    world.all_ends();
    assert!(world.shows(0, Use::Dock, look, Mood::Neutral));
}

#[test]
fn the_call_page_has_a_smaller_face_until_the_large_one_is_drawn_in_any_mood() {
    let mut world = World::good(1, 3);
    world.around = 0;
    world.middle = 2;
    // Fonso 0 gets a list picture first, and no picture of the dock's size in the folder, to see that any smaller one serves.
    world.page = vec![(0, Use::List)];
    world.want();
    world.up(0);
    world.all_ends();
    let look = world.look(0);
    assert!(
        !world
            .folder
            .contains_key(&name(look, Mood::Neutral, Use::Dock, &world.sizes))
    );
    let smaller = world.face(0, Use::List);
    assert!(smaller.file.is_some());

    world.page = vec![(0, Use::Call)];
    world.want();
    assert_eq!(world.face(0, Use::Call), smaller);
    world.all_ends();

    assert!(world.shows(0, Use::Call, look, Mood::Neutral));
    assert_eq!(world.face(1, Use::Call), Face::default());
    assert_eq!(world.face(2, Use::Call), Face::default());

    // Whoever needs another mood gets it in the call's size too, and never sees an empty row on the way.
    for mood in MOODS {
        world.moods[0] = mood;
        world.want();
        assert!(world.face(0, Use::Call).file.is_some());
        world.all_ends();
        assert_eq!(
            world.face(0, Use::Call).file,
            Some(name(look, mood, Use::Call, &world.sizes).into()),
            "{mood:?}"
        );
    }

    // Closing the call page clears its row. The file itself follows the folder's rules.
    world.page.clear();
    world.want();
    assert_eq!(world.face(0, Use::Call), Face::default());
    assert!(
        world
            .folder
            .contains_key(&name(look, MOODS[4], Use::Call, &world.sizes))
    );
}

#[test]
fn the_call_page_prefers_the_dock_size_among_the_files_that_are_there() {
    let mut world = World::good(1, 1);
    world.want();
    world.up(0);
    world.all_ends();

    world.page = vec![(0, Use::Call)];
    world.want();
    assert_eq!(world.face(0, Use::Call), world.face(0, Use::Dock));
    world.all_ends();
    assert!(world.shows(0, Use::Call, world.look(0), Mood::Neutral));
}
