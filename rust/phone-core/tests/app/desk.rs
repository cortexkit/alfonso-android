//! Both pages go on receiving news while there is room for them.

use phone_chat::fakes::BEGAN;
use phone_chat::{Aim, Level};
use phone_core::chat_outbox::State;
use phone_core::{
    DockCommand, End, Kind, Layout, OnChat, OpenChat, OpenPage, Order, Refused, Signal, View,
};

use crate::boards::{asked, set_board, shown};
use crate::chats::talking;
use crate::support::{Random, SECOND, cases};
use crate::truth::Doing;
use crate::world::World;

fn desk(world: &mut World, at_chat: bool) -> u64 {
    world.command(Kind::Layout(Layout::Desk { at_chat }))
}

fn narrow(world: &mut World) -> u64 {
    world.command(Kind::Layout(Layout::One))
}

fn open_chat(world: &mut World, id: &str) -> u64 {
    world.open_page(OpenPage::Chat(OpenChat {
        fonso: id.into(),
        aim: Aim::Usual,
    }))
}

fn choose(world: &mut World, id: &str) -> u64 {
    world.command(Kind::Dock(DockCommand::Chosen(id.into())))
}

fn watched(world: &World, id: &str) -> bool {
    let (_, (_, session)) = &world.talks.homes[id];
    world.talks.watches_session(session)
}

fn chat_is_closed(world: &mut World, opening: u64) {
    let search = world.command(Kind::Open(OpenPage::Search(opening)));
    world.run(SECOND);
    assert_eq!(world.screens.ends[&search], End::Refused(Refused::Gone));
}

fn board(world: &World, id: &str, number: u64) {
    assert_eq!(world.screens.fonso.as_ref().unwrap().fonso.as_str(), id);
    assert_eq!(shown(world), Some(number));
}

#[test]
fn layout_is_accepted_before_the_store_and_is_not_kept_for_a_new_core() {
    let (mut world, ids) = talking(1, 1, 1);
    let id = ids[0].as_str();
    set_board(&mut world, id, 1);
    world.end_core();
    world.go_front_unopened();
    world.open();
    world.storage_hangs = true;
    let layout = desk(&mut world, false);
    let opening = open_chat(&mut world, id);
    world.run(SECOND);
    assert!(!world.screens.ends.contains_key(&layout));
    assert!(
        !world.screens.ends.contains_key(&opening),
        "storage is still closed"
    );
    world.storage_hangs = false;
    world.run(3 * SECOND);
    assert_eq!(world.screens.ends[&opening], End::Done);
    board(&world, id, 1);

    world.end_core();
    world.go_front_unopened();
    world.open();
    world.run(3 * SECOND);
    assert!(watched(&world, id));
    assert!(
        world.screens.fonso.is_none(),
        "a new core starts on one page"
    );
}

#[test]
fn the_chat_gets_its_board_when_it_gains_room_without_reopening_either_page() {
    let (mut world, ids) = talking(1, 3, 2);
    let id = ids[1].as_str();
    // On a phone an unmetered connection can read neighbours in advance.
    world.signal(Signal::Metered(false));
    for (place, id) in ids.iter().enumerate() {
        set_board(&mut world, id, 1 + place as u64);
    }
    open_chat(&mut world, id);
    world.run(3 * SECOND);
    assert!(world.screens.fonso.is_none());
    assert!(watched(&world, id));
    let opening = world.chat_number();
    world.talks.asked.clear();
    world.forget_the_past();

    desk(&mut world, false);
    world.run(3 * SECOND);
    board(&world, id, 2);
    assert_eq!(asked(&mut world), (1, 1), "only the board in front is read");
    desk(&mut world, true);
    world.run(SECOND);
    assert_eq!(asked(&mut world), (0, 0), "focus does not change the board");
    narrow(&mut world);
    world.run(SECOND);
    set_board(&mut world, id, 5);
    world.run(SECOND);
    assert!(!world.screens.batches.contains_key(&View::Fonso(id.into())));
    desk(&mut world, false);
    world.run(3 * SECOND);
    board(&world, id, 5);
    assert_eq!(world.chat_number(), opening);
    assert!(
        world
            .talks
            .asked
            .iter()
            .all(|(_, op)| *op != "session.chat_watch")
    );
}

