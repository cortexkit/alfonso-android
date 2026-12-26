//! What is drawn, in which order, and what can go wrong.

use phone_pictures::{Event, Use};
use phone_views::Mood;

use crate::support::{HOUR, Look, computer, name};
use crate::world::{Colors, World};

#[test]
fn the_first_want_is_drawn_first_and_the_list_counts_anew_after_each() {
    let mut world = World::good(1, 100);
    world.want();
    world.up(0);
    world.all_ends();

    let file = |world: &World, fonso, place| {
        let look = world.look(fonso);
        name(look, Mood::Working, place, &world.sizes)
    };
    // Every genome that is needed here is in the store by now.
    let next = |world: &mut World| {
        while world.draws_now().is_none() {
            world.one_ends();
        }
        world.the_drawing_ends()
    };
    world.moods[40..60].fill(Mood::Working);
    world.page = vec![(41, Use::Sheet)];
    world.want();
    assert_eq!(next(&mut world), file(&world, 41, Use::Sheet));
    // From the middle outwards.
    assert_eq!(next(&mut world), file(&world, 50, Use::Dock));
    assert_eq!(next(&mut world), file(&world, 49, Use::Dock));
    // The person moves the dock while the next one is drawn. That one ends, and then it goes on in the new middle.
    while world.draws_now().is_none() {
        world.one_ends();
    }
    world.middle = 58;
    world.want();
    assert_eq!(next(&mut world), file(&world, 51, Use::Dock));
    assert_eq!(next(&mut world), file(&world, 58, Use::Dock));
}

#[test]
fn in_the_back_one_drawing_ends_and_nothing_begins() {
    let mut world = World::good(1, 30);
    world.want();
    world.up(0);
    while world.work.drawings == 0 {
        world.one_ends();
    }
    world.back();
    let work = world.work;
    world.all_ends();
    assert_eq!(
        (world.work.drawings, world.work.calls),
        (work.drawings, work.calls)
    );
    assert_eq!(world.pictures.wake_at(), None);
    assert!(!world.folder.is_empty());

    world.front();
    world.all_ends();
    assert_eq!(world.work.drawings, 30);
}

#[test]
fn all_seven_kinds_are_drawn_and_an_unknown_one_is_never_asked_for() {
    // The first eight have the eight kinds, and the sixth one has no version.
    let looks: Vec<_> = [0, 1, 2, 3, 4, 13, 6, 7, 5].map(Look).into();
    let mut world = World::new(1, looks, 1);
    world.want();
    world.up(0);
    world.all_ends();
    assert_eq!(world.work.drawings, 7);
    assert_eq!(world.work.calls, 2);
    for fonso in 0..7 {
        assert!(world.shows(fonso, Use::Dock, world.look(fonso), Mood::Neutral));
    }
    for fonso in [7, 8] {
        assert_eq!(
            world.face(fonso, Use::Dock),
            phone_pictures::Face::default()
        );
    }
}

#[test]
fn a_picture_that_cannot_be_drawn_costs_no_face() {
    let mut world = World::good(1, 9);
    world.want();
    world.up(0);
    world.all_ends();
    let old = world.look(2);
    let face = world.face(2, Use::Dock);

    // One from tomorrow.
    world.paint(0, 2, Some(Look(7)));
    world.names(0);
    world.all_ends();
    assert_eq!(world.face(2, Use::Dock), face);
    assert_eq!(face.color, Some(old.color()));

    // One that brings the library to its knees, but only when it works.
    let bad = Look(16);
    assert!(bad.panics(Mood::Working) && bad.can_be_drawn());
    world.paint(0, 2, Some(bad));
    world.names(0);
    world.all_ends();
    assert!(world.shows(2, Use::Dock, bad, Mood::Neutral));
    let drawings = world.work.drawings;
    world.moods[2] = Mood::Working;
    world.moods[3] = Mood::Working;
    world.want();
    world.all_ends();
    assert!(world.shows(2, Use::Dock, bad, Mood::Neutral));
    assert!(world.shows(3, Use::Dock, world.look(3), Mood::Working));
    assert_eq!(world.work.drawings, drawings + 2);

    // It isn't tried again before the next start.
    world.back();
    world.wait(HOUR);
    world.front();
    world.up(0);
    world.all_ends();
    assert_eq!(world.work.drawings, drawings + 2);
    world.start_anew();
    world.all_ends();
    assert_eq!(world.work.drawings, drawings + 3);
}

