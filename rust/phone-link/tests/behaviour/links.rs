//! Links: when they are made, checked and closed.

use phone_link::{Action, ComputerId, Standing, Thing, WatchEnd};

use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::{World, board, on_screen};

pub const ONE: ComputerId = ComputerId(1);
pub const TWO: ComputerId = ComputerId(2);

/// What was done with the account connection and with links, in its order. The rest of an action is left out.
fn done(world: &World) -> Vec<&'static str> {
    let names = world.log.iter().filter_map(|(_, action)| match action {
        Action::Account(true) => Some("open the account"),
        Action::Account(false) => Some("close the account"),
        Action::CheckAccount => Some("check the account"),
        Action::Connect(..) => Some("connect"),
        Action::Disconnect(_) => Some("disconnect"),
        Action::Check(_) => Some("check"),
        _ => None,
    });
    names.collect()
}

#[test]
fn nothing_is_connected_before_the_app_is_in_front() {
    let mut world = World::new(3, 1);
    world.run(HOUR);
    assert_eq!(world.links(), 0);
    assert_eq!(world.wake_at(), None);
}

#[test]
fn all_computers_are_connected_at_once() {
    let mut world = World::new(3, 1);
    world.vanish(ONE, 0);
    world.front();
    assert_eq!(world.tally.links, 3);
    world.run(SECOND);
    // The one that is away holds nobody up.
    let connected = [TWO, ComputerId(3)].map(|computer| world.standing(computer));
    assert_eq!(connected, [Standing::Answering; 2]);
}

#[test]
fn what_is_unsaved_is_saved_at_once_and_everything_is_closed_after_half_a_minute() {
    let mut world = World::at_rest();
    world.back();
    assert_eq!(world.log.len(), 1);
    assert_eq!(world.log[0].1, Action::Save);
    world.run(20 * SECOND);
    // Saying it twice changes nothing.
    world.back();
    world.run(9 * SECOND);
    assert_eq!(world.open_watches().len(), 6);
    world.run(SECOND);
    assert_eq!(world.links(), 0);
    assert_eq!(world.open_watches(), []);
    assert_eq!(world.wake_at(), None);
    assert_eq!(world.saves, 1);
}

#[test]
fn everything_is_kept_up_to_date_during_the_half_minute() {
    let mut world = World::at_rest();
    world.back();
    world.run(10 * SECOND);
    world.change(ONE, Thing::Names);
    world.run(10 * SECOND);
    assert_eq!(world.behind(), []);
}

#[test]
fn a_computer_that_is_needed_in_the_back_keeps_its_link_and_nothing_else() {
    let mut world = World::new(2, 1);
    world.front();
    world.run(MINUTE);
    world.forget_the_past();
    world.back_with(vec![ONE]);
    world.run(HOUR);
    assert_eq!(world.links(), 1);
    assert_eq!(world.open_watches(), []);
    assert_eq!(world.tally.requests(), 0);
    assert_eq!(world.wake_at(), None);

    // It's not needed any more.
    world.back();
    assert_eq!(world.links(), 0);

    // A file is on its way while the app isn't open at all.
    world.back_with(vec![TWO]);
    assert_eq!(world.links(), 1);
    world.run(HOUR);
    assert_eq!(world.tally.requests(), 0);

    // The link that is there already is used when the person comes back.
    world.forget_the_past();
    world.front();
    world.run(20 * SECOND);
    assert_eq!(world.tally.links, 1);
    assert_eq!(world.tally.checks, 1);
    assert_eq!(world.behind(), []);
}

#[test]
fn the_changes_of_a_second_lead_to_one_check_of_each_link() {
    let mut world = World::new(2, 1);
    world.front();
    world.run(MINUTE);
    world.forget_the_past();
    for _ in 0..5 {
        world.change_network(0);
        world.run(199);
    }
    assert_eq!(world.tally.checks, 0);
    world.run(5);
    assert_eq!(world.tally.checks, 2);
    world.run(MINUTE);
    assert_eq!(world.tally.checks, 2);
    assert_eq!(world.behind(), []);
    assert_eq!(world.wake_at(), None);
}

