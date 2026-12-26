//! After a start the page is there before any computer is.

use phone_views::{DockCommand, HomeRow, Input, Mood, Part, Reach, Saved, Standing, StoreAction};

use crate::support::*;

const PARTS: [Part; 4] = [Part::Names, Part::Places, Part::Fleet, Part::Rooms];

/// What the disk has beside the parts.
pub fn saved(stored: &[StoreAction]) -> Saved {
    let mut saved = Saved::default();
    for action in stored.iter().cloned() {
        match action {
            StoreAction::Memory(memory) => saved.memory = memory,
            StoreAction::Dock { order, chosen } => (saved.dock, saved.chosen) = (order, chosen),
            StoreAction::BellOrder(order) => saved.bell_order = order,
            StoreAction::DockFilter(filter) => saved.filter = filter,
            StoreAction::Part { .. }
            | StoreAction::LastAnswer { .. }
            | StoreAction::Forget(_)
            | StoreAction::Board(_)
            | StoreAction::BoardSeen { .. }
            | StoreAction::ForgetBoard(_)
            | StoreAction::Room(_)
            | StoreAction::RoomUsed { .. }
            | StoreAction::ForgetRoom(_) => {}
        }
    }
    saved
}

/// The app is ended, and started again an hour later.
fn starts_again(before: &mut Phone, computers: &[&str]) -> Phone {
    before.handle(Input::Leaving);
    let mut phone = Phone::starts(saved(&before.stored), computers);
    for computer in computers {
        for part in PARTS {
            phone.restores(computer, part, &before.stored_part(computer, part).1, START);
        }
    }
    phone.now.real = START + HOUR;
    phone.handle(Input::Tick);
    phone
}

fn two() -> Phone {
    let mut phone = Phone::with(&["studio", "workshop"]);
    settle(&mut phone, "studio", 1, &["ada", "bo"]);
    phone
        .reads(
            "workshop",
            Part::Names,
            &names(1, &[name("ada"), name("bo"), name("cy")]),
        )
        .reads(
            "workshop",
            Part::Places,
            &places(&[on("ada", 1, "studio"), on("bo", 1, "studio"), here("cy", 1)]),
        )
        .reads("workshop", Part::Fleet, &fleet(&[busy("cy")]))
        .reads("workshop", Part::Questions, &value!([ask("q", "cy", 1)]))
        .reads("workshop", Part::Approvals, &cards(&[]));
    let text = value!({"agentId": "ada", "board": {"statusText": "Reading", "lanes": []}});
    phone
        .notice("studio", Part::Fleet, &resync(&[runs("ada"), runs("bo")]))
        .notice("studio", Part::Fleet, &patch(&[text]))
        .handle(Input::Dock(DockCommand::Chosen("bo".into())));
    phone
}

#[test]
fn after_a_start_the_page_is_there_and_no_question_is() {
    let mut before = two();
    let dock: Vec<String> = before.dock().iter().map(ToString::to_string).collect();
    let mut phone = starts_again(&mut before, &["studio", "workshop"]);
    assert_eq!(phone.dock(), dock);
    assert_eq!(phone.home.facts.chosen, Some("bo".into()));
    assert!(phone.home.facts.names_read && phone.home.facts.paired);
    let last_answer = Some(START);
    for row in &phone.home.rows {
        assert_eq!(row.reach, Some(Reach::Connecting { last_answer }));
        assert_eq!(row.standing, Standing::Connecting { last_answer });
    }
    let ada = phone.fonso("ada");
    assert_eq!(ada.speech, says("Reading"));
    assert_eq!(
        ada.computer.expect("two are paired").name.as_ref(),
        "studio's name"
    );
    assert_eq!(
        phone.fonso("cy").mood,
        Mood::Neutral,
        "busy an hour ago is no news"
    );

    assert!(phone.needs().is_empty());
    assert!(
        !phone.bell.facts.nothing_waits,
        "nobody has said that nothing waits"
    );
    assert!(
        phone.bell.facts.silent.is_empty(),
        "connecting isn't silent"
    );
    assert!(!phone.fonso("cy").badge.exact);
}

/// Each computer knows only its own Fonsos here, and the disk gives back one part after the other.
#[test]
fn the_dock_comes_back_in_its_order_when_the_computers_dont_share_their_names() {
    let mut before = Phone::with(&["studio", "workshop"]);
    settle(&mut before, "studio", 1, &["ada", "bo"]);
    settle(&mut before, "workshop", 1, &["cy", "dot"]);
    before.handle(Input::Dock(DockCommand::Chosen("dot".into())));
    before.reads("studio", Part::Questions, &value!([ask("q", "bo", 1)]));
    before.handle(Input::Front { away: HOUR });
    before.reads("studio", Part::Names, &names(1, &[name("ada"), name("bo")]));
    before.waits(2 * SECOND);
    let dock: Vec<String> = before.dock().iter().map(ToString::to_string).collect();
    assert_eq!(
        dock,
        ["ada", "dot", "bo", "cy"],
        "sorted by need around dot"
    );

    let mut phone = starts_again(&mut before, &["studio", "workshop"]);
    assert_eq!(phone.dock(), dock);
    assert_eq!(phone.home.facts.chosen, Some("dot".into()));

    // Once everybody's names are there, one that nobody names has gone.
    phone.reads("workshop", Part::Names, &names(2, &[name("cy")]));
    assert_eq!(phone.dock(), ["ada", "bo", "cy"]);
    assert_eq!(phone.home.facts.chosen, Some("bo".into()));
}