#[test]
fn on_a_full_storage_one_try_is_enough_until_something_new_is_wanted() {
    let mut world = World::good(1, 30);
    world.want();
    world.up(0);
    world.all_ends();
    world.storage_is_full = true;
    let drawings = world.work.drawings;
    world.moods[..10].fill(Mood::Sleepy);
    world.want();
    world.all_ends();
    assert_eq!(world.work.drawings, drawings + 1);
    world.wait(HOUR);
    world.up(0);
    world.moods[0] = Mood::Neutral;
    world.want();
    world.all_ends();
    assert_eq!(world.work.drawings, drawings + 1);

    world.moods[11] = Mood::Sleepy;
    world.want();
    world.all_ends();
    assert_eq!(world.work.drawings, drawings + 2);

    world.storage_is_full = false;
    assert!(world.is_idle());
    world.front();
    world.all_ends();
    // Nine that sleep and the one from just now. The first one is calm again.
    assert_eq!(world.work.drawings, drawings + 2 + 10);
}

#[test]
fn a_file_that_vanishes_again_and_again_is_not_drawn_for_ever() {
    let mut world = World::good(1, 1);
    world.want();
    world.up(0);
    world.all_ends();
    let lose = |world: &mut World, times: usize| {
        let before = world.work.drawings;
        for _ in 0..times {
            let file = world.folder.keys().next().cloned();
            if let Some(file) = file {
                world.lose(&file);
                world.all_ends();
            }
        }
        world.work.drawings - before
    };
    assert_eq!(lose(&mut world, 10), 3);
    assert_eq!(world.face(0, Use::Dock).file, None);
    world.back();
    world.front();
    world.all_ends();
    assert_eq!(lose(&mut world, 10), 3);
}

#[test]
fn a_color_alone_is_found_without_drawing() {
    let mut world = World::good(1, 5);
    world.want();
    world.up(0);
    world.all_ends();
    // The store has lost its colors, or an older version of the app didn't know them.
    for color in world.store.values_mut() {
        *color = None;
    }
    let work = world.work;
    world.start_anew();
    assert!((0..5).all(|fonso| world.face(fonso, Use::Dock).file.is_some()));
    assert!((0..5).all(|fonso| world.face(fonso, Use::Dock).color.is_none()));
    world.all_ends();
    assert!(
        (0..5).all(|fonso| world.face(fonso, Use::Dock).color == Some(world.look(fonso).color()))
    );
    assert_eq!(world.work.colors, work.colors + 5);
    assert_eq!(
        (world.work.drawings, world.work.calls),
        (work.drawings, work.calls)
    );
    assert!(world.store.values().all(Option::is_some));
}

#[test]
fn a_color_that_the_library_refuses_is_asked_for_once() {
    let mut world = World::good(1, 1);
    world.colors = Colors::Refused;
    world.want();
    world.up(0);
    world.all_ends();
    assert_eq!((world.work.drawings, world.work.colors), (1, 1));
    world.front();
    world.moods[0] = Mood::Working;
    world.want();
    world.all_ends();
    assert_eq!((world.work.drawings, world.work.colors), (2, 1));
}

#[test]
fn a_genome_that_the_store_has_lost_is_fetched_again() {
    let mut world = World::good(1, 1);
    world.want();
    world.up(0);
    world.all_ends();
    world.store.clear();
    world.moods[0] = Mood::Waiting;
    world.want();
    world.all_ends();
    assert!(world.shows(0, Use::Dock, world.look(0), Mood::Waiting));
    assert_eq!((world.work.reads, world.work.calls), (1, 2));
    assert_eq!(world.asks_now(), [] as [(_, _); 0]);
    world.event(Event::Silent(computer(0)));
}

/// The form for a new Fonso shows its creature, and no computer has it yet.
#[test]
fn a_creature_that_was_made_here_is_drawn_without_a_computer() {
    let (found, now) = (
        phone_pictures::Found {
            files: Vec::new(),
            genomes: Vec::new(),
            kinds: crate::support::kinds(),
            sizes: crate::support::sizes(2.0),
            in_front: true,
        },
        phone_views::Now {
            steady: 0,
            real: crate::support::REAL,
        },
    );
    let (mut pictures, _) = phone_pictures::Pictures::start(found, now);
    let creature = phone_pictures::Creature {
        kind: "creature.wild".into(),
        version: 2,
        seed: [3; 32],
    };
    let made = Event::Made(creature.fingerprint(), creature.genome());
    let kept = [phone_pictures::Action::KeepGenome(
        creature.fingerprint(),
        creature.genome(),
    )];
    assert_eq!(pictures.handle(made, now), kept);
    let want = phone_pictures::Want {
        fonso: "the new one".into(),
        place: Use::List,
        picture: phone_views::Picture {
            kind: creature.kind.clone(),
            version: Some(i64::from(creature.version)),
            fingerprint: creature.fingerprint(),
            computers: [].into(),
        }
        .into(),
        mood: Mood::Neutral,
        effort: phone_pictures::Effort::Make,
    };
    // It's in the store by the time it's wanted, or still in memory.
    let actions = pictures.handle(Event::Wants(vec![want]), now);
    let draws = actions.iter().any(|action| {
        matches!(action, phone_pictures::Action::Draw(drawing) if drawing.genome == creature.genome())
    });
    assert!(draws, "{actions:?}");
}
