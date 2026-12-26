//! The list above the field: when it's read, what is in it, and when it's open.

use phone_commands::{Came, Event, Field, HowPressed};
use serde_json::{Value, json};

use crate::support::{MINUTE, Phone, SECOND, STUDIO, asks, chat, entry, params, subject};

fn water() -> Value {
    entry("water", "Water the garden", &["reversible"], json!([]))
}

fn garden() -> Vec<Value> {
    let mut mow = entry("mow", "Mow", &["reversible"], json!([]));
    mow["command"]["summary"] = "Cuts the grass in the garden.".into();
    let mut harvest = entry("harvest", "Harvest", &["reversible"], json!([]));
    harvest["command"]["summary"] = "Picks what is ripe.".into();
    vec![mow, water(), harvest]
}

#[test]
fn it_is_read_when_the_chat_has_everything_and_only_once() {
    let mut phone = Phone::new();
    phone.event(Event::Session(STUDIO.into(), true));
    assert_eq!(
        phone.event(Event::Open(chat("ses_1"))),
        [],
        "the chat itself comes first"
    );
    phone.event(Event::Quiet);
    phone.tells_the_subject();
    let ask = phone.asked();
    assert_eq!((ask.service, ask.operation), ("occipital", "commands.list"));
    let wanted = json!({"subject": {"kind": "session", "session": subject("ses_1")}});
    assert_eq!(params(&ask.params), wanted);
    phone.answers(&json!({"commands": garden()}));

    for event in [
        Event::Quiet,
        Event::Front(false),
        Event::Front(true),
        Event::Session(STUDIO.into(), false),
        Event::Session(STUDIO.into(), true),
        Event::Open(chat("ses_1")),
    ] {
        assert_eq!(phone.event(event), []);
    }
    phone.types("/");
    assert_eq!(phone.said, []);
    assert_eq!(phone.titles().len(), 3);
    assert_eq!(phone.commands.wake_at(), None);
}

#[test]
fn whoever_types_a_slash_does_not_wait_for_the_chat() {
    let mut phone = Phone::new();
    phone.event(Event::Session(STUDIO.into(), true));
    phone.event(Event::Open(chat("ses_1")));
    phone.types("/");
    phone.tells_the_subject();
    phone.answers(&json!({"commands": garden()}));
    assert_eq!(phone.titles().len(), 3);
}

/// The iPhone had put the three names together by itself, and the list stayed empty for some Fonsos without a word.
#[test]
fn a_chat_without_a_subject_has_no_commands() {
    for details in [
        json!({"sender": {"interrupt": true}}),
        json!({"subject": null}),
        json!({"subject": {"runner": "r", "session": "s"}}),
        json!({"subject": {"runner": "", "harness": "h", "session": "s"}}),
        json!({"subject": {"runner": 1, "harness": "h", "session": "s"}}),
        json!({"subject": {"runner": "r".repeat(257), "harness": "h", "session": "s"}}),
    ] {
        let mut phone = Phone::new();
        phone.event(Event::Session(STUDIO.into(), true));
        phone.event(Event::Open(chat("ses_1")));
        phone.event(Event::Quiet);
        phone.answers(&details);
        assert_eq!(phone.said, [], "{details}");
        phone.types("/");
        assert_eq!((phone.said.len(), phone.titles().len()), (0, 0));
        assert_eq!(phone.commands.wants_summary(), None);
    }
}