fn with_board() -> (World, Vec<String>) {
    let (mut world, ids) = talking(1, 2, 4);
    desk(&mut world, false);
    set_board(&mut world, &ids[0], 1);
    set_board(&mut world, &ids[1], 2);
    choose(&mut world, &ids[0]);
    open_chat(&mut world, &ids[0]);
    world.run(3 * SECOND);
    board(&world, &ids[0], 1);
    (world, ids)
}

fn updates_while_covered(world: &mut World, id: &str, board_stays: bool) {
    world.run(3 * SECOND);
    let opening = world.chat_number();
    let batches = world.screens.chat.as_ref().unwrap().batches.len();
    world.talks.asked.clear();
    world.forget_the_past();
    set_board(world, id, 3);
    world.in_the_chat(id, |chat| chat.words("The gauge is still rising."));
    world.run(3 * SECOND);
    assert!(watched(world, id));
    let updates = &world.screens.chat.as_ref().unwrap().batches[batches..];
    assert!(!updates.is_empty() && updates.iter().all(|batch| !batch.is_new));
    if board_stays {
        board(world, id, 3);
        assert_eq!(asked(world), (0, 1));
    } else {
        assert!(!world.screens.batches.contains_key(&View::Fonso(id.into())));
        assert_eq!(asked(world), (0, 0));
    }
    world.comes_back_to(View::Chat);
    world.run(3 * SECOND);
    assert_eq!(world.chat_number(), opening);
    board(world, id, 3);
    assert!(
        world
            .talks
            .asked
            .iter()
            .all(|(_, op)| *op != "session.chat_watch")
    );
}

#[test]
fn the_bell_filter_and_own_details_keep_both_pages() {
    for cover in 0..3 {
        let (mut world, ids) = with_board();
        let id = ids[0].as_str();
        world.show(match cover {
            0 => View::Bell,
            1 => View::Filter,
            _ => View::Details(id.into()),
        });
        updates_while_covered(&mut world, id, true);
    }
}

#[test]
fn a_step_keeps_both_pages() {
    let (mut world, ids) = with_board();
    let id = ids[0].as_str();
    world.does_in_the_chat(OnChat::Shows(Level::Everything));
    world.in_the_chat(id, |chat| {
        chat.person("Check the gauge.");
        chat.words("Checking.");
        chat.call("gauge.txt");
        chat.store_step();
        chat.end_call();
    });
    world.run(3 * SECOND);
    let call = world.calls_on_the_page().pop().expect("there is a call");
    let step = world.opens_a_step(&call);
    updates_while_covered(&mut world, id, true);
    assert_eq!(world.screens.ends[&step], End::Done);
}

#[test]
fn search_keeps_the_chat_but_not_its_board() {
    let (mut world, ids) = with_board();
    let search = world.command(Kind::Open(OpenPage::Search(world.chat_number())));
    world.view = View::Search;
    updates_while_covered(&mut world, &ids[0], false);
    assert_eq!(world.screens.ends[&search], End::Done);
}

#[test]
fn documents_and_their_notes_and_versions_keep_the_chat_but_not_the_board() {
    for view in [View::Document, View::Notes, View::Version] {
        let (mut world, ids) = with_board();
        world.show(view);
        updates_while_covered(&mut world, &ids[0], false);
    }
}

#[test]
fn other_pages_leave_the_chat_and_its_board() {
    for details in [false, true] {
        let (mut world, ids) = with_board();
        let id = ids[0].as_str();
        let opening = world.chat_number();
        world.show(if details {
            View::Details(ids[1].as_str().into())
        } else {
            View::Home
        });
        world.run(3 * SECOND);
        chat_is_closed(&mut world, opening);
        world.forget_the_past();
        set_board(&mut world, id, 3);
        world.in_the_chat(id, |chat| chat.words("The gauge is still rising."));
        world.run(3 * SECOND);
        assert!(!world.screens.batches.contains_key(&View::Fonso(id.into())));
        assert!(!world.screens.batches.contains_key(&View::Chat));
    }
}

#[test]
fn narrowing_under_a_desk_only_cover_leaves_the_chat() {
    let (mut world, ids) = with_board();
    let id = ids[0].as_str();
    let opening = world.chat_number();
    world.show(View::Bell);
    world.run(3 * SECOND);
    assert!(watched(&world, id));
    narrow(&mut world);
    world.run(3 * SECOND);
    chat_is_closed(&mut world, opening);
}

