//! The app ends at any point, as Android wants it, and is opened again on the same folder.

use std::collections::BTreeSet;
use std::path::Path;

use phone_core::{BellOrder, DockCommand, End, Field, Kind, Speech};

use crate::support::{MINUTE, SECOND, cases};
use crate::world::World;

fn field() -> Field {
    Field::Fonso("agent_0001".into())
}

/// What the files hold, read as the next core would.
fn on_the_storage(folder: &Path) -> (Option<u64>, BellOrder) {
    let store = phone_store::open(phone_store::Opening {
        folder,
        app_version: "1.0",
        fresh_cache: false,
    });
    let store = store.expect("the files are good");
    let draft = store.sent.draft(&field()).expect("it can be read");
    let number = draft.map(|draft| draft.text.parse().expect("a number"));
    (number, store.saved.bell_order)
}

#[test]
fn the_end_at_any_point_loses_nothing_that_was_confirmed_and_no_reply() {
    cases("the_end_at_any_point", 24, |case| {
        let mut world = World::new(2, case);
        for _ in 0..4 {
            world.change_truth(|truth| {
                truth.hire(0);
                truth.hire(1);
            });
        }
        // Everything that was ever so.
        let mut names: BTreeSet<String> = BTreeSet::new();
        let mut words: BTreeSet<String> = BTreeSet::new();
        let mut number = 0;
        // The commands about each of the two things, in their order.
        let (mut drafts, mut orders) = (Vec::new(), Vec::new());
        world.open();
        for _ in 0..8 {
            for _ in 0..1 + world.random.below(6) {
                match world.random.below(6) {
                    0 | 1 => {
                        number += 1;
                        let text = number.to_string();
                        let mut command = world.screens.new_command(Kind::Draft {
                            edition: 0,
                            cursor: None,
                            answers: None,
                            urgent: false,
                            field: field(),
                            text,
                        });
                        command.computer = Some(crate::truth::key_of(0).into());
                        drafts.push((command.id, number));
                        world.give(command);
                    }
                    2 => {
                        let order = world
                            .random
                            .one_of(&[BellOrder::OldestFirst, BellOrder::NewestFirst]);
                        orders.push((world.command(Kind::BellOrder(order)), order));
                    }
                    3 => {
                        let real = world.real();
                        for _ in 0..3 {
                            world.truth.change(&mut world.random, 2, real);
                        }
                        world.tell_truth();
                    }
                    4 => {
                        world.command(Kind::Dock(DockCommand::Chosen("agent_0002".into())));
                    }
                    _ => world.go_back(),
                }
                for fonso in world.truth.fonsos.values() {
                    names.insert(fonso.name.clone());
                    words.extend(fonso.words.clone());
                }
                let span = world.random.between(0, 40 * SECOND);
                world.run(span);
            }
            let steps = world.random.below(12);
            world.half_settle(steps);
            world.end_core();

            // The last draft that was confirmed is there, or one that was given after it.
            let (draft, order) = on_the_storage(world.folder.path());
            let is_done = |id: &u64| world.screens.ends.get(id) == Some(&End::Done);
            let confirmed = drafts
                .iter()
                .rfind(|(id, _)| is_done(id))
                .map(|(_, text)| *text);
            assert!(draft >= confirmed, "{draft:?} is older than {confirmed:?}");
            assert!(draft <= Some(number));
            let last = orders.iter().rposition(|(id, _)| is_done(id));
            let possible = &orders[last.unwrap_or(0)..];
            let was_default = last.is_none() && order == BellOrder::default();
            assert!(was_default || possible.iter().any(|(_, its)| *its == order));

            world.go_front_unopened();
            world.open();
            let steps = world.random.below(12);
            world.half_settle(steps);
            for row in &world.screens.home.rows {
                let name = row.name.as_deref().expect("they all have one");
                assert!(names.contains(name), "nobody was ever called {name}");
                if let Speech::Words(text) = &row.speech {
                    assert!(words.contains(&text.text), "nobody ever wrote {text:?}");
                }
            }
        }
        world.go_front();
        world.run(4 * MINUTE);
        world.check_pages();
        // `Screens` fails by itself when a command gets a second reply.
        assert!(
            world.screens.open.is_empty(),
            "{:?} have none",
            world.screens.open
        );
        let (draft, _) = {
            world.end_core();
            on_the_storage(world.folder.path())
        };
        assert_eq!(
            draft,
            (number > 0).then_some(number),
            "the newest draft stays"
        );
    });
}
