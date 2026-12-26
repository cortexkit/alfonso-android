//! When what is read, and that the panel is there before any answer.

use std::sync::Arc;

use phone_panel::{
    Below, ComputerKey, Event, Line, ListIs, Name, NextModel, NotChanged, Offered, Order, Page,
    StandIn, Stands,
};
use serde_json::json;

use crate::phone::{MOSS, Phone, choice, done, models, moss, there};

#[test]
fn the_first_page_has_what_was_known_last() {
    let mut phone = Phone::with(&choice("sol", Some("low"), None));
    assert!(phone.page().is_current);
    // Everything stands there, and only this says that it's from before.
    let before = Page {
        is_current: false,
        ..phone.page()
    };
    phone.hears(Event::Closes);
    assert_eq!(phone.panel.page(), None);
    phone.hears(Event::Opens(moss()));
    assert_eq!(phone.page(), before);
    // The details and the list are asked for together: the program that runs the Fonso, which the list needs, is known from before.
    phone.hears(Event::Stands(moss(), there(2)));
    assert_eq!(phone.orders.len(), 2, "{:?}", phone.orders);
    assert_eq!(phone.page(), before);
    // When neither is answered, it stays.
    phone.read(None);
    phone.says_models(None);
    assert_eq!(phone.page(), before);
}

#[test]
fn nothing_is_said_before_the_first_answer() {
    let mut phone = Phone::new();
    phone.hears(Event::Opens(moss()));
    let page = phone.page();
    assert_eq!(
        (page.line, page.below, page.list.is),
        (Line::NotKnown, Below::Room, ListIs::Reading)
    );
    phone.hears(Event::Stands(moss(), there(1)));
    phone.says_details(&choice("sol", None, None));
    assert_eq!(phone.page().below, Below::Room);
    phone.says_models(None);
    let page = phone.page();
    assert_eq!((page.below, page.list.is), (Below::Room, ListIs::Failed));
    phone.hears(Event::Does(phone_panel::OnPanel::TriesAgain));
    assert_eq!(phone.page().list.is, ListIs::Reading);
    phone.says_models(Some(models()));
    assert_eq!(phone.page().list.is, ListIs::Here);
}

#[test]
fn details_that_dont_come_are_asked_for_after_longer_and_longer_pauses() {
    let mut phone = Phone::new();
    phone.opens(MOSS, 1);
    for pause in [5_000, 10_000, 20_000, 40_000, 60_000, 60_000] {
        phone.read(None);
        assert_eq!(phone.asks_for_details(), None);
        assert_eq!(phone.panel.wake_at(), Some(phone.now + pause));
        phone.now += pause;
        phone.hears(Event::Tick);
    }
    // A new session doesn't wait.
    phone.read(None);
    phone.hears(Event::Stands(moss(), there(2)));
    assert!(phone.asks_for_details().is_some());
}

#[test]
fn a_row_that_changes_all_the_time_is_followed_every_ten_seconds() {
    let mut phone = Phone::with(&choice("sol", None, None));
    phone.hears(Event::RowChanged(moss()));
    assert_eq!(phone.asks_for_details(), None);
    assert_eq!(phone.panel.wake_at(), Some(phone.now + 10_000));
    phone.now += 10_000;
    phone.hears(Event::Tick);
    phone.says_details(&choice("terra", None, None));
    assert_eq!(phone.line().0, "openai/terra");
    // In the back nobody sees it.
    phone.hears(Event::InFront(false));
    phone.hears(Event::RowChanged(moss()));
    assert_eq!(phone.panel.wake_at(), None);
    phone.now += 60_000;
    phone.hears(Event::InFront(true));
    assert!(phone.asks_for_details().is_some());
}

#[test]
fn a_computer_that_offers_neither_is_asked_nothing() {
    let mut phone = Phone::new();
    let stands = |details, models| Stands {
        details,
        models,
        ..there(1)
    };
    phone.hears(Event::Opens(moss()));
    phone.hears(Event::Stands(
        moss(),
        stands(Offered::NotKnownYet, Offered::NotKnownYet),
    ));
    assert!(phone.orders.is_empty());
    phone.hears(Event::Stands(
        moss(),
        stands(Offered::Yes, Offered::NotKnownYet),
    ));
    phone.says_details(&choice("sol", None, None));
    assert!(phone.orders.is_empty());
    phone.hears(Event::Stands(moss(), stands(Offered::Yes, Offered::No)));
    assert_eq!(phone.page().list.is, ListIs::Failed);
    // It can still come, when a service begins.
    phone.hears(Event::Stands(moss(), stands(Offered::Yes, Offered::Yes)));
    phone.says_models(Some(models()));
    assert_eq!(phone.page().list.is, ListIs::Here);
}

#[test]
fn on_another_computer_it_begins_anew() {
    let mut phone = Phone::with(&choice("sol", None, None));
    let boxy = Stands {
        computer: Some(ComputerKey::from("boxy")),
        ..there(7)
    };
    phone.hears(Event::Stands(moss(), boxy));
    assert_eq!(phone.page().line, Line::NotKnown);
    phone.says_details(&choice("sol", None, None));
    // The same program has another list there.
    assert_eq!(phone.page().list.is, ListIs::Reading);
    phone.says_models(Some(Vec::new()));
    assert_eq!(phone.page().list.is, ListIs::NothingToChoose(None));
}

fn next(model: &str) -> NextModel {
    NextModel {
        model: choice(model, None, Some("fast")),
        default_variant: Some("xhigh".into()),
        stands_in: None,
    }
}