#[test]
fn a_change_of_the_network_adds_nothing_to_the_check_of_a_return() {
    let mut world = World::at_rest();
    world.back();
    // The return doesn't wait for the change that was reported just before, and makes up for it.
    world.change_network(0);
    world.run(500);
    world.front();
    assert_eq!(world.tally.checks, 1);
    world.run(900);
    world.change_network(0);
    world.run(MINUTE);
    assert_eq!(world.tally.checks, 1);
    assert_eq!(world.behind(), []);

    // A check without a network was in vain.
    world.lose_network();
    world.back();
    world.run(SECOND);
    world.front();
    assert_eq!(world.tally.checks, 2);
    world.run(500);
    world.change_network(0);
    world.run(SECOND);
    assert_eq!(world.tally.checks, 3);

    // So is one after the network has gone again.
    world.run(MINUTE);
    world.change_network(0);
    world.run(500);
    world.lose_network();
    world.run(MINUTE);
    assert_eq!(world.tally.checks, 3);
}

#[test]
fn a_clock_that_runs_back_is_taken_as_standing_still() {
    use phone_link::{Event, Keeper};
    let mut keeper = Keeper::new(1);
    keeper.handle(Event::Paired(vec![ONE]), 50_000);
    keeper.handle(Event::Front, 50_000);
    assert_eq!(keeper.wake_at(), Some(60_000));
    let back = Event::Back {
        keep: vec![],
        find: vec![],
    };
    assert_eq!(keeper.handle(back, 1_000).len(), 1);
    assert_eq!(keeper.wake_at(), Some(80_000));
}

#[test]
fn a_computer_that_isnt_paired_any_more_is_dropped_at_once() {
    let mut world = World::new(2, 1);
    world.front();
    world.run(MINUTE);
    world.pair(vec![TWO]);
    assert_eq!(world.links(), 1);
    assert_eq!(world.open_watches().len(), 6);
}

#[test]
fn a_computer_that_refuses_the_phone_for_good_isnt_asked_again() {
    let mut world = World::at_rest();
    world.refuse_for_good(ONE);
    assert_eq!(world.links(), 0);
    assert_eq!(world.standing(ONE), Standing::Refused);
    world.back();
    world.run(HOUR);
    world.front();
    world.change_network(0);
    world.run(HOUR);
    assert_eq!(world.tally.links, 0);
    assert_eq!(world.standing(ONE), Standing::Refused);

    // Only a new pairing changes that.
    world.pair(vec![]);
    world.pair(vec![ONE]);
    world.run(MINUTE);
    assert_eq!(world.behind(), []);
    assert_eq!(world.standing(ONE), Standing::Answering);
}

#[test]
fn the_proof_is_read_once_after_each_connect() {
    let mut world = World::at_rest();
    for _ in 0..3 {
        world.break_session(ONE, 0);
        world.run(MINUTE);
    }
    assert_eq!(world.tally.readings[&Thing::OwnProof], 3);
}

#[test]
fn a_page_is_kept_for_fifteen_seconds_after_it_was_left() {
    let mut world = World::at_rest();
    let page = board(7);
    world.show(vec![on_screen(ONE, page)]);
    world.run(MINUTE);
    world.forget_the_past();
    // Back and forth costs nothing.
    for _ in 0..5 {
        world.show(vec![]);
        world.run(14 * SECOND);
        world.show(vec![on_screen(ONE, page)]);
        world.run(14 * SECOND);
    }
    assert_eq!(world.log, []);
    world.show(vec![]);
    world.run(14 * SECOND);
    assert!(world.open_watches().contains(&page));
    world.run(SECOND);
    assert!(!world.open_watches().contains(&page));
    assert_eq!(world.wake_at(), None);
}

/// On the first page that a person sees, the list of rooms is no more than a dot. So everything else goes before it.
#[test]
fn the_list_of_rooms_is_watched_without_a_look_at_it_and_comes_last() {
    let mut world = World::new(1, 1);
    world.front();
    world.run(20 * SECOND);
    let mut watches = world.log.iter().filter_map(|(_, action)| match action {
        Action::OpenWatch { thing, .. } => Some(*thing),
        _ => None,
    });
    assert_eq!(watches.next_back(), Some(Thing::Rooms));
    let mut readings = world.log.iter().filter_map(|(_, action)| match action {
        Action::Read { thing, .. } => Some(*thing),
        _ => None,
    });
    assert_eq!(readings.next_back(), Some(Thing::Rooms));
}

