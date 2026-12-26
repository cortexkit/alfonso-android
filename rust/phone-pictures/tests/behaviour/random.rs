//! Everything at once: random worlds, with the promises looked at after every event.

use std::collections::BTreeSet;
use std::sync::Mutex;

use phone_pictures::{Event, Use};

use crate::support::{DAY, HOUR, Look, MOODS, Random, SECOND, cases, sizes};
use crate::world::{Fate, World};

/// What has happened in at least one world. One in which something never happens proves nothing about it.
type Seen = BTreeSet<&'static str>;

fn anything(world: &mut World, seen: &mut Seen) {
    let computer = world.random.below(world.computers.len());
    let fonso = world.random.below(world.fonsos());
    match world.random.below(34) {
        0..6 => {
            // The person moves the dock, by a little or by a lot.
            let far = world.random.once_in(4);
            let step = world.random.below(if far { world.fonsos() } else { 3 });
            world.middle = (world.middle + step) % world.fonsos();
            world.want();
        }
        6..11 => {
            world.moods[fonso] = world.random.one_of(&MOODS);
            world.want();
        }
        11 | 12 => {
            // A Fonso gets another picture, sometimes one that others have, too, and one computer knows it first.
            let look = world.random.below(3 * world.fonsos()) as u32;
            let look = (!world.random.once_in(10)).then_some(Look(look));
            world.paint(computer, fonso, look);
        }
        13 => {
            let other = world.random.below(world.computers.len());
            world.agree(other, computer);
        }
        14..17 => world.names(computer),
        17..19 => {
            let wanted = world.random.below(5);
            // `Use::Call` belongs to the one open call page, never to several page rows at once (and at test density 12 its
            // pixel size is past what the library draws). It has its own tests.
            const PAGE_USES: [Use; 2] = [Use::Sheet, Use::List];
            world.page = (0..wanted)
                .map(|_| {
                    let place = world.random.one_of(&PAGE_USES);
                    (world.random.below(world.fonsos()), place)
                })
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            world.want();
        }
        19..22 => world.up(computer),
        22 => world.down(computer),
        23 | 24 => {
            let fates = [Fate::Good, Fate::Nothing, Fate::Nonsense, Fate::OneBroken];
            world.computers[computer].fate = world.random.one_of(&fates);
        }
        25..28 => {
            let names: Vec<_> = world.folder.keys().cloned().collect();
            let everything = world.random.once_in(4);
            for name in names {
                if everything || world.random.once_in(6) {
                    seen.insert("lost");
                    world.lose(&name);
                }
            }
        }
        28 => {
            world.storage_is_full = !world.storage_is_full;
            if world.storage_is_full {
                seen.insert("full");
            }
        }
        29 => {
            let density = world.random.one_of(&[2.0, 2.625, 3.0, 12.0]);
            world.change_sizes(sizes(density));
        }
        30 | 31 => {
            let deleted = world.work.deleted;
            world.back();
            if world.work.deleted > deleted {
                seen.insert("deleted");
            }
        }
        32 => world.front(),
        33 if world.random.once_in(2) => {
            seen.insert("cleared");
            world.clear();
        }
        _ => {
            // A report about something that never was.
            let gone = Look(1_000 + fonso as u32).fingerprint();
            world.event(Event::FileGone(format!("{gone}-neutral-7").into()));
            world.event(Event::ColorFound(gone.into(), Some([1, 2, 3])));
        }
    }
}

fn any_time(random: &mut Random) -> i64 {
    match random.below(20) {
        0..12 => 0,
        12..16 => random.between(0, SECOND),
        16..18 => random.between(0, 40 * SECOND),
        18 => random.between(0, HOUR),
        _ => random.between(0, 10 * DAY),
    }
}

#[test]
fn whatever_happens_the_promises_hold() {
    let all = Mutex::new(Seen::new());
    cases("whatever_happens", 400, |case| {
        let mut seen = Seen::new();
        let mut world = World::new(1 + case as usize % 3, (0..24).map(Look).collect(), case);
        world.around = 3;
        world.want();
        for _ in 0..200 {
            anything(&mut world, &mut seen);
            for _ in 0..world.random.below(8) {
                world.one_ends();
            }
            let time = any_time(&mut world.random);
            world.wait(time);
            if world.random.once_in(60) {
                seen.insert("started anew");
                world.start_anew();
            }
        }
        for (what, count) in [
            ("asked", world.work.calls),
            ("drawn", world.work.drawings),
            ("colored", world.work.colors),
            ("read", world.work.reads),
        ] {
            if count > 0 {
                seen.insert(what);
            }
        }
        world.comes_to_rest();
        all.lock().expect("no other thread panicked").extend(seen);
    });
    if std::env::var("PHONE_PICTURES_CASE").is_err() {
        let seen = all.into_inner().expect("no thread panicked");
        assert_eq!(seen.len(), 9, "{seen:?}");
    }
}