#[test]
fn the_effort_that_is_sent_anyway_comes_from_the_chat_unless_something_is_on_its_way() {
    let mut phone = Phone::with(&choice("sol", None, None));
    let effort = |phone: &Phone| phone.line().1;
    phone.hears(Event::NextModel(moss(), Arc::new(next("terra"))));
    assert_eq!(effort(&phone), None);
    phone.hears(Event::NextModel(moss(), Arc::new(next("sol"))));
    assert_eq!(effort(&phone).as_deref(), Some("xhigh"));
    phone.taps_effort("sol", "low");
    assert_eq!(effort(&phone), None);
    phone.ends(done(true));
    assert_eq!(effort(&phone), None);
    phone.says_details(&choice("sol", Some("low"), None));
    assert_eq!(effort(&phone).as_deref(), Some("low"));
}

#[test]
fn a_model_that_waits_for_the_next_message_says_so() {
    let mut phone = Phone::with(&choice("sol", None, None));
    let says = |applied| json!({"runnerModule": "broca", "runnerHeadModel": choice("sol", None, None), "appliedRunnerHeadModel": applied});
    let mut reads = |applied| {
        phone.now += 20_000;
        phone.hears(Event::RowChanged(moss()));
        phone.read(Some(says(applied).to_string().into()));
        phone.page().below
    };
    // Something else than the model waits. The standard speed is the same with and without its word.
    let same = reads(choice("sol", None, Some("standard")));
    assert_ne!(same, Below::FromTheNextMessage);
    for other in [
        choice("terra", None, None),
        choice("sol", Some("low"), None),
        choice("sol", None, Some("fast")),
    ] {
        assert_eq!(reads(other), Below::FromTheNextMessage);
    }
}

#[test]
fn a_program_that_chooses_its_model_itself_has_a_line_and_no_list() {
    let mut phone = Phone::new();
    phone.opens(MOSS, 1);
    phone.read(Some(b"{}".to_vec()));
    assert_eq!(phone.page().line, Line::Fixed(None));
    assert_eq!(phone.page().below, Below::Nothing);
    phone.hears(Event::NextModel(moss(), Arc::new(next("sol"))));
    assert_eq!(
        phone.line(),
        ("openai/sol".to_owned(), Some("xhigh".to_owned()), true)
    );
    phone.hears(Event::Does(phone_panel::OnPanel::OpensList));
    phone.taps("sol");
    assert!(!phone.page().list.is_open && phone.orders.is_empty());
}

#[test]
fn another_model_that_answers_for_now_stands_there_by_its_name() {
    let mut phone = Phone::with(&choice("sol", None, None));
    let stands_in = StandIn {
        requested: "openai/sol".into(),
        answered: "openai/terra:low".into(),
    };
    let next = NextModel {
        stands_in: Some(stands_in),
        ..next("sol")
    };
    phone.hears(Event::NextModel(moss(), Arc::new(next)));
    let both = |phone: &Phone| {
        let its = phone.page().stands_in.expect("another one answers");
        (its.requested.to_string(), its.answered.to_string())
    };
    assert_eq!(
        both(&phone),
        ("openai/sol".to_owned(), "openai/terra:low".to_owned())
    );
    let mut unnamed = phone.panel.unnamed();
    unnamed.sort();
    unnamed.dedup();
    let all = [
        "openai/sol",
        "openai/terra",
        "openai/terra:low",
        "xai/plain",
    ];
    assert_eq!(unnamed.iter().map(|id| &**id).collect::<Vec<_>>(), all);
    let name = |id: &str, name: &str, variant: Option<&str>| Name {
        id: id.into(),
        name: name.into(),
        provider: None,
        variant: variant.map(Into::into),
    };
    let names = vec![
        name("openai/sol", "Sol", None),
        name("openai/terra:low", "Terra", Some("low")),
    ];
    phone.hears(Event::Names(names));
    assert_eq!(both(&phone), ("Sol".to_owned(), "Terra (low)".to_owned()));
    assert_eq!(phone.panel.unnamed().len(), 2);
}

#[test]
fn an_answer_that_cant_be_read_is_none_and_goes_into_the_record() {
    let mut phone = Phone::with(&choice("sol", None, None));
    phone.hears(Event::Stands(moss(), there(2)));
    phone.read(Some(
        br#"{"result": {"runnerHeadModel": {"provider": 7}}}"#.to_vec(),
    ));
    assert!(matches!(phone.orders[..], [Order::Unreadable(_)]));
    assert_eq!(phone.line().0, "openai/sol");
}

#[test]
fn thirty_two_fonsos_stay_and_one_with_a_change_never_goes() {
    let mut phone = Phone::with(&choice("sol", None, None));
    phone.taps("terra");
    let opens = |phone: &mut Phone, at: usize| {
        phone.hears(Event::Closes);
        phone.hears(Event::Opens(format!("agent_{at}").into()));
        phone.page().line
    };
    for at in 0..40 {
        assert_eq!(opens(&mut phone, at), Line::NotKnown);
        let fonso = format!("agent_{at}");
        phone.hears(Event::Stands(fonso.into(), there(1)));
        phone.says_details(&choice("sol", None, None));
    }
    assert_ne!(opens(&mut phone, 39), Line::NotKnown);
    assert_ne!(opens(&mut phone, 9), Line::NotKnown);
    assert_eq!(opens(&mut phone, 0), Line::NotKnown);
    phone.ends(phone_panel::End::NotSent);
    phone.hears(Event::Closes);
    phone.opens(MOSS, 1);
    phone.is_not_changed(NotChanged::NotSent);
}
