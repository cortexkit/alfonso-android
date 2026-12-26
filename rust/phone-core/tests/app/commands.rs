//! Commands and their replies, and what happens when the storage or Android refuses something.

use phone_core::{
    Ask, BellOrder, Closed, Command, DockCommand, End, Error, Field, Kind, Reason, Refused, Stage,
};

use crate::screens::Keystore;
use crate::support::{MINUTE, SECOND};
use crate::world::{World, at_rest};

fn draft(world: &mut World, text: &str) -> u64 {
    let field = Field::Room("rm_1".into());
    let text = text.to_owned();
    let mut command = world.screens.new_command(Kind::Draft {
        field,
        text,
        edition: 0,
        cursor: None,
        answers: None,
        urgent: false,
    });
    command.computer = Some(crate::truth::key_of(0).into());
    let id = command.id;
    world.give(command);
    id
}

fn end_of(world: &World, id: u64) -> Option<End> {
    world.screens.ends.get(&id).cloned()
}

#[test]
fn what_has_to_outlast_the_app_is_written_before_its_reply() {
    let mut world = at_rest(1);
    let draft = draft(&mut world, "hello");
    let order = world.command(Kind::BellOrder(BellOrder::NewestFirst));
    // The loop has taken both, and the storage nothing yet.
    world.core().turn();
    world.fetch();
    assert_eq!((end_of(&world, draft), end_of(&world, order)), (None, None));
    let facts = world.screens.bell.facts.as_ref().expect("it's there");
    assert_eq!(facts.order, BellOrder::OldestFirst);
    world.settle();
    assert_eq!(end_of(&world, draft), Some(End::Done));
    assert_eq!(end_of(&world, order), Some(End::Done));
    let facts = world.screens.bell.facts.as_ref().expect("it's there");
    assert_eq!(facts.order, BellOrder::NewestFirst);
}

#[test]
fn a_full_phone_refuses_says_so_and_goes_on() {
    let mut world = at_rest(1);
    world.core().storage_fails(Some(Error::Full));
    let id = draft(&mut world, "hello");
    let order = world.command(Kind::BellOrder(BellOrder::NewestFirst));
    world.settle();
    assert_eq!(end_of(&world, id), Some(End::Refused(Refused::StorageFull)));
    assert_eq!(
        end_of(&world, order),
        Some(End::Refused(Refused::StorageFull))
    );
    let facts = world.screens.bell.facts.as_ref().expect("it's there");
    assert_eq!(
        facts.order,
        BellOrder::OldestFirst,
        "the page and the reply say the same"
    );
    assert!(world.screens.app.as_ref().expect("a page").storage_full);

    // The pages go on, and what they want written waits for the next write.
    world.change_truth(|truth| {
        truth.hire(0);
    });
    world.run(MINUTE);
    world.check_pages();
    assert!(world.screens.app.as_ref().expect("a page").storage_full);

    world.core().storage_fails(None);
    let id = draft(&mut world, "hello");
    world.settle();
    assert_eq!(end_of(&world, id), Some(End::Done));
    assert!(!world.screens.app.as_ref().expect("a page").storage_full);
    // One more write, and with it everything that couldn't be written before.
    world.change_truth(|truth| {
        truth.fonsos.values_mut().next().expect("one").words = Some("new".into());
    });
    world.run(MINUTE);
    world.end_core();
    for at in 0..1 {
        world.vanish(at, 0);
    }
    world.open();
    world.settle();
    assert_eq!(
        world.screens.home.rows.len(),
        2,
        "the new Fonso came from the storage"
    );
}