#[test]
fn a_late_word_about_an_old_link_doesnt_touch_the_new_one() {
    use phone_link::{Event, Keeper};
    let mut keeper = Keeper::new(1);
    keeper.handle(Event::SignedIn(true), 0);
    keeper.handle(Event::Paired(vec![ONE]), 0);
    let connected = |actions: Vec<Action>| {
        let link = actions.into_iter().find_map(|action| match action {
            Action::Connect(_, link) => Some(link),
            _ => None,
        });
        link.expect("it connects")
    };
    let old = connected(keeper.handle(Event::Front, 0));
    keeper.handle(Event::SessionUp(old), 100);
    let back = Event::Back {
        keep: vec![],
        find: vec![],
    };
    keeper.handle(back, 200);
    assert!(
        keeper
            .handle(Event::Tick, 30_200)
            .contains(&Action::Disconnect(old))
    );
    let new = connected(keeper.handle(Event::Front, 40_000));
    keeper.handle(Event::SessionUp(new), 40_300);
    for late in [
        Event::SessionDown(old),
        Event::LinkRefused(old),
        Event::SessionUp(old),
    ] {
        assert_eq!(keeper.handle(late, 40_400), []);
    }
}

#[test]
fn a_watch_that_reports_the_end_of_the_session_first_leads_to_nothing_in_it() {
    let mut world = World::at_rest();
    world.end_watch(ONE, Thing::Names, WatchEnd::SessionGone);
    world.run(SECOND);
    assert_eq!(world.tally.requests(), 0);
}

#[test]
fn the_account_is_the_first_to_be_opened_and_checked_and_the_last_to_be_closed() {
    let mut world = World::new(2, 1);
    world.front();
    assert_eq!(done(&world), ["open the account", "connect", "connect"]);
    world.run(MINUTE);

    let checked = ["check the account", "check", "check"];
    world.forget_the_past();
    world.back();
    world.run(29 * SECOND);
    world.front();
    world.run(MINUTE);
    assert_eq!(done(&world), checked);

    world.forget_the_past();
    for _ in 0..3 {
        world.change_network(0);
        world.run(100);
    }
    world.run(MINUTE);
    assert_eq!(done(&world), checked);

    world.forget_the_past();
    world.back();
    world.run(30 * SECOND);
    assert_eq!(
        done(&world),
        ["disconnect", "disconnect", "close the account"]
    );
    assert_eq!(world.wake_at(), None);
}

/// The first computer can only be paired with the list that this connection brings.
#[test]
fn the_account_is_open_without_any_computer() {
    let mut world = World::new(0, 1);
    world.run(HOUR);
    assert!(!world.has_account());
    world.front();
    assert!(world.has_account());
    world.run(HOUR);
    assert_eq!(world.wake_at(), None);
    world.back();
    world.run(29 * SECOND);
    assert!(world.has_account());
    world.front();
    world.run(MINUTE);
    assert_eq!(done(&world), ["open the account", "check the account"]);
    world.back();
    world.run(30 * SECOND);
    assert!(!world.has_account());
    assert_eq!(world.wake_at(), None);
}

#[test]
fn the_account_stays_in_the_back_as_long_as_a_link_that_is_kept() {
    let end: [fn(&mut World); 3] = [
        |world| world.back(),
        |world| world.pair(vec![TWO]),
        |world| world.refuse_for_good(ONE),
    ];
    for end in end {
        let mut world = World::new(2, 1);
        world.front();
        world.run(MINUTE);
        world.back_with(vec![ONE]);
        world.run(HOUR);
        assert!(world.has_account());
        assert_eq!(world.wake_at(), None);
        end(&mut world);
        assert_eq!(world.links(), 0);
        assert!(!world.has_account());
        // The computer that is needed isn't there any more, or it's another one that wants it now.
        world.back_with(vec![TWO]);
        assert!(world.has_account());
    }
}

#[test]
fn without_an_account_nothing_is_open() {
    use phone_link::{Event, Keeper};
    // Nobody has said yet whether there is one.
    let mut keeper = Keeper::new(1);
    keeper.handle(Event::Paired(vec![ONE]), 0);
    assert_eq!(keeper.handle(Event::Front, 0), []);
    let actions = keeper.handle(Event::SignedIn(true), 0);
    assert!(matches!(
        actions[..],
        [Action::Account(true), Action::Connect(ONE, _)]
    ));

    let mut world = World::at_rest();
    world.sign_in(false);
    assert_eq!(done(&world), ["disconnect", "close the account"]);
    world.run(MINUTE);
    world.forget_the_past();
    world.back_with(vec![ONE]);
    world.run(HOUR);
    world.front();
    world.change_network(0);
    world.run(HOUR);
    assert_eq!(done(&world), [""; 0]);
    assert_eq!(world.wake_at(), None);

    world.sign_in(true);
    assert_eq!(done(&world), ["open the account", "connect"]);
    world.run(MINUTE);
    assert_eq!(world.behind(), []);
}