/// The first answer of a computer is seldom the one about what runs there.
#[test]
fn what_the_disk_says_about_a_computer_that_answers_isnt_shown_as_news() {
    let mut phone = starts_again(&mut two(), &["studio", "workshop"]);
    phone.reach("workshop", Reach::Answering);
    phone.reads(
        "workshop",
        Part::Names,
        &names(1, &[name("ada"), name("bo"), name("cy")]),
    );
    let cy = |phone: &mut Phone| -> HomeRow { phone.fonso("cy") };
    let row = cy(&mut phone);
    assert_eq!(
        (row.standing, row.mood),
        (Standing::NotReadYet, Mood::Neutral)
    );
    phone.notice("workshop", Part::Fleet, &resync(&[busy("cy")]));
    let row = cy(&mut phone);
    assert_eq!((row.standing, row.mood), (Standing::Working, Mood::Working));
}

#[test]
fn a_list_from_the_disk_is_no_beginning_for_a_watch() {
    let mut phone = starts_again(&mut two(), &["studio", "workshop"]);
    for part in Part::ALL {
        assert_eq!(
            phone.views.cursor(&"studio".into(), part).is_some(),
            part == Part::Names,
            "{part:?}"
        );
    }
    let page = phone.fonso("ada");
    phone.notice("studio", Part::Fleet, &patch(&[busy("ada")]));
    assert_eq!(phone.fonso("ada"), page);
    assert!(phone.wants("studio", Part::Fleet));
}