#[test]
fn a_command_that_is_given_again_runs_unless_it_depended_on_what_the_person_saw() {
    let mut world = at_rest(2);
    let give = |world: &mut World, kind: Kind, seen_revision: Option<u64>| {
        let command = Command {
            again: true,
            seen_revision,
            ..world.screens.new_command(kind)
        };
        let id = command.id;
        world.give(command);
        world.settle();
        end_of(world, id)
    };
    let newest = Kind::BellOrder(BellOrder::NewestFirst);
    assert_eq!(
        give(&mut world, newest.clone(), Some(1)),
        Some(End::NotSent)
    );
    let order = |world: &World| world.screens.bell.facts.as_ref().map(|facts| facts.order);
    assert_eq!(order(&world), Some(BellOrder::OldestFirst));
    assert_eq!(give(&mut world, newest, None), Some(End::Done));
    assert_eq!(order(&world), Some(BellOrder::NewestFirst));
    // A finger on the dock of a core that is gone.
    let touched = Kind::Dock(DockCommand::Touched(true));
    assert_eq!(give(&mut world, touched, None), Some(End::Done));
}

#[test]
fn what_cant_be_read_is_refused_by_name() {
    let mut world = at_rest(1);
    let malformed = world.command(Kind::Malformed);
    // A draft has to say on which computer its Fonso is, or unpairing that couldn't find it.
    let field = Field::Fonso("agent_0001".into());
    let text = "hello".to_owned();
    let homeless = world.command(Kind::Draft {
        field,
        text,
        edition: 0,
        cursor: None,
        answers: None,
        urgent: false,
    });
    world.settle();
    for id in [malformed, homeless] {
        assert_eq!(end_of(&world, id), Some(End::Refused(Refused::Malformed)));
    }
}

#[test]
fn commands_wait_for_the_store_and_are_refused_when_it_cant_be_opened() {
    let mut world = World::new(1, 1);
    world.open();
    let early = draft(&mut world, "early");
    world.run(SECOND);
    assert_eq!(end_of(&world, early), Some(End::Done));

    world.end_core();
    world.open();
    world
        .core()
        .storage_fails(Some(Error::System("broken".into())));
    let waits = draft(&mut world, "waits");
    world.settle();
    assert_eq!(world.stage(), Stage::Starting, "it may be over in a second");
    assert_eq!(end_of(&world, waits), None);
    world.run(2 * SECOND);
    assert_eq!(
        world.stage(),
        Stage::CantOpen {
            why: Closed::System,
            leaves: None
        }
    );
    let late = draft(&mut world, "late");
    world.settle();
    for id in [waits, late] {
        assert_eq!(end_of(&world, id), Some(End::Refused(Refused::Storage)));
    }

    world.core().storage_fails(None);
    let again = world.command(Kind::KeysAgain);
    world.run(MINUTE);
    assert_eq!(end_of(&world, again), Some(End::Done));
    world.check_pages();
}

#[test]
fn a_full_phone_is_told_at_once_when_the_store_cant_be_opened() {
    for (error, closed) in [
        (Error::Full, Closed::Full),
        (Error::NewerApp, Closed::NewerApp),
    ] {
        let mut world = World::new(1, 1);
        world.open();
        world.core().storage_fails(Some(error));
        world.settle();
        assert_eq!(
            world.stage(),
            Stage::CantOpen {
                why: closed,
                leaves: None
            }
        );
        assert_eq!(world.core().wake_at(), None, "nothing changes by itself");
    }
}

#[test]
fn a_store_that_another_core_still_has_is_tried_again() {
    let mut world = World::new(1, 1);
    world.prepare();
    let other = phone_store::open(phone_store::Opening {
        folder: world.folder.path(),
        app_version: "1.0",
        fresh_cache: false,
    });
    world.open();
    world.run(SECOND);
    assert_eq!(world.stage(), Stage::Starting);
    drop(other);
    world.run(MINUTE);
    world.check_pages();
}

