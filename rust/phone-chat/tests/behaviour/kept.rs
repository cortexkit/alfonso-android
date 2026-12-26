//! What is kept of a chat, and where a page opens.

use alfonso_chat::chat_levels::Level;
use phone_chat::{Aim, Change, Event, Goal, Order, Place, Ready, Says, Shows};

use crate::phone::{PAGE, Phone, STUDIO, address};
use crate::reading::{asked, with};
use crate::world::World;
use phone_chat::fakes::{Chat, Computer};

#[test]
fn a_chat_is_kept_every_half_minute_while_it_changes_and_when_it_is_left() {
    let mut world = with(6);
    world.open(Aim::Usual);
    world.run(29_000);
    assert!(world.phone.kept.is_empty());
    world.run(2_000);
    let key = world.studio().chat().key.clone();
    let first = world.phone.kept[&key].clone();
    assert_eq!(first.0, Some(STUDIO));
    world.run(100_000);
    assert_eq!(world.phone.kept[&key], first);
    world.write(|chat| chat.person("w7"));
    world.run(1_000);
    world.give(Event::Back);
    let second = world.phone.kept[&key].clone();
    assert_ne!(second, first);
    world.give(Event::Front);
    world.write(|chat| chat.rest());
    world.write(|chat| chat.person("w8"));
    world.run(1_000);
    world.give(Event::Left);
    assert_ne!(world.phone.kept[&key], second);
}

#[test]
fn a_kept_chat_shows_without_a_connection_and_then_brings_only_what_is_new() {
    let mut world = with(200);
    world.open(Aim::Usual);
    world.run(1_000);
    while world.phone.screen.rows.len() < 120 {
        world.sees(0, 10, false);
        world.run(1_000);
    }
    let all = world.phone.text();
    world.give(Event::Left);
    world.run(20_000);
    world.disconnect(STUDIO);
    let kept = std::mem::take(&mut world.phone.kept);
    let now = world.phone.now;
    world.phone = Phone::new();
    (world.phone.kept, world.phone.now) = (kept, now);
    world.open(Aim::Usual);
    let batch = world.phone.fetch_one().expect("a page");
    assert!(batch.is_new && batch.has_more);
    assert_eq!(batch.changes.len(), 60, "about two screens first");
    assert_eq!(batch.facts.shows, Shows::Chat);
    assert_eq!(batch.opens.map(|opens| opens.at), Some(Place::End));
    let Change::Put { row, .. } = batch.changes.last().unwrap() else {
        panic!()
    };
    assert_eq!(crate::phone::line(row), "said: w200", "from the end on");
    world.phone.fetch();
    assert_eq!(world.phone.text(), all);
    world.write(|chat| chat.person("w201"));
    asked(&mut world);
    world.connect(STUDIO);
    world.run(1_000);
    assert_eq!(
        world.phone.text()[all.len()..],
        ["person: w201", "now "],
        "with the line that says that it works"
    );
    let [(operation, params)] = &world.asked[..] else {
        panic!("{:?}", world.asked);
    };
    assert_eq!(operation, "session.chat_watch");
    assert!(params["after"].is_u64(), "it goes on from what was kept");
}

#[test]
fn bytes_that_cant_be_used_read_as_nothing_kept() {
    let mut world = with(6);
    world.open(Aim::Usual);
    world.run(40_000);
    let key = world.studio().chat().key.clone();
    let (from, bytes) = world.phone.kept[&key].clone();
    let text = String::from_utf8(bytes.clone()).unwrap();
    for bytes in [
        text.replacen("\"version\":\"", "\"version\":\"0", 1)
            .into_bytes(),
        b"{}".to_vec(),
        Vec::new(),
        bytes[..200].to_vec(),
    ] {
        let mut phone = Phone::new();
        phone.kept.insert(key.clone(), (from, bytes));
        phone.open(address(STUDIO, &key), Aim::Usual);
        phone.fetch();
        assert_eq!(phone.text(), [""; 0]);
        assert_eq!(phone.screen.facts.shows, Shows::Nothing);
    }
}

#[test]
fn a_long_chat_is_kept_in_half_a_megabyte() {
    let mut chat = Chat::new("ses", "one");
    let long = "word ".repeat(1_000);
    chat.fill(230, || long.clone());
    let mut world = World::new(Computer::with(chat));
    world.open(Aim::Usual);
    world.run(2_000);
    while world.phone.chats.entries() < 200 {
        world.sees(0, 5, false);
        world.run(2_000);
    }
    world.give(Event::Back);
    let bytes = &world.phone.kept.values().next().unwrap().1;
    assert!(bytes.len() < 512 * 1024, "{}", bytes.len());
    assert!(bytes.len() > 80 * long.len(), "{}", bytes.len());
    // The newest part of it, without a hole.
    let mut phone = Phone::new();
    let key = world.studio().chat().key.clone();
    phone.kept = world.phone.kept.clone();
    phone.open(address(STUDIO, &key), Aim::Usual);
    phone.fetch();
    let last = world.phone.screen.rows.last().expect("a row");
    assert_eq!(phone.screen.rows.last().expect("a row").key, last.key);
    assert_eq!(phone.screen.facts.below, phone_chat::Edge::Whole);
}

