//! What is asked for, and what the phone keeps.

use std::collections::BTreeMap;

use phone_display::*;
use phone_merge::ComputerKey;
use serde_json::{Value, json};

use crate::iphone::{PIN, ROW, phone_with};
use crate::phone::{Computer, Fate, Phone, Store, asks_for, studio, want};
use crate::support::{command, recorded, template, view, words};

fn done() -> Call {
    recorded(
        command(json!({ "command": "ls" })),
        json!({ "exitCode": 0 }),
    )
}

/// A computer that has a view of its own for so many pins, all with the same row.
fn many(count: usize) -> (Vec<String>, Phone) {
    let row = template("tool_row", ROW);
    let pins: Vec<String> = (0..count).map(|nth| format!("tp1:tool{nth}:x:1")).collect();
    let views = pins
        .iter()
        .map(|pin| (pin.clone(), view(1, Some(&row.0), None)));
    let phone = Phone::with(views.collect(), [row].into());
    (pins, phone)
}

fn open(phone: &mut Phone, pins: &[String]) {
    let pins: Vec<&str> = pins.iter().map(String::as_str).collect();
    phone.opens(&pins);
    phone.comes_to_rest();
}

#[test]
fn sixty_four_pins_stand_in_a_question() {
    let (pins, mut phone) = many(150);
    open(&mut phone, &pins);
    let views = phone
        .asked
        .iter()
        .filter(|ask| ask.operation == "display.views");
    let counts: Vec<usize> = views.map(|ask| asks_for(ask).len()).collect();
    assert_eq!(counts, [64, 64, 22]);
    let templates = phone
        .asked
        .iter()
        .filter(|ask| ask.operation == "display.template");
    assert_eq!(templates.count(), 1);
}

#[test]
fn the_next_start_asks_once_what_got_better_and_nothing_else() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.comes_to_rest();
    phone.starts_again();
    phone.event(Event::Answers(studio()));
    phone.opens(&[PIN]);
    phone.comes_to_rest();
    assert_eq!(phone.asked.len(), 1);
    let params: Value = serde_json::from_str(&phone.asked[0].params).unwrap();
    assert_eq!(params, json!({ "pins": [PIN], "held": { PIN: 1 } }));
}

#[test]
fn a_better_card_waits_for_its_templates() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.comes_to_rest();
    let better = template("tool_row", &ROW.replace("Done", "All is well"));
    let computer = phone.computers.get_mut(&studio()).unwrap();
    (computer.views).insert(PIN.into(), view(2, Some(&better.0), None));
    // This computer doesn't have the template that it names.
    phone.opens(&[PIN]);
    phone.comes_to_rest();
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
    assert_eq!(
        words(&phone.card("call").end.as_ref().unwrap().parts),
        "Done"
    );
    assert_eq!(phone.store.views[0].revision, 1);

    let computer = phone.computers.get_mut(&studio()).unwrap();
    computer.templates.extend([better.clone()]);
    phone.opens(&[PIN]);
    phone.comes_to_rest();
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
    assert_eq!(
        words(&phone.card("call").end.as_ref().unwrap().parts),
        "All is well"
    );
    assert_eq!(phone.store.views[0].revision, 2);
    // Nobody names the old one any more.
    let kept: Vec<&String> = phone.store.templates.keys().collect();
    assert_eq!(kept, [&better.0]);
}

#[test]
fn a_lost_connection_asks_again_when_it_is_back() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.away.clear();
    phone.event(Event::Silent(studio()));
    phone.waits(3_600_000);
    assert_eq!(phone.asked.len(), 1);
    phone.event(Event::Answers(studio()));
    assert_eq!(phone.asked.len(), 2);
    phone.comes_to_rest();
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
    assert!(phone.row("call").card.is_some());
}

/// The first computer was asked, and both sessions end together. The second one isn't asked in its last moment.
#[test]
fn when_all_sessions_end_nobody_is_asked_before_the_next_one() {
    let row = template("tool_row", ROW);
    let computer = Computer {
        views: [(PIN.to_owned(), view(1, Some(&row.0), None))].into(),
        templates: [row].into(),
    };
    let laptop = ComputerKey::from("key-of-laptop");
    let computers = [(studio(), computer.clone()), (laptop.clone(), computer)];
    let mut phone = Phone::new(BTreeMap::from(computers), Store::default());
    phone.event(Event::Answers(studio()));
    phone.event(Event::Answers(laptop.clone()));
    phone.opens(&[PIN]);
    phone.opens_at(ChatId("other".into()), laptop.clone(), &[PIN]);
    assert_eq!(phone.asked.len(), 1);
    phone.away.clear();
    phone.event(Event::AllSilent);
    assert_eq!(phone.asked.len(), 1);
    phone.event(Event::Answers(laptop));
    phone.event(Event::Answers(studio()));
    assert_eq!(phone.asked.len(), 2);
}

/// Two computers with a chat each. What one is asked for, the other one isn't.
#[test]
fn two_computers_are_not_asked_for_the_same() {
    let row = template("tool_row", ROW);
    let computer = Computer {
        views: [(PIN.to_owned(), view(1, Some(&row.0), None))].into(),
        templates: [row].into(),
    };
    let laptop = ComputerKey::from("key-of-laptop");
    let computers = [(studio(), computer.clone()), (laptop.clone(), computer)];
    let mut phone = Phone::new(BTreeMap::from(computers), Store::default());
    phone.event(Event::Answers(studio()));
    phone.event(Event::Answers(laptop.clone()));
    phone.opens(&[PIN]);
    phone.opens_at(ChatId("other".into()), laptop, &[PIN]);
    assert_eq!(phone.asked.len(), 1);
    // The first one has failed, so the other one is asked.
    phone.answer(0, Fate::Nothing);
    assert_eq!(phone.asked.len(), 2);
    phone.comes_to_rest();
    assert_eq!(phone.asked.len(), 3);
}

/// All makers together have about fifty views. The store has room for many more, but not for ever more.
#[test]
fn the_longest_unused_views_go() {
    let (pins, mut phone) = many(300);
    open(&mut phone, &pins[..200]);
    open(&mut phone, &pins[200..]);
    phone.event(Event::Closed(crate::phone::chat()));
    assert_eq!(phone.store.views.len(), 256);
    // The last opened chat has all of its views, and their row, too.
    for pin in &pins[200..] {
        let mut kept = phone.store.views.iter();
        assert!(kept.any(|view| *view.pin == **pin), "{pin}");
    }
    assert_eq!(phone.store.templates.len(), 1);
}

#[test]
fn a_full_store_takes_no_card_away() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.store.is_full = true;
    phone.comes_to_rest();
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
    assert!(phone.row("call").card.is_some());
    // What isn't there after all is asked for again.
    phone.event(Event::Closed(crate::phone::chat()));
    phone.opens(&[PIN]);
    phone.comes_to_rest();
    phone.shows_rows(vec![want("call", Some(PIN), done(), true)]);
    assert!(phone.row("call").card.is_some());
}

/// The caller promises to report the end of each question. If it ever forgets one, the pin isn't left alone for good.
#[test]
fn a_question_whose_end_is_never_told_is_given_up() {
    let mut phone = phone_with(template("tool_row", ROW));
    phone.away.clear();
    phone.waits(39_999);
    phone.opens(&[PIN]);
    assert_eq!(phone.asked.len(), 1);
    phone.waits(1);
    phone.opens(&[PIN]);
    assert_eq!(phone.asked.len(), 2);
}
