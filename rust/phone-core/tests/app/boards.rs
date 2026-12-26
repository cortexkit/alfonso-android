//! The page of a Fonso joined to everything: what is asked for because of it, and of which computer.

use phone_core::{BoardState, BoardTrouble, Refusal, Signal, View, WatchEnd};

use crate::computer::Service;
use crate::support::{DAY, HOUR, MINUTE, SECOND, START};
use crate::world::{Conduct, World, at_rest, member_of};

/// How often a board was watched and read since the last look.
pub fn asked(world: &mut World) -> (u32, u32) {
    let count = |of: &std::collections::BTreeMap<Service, u32>| {
        of.get(&Service::Board).copied().unwrap_or(0)
    };
    let asked = (count(&world.tally.watches), count(&world.tally.readings));
    world.forget_the_past();
    asked
}

/// The Fonsos in the order of the dock.
pub fn dock(world: &World) -> Vec<String> {
    let rows = world.screens.home.rows.iter();
    rows.map(|row| row.fonso.to_string()).collect()
}

pub fn set_board(world: &mut World, id: &str, board: u64) {
    let real = world.real();
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(id).expect("it's there");
        fonso.set_board(board, real);
    });
}

/// The number of the board that the page shows, if that one has any lanes.
pub fn shown(world: &World) -> Option<u64> {
    let page = world.screens.fonso.as_ref().expect("a page");
    let (board, _) = page.titles().first()?.split_once(',')?;
    board.strip_prefix("board ")?.parse().ok()
}

fn as_of(world: &World) -> Option<i64> {
    world.screens.fonso.as_ref().expect("a page").board().as_of
}

/// While Kotlin waits for the next batch, it asks the loop now and then whether it still runs.
fn looks_on_for(world: &mut World, span: i64) {
    for _ in 0..span / (20 * SECOND) {
        world.run(20 * SECOND);
        world.signal(Signal::TimeChanged);
    }
    world.settle();
}

#[test]
fn ten_pages_in_a_row_are_one_watch_and_at_most_one_reading() {
    let mut world = at_rest(12);
    let dock = dock(&world);
    world.show_fonso(&dock[10]);
    world.run(SECOND);
    world.check_fonso();
    assert_eq!(asked(&mut world), (1, 1));
    // Even if somebody rests just long enough on each page, no board is read whose watch says that it's known.
    for id in &dock[..10] {
        world.show_fonso(id);
        world.run(SECOND);
    }
    assert_eq!(asked(&mut world), (10, 10));
    world.show(View::Home);
    world.run(MINUTE);
    for id in &dock[..10] {
        world.show_fonso(id);
        world.run(SECOND);
        world.check_fonso();
    }
    assert_eq!(asked(&mut world), (10, 0));
}

#[test]
fn what_one_opened_page_costs() {
    let mut world = at_rest(5);
    let id = dock(&world)[2].clone();
    set_board(&mut world, &id, 6);
    world.run(MINUTE);
    let open = |world: &mut World, what: &str| {
        world.board_bytes = (0, 0);
        world.show_fonso(&id);
        world.run(10 * SECOND);
        world.check_fonso();
        let batches = world.screens.batches[&View::Fonso(id.as_str().into())];
        let (sent, came) = world.board_bytes;
        let (watches, readings) = asked(world);
        println!(
            "{what}: {watches} watch, {readings} reading, {sent} bytes sent, {came} received, {batches} batches"
        );
        world.show(View::Home);
        world.run(MINUTE);
        world.forget_the_past();
        (watches, readings, batches)
    };
    // The page as the phone has it, that something is new, and the board.
    assert_eq!(open(&mut world, "never seen"), (1, 1, 2));
    assert_eq!(open(&mut world, "unchanged"), (1, 0, 2));
    set_board(&mut world, &id, 5);
    assert_eq!(open(&mut world, "changed"), (1, 1, 2));
}

#[test]
fn a_page_that_is_opened_again_within_fifteen_seconds_costs_nothing() {
    let mut world = at_rest(3);
    let id = dock(&world)[0].clone();
    world.show_fonso(&id);
    world.run(MINUTE);
    world.forget_the_past();
    for _ in 0..5 {
        world.show(View::Home);
        world.run(14 * SECOND);
        world.show_fonso(&id);
        world.run(10 * SECOND);
        world.check_fonso();
    }
    assert_eq!(asked(&mut world), (0, 0));
}