/// What is made on the store's thread has to be able to get to the loop's.
#[test]
fn a_ready_page_can_go_to_another_thread() {
    fn goes<T: Send>() {}
    goes::<Ready>();
    goes::<phone_chat::Recipe>();
    goes::<phone_chat::Chats>();
}

fn aim(message: &str) -> Aim {
    Aim::At {
        goal: Goal::Message {
            message: message.into(),
        },
        sent: None,
    }
}

fn opened(world: &World) -> (Place, bool) {
    let opens = world.phone.screen.opened.last().expect("a place");
    (opens.at.clone(), opens.has_news_below)
}

/// Leaves the page at the row with this number, for so long, and opens it again.
fn leave_at(world: &mut World, row: usize, is_at_end: bool, away: i64, aim: Aim) -> Place {
    world.open(Aim::Usual);
    world.run(1_000);
    let key = world.phone.screen.rows[row].key.clone();
    world.sees(row, row + 5, is_at_end);
    world.run(1_000);
    world.give(Event::Left);
    world.run(away);
    world.open(aim);
    world.phone.fetch();
    Place::Row { key, offset: 7 }
}

#[test]
fn a_page_opens_where_the_person_left_it_for_an_hour() {
    for away in [5_000, 100_000, 3_590_000] {
        let mut world = with(200);
        let place = leave_at(&mut world, 20, false, away, Aim::Usual);
        assert_eq!(opened(&world), (place.clone(), false), "away for {away}");
        // Whoever leaves it again without having moved it finds it there again, also when more has come.
        world.give(Event::Left);
        world.write(|chat| chat.person("w201"));
        world.run(10_000);
        world.open(Aim::Usual);
        world.phone.fetch();
        assert_eq!(opened(&world), (place, true), "it says that there is more");
    }
    let mut world = with(200);
    leave_at(&mut world, 20, false, 3_610_000, Aim::Usual);
    assert_eq!(opened(&world), (Place::End, false));
    let mut world = with(200);
    leave_at(&mut world, 24, true, 5_000, Aim::Usual);
    assert_eq!(opened(&world), (Place::End, false), "it was at the end");
    let mut world = with(200);
    leave_at(&mut world, 20, false, 5_000, Aim::End);
    assert_eq!(
        opened(&world),
        (Place::End, false),
        "the person has just sent something"
    );
}

#[test]
fn news_below_the_old_place_are_told_and_the_page_stays() {
    let mut world = with(200);
    world.open(Aim::Usual);
    world.run(1_000);
    let key = world.phone.screen.rows[20].key.clone();
    world.sees(20, 25, false);
    world.give(Event::Left);
    world.write(|chat| chat.person("w201"));
    world.run(10_000);
    world.open(Aim::Usual);
    world.phone.fetch();
    assert_eq!(opened(&world), (Place::Row { key, offset: 7 }, true));
    assert_eq!(world.phone.screen.opened.len(), 1);
    // The first rows that come are those around the place.
    world.run(5_000);
    assert_eq!(world.phone.screen.opened.len(), 1);
}

#[test]
fn a_page_that_the_screen_has_lost_opens_where_it_was() {
    let mut world = with(200);
    world.open(Aim::Usual);
    world.run(1_000);
    let key = world.phone.screen.rows[20].key.clone();
    world.sees(20, 25, false);
    world.run(1_000);
    world.give(Event::Lost(PAGE.into()));
    world.phone.fetch();
    assert_eq!(opened(&world), (Place::Row { key, offset: 7 }, false));
}

#[test]
fn a_tapped_alert_leads_to_its_message_also_when_it_comes_a_moment_later() {
    let mut world = with(200);
    world.open(Aim::Usual);
    world.run(1_000);
    world.give(Event::Left);
    world.run(30_000);
    let id = world.write(|chat| chat.person("w201"));
    world.open(aim(&id));
    world.phone.fetch();
    assert_eq!(opened(&world).0, Place::End);
    world.run(1_000);
    let place = |world: &World, text: &str| {
        let at = world
            .phone
            .text()
            .iter()
            .position(|row| row == text)
            .unwrap();
        Place::Row {
            key: world.phone.screen.rows[at].key.clone(),
            offset: 0,
        }
    };
    assert_eq!(opened(&world).0, place(&world, "person: w201"));
    assert_eq!(world.phone.screen.opened.len(), 2);
    // One that is there already is opened at once, and beats the place where the person was.
    leave_at(&mut world, 20, false, 5_000, aim("m190"));
    assert_eq!(world.phone.screen.opened.len(), 1);
    assert_eq!(opened(&world).0, place(&world, "said: w190"));
    // One from far back is read, and then the page goes there.
    leave_at(&mut world, 20, false, 5_000, aim("m3"));
    world.run(2_000);
    assert_eq!(opened(&world).0, place(&world, "person: w3"));
}

