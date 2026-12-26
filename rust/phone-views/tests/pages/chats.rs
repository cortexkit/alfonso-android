//! Where the chat of a Fonso is, for whoever reads it or writes to it.

use phone_views::{ChatOf, Part, Reach, Runs};

use crate::support::*;

fn at(computer: &str, harness: &str, session: &str) -> ChatOf {
    ChatOf::At {
        computer: computer.into(),
        harness: harness.into(),
        session: session.into(),
    }
}

fn chat(phone: &Phone) -> ChatOf {
    phone.views.chat_of(&"ada".into())
}

fn lives(harness: &str, session: &str) -> Value {
    let residence = value!({"harness": harness, "session": session, "state": "active"});
    with(runs("ada"), value!({ "residence": residence }))
}

/// Two computers, ada on the studio, and everything read.
fn two() -> Phone {
    let mut phone = Phone::with(&["studio", "workshop"]);
    settle(&mut phone, "studio", 1, &["ada"]);
    settle(&mut phone, "workshop", 1, &[]);
    let there = on("ada", 1, "studio");
    phone.reads("workshop", Part::Places, &places(&[there]));
    phone
}

#[test]
fn a_chat_is_where_the_computer_of_its_fonso_has_it() {
    let mut phone = two();
    assert_eq!(chat(&phone), at("studio", "opencode", "ses-ada"));
    assert_eq!(phone.views.chat_of(&"nobody".into()), ChatOf::Unknown);

    // Another program, and another session with it.
    let list = fleet(&[lives("claude-code", "ses-2")]);
    phone.reads("studio", Part::Fleet, &list);
    assert_eq!(chat(&phone), at("studio", "claude-code", "ses-2"));

    // The last word of a silent computer counts until another one knows better.
    phone.reach("studio", Reach::Silent { last_answer: None });
    assert_eq!(chat(&phone), at("studio", "claude-code", "ses-2"));
    phone.reads("workshop", Part::Places, &places(&[here("ada", 2)]));
    assert_eq!(chat(&phone), ChatOf::Unknown, "its new session isn't known");
    phone.reads("workshop", Part::Fleet, &fleet(&[runs("ada")]));
    assert_eq!(chat(&phone), at("workshop", "opencode", "ses-ada"));
}

#[test]
fn a_fonso_on_its_way_has_no_address() {
    for state in ["running", "stuck"] {
        let mut phone = two();
        let switch = value!({"switch": {
            "switchId": "s", "state": state, "to": {"harness": "claude-code"},
        }});
        let row = with(runs("ada"), switch);
        phone.reads("studio", Part::Fleet, &fleet(&[row]));
        assert_eq!(chat(&phone), ChatOf::Moving, "{state}");
    }
    let mut phone = Phone::with(&["studio", "workshop"]);
    phone.reads("studio", Part::Names, &names(1, &[name("ada")]));
    let moving = value!({"moving": {
        "cut_id": "c", "side": "source", "step": "published", "peer": "box-workshop",
        "peer_name": "WORKSHOP.local",
    }});
    let place = with(here("ada", 1), moving);
    phone.reads("studio", Part::Places, &places(&[place]));
    assert_eq!(chat(&phone), ChatOf::Moving);
}

/// That a Fonso is gone counts only when a computer has said it.
#[test]
fn gone_and_not_known_are_different_things() {
    let strange = |more| {
        with(
            place("ada", "held_elsewhere", 2),
            with(value!({"holder_name": "Lab"}), more),
        )
    };
    for (what, says, is) in [
        (
            "on a computer that isn't paired",
            strange(value!({"holder_box": "box-strange"})),
            ChatOf::OutOfReach,
        ),
        (
            "on another one, and nobody says on which",
            strange(value!({})),
            ChatOf::Unknown,
        ),
        (
            "in the archive",
            place("ada", "archived", 2),
            ChatOf::Archived,
        ),
    ] {
        let mut phone = two();
        phone.reads("studio", Part::Places, &places(&[says]));
        assert_eq!(chat(&phone), is, "{what}");
    }

    let mut phone = two();
    let stopped = value!({"agentId": "ada", "activity": "unknown", "residence": null});
    phone.reads("studio", Part::Fleet, &fleet(&[stopped]));
    assert_eq!(chat(&phone), ChatOf::Unknown, "it has no session");
}

/// Whoever sends something about a Fonso goes after it with this.
#[test]
fn where_a_fonso_runs_is_told_with_the_number_of_its_moves() {
    let runs = |phone: &Phone| phone.views.runs(&"ada".into());
    let on = |computer: &str, moves| Runs::On {
        computer: computer.into(),
        moves: Some(moves),
    };
    let mut phone = two();
    phone.reads("studio", Part::Places, &places(&[here("ada", 1)]));
    assert_eq!(runs(&phone), on("studio", 1));
    let moving = value!({"moving": {
        "cut_id": "c", "side": "source", "step": "published", "peer": "box-workshop",
        "peer_name": "WORKSHOP.local",
    }});
    let moving = with(here("ada", 1), moving);
    phone.reads("studio", Part::Places, &places(&[moving]));
    assert_eq!(runs(&phone), Runs::Moving);
    phone.reads("workshop", Part::Places, &places(&[here("ada", 2)]));
    assert_eq!(runs(&phone), on("workshop", 2));
    // A later one of the two says that it's on a computer that nobody here knows.
    let strange = value!({"holder_box": "box-strange", "holder_name": "Lab"});
    let away = with(place("ada", "held_elsewhere", 3), strange);
    phone.reads("workshop", Part::Places, &places(&[away]));
    assert_eq!(runs(&phone), Runs::NotPaired);
    phone.reads(
        "workshop",
        Part::Places,
        &places(&[place("ada", "archived", 4)]),
    );
    assert_eq!(runs(&phone), Runs::Unknown);
    assert_eq!(phone.views.runs(&"nobody".into()), Runs::Unknown);
}

/// The Fonso may have got another chat while the app was closed.
#[test]
fn what_the_disk_has_kept_is_no_address() {
    let mut phone = Phone::with(&["studio"]);
    let parts = [
        (Part::Names, names(1, &[name("ada")])),
        (Part::Places, places(&[here("ada", 1)])),
        (Part::Fleet, fleet(&[runs("ada")])),
    ];
    for (part, body) in &parts {
        phone.restores("studio", *part, body.to_string().as_bytes(), START - HOUR);
    }
    assert_eq!(phone.fonso("ada").fonso, "ada".into());
    assert_eq!(chat(&phone), ChatOf::Unknown);
    assert!(!phone.views.has_read_chat_place(&"ada".into()));
    phone.reads("studio", Part::Fleet, &fleet(&[runs("ada")]));
    assert_eq!(chat(&phone), at("studio", "opencode", "ses-ada"));
    assert!(phone.views.has_read_chat_place(&"ada".into()));

    // The same for the word that it's gone.
    let gone = places(&[place("ada", "archived", 2)]);
    let mut phone = Phone::with(&["studio"]);
    let body = names(1, &[name("ada")]).to_string();
    phone.restores("studio", Part::Names, body.as_bytes(), START - HOUR);
    phone.restores(
        "studio",
        Part::Places,
        gone.to_string().as_bytes(),
        START - HOUR,
    );
    assert_eq!(chat(&phone), ChatOf::Unknown);
    assert!(!phone.views.has_read_chat_place(&"ada".into()));
    phone.reads("studio", Part::Places, &gone);
    assert_eq!(chat(&phone), ChatOf::Archived);
}