#[test]
fn a_changed_board_is_read_once_and_with_the_version_that_is_held() {
    let mut world = at_rest(3);
    let id = dock(&world)[0].clone();
    set_board(&mut world, &id, 1);
    world.show_fonso(&id);
    world.run(MINUTE);
    world.forget_the_past();
    set_board(&mut world, &id, 2);
    world.run(MINUTE);
    world.check_fonso();
    assert_eq!(asked(&mut world), (0, 1));
}

#[test]
fn an_open_page_on_which_nothing_happens_does_nothing_for_a_day() {
    let mut world = at_rest(5);
    let id = dock(&world)[2].clone();
    // One that time alone doesn't change.
    set_board(&mut world, &id, 2);
    world.signal(Signal::Metered(false));
    world.show_fonso(&id);
    world.run(2 * MINUTE);
    world.forget_the_past();
    let (turns, jobs) = (world.core_turns(), world.jobs);
    world.run(DAY);
    assert_eq!(world.core_turns(), turns, "the loop was woken for nothing");
    assert_eq!(world.jobs, jobs, "something was written");
    assert_eq!(world.tally, crate::world::Tally::default());
    assert!(world.screens.batches.is_empty());
}

#[test]
fn an_hour_in_the_back_costs_one_watch_and_the_page_carries_its_age_meanwhile() {
    let mut world = at_rest(3);
    let id = dock(&world)[0].clone();
    world.show_fonso(&id);
    looks_on_for(&mut world, 2 * MINUTE);
    let left = world.real();
    world.go_back();
    world.run(HOUR);
    world.forget_the_past();
    world.go_front();
    world.settle();
    let age = as_of(&world).expect("nobody can know yet");
    assert!((left..=left + 30 * SECOND).contains(&age), "{age} {left}");
    world.run(MINUTE);
    world.check_fonso();
    assert_eq!(asked(&mut world), (1, 0));
}

/// The app was stopped before it could close anything. Its watches look as if they stood, and the session is dead.
#[test]
fn an_hour_in_the_pocket_makes_no_old_board_look_new() {
    let mut world = at_rest(3);
    let id = dock(&world)[0].clone();
    set_board(&mut world, &id, 1);
    world.show_fonso(&id);
    looks_on_for(&mut world, 2 * MINUTE);
    let left = world.real();
    world.go_back();
    world.run(5 * SECOND);
    world.stop(true);
    world.vanish(0, 20 * SECOND);
    set_board(&mut world, &id, 2);
    world.run(HOUR);
    world.stop(false);
    world.go_front();
    world.settle();
    assert_eq!(shown(&world), Some(1));
    let age = as_of(&world).expect("it's an hour old");
    assert!(age <= left + 10 * SECOND, "{age} {left}");
    world.come_back(0);
    world.run(MINUTE);
    world.check_fonso();
}

// The neighbours

/// Everything is known, and then the boards of these change while the person is somewhere else.
fn with_changed_boards(changed: &[usize]) -> (World, Vec<String>) {
    let mut world = at_rest(5);
    let dock = dock(&world);
    world.signal(Signal::Metered(true));
    for id in &dock {
        set_board(&mut world, id, 1);
        world.show_fonso(id);
        world.run(2 * SECOND);
    }
    world.show(View::Home);
    world.run(MINUTE);
    for place in changed {
        set_board(&mut world, &dock[*place], 2);
    }
    world.run(MINUTE);
    world.signal(Signal::Metered(false));
    world.forget_the_past();
    (world, dock)
}

#[test]
fn after_a_second_the_neighbours_that_have_changed_are_read_once() {
    let (mut world, dock) = with_changed_boards(&[1, 3, 4]);
    world.show_fonso(&dock[2]);
    world.run(690);
    assert_eq!(asked(&mut world), (1, 0));
    world.run(HOUR);
    assert_eq!(asked(&mut world), (0, 2), "both neighbours, and only once");
    // The next page shows today's board at once, before anything has come from the computer.
    world.show_fonso(&dock[3]);
    world.settle();
    assert_eq!(shown(&world), Some(2));
    world.run(HOUR);
    // Its own watch, and the one neighbour that still was old.
    assert_eq!(asked(&mut world), (1, 1));
}