#[test]
fn the_rail_ignores_passes_and_switches_board_before_the_next_chat_opens() {
    let (mut world, ids) = with_board();
    let (old, new) = (ids[0].as_str(), ids[1].as_str());
    let opening = world.chat_number();
    world.forget_the_past();
    world.command(Kind::Dock(DockCommand::Passes(new.into())));
    choose(&mut world, old);
    world.run(3 * SECOND);
    assert_eq!(asked(&mut world), (0, 0));
    assert!(watched(&world, old));
    board(&world, old, 1);

    world.is_slow = true;
    world.in_the_chat(old, |chat| chat.words("This batch is still waiting."));
    world.run(SECOND);
    assert!(world.core().look().batches.contains(&View::Chat));
    choose(&mut world, new);
    world.run(3 * SECOND);
    assert!(!world.core().look().batches.contains(&View::Chat));
    world.is_slow = false;
    world.run(SECOND);
    board(&world, new, 2);
    assert_eq!(asked(&mut world), (1, 1));
    chat_is_closed(&mut world, opening);
    assert!(!watched(&world, new), "the app has not opened it yet");
    world.in_the_chat(old, |chat| chat.words("This belongs to the old chat."));
    world.run(SECOND);
    assert!(!world.screens.batches.contains_key(&View::Chat));
    open_chat(&mut world, new);
    world.run(3 * SECOND);
    assert!(watched(&world, new));
    assert_ne!(world.chat_number(), opening);
    assert_eq!(asked(&mut world), (0, 0), "its board was already read");
}

#[test]
fn a_work_transcript_has_no_board_and_the_bell_leaves_it() {
    let (mut world, ids) = with_board();
    let id = ids[0].as_str();
    let work = world.gives_work(id);
    world.opens_the_work(&work);
    world.run(3 * SECOND);
    assert!(world.talks.watches_session(&work.session));
    world.forget_the_past();
    set_board(&mut world, id, 3);
    world.run(3 * SECOND);
    assert!(!world.screens.batches.contains_key(&View::Fonso(id.into())));
    world.show(View::Bell);
    world.run(3 * SECOND);
    assert!(!world.talks.watches_session(&work.session));
}

#[test]
fn failure_and_stopped_messages_are_seen_even_without_chat_focus() {
    use phone_core::Standing;

    let (mut world, ids) = with_board();
    let id = ids[0].as_str();
    world.show(View::Bell);
    world.run(SECOND);
    world.change_truth(|truth| {
        let fonso = truth.fonsos.get_mut(id).unwrap();
        fonso.last_failed = Some(BEGAN);
        fonso.doing = Doing::Idle(BEGAN);
    });
    world.run(3 * SECOND);
    let standing = |world: &World| {
        world
            .screens
            .home
            .rows
            .iter()
            .find(|row| row.fonso.as_str() == id)
            .unwrap()
            .standing
            .clone()
    };
    assert_eq!(standing(&world), Standing::Failed { at: BEGAN });
    world.comes_back_to(View::Chat);
    world.run(SECOND);
    assert_eq!(standing(&world), Standing::Idle { since: Some(BEGAN) });

    world.says(id);
    world.run(4 * SECOND);
    world.in_the_chat(id, |chat| assert!(chat.gives_up()));
    world.run(3 * SECOND);
    let messages = world.core().messages_of(&id.into());
    assert!(matches!(messages[0].message.state, State::Stopped { .. }));
    assert!(
        world.screens.own_alerts.is_empty(),
        "the stopped message is on the screen"
    );
}

#[test]
fn saying_one_page_changes_none_of_the_orders_in_a_random_phone_world() {
    cases(
        "saying_one_page_changes_none_of_the_orders_in_a_random_phone_world",
        5,
        |seed| {
            let (mut phone, ids) = talking(1, 3, seed + 1);
            let (mut one, _) = talking(1, 3, seed + 1);
            phone.orders = Some(Vec::new());
            one.orders = Some(Vec::new());
            let mut random = Random::new(seed + 11);
            for edit in 1..=48 {
                let id = &ids[random.below(ids.len())];
                let what = random.below(7);
                let span = random.between(0, SECOND);
                narrow(&mut one);
                for world in [&mut phone, &mut one] {
                    match what {
                        0 => world.show(View::Home),
                        1 => world.show(View::Bell),
                        2 => world.show(View::Details(id.as_str().into())),
                        3 => world.passes(id),
                        4 => {
                            open_chat(world, id);
                        }
                        5 => world.show_fonso(id),
                        _ => set_board(world, id, edit),
                    }
                    world.run(span);
                }
                assert_eq!(phone.orders, one.orders, "after event {edit}");
                phone.orders.as_mut().unwrap().clear();
                one.orders.as_mut().unwrap().clear();
                assert_eq!(
                    phone.screens.batches, one.screens.batches,
                    "after event {edit}"
                );
            }
        },
    );
}

