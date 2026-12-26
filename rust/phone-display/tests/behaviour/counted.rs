//! How much work there is. Counted, because a time says nothing about the phone.

use phone_display::*;
use serde_json::json;

use crate::iphone::{PIN, ROW, phone_with};
use crate::phone::{Phone, want};
use crate::support::{command, recorded, template};

const CALLS: usize = 10_000;

fn call(nth: usize) -> Call {
    command(json!({ "command": format!("step {nth}") }))
}

/// All calls of a long chat, of which twenty are on the screen. The caller may name them all.
fn all(first: usize) -> Vec<Want> {
    let wants = (0..CALLS).map(|nth| {
        let on_screen = (first..first + 20).contains(&nth);
        want(&nth.to_string(), Some(PIN), call(nth), on_screen)
    });
    wants.collect()
}

fn long_chat() -> Phone {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.comes_to_rest();
    phone.shows_rows(all(5_000));
    phone
}

#[test]
fn a_chat_of_ten_thousand_calls_makes_what_the_screen_shows_and_some_around() {
    let mut phone = long_chat();
    // The screen at once, and only a few beside it in the same turn.
    assert_eq!(phone.cards.made(), 28);
    phone.comes_to_rest();
    assert_eq!((phone.cards.made(), phone.shows), (60, 60));
    assert_eq!(phone.most_in_a_turn, 28);
    assert_eq!(phone.cards.checked(), 1);
    // One question for the view, and one for its template.
    assert_eq!(phone.asked.len(), 2);
}

#[test]
fn a_word_of_the_reply_makes_nothing() {
    let mut phone = long_chat();
    phone.comes_to_rest();
    let before = (phone.cards.made(), phone.shows, phone.asked.len());
    for _ in 0..100 {
        phone.shows_rows(phone.screen().wants.clone());
        phone.comes_to_rest();
    }
    assert_eq!((phone.cards.made(), phone.shows, phone.asked.len()), before);
}

#[test]
fn a_record_makes_its_own_row_and_no_other() {
    let mut phone = long_chat();
    phone.comes_to_rest();
    let (made, shows) = (phone.cards.made(), phone.shows);
    let mut wants = all(5_000);
    wants[5_003] = want(
        "5003",
        Some(PIN),
        recorded(call(5_003), json!({ "exitCode": 0 })),
        true,
    );
    // One that is far away costs nothing.
    wants[7] = want(
        "7",
        Some(PIN),
        recorded(call(7), json!({ "exitCode": 0 })),
        false,
    );
    phone.shows_rows(wants);
    phone.comes_to_rest();
    assert_eq!((phone.cards.made(), phone.shows), (made + 1, shows + 1));
}

#[test]
fn moving_by_one_row_makes_one() {
    let mut phone = long_chat();
    phone.comes_to_rest();
    let made = phone.cards.made();
    phone.shows_rows(all(5_001));
    phone.comes_to_rest();
    assert_eq!(phone.cards.made(), made + 1);
}

#[test]
fn an_open_page_is_made_again_only_when_its_call_changes() {
    let mut phone = Phone::of(&crate::support::providers());
    phone.opens(&[]);
    let mut call = crate::stranger::page_call(json!({ "command": "ls" }));
    let views = &phone.computers[&crate::phone::studio()].views;
    let pin = views.keys().find(|pin| pin.contains(":bash:")).unwrap();
    call.pin = Some(pin.as_str().into());
    phone.event(Event::Page(crate::phone::chat(), Some(call.clone().into())));
    phone.comes_to_rest();
    let made = phone.cards.made();
    phone.event(Event::Page(crate::phone::chat(), Some(call.clone().into())));
    assert_eq!(phone.cards.made(), made);
    call.output = Some("more".into());
    phone.event(Event::Page(crate::phone::chat(), Some(call.into())));
    assert_eq!(phone.cards.made(), made + 1);
}