#[test]
fn the_names_go_back_as_they_came_and_with_what_is_new_in_them() {
    let mut phone = Phone::new();
    phone.event(Event::Session(STUDIO.into(), true));
    phone.event(Event::Open(chat("ses_1")));
    phone.event(Event::Quiet);
    let id = phone.asked().id;
    let names = r#"{"session":"ses_é","zone":{"b":1,"a":2},"runner":"r","harness":"h"}"#;
    let body = format!(r#"{{"result":{{"subject":{names}}}}}"#);
    phone.hears(id, Came::Answer(body.into_bytes()));
    assert!(
        phone.asked().params.contains(names),
        "{}",
        phone.asked().params
    );
}

#[test]
fn what_could_not_be_read_is_read_again_when_something_has_happened() {
    let refused = || Came::Refused {
        code: "unavailable".into(),
        detail: None,
    };
    let mut phone = Phone::new();
    phone.event(Event::Session(STUDIO.into(), true));
    phone.event(Event::Open(chat("ses_1")));
    phone.event(Event::Quiet);
    let id = phone.asked().id;
    assert_eq!(phone.hears(id, Came::Nothing), [], "not in a circle");
    assert_eq!(phone.wait(MINUTE), []);
    phone.event(Event::Session(STUDIO.into(), true));
    phone.tells_the_subject();
    let ask = phone.asked();
    assert_eq!(phone.hears(ask.id, refused()), []);
    // What it's about is known by now.
    phone.types("/");
    assert_eq!(phone.asked().operation, "commands.list");
    // An answer that never comes ends, too.
    let id = phone.asked().id;
    phone.wait(30 * SECOND);
    assert_eq!(phone.said, [phone_commands::Order::Forget(id)]);
    phone.event(Event::Front(false));
    phone.event(Event::Front(true));
    phone.answers(&json!({"commands": garden()}));
    assert_eq!(phone.titles().len(), 3);
}

#[test]
fn nothing_is_read_without_a_connection_or_while_nobody_looks() {
    let mut phone = Phone::new();
    phone.event(Event::Open(chat("ses_1")));
    assert_eq!(phone.event(Event::Quiet), []);
    phone.event(Event::Front(false));
    assert_eq!(phone.event(Event::Session(STUDIO.into(), true)), []);
    phone.event(Event::Front(true));
    assert_eq!(phone.asked().operation, "session.details");
}

#[test]
fn a_moved_fonso_has_another_list() {
    let mut phone = Phone::with(&garden());
    phone.types("/wa");
    let mut there = chat("ses_9");
    there.harness = "pi".into();
    phone.event(Event::Moved(there));
    assert_eq!(phone.titles().len(), 0, "the old one is worth nothing");
    assert_eq!(params(&phone.asked().params)["harness"], "pi");
    phone.tells_the_subject();
    phone.answers(&json!({"commands": [water()]}));
    assert_eq!(
        phone.titles(),
        ["Water the garden"],
        "the text still stands there"
    );
}

#[test]
fn titles_come_first_and_then_what_a_command_does() {
    let mut phone = Phone::with(&garden());
    let mut finds = |text: &str| {
        phone.types(text);
        phone.titles()
    };
    let all = ["Mow", "Water the garden", "Harvest"];
    assert_eq!(finds("/"), all, "in the order of the services");
    assert_eq!(finds("/ "), all);
    assert_eq!(finds("/garden"), ["Water the garden", "Mow"]);
    assert_eq!(finds("/GAR"), ["Water the garden", "Mow"]);
    assert_eq!(finds("/water the"), ["Water the garden"]);
    assert_eq!(finds("/arv"), ["Harvest"], "the middle of a title");
    assert_eq!(
        finds("/ras"),
        [""; 0],
        "and not the middle of a longer text"
    );
    assert_eq!(finds("/ripe"), ["Harvest"]);
}

#[test]
fn everything_else_is_a_text() {
    let mut phone = Phone::with(&garden());
    for text in [
        "",
        "water",
        " /water",
        "hello /water",
        "/etc/hosts",
        "/water\n",
        "/\n",
    ] {
        phone.types(text);
        assert_eq!(phone.titles(), [""; 0], "{text:?}");
    }
    // No command takes a quote or a file.
    phone.event(Event::Draft {
        text: "/water".into(),
        has_more: true,
    });
    assert_eq!(phone.titles(), [""; 0]);
}

#[test]
fn a_chosen_command_takes_the_place_of_the_text() {
    let mut phone = Phone::with(&garden());
    phone.types("/wa");
    phone.picks(&water());
    assert_eq!(phone.said[0], phone_commands::Order::EmptyField);
    assert_eq!(phone.titles(), [""; 0]);
    assert_eq!(phone.card().title, "Water the garden");
    phone.event(Event::Drop);
    assert_eq!(phone.page().card, None);
    assert_eq!(phone.titles(), [""; 0], "the field is empty");
    phone.types("/");
    assert_eq!(phone.titles().len(), 3);
}

/// One command that can't be read, or whose values can't all be shown, hides no other one.
#[test]
fn only_commands_that_the_card_can_show_are_in_it() {
    let args = |args: Value| entry("odd", "Odd", &["reversible"], args);
    let with = |change: &dyn Fn(&mut Value)| {
        let mut odd = args(json!([]));
        change(&mut odd);
        odd
    };
    let left_out = [
        args(json!(null)),
        args(json!([{"kind": "number", "label": "Count"}])),
        args(json!([{"key": "n", "label": "Count", "default": 20}])),
        args(json!([{"key": "n", "kind": "number", "label": 1}])),
        args(json!([{"key": "n", "kind": "number", "label": "Count", "default": true}])),
        args(json!([{"key": "n", "kind": "toggle", "label": "Pin", "default": 1}])),
        args(json!([{"key": "n", "kind": "text", "label": "Text", "default": null}])),
        args(json!([{"key": "n", "kind": "text", "label": "Text", "default": "x".repeat(2_001)}])),
        args(json!([{"key": "n", "kind": "agent", "label": "Fonso", "default": ""}])),
        args(json!([{"key": "n", "kind": "session", "label": "Chat"}])),
        args(json!([{"key": "n", "kind": "of_the_future", "label": "New"}])),
        args(json!([{"key": "n", "kind": "choice", "label": "One"}])),
        args(json!([{"key": "n", "kind": "choice", "label": "One", "options": []}])),
        args(
            json!([{"key": "n", "kind": "choice", "label": "One", "options": [{"label": "No value"}]}]),
        ),
        args(
            json!([{"key": "n", "kind": "choice", "label": "One", "default": "b", "options": [{"value": "a", "label": "A"}]}]),
        ),
        args(
            json!([{"key": "n", "kind": "text", "label": "One"}, {"key": "n", "kind": "text", "label": "Two"}]),
        ),
        with(&|odd| odd["command"]["subject"] = "project".into()),
        with(&|odd| odd["command"]["title"] = "".into()),
        with(&|odd| odd["command"]["effects"] = json!([])),
        with(&|odd| odd["module"] = json!(null)),
        with(&|odd| *odd = json!("odd")),
    ];
    for odd in left_out {
        let mut phone = Phone::with(&[odd.clone(), water(), water()]);
        phone.types("/");
        assert_eq!(phone.titles(), ["Water the garden"], "{odd}");
    }
    // A number that no computer can hold only spoils its own command.
    let mut phone = Phone::with(&[]);
    phone.event(Event::Moved(chat("ses_2")));
    phone.tells_the_subject();
    let odd =
        args(json!([{"key": "n", "kind": "number", "label": "Count", "default": 7}])).to_string();
    let body = format!(
        r#"{{"commands":[{},{}]}}"#,
        odd.replace(":7", ":1e999"),
        water()
    );
    let id = phone.asked().id;
    phone.hears(id, Came::Answer(body.into_bytes()));
    phone.types("/");
    assert_eq!(phone.titles(), ["Water the garden"]);
}

#[test]
fn a_value_that_cannot_be_shown_is_no_trouble_when_it_has_a_default() {
    let names = json!({"runner": "r", "harness": "h", "session": "s"});
    let odd = entry(
        "odd",
        "Odd",
        &["reversible"],
        json!([
            {"key": "chat", "kind": "session", "label": "Chat", "default": names, "hint": 1},
            {"key": "new", "kind": "of_the_future", "label": "New", "default": [1, null]},
        ]),
    );
    let mut phone = Phone::with(std::slice::from_ref(&odd));
    phone.picks(&odd);
    assert_eq!(
        params(&phone.asked().params)["args"],
        json!({}),
        "the service's own value stands"
    );
    let rows = phone.card().rows;
    assert!(
        rows.iter()
            .all(|row| row.field == Field::Fixed && !row.is_not_taken)
    );
}

#[test]
fn the_strictest_effect_says_how_run_is_pressed() {
    let press = |is_held, is_checked| {
        Some(HowPressed {
            is_held,
            is_checked,
        })
    };
    for (effects, wanted) in [
        (&["read"][..], None),
        (&["reversible"], press(false, false)),
        (&["reversible", "context_change"], press(true, false)),
        (&["context_change"], press(true, false)),
        (&["narrow"], press(true, false)),
        (&["ends"], press(true, false)),
        (&["writes_files"], press(true, false)),
        (&["widen"], press(false, true)),
        (&["widen", "reversible"], press(false, true)),
        (&["widen", "ends"], press(true, true)),
        (&["spend"], press(true, true)),
        (&["destroys"], press(true, true)),
        (&["of_the_future"], None),
        (&["reversible", "of_the_future"], None),
        // A service that says both contradicts itself.
        (&["read", "reversible"], None),
    ] {
        let command = entry("x", "X", effects, json!([]));
        let phone = Phone::with_card(&command, &crate::support::beds("v1", 1));
        assert_eq!(phone.card().run.map(|run| run.press), wanted, "{effects:?}");
    }
    // Without the word that it runs, there's nothing to press.
    let mut silent = entry("x", "X", &["reversible"], json!([]));
    silent["command"]
        .as_object_mut()
        .expect("an object")
        .shift_remove("run");
    let phone = Phone::with_card(&silent, &crate::support::beds("v1", 1));
    assert_eq!(phone.card().run, None);
    assert!(asks(&phone.said).is_empty());
}
