//! Answers that take long, and computers that don't answer: what the person sees, and what is asked for meanwhile.

use phone_core::{Millis, Reach};

use crate::computer::{EVERY, Service};
use crate::support::{HOUR, MINUTE, SECOND};
use crate::world::{Conduct, World, at_rest};

/// Lets the time pass second by second, and looks each time whether the computer still answers on the page.
fn answers_for(world: &mut World, time: Millis) {
    for _ in 0..time / SECOND {
        world.run(SECOND);
        for row in &world.screens.home.rows {
            assert_eq!(row.reach, Some(Reach::Answering));
        }
    }
}

/// With how much patience a service was read, in seconds.
fn patience(world: &World, of: Service) -> Vec<Millis> {
    let asked = world.asked.iter().filter(|(_, service, _)| *service == of);
    asked.map(|(.., patience)| patience / SECOND).collect()
}

#[test]
fn a_long_answer_on_a_slow_network_is_read_once_and_the_computer_never_looks_silent() {
    let mut world = at_rest(3);
    world.behave(0, Service::Names, Conduct::LongAnswers(90 * SECOND));
    world.change_truth(|truth| {
        truth.hire(0);
    });
    answers_for(&mut world, 2 * MINUTE);
    world.check_pages();
    assert_eq!(patience(&world, Service::Names), [20]);
}

#[test]
fn a_service_that_hangs_never_makes_its_computer_silent_and_the_patience_grows() {
    let mut world = at_rest(3);
    world.behave(0, Service::Names, Conduct::Hangs);
    world.change_truth(|truth| {
        truth.hire(0);
    });
    answers_for(&mut world, 10 * MINUTE);
    let names = patience(&world, Service::Names);
    assert_eq!(names, [20, 40, 80, 160, 160, 160]);
    world.is_good_at(0, Service::Names);
    world.run(4 * MINUTE);
    world.check_pages();
}

/// The computer is there again after a moment, but nobody there says what is so. The page mustn't look like today's.
#[test]
fn when_only_the_link_answers_the_page_says_how_old_it_is() {
    let mut world = at_rest(3);
    world.is_asked = true;
    world.run(HOUR);
    for service in EVERY {
        world.behave(0, service, Conduct::Hangs);
    }
    let last_answer = Some(world.real());
    world.break_session(0, 0);
    world.run(5 * MINUTE);
    let reach = world.screens.home.rows[0].reach;
    assert_eq!(reach, Some(Reach::Connecting { last_answer }));
    // Nor does the end of such a session say anything about what was so until then.
    world.vanish(0, 0);
    world.run(MINUTE);
    let reach = world.screens.home.rows[0].reach;
    assert_eq!(reach, Some(Reach::Silent { last_answer }));
}

/// The approvals come in pages, and each has its own time.
#[test]
fn every_page_of_an_answer_has_its_own_patience() {
    let mut world = World::new(1, 1);
    world.change_truth(|truth| {
        let id = truth.hire(0);
        for _ in 0..7 {
            truth.file_card(0, &id, None);
        }
    });
    world.behave(0, Service::Approvals, Conduct::Slow(15 * SECOND));
    world.open();
    world.run(MINUTE);
    world.check_pages();
    assert_eq!(patience(&world, Service::Approvals), [20, 20, 20]);
    assert_eq!(world.tally.readings[&Service::Approvals], 1);
}

#[test]
fn a_dead_connection_is_found_by_the_check_and_the_page_says_so_at_once() {
    let mut world = at_rest(3);
    world.change_truth(|truth| {
        truth.hire(0);
    });
    world.run(100);
    // The phone wouldn't hear of it by itself.
    world.vanish(0, HOUR);
    answers_for(&mut world, 9 * SECOND);
    world.run(SECOND);
    for row in &world.screens.home.rows {
        assert!(matches!(row.reach, Some(Reach::Silent { .. })));
    }
    assert_eq!(world.tally.checks, 1);
}
