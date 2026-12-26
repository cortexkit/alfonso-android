//! The start: what can be shown before anything is connected, and what happens when something can't be opened.

use phone_core::{Ask, HomeRow, Kind, Membership, Question, Reach, Stage};

use crate::support::{DAY, MINUTE};
use crate::world::{World, at_rest};

#[test]
fn the_pages_can_be_fetched_before_there_is_a_driver() {
    let mut world = at_rest(5);
    world.go_back();
    world.run(MINUTE);
    let before = world.screens.home.rows.clone();
    world.end_core();
    world.run(DAY);

    world.screens.answers_by_hand = true;
    world.go_front_unopened();
    world.open();
    world.settle();
    // Android hasn't opened the key yet.
    let questions = &world.screens.questions[..];
    assert!(matches!(
        questions,
        [Question {
            ask: Ask::UnwrapKeys(_),
            ..
        }]
    ));
    assert!(!world.has_driver());
    assert_eq!(world.stage(), Stage::Ready);
    let rows = world.screens.home.rows.clone();
    let of = |rows: &[HomeRow]| -> Vec<_> {
        let of = |row: &HomeRow| (row.fonso.clone(), row.name.clone(), row.speech.clone());
        rows.iter().map(of).collect()
    };
    assert_eq!(of(&rows), of(&before), "the same Fonsos in the same order");
    for row in &rows {
        assert!(matches!(
            row.reach,
            Some(Reach::Connecting {
                last_answer: Some(_)
            })
        ));
    }
    assert!(
        !world
            .screens
            .bell
            .facts
            .as_ref()
            .expect("the bell")
            .nothing_waits
    );

    let question = world.screens.questions.remove(0);
    let answer = world.screens.answer(&question.ask);
    world.command(Kind::Answer(question.number, answer));
    world.run(MINUTE);
    assert!(world.has_driver());
    world.check_pages();
}

#[test]
fn the_first_screen_says_where_the_app_stands() {
    let mut world = World::new(1, 1);
    let paired = std::mem::take(&mut world.membership);
    world.open();
    // The storage hasn't done anything yet.
    world.fetch();
    assert_eq!(world.stage(), Stage::Starting);
    assert_eq!(
        world.screens.home.facts, None,
        "nobody knows yet what is on the page"
    );
    world.run(MINUTE);
    assert_eq!(world.stage(), Stage::SignedOut);
    assert!(!world.account);
    world.join(Membership {
        signed_in: true,
        ..Membership::default()
    });
    world.run(MINUTE);
    assert_eq!(world.stage(), Stage::NoComputer);
    assert!(world.account, "pairing needs the list of devices");
    world.join(paired);
    world.run(MINUTE);
    world.check_pages();
    world.join(Membership::default());
    world.run(MINUTE);
    assert_eq!(world.stage(), Stage::SignedOut);
    assert!(!world.account);
}

/// Until there is a driver, the pages hear at once that there's no network. After that they hear it a moment later, because a
/// phone that goes from one network to another has none for an instant. A network that comes in just this moment ends the first
/// word, too.
#[test]
fn a_network_that_comes_right_after_the_start_is_on_the_pages() {
    let mut world = World::new(1, 1);
    world.lose_network();
    world.open();
    world.run(100);
    assert!(world.has_driver());
    let is_offline = |world: &World| world.screens.home.facts.as_ref().map(|its| its.offline);
    assert_eq!(is_offline(&world), Some(true));
    world.change_network(0);
    world.run(MINUTE);
    assert_eq!(is_offline(&world), Some(false));
}