#[test]
fn a_random_desk_keeps_the_same_board_as_the_phone_without_reading_it_twice() {
    cases(
        "a_random_desk_keeps_the_same_board_as_the_phone_without_reading_it_twice",
        5,
        |seed| {
            let (mut wide, ids) = talking(1, 3, seed + 1);
            let (mut phone, _) = talking(1, 3, seed + 1);
            wide.orders = Some(Vec::new());
            let mut random = Random::new(seed + 11);
            let mut is_desk = false;
            let mut shown_view = View::Home;
            let mut chat = None;
            let mut last_phone_board = None;
            let mut versions = [1; 3];
            let mut last_read = [None; 3];
            for id in &ids {
                set_board(&mut wide, id, 1);
                set_board(&mut phone, id, 1);
            }
            for edit in 2..=49 {
                let place = random.below(ids.len());
                let id = ids[place].as_str();
                let covered_by_sheet =
                    |view: &View| matches!(view, View::Bell | View::Filter | View::Details(_));
                wide.talks.asked.clear();
                wide.forget_the_past();
                match random.below(8) {
                    0 => {
                        is_desk = !is_desk;
                        if is_desk {
                            desk(&mut wide, false);
                        } else {
                            narrow(&mut wide);
                            if covered_by_sheet(&shown_view) {
                                chat = None;
                            }
                        }
                    }
                    1 => {
                        open_chat(&mut wide, id);
                        shown_view = View::Chat;
                        chat = Some(place);
                    }
                    2 if chat.is_some() => {
                        wide.comes_back_to(View::Chat);
                        shown_view = View::Chat;
                    }
                    3 => {
                        wide.show_fonso(id);
                        shown_view = View::Fonso(id.into());
                        chat = None;
                    }
                    what @ 4..=6 => {
                        shown_view = match what {
                            4 => View::Bell,
                            5 => View::Filter,
                            _ => View::Details(id.into()),
                        };
                        if !is_desk
                            || matches!(&shown_view, View::Details(_)) && chat != Some(place)
                        {
                            chat = None;
                        }
                        wide.show(shown_view.clone());
                    }
                    _ => {
                        versions[place] = edit;
                        set_board(&mut wide, id, edit);
                        set_board(&mut phone, id, edit);
                    }
                }

                // The reference puts just the board in front whenever it should be on the desk.
                let expected = match &shown_view {
                    View::Fonso(id) => ids.iter().position(|its| its == id.as_str()),
                    _ if is_desk => chat,
                    _ => None,
                };
                if expected != last_phone_board {
                    if let Some(place) = expected {
                        phone.show_fonso(&ids[place]);
                    } else {
                        phone.show(View::Home);
                    }
                    last_phone_board = expected;
                }
                wide.run(2 * SECOND);
                phone.run(2 * SECOND);
                if let Some(place) = expected {
                    let id = &ids[place];
                    board(&wide, id, versions[place]);
                    assert_eq!(shown(&wide), shown(&phone));
                }
                for order in wide.orders.as_mut().unwrap().drain(..) {
                    let Order::Read { calls, .. } = order else {
                        continue;
                    };
                    for call in calls.iter().filter(|call| call.operation == "board.state") {
                        let params: serde_json::Value = serde_json::from_str(&call.params).unwrap();
                        let id = params["agentId"].as_str().unwrap();
                        let place = ids.iter().position(|its| its == id).unwrap();
                        if is_desk {
                            assert_eq!(Some(place), expected, "event {edit} read a hidden board");
                        }
                        assert_ne!(
                            last_read[place],
                            Some(versions[place]),
                            "event {edit} read version {} of {id} twice",
                            versions[place]
                        );
                        last_read[place] = Some(versions[place]);
                    }
                }
                let chat_watches = wide
                    .talks
                    .asked
                    .iter()
                    .filter(|(_, op)| *op == "session.chat_watch");
                assert!(
                    chat_watches.count() <= 1,
                    "event {edit} opened a second chat watch"
                );
            }
        },
    );
}
