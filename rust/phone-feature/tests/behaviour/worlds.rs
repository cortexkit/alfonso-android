//! The toy world finds each broken promise, and nothing in a feature that keeps them all.

use std::rc::Rc;

use phone_feature::world::{Dice, Promise, run, run_one};

use crate::counter::{Breaks, Rooms, Steps};

#[test]
fn a_good_feature_breaks_no_promise() {
    run(|_| Rooms::new(Breaks::Nothing), 0..1_000);
}

/// Each of these features has one mistake. The first promise that breaks has to be the one that it's about.
#[test]
fn each_broken_promise_is_found() {
    let table = [
        (Breaks::UsesANumberTwice, Promise::NumbersAreUsedOnce),
        (
            Breaks::GoesOnWithoutAPage,
            Promise::NothingIsAskedForAClosedPage,
        ),
        (Breaks::TapsTwice, Promise::TapsAreSentOnce),
        (Breaks::WakesAgainAndAgain, Promise::MomentsPass),
        (Breaks::ShowsAClosedPage, Promise::ThePageIsTheOpenOne),
        (Breaks::CallsSomethingUnlisted, Promise::CallsAreListed),
        (
            Breaks::FetchesFromElsewhere,
            Promise::ItFetchesOnlyWhatItMay,
        ),
        (
            Breaks::TellsWhatIsNotItsOwn,
            Promise::ItTellsOnlyWhatIsItsOwn,
        ),
        (Breaks::KeepsTooMuch, Promise::LastingThingsAreSmall),
        (Breaks::AsksInTheLastSession, Promise::ItComesToRest),
        (Breaks::AsksAllTheTime, Promise::ItComesToRest),
        (Breaks::ShowsNothing, Promise::NothingWaitsInTheEnd),
        (
            Breaks::GivesUpAfterAFailure,
            Promise::ItsOwn("the page has an old number".to_owned()),
        ),
    ];
    for (breaks, promise) in table {
        let broken = (0..300).find_map(|seed| run_one(|_| Rooms::new(breaks), seed).err());
        let broken = broken.unwrap_or_else(|| panic!("nobody has noticed {breaks:?}"));
        assert_eq!(broken.promise, promise, "{breaks:?}: {broken:#?}");
        // The same life ends in the same way.
        let again = run_one(|_| Rooms::new(breaks), broken.seed).expect_err("it broke before");
        assert_eq!((again.promise, again.steps), (broken.promise, broken.steps));
    }
}

/// Many pages ask nothing before their computer has said what it offers. If that was rare here, hardly anything of them would be tried.
#[test]
fn mostly_the_computer_of_an_open_page_has_said_what_it_offers() {
    let steps = Rc::new(Steps::default());
    let rooms = |_: &mut Dice| {
        let mut rooms = Rooms::new(Breaks::Nothing);
        rooms.steps = steps.clone();
        rooms
    };
    run(rooms, 0..1_000);
    let (all, with_offers) = (steps.all.get(), steps.with_offers.get());
    println!("{with_offers} of {all} steps");
    assert!(all > 10_000, "only {all} steps had a page");
    assert!(with_offers * 2 >= all, "{with_offers} of {all}");
    // The rare cases stay.
    assert!(with_offers * 20 <= all * 19, "{with_offers} of {all}");
}

/// The feature does without the first, and opens the second again.
#[test]
fn a_computer_can_refuse_a_watch_and_end_one_that_stands() {
    let steps = Rc::new(Steps::default());
    let rooms = |_: &mut Dice| {
        let mut rooms = Rooms::that_end_watches();
        rooms.steps = steps.clone();
        rooms
    };
    run(rooms, 0..300);
    let counts = (steps.refused.get(), steps.ended.get());
    assert!(counts.0 > 50 && counts.1 > 50, "{counts:?}");
}