#[test]
fn neighbours_that_are_as_the_phone_has_them_arent_read() {
    let (mut world, dock) = with_changed_boards(&[0]);
    world.show_fonso(&dock[2]);
    world.run(HOUR);
    assert_eq!(asked(&mut world), (1, 0));
}

#[test]
fn a_page_that_is_left_within_a_second_reads_no_neighbour() {
    let (mut world, dock) = with_changed_boards(&[1, 3]);
    world.show_fonso(&dock[2]);
    world.run(600);
    world.show(View::Home);
    world.run(HOUR);
    assert_eq!(asked(&mut world), (1, 0));
}

#[test]
fn on_a_metered_network_no_neighbour_is_read() {
    let (mut world, dock) = with_changed_boards(&[1, 3]);
    world.signal(Signal::Metered(true));
    world.show_fonso(&dock[2]);
    world.run(HOUR);
    assert_eq!(asked(&mut world), (1, 0));

    // It becomes metered while the neighbours' boards are on their way. In the new session nobody asks again.
    world.show(View::Home);
    world.run(MINUTE);
    world.signal(Signal::Metered(false));
    world.behave(0, Service::Board, Conduct::Slow(10 * SECOND));
    world.forget_the_past();
    world.show_fonso(&dock[2]);
    world.run(2 * SECOND);
    assert_eq!(asked(&mut world), (1, 2));
    world.signal(Signal::Metered(true));
    world.change_network(0);
    world.run(HOUR);
    assert_eq!(asked(&mut world), (1, 0));
}

#[test]
fn until_somebody_has_said_it_the_network_counts_as_metered() {
    let mut world = at_rest(5);
    let dock = dock(&world);
    world.show_fonso(&dock[2]);
    world.run(HOUR);
    assert_eq!(asked(&mut world), (1, 1));
}

// A Fonso that moves

fn on_two_computers() -> (World, String) {
    let mut world = World::new(2, 1);
    let mut id = String::new();
    world.change_truth(|truth| id = truth.hire(0));
    set_board(&mut world, &id, 1);
    world.open();
    world.run(MINUTE);
    world.show_fonso(&id);
    looks_on_for(&mut world, 2 * MINUTE);
    world.check_fonso();
    world.forget_the_past();
    (world, id)
}

fn move_to(world: &mut World, id: &str, at: usize) {
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(id).expect("it's there");
        fonso.at = at;
        fonso.epoch += 1;
    });
}

#[test]
fn the_board_of_a_fonso_that_moves_comes_from_its_new_computer() {
    let (mut world, id) = on_two_computers();
    world.behave(1, Service::Board, Conduct::Slow(5 * SECOND));
    let moved = world.real();
    move_to(&mut world, &id, 1);
    set_board(&mut world, &id, 2);
    world.run(4 * SECOND);
    // The new one hasn't answered, so the old copy stands there with its age.
    assert_eq!(shown(&world), Some(1));
    let age = as_of(&world).expect("nobody says that it's so now");
    assert!((age - moved).abs() < 2 * SECOND, "{age} {moved}");
    world.run(MINUTE);
    world.check_fonso();
    assert_eq!(asked(&mut world), (1, 1));
}

/// Its first watch still stands then, and doesn't repeat what it has said while it didn't count.
#[test]
fn a_fonso_that_is_back_after_a_moment_is_up_to_date_again() {
    let (mut world, id) = on_two_computers();
    move_to(&mut world, &id, 1);
    world.run(5 * SECOND);
    move_to(&mut world, &id, 0);
    set_board(&mut world, &id, 4);
    world.run(MINUTE);
    world.check_fonso();
    assert_eq!(shown(&world), Some(4));
}

#[test]
fn a_fonso_on_a_computer_that_isnt_paired_is_asked_for_nowhere() {
    let (mut world, id) = on_two_computers();
    move_to(&mut world, &id, 7);
    world.run(MINUTE);
    world.check_fonso();
    world.forget_the_past();
    world.run(HOUR);
    assert_eq!(asked(&mut world), (0, 0));
    assert!(as_of(&world).is_some());
}

// What the disk keeps

