//! Choosing another model, from the tap to what the computer says.

use phone_panel::{Below, ChangeId, ComputerKey, End, Event, NotChanged, Order, Stands};

use crate::phone::{MOSS, Phone, choice, details, done, moss, there};

#[test]
fn three_quick_taps_send_the_first_and_the_last_and_the_line_waits_for_the_computer() {
    let before = choice("sol", Some("high"), Some("standard"));
    let mut phone = Phone::with(&before);
    let line = phone.line();
    for effort in ["low", "medium", "high"] {
        phone.taps_effort("terra", effort);
        let filled = vec![effort.to_owned(), "Standard".to_owned()];
        assert_eq!(phone.checked(), Some(("terra".to_owned(), filled)));
        assert_eq!(
            (phone.line(), phone.page().below),
            (line.clone(), Below::Changing)
        );
    }
    assert_eq!(
        phone.ends(done(true)),
        choice("terra", Some("low"), Some("standard"))
    );
    // Between the two nothing is said but that it goes on.
    assert_eq!(
        (phone.line(), phone.page().below),
        (line.clone(), Below::Changing)
    );
    let last = choice("terra", Some("high"), Some("standard"));
    assert_eq!(phone.ends(done(true)), last);
    assert_eq!((phone.line(), phone.page().below), (line, Below::Changing));
    assert_eq!(phone.change(), None);

    phone.says_details(&last);
    assert_eq!(phone.line().0, "openai/terra");
    assert_eq!(phone.page().below, Below::Nothing);
}

#[test]
fn after_a_lost_answer_nothing_goes_out_again() {
    let (before, wish) = (
        choice("sol", None, None),
        choice("terra", None, Some("standard")),
    );
    let mut phone = Phone::with(&before);
    phone.taps("terra");
    assert_eq!(phone.ends(End::MayHaveRun), wish);
    assert_eq!(phone.page().below, Below::Checking);
    assert_eq!(phone.checked().expect("a check").0, "terra");
    // Somebody else has chosen a third one meanwhile, or it still comes.
    phone.says_details(&before);
    phone.is_not_changed(NotChanged::NotKnown);
    assert_eq!(phone.checked().expect("a check").0, "sol");

    // Everything that can happen by itself, and nothing goes out.
    for session in 2..5 {
        phone.now += 100_000;
        phone.hears(Event::Tick);
        phone.hears(Event::RowChanged(moss()));
        phone.hears(Event::Stands(moss(), there(session)));
        phone.says_details(&before);
        assert_eq!(phone.change(), None);
        phone.is_not_changed(NotChanged::NotKnown);
    }
    // They open the panel again to check, as the page has said.
    phone.hears(Event::Closes);
    phone.opens(MOSS, 5);
    assert_eq!(phone.page().below, Below::Checking);
    phone.says_details(&before);
    assert_eq!(phone.page().below, Below::Nothing);
    assert_eq!(
        (phone.line().0.as_str(), phone.change()),
        ("openai/sol", None)
    );
}

#[test]
fn after_a_lost_answer_the_details_can_say_that_its_done() {
    let wish = choice("terra", None, Some("standard"));
    let mut phone = Phone::with(&choice("sol", None, None));
    phone.taps("terra");
    phone.ends(End::MayHaveRun);
    phone.says_details(&wish);
    assert_eq!(
        (phone.line().0.as_str(), phone.page().below),
        ("openai/terra", Below::Nothing)
    );

    // The same when it comes later than the first look.
    phone.taps("sol");
    phone.ends(End::MayHaveRun);
    phone.says_details(&wish);
    phone.is_not_changed(NotChanged::NotKnown);
    phone.now += 20_000;
    phone.hears(Event::RowChanged(moss()));
    phone.says_details(&choice("sol", Some("high"), None));
    assert_eq!(phone.page().below, Below::Nothing);
}