#[test]
fn keys_that_dont_open_are_tried_three_times_and_then_by_the_person() {
    let mut world = at_rest(2);
    world.go_back();
    world.run(MINUTE);
    world.end_core();
    world.go_front_unopened();
    world.screens.keystore = Keystore::Fails;
    world.open();
    world.run(1_900);
    assert_eq!(world.stage(), Stage::Ready, "the pages are there meanwhile");
    world.run(SECOND);
    assert_eq!(
        world.stage(),
        Stage::CantOpen {
            why: Closed::Keys,
            leaves: None
        }
    );
    assert!(!world.has_driver());
    assert_eq!(world.core().wake_at(), None, "only the person tries again");

    world.screens.keystore = Keystore::Works;
    world.command(Kind::KeysAgain);
    world.run(MINUTE);
    world.check_pages();
}

/// Without a key of the store nobody could sign in, because an open sign-in is kept sealed.
#[test]
fn a_first_key_that_android_doesnt_wrap_is_told_and_can_be_tried_again() {
    let mut world = World::new(0, 1);
    world.membership = phone_core::Membership::default();
    world.screens.keystore = Keystore::Fails;
    world.open();
    world.run(MINUTE);
    assert_eq!(
        world.stage(),
        Stage::CantOpen {
            why: Closed::Keys,
            leaves: None
        }
    );
    world.screens.keystore = Keystore::Works;
    world.command(Kind::KeysAgain);
    world.run(MINUTE);
    assert_eq!(world.stage(), Stage::SignedOut);
    assert!(world.has_driver());
}

#[test]
fn a_key_that_android_has_forgotten_begins_a_new_store_and_the_person_reads_why() {
    let mut world = at_rest(2);
    world.go_back();
    world.run(MINUTE);
    world.end_core();
    world.go_front_unopened();
    world.screens.keystore = Keystore::HasForgotten;
    world.open();
    world.run(MINUTE);
    assert_eq!(world.stage(), Stage::SignedOut);
    let lost = |world: &World| world.screens.app.as_ref().and_then(|facts| facts.lost);
    assert_eq!(lost(&world), Some(Reason::KeyGone));
    assert_eq!(
        world.screens.home.rows,
        [],
        "nothing of the computers is left"
    );
    // The new store has a key.
    assert!(world.has_driver());

    // It stands there until the person has read it, also after another start.
    for read in [false, true] {
        world.end_core();
        world.screens.keystore = Keystore::Works;
        world.open();
        world.run(MINUTE);
        assert_eq!(lost(&world), Some(Reason::KeyGone));
        if read {
            world.command(Kind::ForgetLost);
            world.settle();
            assert_eq!(lost(&world), None);
        }
    }
    world.end_core();
    world.open();
    world.run(MINUTE);
    assert_eq!(lost(&world), None);
}

#[test]
fn an_answer_to_a_question_that_isnt_open_is_refused() {
    let mut world = at_rest(1);
    world.end_core();
    world.screens.answers_by_hand = true;
    world.open();
    world.settle();
    let question = world.screens.questions.remove(0);
    assert!(matches!(question.ask, Ask::UnwrapKeys(_)));
    let answer = world.screens.answer(&question.ask);
    let of_another_core = world.command(Kind::Answer(question.number + 7, answer.clone()));
    let first = world.command(Kind::Answer(question.number, answer.clone()));
    let second = world.command(Kind::Answer(question.number, answer));
    world.settle();
    let too_late = Some(End::Refused(Refused::TooLate));
    assert_eq!(end_of(&world, of_another_core), too_late);
    assert_eq!(end_of(&world, first), Some(End::Done));
    assert_eq!(end_of(&world, second), too_late);
}

#[test]
fn a_fresh_cache_shows_nothing_from_the_last_time() {
    let mut world = at_rest(2);
    world.end_core();
    world.vanish(0, 0);
    let mut config = world.config();
    config.fresh_cache = true;
    world.open_with(config);
    world.settle();
    assert_eq!(world.screens.home.rows, []);
    let facts = world
        .screens
        .home
        .facts
        .as_ref()
        .expect("the page is there");
    assert!(
        !facts.names_read,
        "an empty page doesn't mean that there is no Fonso"
    );
}