#[test]
fn after_a_start_the_page_is_there_before_any_connection() {
    let mut world = at_rest(3);
    let id = dock(&world)[0].clone();
    set_board(&mut world, &id, 2);
    world.show_fonso(&id);
    looks_on_for(&mut world, 2 * MINUTE);
    let left = world.real();
    world.go_back();
    world.run(SECOND);
    world.end_core();
    world.run(DAY);
    world.go_front_unopened();
    world.forget_the_past();
    // The core is opened with the page that was shown.
    world.open();
    world.settle();
    assert_eq!(shown(&world), Some(2));
    assert_eq!(as_of(&world), Some(left));
    world.run(MINUTE);
    world.check_pages();
    assert_eq!(asked(&mut world), (1, 0), "the version is kept, too");
}

#[test]
fn the_boards_of_an_unpaired_computer_and_of_a_fonso_that_is_gone_leave_the_disk() {
    let (mut world, id) = on_two_computers();
    let mut other = String::new();
    world.change_truth(|truth| other = truth.hire(1));
    world.run(MINUTE);
    world.show_fonso(&other);
    world.run(MINUTE);
    let on_disk = |world: &mut World| {
        world.go_back();
        world.run(SECOND);
        world.end_core();
        let store = phone_store::open(phone_store::Opening {
            folder: world.folder.path(),
            app_version: "1.0",
            fresh_cache: false,
        });
        let restored = store.expect("the files are good").restored;
        let boards = restored.into_iter().filter_map(|input| match input {
            phone_views::Input::RestoredBoard(kept) => Some(kept.fonso.to_string()),
            _ => None,
        });
        let boards: Vec<String> = boards.collect();
        world.go_front_unopened();
        world.open();
        world.run(MINUTE);
        boards
    };
    assert_eq!(on_disk(&mut world), [id.clone(), other.clone()]);
    world.join(member_of([0]));
    world.run(MINUTE);
    assert_eq!(on_disk(&mut world), [id.as_str()]);
    world.change_truth(|truth| {
        truth.fonsos.remove(&id);
        truth.names_changed += 1;
    });
    world.run(MINUTE);
    assert_eq!(on_disk(&mut world), [""; 0]);
}

// When it doesn't work

fn trouble(world: &World) -> Option<BoardTrouble> {
    world
        .screens
        .fonso
        .as_ref()
        .expect("a page")
        .board()
        .trouble
}

#[test]
fn a_computer_that_offers_no_boards_is_a_fact_and_isnt_asked_again() {
    let mut world = at_rest(3);
    let id = dock(&world)[0].clone();
    let refuses = Conduct::EndsWatches(0, WatchEnd::NotAllowed);
    world.behave(0, Service::Board, refuses);
    world.show_fonso(&id);
    world.run(SECOND);
    assert_eq!(trouble(&world), Some(BoardTrouble::NotOffered));
    world.run(HOUR);
    assert_eq!(asked(&mut world), (1, 0));
    let facts = world.screens.fonso.as_ref().expect("a page").board();
    assert_eq!(facts.state, BoardState::NotReadYet);
}

#[test]
fn readings_that_fail_are_told_after_ten_seconds_and_taken_back_with_the_first_answer() {
    let mut world = at_rest(3);
    let id = dock(&world)[0].clone();
    for (conduct, told) in [
        (Conduct::LosesReadings, BoardTrouble::Fails),
        (
            Conduct::RefusesReadings(Refusal::NotNow),
            BoardTrouble::Fails,
        ),
        (
            Conduct::RefusesReadings(Refusal::TooLarge),
            BoardTrouble::CantBeRead,
        ),
        (Conduct::GarbledAnswers, BoardTrouble::CantBeRead),
    ] {
        world.behave(0, Service::Board, conduct);
        world.show_fonso(&id);
        world.run(9 * SECOND);
        assert_eq!(trouble(&world), None, "{conduct:?}");
        world.run(5 * SECOND);
        assert_eq!(trouble(&world), Some(told), "{conduct:?}");
        world.is_good_at(0, Service::Board);
        // What is too large isn't asked for again in the same session.
        world.break_sessions(0);
        world.run(MINUTE);
        world.check_fonso();
        let next = world.truth.fonsos[&id].board % 3 + 1;
        world.show(View::Home);
        world.run(MINUTE);
        set_board(&mut world, &id, next);
    }
    assert!(world.real() > START);
}