#[test]
fn details_that_were_asked_for_before_the_end_decide_nothing() {
    let before = choice("sol", None, None);
    let mut phone = Phone::with(&before);
    phone.taps("terra");
    phone.now += 20_000;
    phone.hears(Event::RowChanged(moss()));
    let asked = phone.asks_for_details().expect("they are asked for");
    phone.ends(End::MayHaveRun);
    phone.hears(Event::Read(asked, Some(details(&before))));
    assert_eq!(phone.page().below, Below::Checking);
    phone.says_details(&choice("terra", None, None));
    assert_eq!(phone.page().below, Below::Nothing);
}

#[test]
fn it_goes_on_when_the_panel_is_closed_and_a_failure_is_told_once() {
    let mut phone = Phone::with(&choice("sol", None, None));
    phone.taps("terra");
    phone.taps("sol");
    phone.hears(Event::Closes);
    assert_eq!(phone.panel.follows(), [moss()]);
    phone.ends(done(true));
    // The one that waited goes to where the Fonso is by now.
    let studio = ComputerKey::from("studio");
    let is_there =
        |order: &Order| matches!(order, Order::Change { computer, .. } if *computer == studio);
    assert!(phone.orders.iter().any(is_there));
    phone.ends(End::NotSent);
    assert!(phone.panel.follows().is_empty() && phone.asks_for_details().is_none());

    phone.opens(MOSS, 2);
    phone.is_not_changed(NotChanged::NotSent);
    phone.says_details(&choice("terra", None, None));
    phone.is_not_changed(NotChanged::NotSent);
    phone.hears(Event::Closes);
    phone.opens(MOSS, 2);
    assert_eq!(phone.page().below, Below::Nothing);
}

#[test]
fn a_tap_back_to_the_one_that_is_out_sends_nothing_more() {
    let mut phone = Phone::with(&choice("sol", None, None));
    phone.taps("terra");
    phone.taps_effort("terra", "low");
    phone.taps("sol");
    phone.taps("terra");
    let out = phone.ends(done(true));
    assert_eq!((&*out.model, phone.change()), ("terra", None));
}

#[test]
fn a_tap_that_changes_nothing_sends_nothing() {
    let mut phone = Phone::with(&choice("sol", None, Some("fast")));
    phone.taps("sol");
    assert_eq!((phone.change(), phone.page().below), (None, Below::Nothing));
    // What the computer has already is no change either.
    phone.taps("terra");
    phone.ends(done(true));
    phone.says_details(&choice("terra", None, Some("standard")));
    phone.taps_effort("terra", "low");
    phone.ends(done(false));
    // The details here said another effort, so they are read.
    assert_eq!(phone.page().below, Below::Changing);
    phone.says_details(&choice("terra", Some("low"), None));
    assert_eq!(phone.page().below, Below::Nothing);
}

#[test]
fn a_tap_keeps_what_the_model_has_and_takes_the_defaults_of_another_one() {
    let mut phone = Phone::with(&choice("sol", Some("low"), Some("fast")));
    phone.taps_effort("sol", "medium");
    assert_eq!(
        phone.ends(End::NotSent),
        choice("sol", Some("medium"), Some("fast"))
    );
    phone.taps("terra");
    assert_eq!(
        phone.ends(End::NotSent),
        choice("terra", None, Some("standard"))
    );
    phone.taps_effort("terra", "low");
    phone.taps("sol");
    assert_eq!(
        phone.ends(End::NotSent),
        choice("terra", Some("low"), Some("standard"))
    );
    // It has its default and not what "sol" had before.
    assert_eq!(
        phone.ends(End::NotSent),
        choice("sol", Some("high"), Some("standard"))
    );
    // A chip that the list doesn't have any more.
    phone.taps_effort("sol", "max");
    assert_eq!(phone.change(), None);
}

#[test]
fn an_unknown_end_does_nothing_and_a_fonso_without_a_computer_isnt_reached() {
    let mut phone = Phone::with(&choice("sol", None, None));
    phone.hears(Event::Ended(ChangeId(99), done(true)));
    assert_eq!(phone.page().below, Below::Nothing);
    // Its computer is unpaired. The list stays, and the tap waits for the computer.
    phone.hears(Event::Stands(moss(), Stands::default()));
    phone.taps("terra");
    assert!(phone.change().is_some());
}
