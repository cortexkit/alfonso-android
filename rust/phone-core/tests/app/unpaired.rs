//! A computer is unpaired: what belongs to it goes, and words for something that has moved stay.

use phone_core::{Error, Field, Kind};

use crate::support::MINUTE;
use crate::world::{World, member_of};

/// What the files hold for these fields, and how many parts of computers there are.
fn on_the_storage(world: &World, fields: &[Field]) -> (Vec<Option<String>>, usize) {
    let store = phone_store::open(phone_store::Opening {
        folder: world.folder.path(),
        app_version: "1.0",
        fresh_cache: false,
    });
    let store = store.expect("the files are good");
    let draft = |field| store.sent.draft(field).expect("it can be read");
    let drafts = fields
        .iter()
        .map(|field| Some(draft(field)?.text))
        .collect();
    (drafts, store.restored.len())
}

/// Two computers. The words are for a Fonso that stays, one that has moved to the other computer since they were written,
/// a room of the first computer and one that both have.
fn with_words() -> (World, [Field; 4]) {
    let mut world = World::new(2, 1);
    let mut fonsos = Vec::new();
    world.change_truth(|truth| {
        fonsos = (0..2).map(|_| truth.hire(0)).collect();
        truth.rooms.insert((0, "rm_own".into()), 1);
        truth.rooms.insert((0, "rm_shared".into()), 9);
        truth.rooms.insert((1, "rm_shared".into()), 1);
    });
    world.open();
    world.show(phone_core::View::Rooms);
    world.run(MINUTE);
    let fields = [
        Field::Fonso(fonsos[0].as_str().into()),
        Field::Fonso(fonsos[1].as_str().into()),
        Field::Room("rm_own".into()),
        Field::Room("rm_shared".into()),
    ];
    for field in &fields {
        let (field, text) = (field.clone(), "words".to_owned());
        let mut command = world.screens.new_command(Kind::Draft {
            field,
            text,
            edition: 0,
            cursor: None,
            answers: None,
            urgent: false,
        });
        command.computer = Some(crate::truth::key_of(0).into());
        world.give(command);
    }
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(&fonsos[1]).expect("it's there");
        fonso.at = 1;
        fonso.epoch += 1;
    });
    world.run(MINUTE);
    (world, fields)
}

fn words(there: [bool; 4]) -> Vec<Option<String>> {
    let words = |there: bool| there.then(|| "words".to_owned());
    there.into_iter().map(words).collect()
}

#[test]
fn words_for_what_is_on_another_computer_stay_and_all_others_go() {
    let (mut world, fields) = with_words();
    world.join(member_of([1]));
    world.run(MINUTE);
    world.check_pages();
    world.end_core();
    assert_eq!(
        on_the_storage(&world, &fields).0,
        words([false, true, false, true])
    );

    // They belong to the other computer now, and go with that one.
    world.open();
    world.run(MINUTE);
    world.join(member_of([]));
    world.run(MINUTE);
    world.check_pages();
    world.end_core();
    assert_eq!(on_the_storage(&world, &fields), (words([false; 4]), 0));
}

#[test]
fn both_computers_at_once_leave_nothing() {
    let (mut world, fields) = with_words();
    world.join(member_of([]));
    world.run(MINUTE);
    world.end_core();
    assert_eq!(on_the_storage(&world, &fields), (words([false; 4]), 0));
}

#[test]
fn an_unpairing_that_couldnt_be_written_is_written_later() {
    let (mut world, fields) = with_words();
    world.core().storage_fails(Some(Error::Full));
    world.join(member_of([1]));
    world.run(MINUTE);
    world.core().storage_fails(None);
    world.go_back();
    world.run(MINUTE);
    world.end_core();
    assert_eq!(
        on_the_storage(&world, &fields).0,
        words([false, true, false, true])
    );
}

/// The app has ended before anything of the unpairing was written.
#[test]
fn what_is_left_of_a_computer_that_isnt_paired_goes_at_the_start() {
    let (mut world, fields) = with_words();
    world.go_back();
    world.run(MINUTE);
    world.end_core();
    world.membership = member_of([1]);
    let (_, before) = on_the_storage(&world, &fields);
    world.open();
    world.settle();
    world.end_core();
    let (drafts, after) = on_the_storage(&world, &fields);
    assert_eq!(drafts, words([false, true, false, true]));
    assert!(after < before);
    world.go_front_unopened();
    world.open();
    world.run(MINUTE);
    world.check_pages();
}

/// `sent.db` couldn't take the unpairing. When it can again, the computer has been paired anew, and what the person has
/// written since must not fall to the old unpairing.
#[test]
fn words_for_a_computer_that_is_paired_anew_outlast_an_unpairing_that_is_written_late() {
    let (mut world, fields) = with_words();
    world.core().storage_fails(Some(Error::Full));
    world.join(member_of([1]));
    world.run(MINUTE);
    world.join(member_of([0, 1]));
    world.run(MINUTE);
    world.core().storage_fails(None);
    let (field, text) = (fields[0].clone(), "words".to_owned());
    let mut command = world.screens.new_command(Kind::Draft {
        field,
        text,
        edition: 0,
        cursor: None,
        answers: None,
        urgent: false,
    });
    command.computer = Some(crate::truth::key_of(0).into());
    world.give(command);
    world.run(MINUTE);
    world.go_back();
    world.run(MINUTE);
    world.end_core();
    assert_eq!(
        on_the_storage(&world, &fields).0,
        words([true, true, false, true])
    );
}