/// A watch of the names carries no rows that would have to fit to a list, so the token is enough to go on from.
#[test]
fn the_watch_of_the_names_goes_on_from_the_names_that_are_held() {
    let cursor = |phone: &mut Phone, part| {
        let cursor = phone.views.cursor(&"studio".into(), part);
        cursor.map(|cursor| cursor.get().to_owned())
    };
    let mut new = Phone::with(&["studio"]);
    assert_eq!(cursor(&mut new, Part::Names), None, "no names yet");
    let quoted = with(names(1, &[name("ada")]), value!({"token": "a\"b"}));
    new.reads("studio", Part::Names, &quoted);
    assert_eq!(
        cursor(&mut new, Part::Names).as_deref(),
        Some(r#""a\"b""#),
        "it's a JSON string"
    );

    let mut phone = starts_again(&mut two(), &["studio"]);
    phone.reach("studio", Reach::Answering);
    assert_eq!(
        cursor(&mut phone, Part::Names).as_deref(),
        Some("\"run:1\"")
    );
    assert_eq!(cursor(&mut phone, Part::Places), None);
    assert!(
        !phone.wants("studio", Part::Names),
        "a quiet watch is enough"
    );

    // The computer doesn't know the token any more.
    phone.notice("studio", Part::Names, &value!({"kind": "resync"}));
    assert!(phone.wants("studio", Part::Names));
    phone.reads("studio", Part::Names, &names(2, &[name("ada")]));
    assert!(!phone.wants("studio", Part::Names));
    assert_eq!(
        cursor(&mut phone, Part::Names).as_deref(),
        Some("\"run:2\"")
    );
}

#[test]
fn what_a_computer_says_itself_isnt_replaced_from_the_disk() {
    let mut phone = Phone::with(&["studio"]);
    settle(&mut phone, "studio", 1, &["ada"]);
    phone.draws();
    for (part, body) in [
        (Part::Names, names(9, &[name("old")])),
        (Part::Places, places(&[place("ada", "archived", 9)])),
        (Part::Fleet, fleet(&[busy("ada")])),
        (Part::Questions, value!([ask("q", "ada", 1)])),
    ] {
        phone.restores("studio", part, body.to_string().as_bytes(), START);
        assert_eq!(phone.draws(), 0, "{part:?}");
    }
    assert_eq!(phone.fonso("ada").reach, Some(Reach::Answering));
}

/// The disk can be slower than the first part of a long list.
#[test]
fn a_late_body_from_the_disk_doesnt_break_a_list_that_comes_in_parts() {
    let mut phone = studio(&["ada", "bo"]);
    phone.pairs(&[]).pairs(&["studio"]);
    phone.reach("studio", Reach::Answering);
    phone.reads("studio", Part::Names, &names(1, &[name("ada"), name("bo")]));
    let first = with(resync(&[busy("ada")]), value!({"final": false}));
    phone.notice("studio", Part::Fleet, &first);
    let old = fleet(&[runs("ada"), runs("bo")]).to_string();
    phone.restores("studio", Part::Fleet, old.as_bytes(), START);
    let second = with(patch(&[busy("bo")]), value!({"cursor": "run:1"}));
    phone.notice("studio", Part::Fleet, &second);
    assert!(!phone.wants("studio", Part::Fleet), "both parts are there");
    for fonso in ["ada", "bo"] {
        assert_eq!(phone.fonso(fonso).mood, Mood::Working, "{fonso}");
    }
}

#[test]
fn questions_and_damaged_bodies_from_the_disk_are_ignored() {
    let mut phone = Phone::starts(Saved::default(), &["studio"]);
    phone.restores("studio", Part::Names, b"{\"agents\": [", START);
    phone.restores("studio", Part::Fleet, b"", START);
    phone.restores("studio", Part::Questions, b"[]", START);
    phone.restores("studio", Part::Approvals, br#"{"records": []}"#, START);
    phone.reach("studio", Reach::Answering);
    phone.draws();
    assert!(phone.home.rows.is_empty() && !phone.home.facts.names_read);
    assert!(!phone.bell.facts.nothing_waits);
}

/// The order from before stands until the needs are known again.
#[test]
fn the_dock_is_sorted_once_when_all_computers_have_said_everything() {
    let mut phone = starts_again(&mut two(), &["studio"]);
    assert_eq!(phone.dock(), ["bo", "ada"]);
    phone.reach("studio", Reach::Answering);
    let both = [name("ada"), name("bo"), name("cy")];
    phone
        .reads("studio", Part::Names, &names(1, &both))
        .reads(
            "studio",
            Part::Fleet,
            &fleet(&[runs("ada"), runs("bo"), runs("cy")]),
        )
        .reads(
            "studio",
            Part::Places,
            &places(&[here("ada", 1), here("bo", 1), here("cy", 1)]),
        )
        .reads("studio", Part::Approvals, &cards(&[]));
    assert_eq!(phone.dock(), ["bo", "ada", "cy"], "cy has only joined");
    phone.reads("studio", Part::Questions, &value!([ask("q", "cy", 1)]));
    assert_eq!(
        phone.dock(),
        ["ada", "bo", "cy"],
        "cy needs the person and stands beside bo"
    );
}

/// The watch of the names stays quiet when they are still right, so nobody answers them after a start.
#[test]
fn the_dock_is_sorted_without_a_wait_when_the_names_are_only_from_the_disk() {
    for names_held in [true, false] {
        let mut before = studio(&["ada", "bo", "cy"]);
        before.handle(Input::Dock(DockCommand::Chosen("ada".into())));
        before.handle(Input::Leaving);
        assert_eq!(before.dock(), ["cy", "ada", "bo"]);
        let mut phone = Phone::starts(saved(&before.stored), &["studio"]);
        if names_held {
            let body = before.stored_part("studio", Part::Names).1;
            phone.restores("studio", Part::Names, &body, START);
        }
        phone.reach("studio", Reach::Answering);
        let fonsos = ["ada", "bo", "cy"];
        phone
            .reads("studio", Part::Fleet, &fleet(&fonsos.map(runs)))
            .reads(
                "studio",
                Part::Places,
                &places(&fonsos.map(|fonso| here(fonso, 1))),
            )
            .reads("studio", Part::Approvals, &cards(&[]));
        let waits = |phone: &Phone| {
            (phone.output.wake_at).is_some_and(|at| at <= phone.now.steady + 2 * SECOND)
        };
        assert!(waits(&phone), "the questions are missing");
        phone.reads("studio", Part::Questions, &value!([ask("q", "cy", 1)]));
        assert_eq!(waits(&phone), !names_held);
        if names_held {
            assert_eq!(phone.dock(), ["bo", "ada", "cy"], "cy needs the person");
        }
    }
}

#[test]
fn the_dock_waits_two_seconds_for_the_others() {
    let mut phone = starts_again(&mut two(), &["studio", "workshop"]);
    let before: Vec<String> = phone.dock().iter().map(ToString::to_string).collect();
    phone.reach("studio", Reach::Answering);
    phone.reads("studio", Part::Questions, &value!([ask("q", "ada", 1)]));
    phone.waits(2 * SECOND - 1);
    assert_eq!(phone.dock(), before);
    phone.sleeps();
    assert_eq!(phone.now.steady, 2 * SECOND);
    let dock = phone.dock();
    let place = |fonso| dock.iter().position(|its| *its == fonso);
    assert_eq!(place("ada"), place("bo").map(|place| place + 1));
}
