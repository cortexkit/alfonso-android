//! The messages of modules that have a view.

use std::sync::Arc;

use phone_display::*;
use serde_json::{Value, json};

use crate::phone::{Phone, chat, makers, want};
use crate::support::{Set, digest_of, providers, words};

const CALL: &str = "nv1:colliculus:call:1";

fn sample(file: &str) -> Value {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/call-card-v1");
    let bytes = std::fs::read(format!("{folder}/{file}.json")).unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn data(file: &str) -> Value {
    let request = sample(file);
    let body = &request["arguments"]["body"];
    assert_eq!(body["view"], "call:1");
    body["data"].clone()
}

fn notice(data: Value) -> Call {
    Call {
        is_notice: true,
        input: Some(Arc::new(data)),
        ..Call::default()
    }
}

/// A recorded view of a module's messages, and two messages with it.
pub fn set() -> Set {
    let answer = &sample("tool_views")["answer"]["views"][CALL];
    let mut set = Set::default();
    let mut view = json!({ "provider": "colliculus", "templateRevision": 1 });
    for side in ["row", "page"] {
        let template = &answer["template"][side];
        let digest = digest_of(template);
        let body = json!({ "result": { "template": template } });
        view[side] = json!(digest);
        (set.templates).insert(digest, serde_json::to_vec(&body).unwrap());
    }
    set.views.insert(CALL.into(), view);
    for (name, file) in [
        ("camera", "display_write_gpt_live_camera"),
        ("long", "display_write_long_call"),
    ] {
        let call = notice(data(file));
        set.calls.push((name.into(), Some(CALL.into()), call));
    }
    set
}

fn shows(phone: &mut Phone, pin: &str, data: &Value) {
    phone.shows_rows(vec![want("m4", Some(pin), notice(data.clone()), true)]);
    phone.comes_to_rest();
}

#[test]
fn a_recorded_message_has_its_makers_row_and_page() {
    let data = data("display_write_gpt_live_camera");
    let mut phone = Phone::of(&set());
    phone.opens(&[CALL]);
    shows(&mut phone, CALL, &data);
    let card = makers(phone.row("m4"));
    assert_eq!(
        (card.sign, &*card.title, &*card.detail),
        (ToolSign::Message, "Call", "45.3 s")
    );
    let call = PageCall {
        name: "m4".into(),
        pin: Some(CALL.into()),
        call: Arc::new(notice(data)),
        ..crate::stranger::page_call(json!({}))
    };
    phone.event(Event::Page(chat(), Some(call.into())));
    phone.comes_to_rest();
    let Some(Page::Card(page)) = &phone.screen().page else {
        panic!("{:?}", phone.screen().page);
    };
    assert!(words(&page.parts).contains("You: Is the release ready?"));
}

/// The message stands in the chat before its record, or without it. The card comes into the height that is there.
#[test]
fn a_record_that_comes_late_gives_the_message_its_card() {
    let mut phone = Phone::of(&set());
    phone.opens(&[CALL]);
    phone.comes_to_rest();
    let mut message = notice(Value::Null);
    (message.input, message.plain_below) = (None, 2);
    phone.shows_rows(vec![want("m4", None, message.clone(), true)]);
    phone.comes_to_rest();
    assert_eq!(phone.row("m4").card, None);
    let before = phone.row("m4").form;
    message.input = Some(Arc::new(data("display_write_gpt_live_camera")));
    phone.shows_rows(vec![want("m4", Some(CALL), message, true)]);
    phone.comes_to_rest();
    let row = phone.row("m4");
    assert_eq!((makers(row).title.as_str(), row.form), ("Call", before));
}

#[test]
fn a_notice_of_another_module_has_its_makers_card() {
    let pin = "nv1:aft:bash_finished:1";
    let mut phone = Phone::of(&providers());
    phone.opens(&[pin]);
    phone.comes_to_rest();
    let data = json!({
        "kind": "finished", "command": "cargo test", "status": "completed", "exit_code": 0, "duration_ms": 65_000,
    });
    shows(&mut phone, pin, &data);
    let row = phone.row("m4");
    let card = makers(row);
    assert_eq!(
        (&*card.title, row.form.below),
        ("cargo test", Below::Lines { count: 1 })
    );
    assert_eq!(words(card.below.as_ref().unwrap()), "Finished · 1 min");
}