#[test]
fn a_page_that_the_person_has_moved_doesnt_go_to_the_message_any_more() {
    let mut world = with(200);
    world.open(Aim::Usual);
    world.run(1_000);
    world.give(Event::Left);
    world.run(30_000);
    let id = world.write(|chat| chat.person("w201"));
    world.open(aim(&id));
    world.phone.fetch();
    world.sees(3, 8, false);
    world.run(2_000);
    assert_eq!(world.phone.screen.opened.len(), 1);
}

#[test]
fn stretches_stay_as_the_person_left_them() {
    let mut chat = Chat::new("ses", "one");
    for nth in 0..12 {
        chat.person(&format!("w{nth}"));
        for call in 0..3 {
            chat.call(&format!("{call}.rs"));
        }
        chat.rest();
    }
    let mut world = World::new(Computer::with(chat));
    let key = world.studio().chat().key.clone();
    let open = |world: &mut World| {
        world.give(Event::Open {
            page: PAGE.into(),
            at: Some(address(STUDIO, &key)),
            level: Level::Activity,
            aim: Aim::Usual,
        });
    };
    open(&mut world);
    world.run(2_000);
    let line = world
        .phone
        .screen
        .rows
        .iter()
        .rfind(|row| matches!(row.says, Says::Stretch(_)))
        .unwrap();
    let line = line.key.clone();
    world.give(Event::Folds {
        page: PAGE.into(),
        key: line.clone(),
        open: true,
    });
    world.phone.fetch();
    let text = world.phone.text();
    assert_eq!(
        text.iter().filter(|row| row.starts_with("call: ")).count(),
        3
    );
    for away in [5_000, 60_000] {
        world.give(Event::Left);
        world.run(away);
        open(&mut world);
        world.phone.fetch();
        assert_eq!(world.phone.text(), text, "away for {away}");
        world.run(2_000);
        assert_eq!(world.phone.text(), text);
    }
}

/// The chat goes to another session while nobody looks at its page, or before its kept copy was read.
#[test]
fn a_page_that_was_left_begins_anew_when_its_chat_has_moved_meanwhile() {
    let mut world = with(6);
    world.open(Aim::Usual);
    world.run(1_000);
    world.give(Event::Left);
    let key = world.studio().chat().key.clone();
    let chat = world.studio().chats.remove(&key).unwrap();
    let chat = chat.moved_to("ses", "two");
    let new = chat.key.clone();
    world.studio().chats.insert(new.clone(), chat);
    world.give(Event::Moved {
        page: PAGE.into(),
        at: Some(address(STUDIO, &new)),
    });
    world.run(1_000);
    world.phone.loads = false;
    world.open(Aim::Usual);
    world.give(Event::Left);
    world.phone.waiting.clear();
    world.phone.loads = true;
    world.open(Aim::Usual);
    world.run(1_000);
    assert_eq!(world.phone.text().len(), 6);
}

#[test]
fn a_copy_that_comes_too_late_is_thrown_away() {
    let mut world = with(6);
    world.open(Aim::Usual);
    world.run(40_000);
    world.give(Event::Left);
    world.run(20_000);
    let kept = std::mem::take(&mut world.phone.kept);
    let now = world.phone.now;
    world.disconnect(STUDIO);
    world.phone = Phone::new();
    (world.phone.kept, world.phone.now) = (kept, now);
    world.connect(STUDIO);
    world.phone.loads = false;
    world.open(Aim::Usual);
    world.run(1_000);
    let late = world.phone.waiting.pop().unwrap();
    assert!(matches!(late, Order::Load { .. }));
    // The chat has gone elsewhere before the disk has answered.
    let key = world.studio().chat().key.clone();
    let chat = world
        .studio()
        .chats
        .remove(&key)
        .unwrap()
        .moved_to("ses", "two");
    let new = chat.key.clone();
    world
        .studio()
        .runners
        .insert(new.clone(), "thalamus-harness".into());
    world.studio().chats.insert(new.clone(), chat);
    world.give(Event::Moved {
        page: PAGE.into(),
        at: Some(address(STUDIO, &new)),
    });
    let orders = world.phone.load(late);
    world.carry(orders);
    world.phone.fetch();
    assert_eq!(world.phone.text(), [""; 0]);
    let next = world.phone.waiting.pop().unwrap();
    let orders = world.phone.load(next);
    world.carry(orders);
    world.run(1_000);
    assert_eq!(world.phone.text().len(), 6);
}
