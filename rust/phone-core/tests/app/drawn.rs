//! What the makers of the tools have drawn, and the creatures of the Fonsos in a chat, all the way from the computer and the storage to the
//! screen.

use phone_chat::fakes::Makers;
use phone_chat::{Call, Says, StepPage};
use phone_core::{Face, Kind, OpenPage, OpenStep, View};

use crate::chats::{ends_and_opens, talking};
use crate::paintings::SIZES;
use crate::support::{MINUTE, SECOND};
use crate::world::World;

fn call(world: &World) -> Option<Call> {
    let page = world.screens.chat.as_ref()?;
    page.rows.iter().find_map(|row| match &row.says {
        Says::Call(call) => Some((**call).clone()),
        _ => None,
    })
}

fn title(world: &World) -> Option<String> {
    Some(call(world)?.card.as_ref()?.title.clone())
}

#[test]
fn a_card_comes_from_the_computer_and_after_a_new_start_from_the_storage() {
    let (mut world, ids) = talking(1, 1, 41);
    let ada = ids[0].as_str();
    world.talks.computers.get_mut(&0).unwrap().makers = Makers::of_code_tools();
    world.in_the_chat(ada, |chat| {
        chat.has_cards = true;
        chat.person("w3");
        chat.call("docs/ramp.rs");
        chat.store_step();
        chat.end_call();
        chat.words("w4 ");
        chat.rest();
    });
    world.opens_the_chat(ada);
    world.run(5 * SECOND);
    assert_eq!(title(&world).as_deref(), Some("ramp.rs"));
    let asked = |world: &World| {
        let asked = world.talks.asked.iter();
        asked.filter(|(_, its)| its.starts_with("display.")).count()
    };
    // The views once, and the templates of the row and of the page.
    assert_eq!(asked(&world), 3);

    // Its page is there, too.
    let number = world.screens.chat.as_ref().unwrap().number;
    let name = call(&world).unwrap().call.unwrap();
    world.view = View::Step;
    world.command(Kind::Open(OpenPage::Step(OpenStep {
        chat: number,
        call: name,
    })));
    world.run(5 * SECOND);
    let step = &world.screens.step.as_ref().expect("a step").step;
    assert!(matches!(step.page, StepPage::Card(_)), "{:?}", step.page);

    world.show(View::Home);
    world.run(5 * SECOND);
    world.vanish(0, 0);
    ends_and_opens(&mut world);
    world.opens_the_chat(ada);
    world.run(SECOND);
    let page = world.screens.chat.as_ref().expect("the page");
    let first = &page.batches[0];
    assert!(first.is_new && !page.rows.is_empty());
    let of_the_first = first.changes.iter().filter_map(|change| match change {
        phone_chat::Change::Put { row, .. } => match &row.says {
            Says::Call(call) => call.card.as_ref().map(|card| card.title.clone()),
            _ => None,
        },
        _ => None,
    });
    assert_eq!(of_the_first.collect::<Vec<_>>(), ["ramp.rs"]);
    assert_eq!(asked(&world), 3, "nobody could be asked");
}

#[test]
fn the_fonsos_that_a_chat_names_get_their_faces() {
    let mut world = World::new(1, 42);
    world.change_truth(|truth| {
        truth.paints = true;
        for _ in 0..2 {
            truth.hire(0);
        }
    });
    let ids: Vec<String> = world.truth.fonsos.keys().cloned().collect();
    let (ada, bo) = (ids[0].as_str(), ids[1].as_str());
    world.talks(ada);
    world.in_the_chat(ada, |chat| {
        chat.person("w1");
        chat.words("w2 ");
        chat.rest();
    });
    // The home page has its pictures. A row of a chat has another size, which nobody has needed until now.
    world.open();
    world.run(MINUTE);
    world.draws_nothing = true;
    world.opens_the_chat(ada);
    world.run(5 * SECOND);
    // A message between two Fonsos names both, and this looks at the one that has written it.
    let faces = |world: &World| {
        let mut faces = world.screens.chat.as_ref().expect("the page").faces.clone();
        faces.retain(|(id, _)| id.as_str() != ada);
        faces
    };
    assert_eq!(faces(&world), [], "nobody is named");
    world.in_the_chat(ada, |chat| chat.arrives(bo, "w3"));
    world.run(5 * SECOND);
    let quiet: Vec<_> = faces(&world);
    let [(id, face)] = &quiet[..] else {
        panic!("{quiet:?}");
    };
    assert_eq!(id.as_str(), bo);
    let has_size = |face: &Face, size: u32| {
        let file = face.file.as_deref().unwrap_or_default();
        file.ends_with(&format!("-{size}"))
    };
    assert!(
        has_size(face, SIZES.dock),
        "the one of the home page stands there meanwhile: {face:?}"
    );
    // Its own picture was asked for in the turn that has brought the row, and follows by itself.
    world.draws_nothing = false;
    world.run(5 * SECOND);
    let painted = faces(&world);
    let [(id, face)] = &painted[..] else {
        panic!("{painted:?}");
    };
    assert_eq!(id.as_str(), bo);
    assert!(
        has_size(face, SIZES.list) && face.color.is_some(),
        "{face:?}"
    );
    // It goes with its row.
    world.in_the_chat(ada, |chat| chat.undo(1));
    world.run(MINUTE);
    assert_eq!(faces(&world), []);
}