#[test]
fn a_link_is_made_anew_when_the_loop_says_so() {
    let mut world = World::new(2, 1);
    world.front();
    world.run(MINUTE);
    world.forget_the_past();
    world.connect_anew(ONE);
    assert_eq!(done(&world), ["disconnect", "connect"]);
    world.run(MINUTE);
    assert_eq!(world.standing(ONE), Standing::Answering);
    assert_eq!(world.behind(), []);

    // A computer that had refused the phone is tried again too, because it may have been paired anew since.
    world.refuse_for_good(ONE);
    world.run(SECOND);
    assert_eq!(world.standing(ONE), Standing::Refused);
    world.connect_anew(ONE);
    world.run(MINUTE);
    assert_eq!(world.standing(ONE), Standing::Answering);

    // While the app is in the back nothing is connected, so there is no new link until it comes to the front.
    world.back();
    world.run(MINUTE);
    world.forget_the_past();
    world.connect_anew(ONE);
    assert_eq!(done(&world), [] as [&str; 0]);
}

#[test]
fn a_computer_that_is_too_old_or_too_new_stands_so_until_the_next_session() {
    use phone_link::{Event, Keeper, Older, Standing};
    for older in [Older::ThisApp, Older::TheOther] {
        let mut keeper = Keeper::new(1);
        keeper.handle(Event::SignedIn(true), 0);
        keeper.handle(Event::Paired(vec![ONE]), 0);
        let link = keeper.handle(Event::Front, 0).into_iter();
        let mut link = link.filter_map(|action| match action {
            Action::Connect(_, link) => Some(link),
            _ => None,
        });
        let link = link.next_back().expect("it connects");
        let stands = |actions: &[Action]| {
            let mut all = actions.iter().filter_map(|action| match action {
                Action::Stands(ONE, standing) => Some(*standing),
                _ => None,
            });
            all.next_back()
        };
        let said = keeper.handle(Event::NoCommonVersion(link, older), 1_000);
        assert_eq!(stands(&said), Some(Standing::TooOld(older)));
        assert!(
            !said.contains(&Action::Disconnect(link)),
            "the link goes on trying"
        );
        // It isn't called silent later on, which would hide what helps.
        assert_eq!(stands(&keeper.handle(Event::Tick, 60_000)), None);
        let said = keeper.handle(Event::SessionUp(link), 90_000);
        assert!(!matches!(stands(&said), None | Some(Standing::TooOld(_))));
    }
}

#[test]
fn the_unpair_hint_waits_a_minute_without_an_interruption_or_sleep() {
    use phone_link::{Away, Event, Keeper};

    let mut keeper = Keeper::new(1);
    keeper.handle(Event::SignedIn(true), 0);
    keeper.handle(Event::Paired(vec![ONE]), 0);
    let link = keeper
        .handle(Event::Front, 0)
        .into_iter()
        .find_map(|action| match action {
            Action::Connect(_, link) => Some(link),
            _ => None,
        })
        .unwrap();
    let hint = Action::Stands(ONE, Standing::MayBeUnpaired);
    let closed = Event::LinkAway(link, Some(Away::ClosedWithoutAnswer));
    keeper.handle(closed.clone(), 1_000);
    assert!(!keeper.handle(Event::Tick, 60_999).contains(&hint));
    keeper.handle(Event::LinkAway(link, None), 61_000);
    keeper.handle(closed.clone(), 62_000);
    assert!(!keeper.handle(Event::PhoneSlept, 125_000).contains(&hint));
    assert!(!keeper.handle(Event::Tick, 184_999).contains(&hint));
    assert!(keeper.handle(Event::Tick, 185_000).contains(&hint));
    keeper.handle(Event::SessionUp(link), 185_001);
    assert!(!keeper.handle(closed, 186_000).contains(&hint));
}
