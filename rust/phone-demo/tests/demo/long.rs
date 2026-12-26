//! The world to measure in, with the real core in front of it.

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::Path;

use occipital_chat_list::{Answer, Entry, Held, Stretch, Taken, View as Entries};
use phone_core::phone_chat::{Aim, Says, Shows};
use phone_core::{Kind, OpenChat, OpenPage, Reach, View};
use phone_demo::{Diary, Player, Way};
use serde_json::{Value, json};

use crate::app::App;
use crate::files::call;

const SECOND: i64 = 1_000;
const NOW: i64 = 1_900_000_000_000;

fn open() -> App {
    let mut app = App::open(Player::test_world(Way::Long), 0);
    app.run_until(3 * SECOND);
    app
}

fn opens_the_chat(app: &mut App, name: &str) {
    let fonso = app.home_by_name()[name].fonso.clone();
    let aim = Aim::Usual;
    app.command(None, Kind::Open(OpenPage::Chat(OpenChat { fonso, aim })));
    app.run_until(app.now() + 2 * SECOND);
    assert_eq!(app.chat_facts.shows, Shows::Chat, "{name}");
}

fn read(player: &mut Player, params: Value) -> Answer {
    let session = "ses_".to_owned() + &session();
    let mut all = json!({"session": session, "harness": "broca", "view": "full", "count": 200});
    for (name, value) in params.as_object().expect("an object") {
        all[name] = value.clone();
    }
    let body = player.call(0, &call("session.chat_read", &all), 0);
    serde_json::from_slice(&body.expect("the computer offers it")).expect("an answer")
}

/// The one of the long chat.
fn session() -> String {
    use sha2::{Digest as _, Sha256};
    let bytes = Sha256::digest("session/Amber");
    let all: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    all[..20].to_owned()
}

#[test]
fn thirty_fonsos_with_a_board_a_chat_and_a_sentence() {
    let mut app = open();
    assert_eq!(app.home.len(), 30);
    assert!((app.home.iter()).all(|row| row.reach == Some(Reach::Answering)));
    let sentences: BTreeSet<_> = app
        .home
        .iter()
        .map(|row| format!("{:?}", row.speech))
        .collect();
    assert_eq!(sentences.len(), 30);
    for name in ["Birk", "Heron", "Amber"] {
        opens_the_chat(&mut app, name);
        assert!(app.said().len() > 3, "{name}: {:?}", app.said());
        let fonso = app.home_by_name()[name].fonso.clone();
        app.command(None, Kind::Show(View::Fonso(fonso)));
        app.run_until(app.now() + 2 * SECOND);
        let board = &app.fonso.as_ref().expect("the page is there").board;
        assert_eq!((board.trouble, board.unreadable_lanes), (None, 0));
        assert!(!app.lanes.is_empty(), "{name}");
    }
    let notes = app.notes.lock().expect("nobody panics with it");
    let unreadable = |note: &&phone_core::Note| matches!(note, phone_core::Note::Unreadable { .. });
    assert_eq!(notes.iter().find(unreadable), None);
    println!("not offered: {:#?}", app.player.not_offered());
}

/// Page by page from the end to the beginning, each message is there once and each text is another one.
#[test]
fn ten_thousand_messages_can_be_read_to_the_first() {
    let mut player = Player::test_world(Way::Long);
    let mut texts = HashSet::new();
    let (mut entries, mut messages, mut bytes, mut before) = (0, BTreeSet::new(), 0, json!(null));
    loop {
        let params = if before.is_null() {
            json!({})
        } else {
            json!({"before": before})
        };
        let page = read(&mut player, params);
        for entry in page.entries.iter().filter(|entry| entry.id != "chat") {
            entries += 1;
            messages.extend(entry.ordinal);
            bytes += serde_json::to_string(entry).expect("JSON").len();
            if let Some(text) = entry.text() {
                assert!(texts.insert(text.to_owned()), "twice: {text}");
            }
        }
        match &page.stretches[0].from {
            Some(from) => before = from.as_str().into(),
            None => break,
        }
    }
    println!("{entries} entries, {bytes} bytes");
    assert_eq!(
        (messages.len(), messages.first(), entries),
        (10_000, Some(&1), 12_000)
    );
}

/// Whoever reads around a place, and then up and down from there, has the same as whoever reads page by page.
#[test]
fn the_shared_rule_takes_every_piece() {
    let mut player = Player::test_world(Way::Long);
    let mut held = Held::new();
    let newest = read(&mut player, json!({"count": 30}));
    assert_eq!(newest.entries.len(), 31, "with the chat's own state");
    assert_eq!(held.opened(&newest), Taken::Done);
    let around = read(&mut player, json!({"around": "m5000", "count": 40}));
    let is_it = |entry: &&Entry| entry.message.as_deref() == Some("m5000");
    assert!(around.entries.iter().any(|entry| is_it(&entry)));
    let Stretch { from, before, .. } = around.stretches[0].clone();
    let above = read(&mut player, json!({"before": from, "count": 10}));
    let below = read(&mut player, json!({"after": before, "count": 10}));
    assert_eq!((above.entries.len(), below.entries.len()), (10, 10));
    for piece in [&around, &above, &below] {
        assert_eq!(held.read(piece, held.openings()), Taken::Done);
    }
    let runs = held.runs(Entries::Full);
    let lengths: Vec<usize> = runs.iter().map(|run| run.entries.len()).collect();
    assert_eq!(
        lengths.len(),
        2,
        "one around the place, and one at the end: {lengths:?}"
    );
    assert_eq!(lengths[0], 60);
    let last = read(&mut player, json!({"after": "0000009999.00000"}));
    assert_eq!(last.stretches[0].before, None);
    assert_eq!(
        last.entries.len(),
        3,
        "two messages and the chat's own state"
    );
    let named = read(
        &mut player,
        json!({"ids": ["m1#k0", "m1#k9", "m10001#k0", "chat"]}),
    );
    assert_eq!((named.entries.len(), named.never_seen.len()), (2, 2));
}

#[test]
fn each_reply_comes_word_by_word_and_whole() {
    let mut app = open();
    assert!(!app.player.plays("long", app.now()), "no chat is open");
    opens_the_chat(&mut app, "Amber");
    for (name, end) in [
        ("quick", "The draft is ready to share"),
        ("tools", "for clear weather"),
        ("long", "around the same finish time"),
        ("correction", "in full"),
    ] {
        let before = app.said().len();
        assert!(app.player.plays(name, app.now()), "{name}");
        assert!(!app.player.plays(name, app.now()), "two at once");
        let mut grew = BTreeSet::new();
        for _ in 0..110 {
            app.run_until(app.now() + 100);
            if let Some((false, text)) = app.said().last() {
                grew.insert(text.len());
            }
        }
        assert!(grew.len() >= 5, "{name} came in {} steps", grew.len());
        let said = app.said();
        assert!(said.len() >= before + 2, "{name}");
        let (by_person, last) = said.last().expect("a reply");
        assert!(!by_person && last.contains(end), "{name}: {last}");
        assert!(!app.chat_facts.works, "{name}");
    }
    assert!(
        !app.player.plays("slow", app.now()),
        "there's no such reply"
    );
}

/// Otherwise nobody could tell a chat that the phone has kept from one that it has to read.
#[test]
fn a_chat_that_the_phone_does_not_have_takes_its_way_from_the_computer() {
    let mut app = open();
    let fonso = app.home_by_name()["Amber"].fonso.clone();
    let aim = Aim::Usual;
    app.command(None, Kind::Open(OpenPage::Chat(OpenChat { fonso, aim })));
    app.run_until(app.now() + 140);
    assert!(app.chat.is_empty(), "{:?}", app.said());
    app.run_until(app.now() + 100);
    assert!(!app.chat.is_empty());
}

#[test]
fn a_stopped_reply_is_over_at_once() {
    let mut app = open();
    opens_the_chat(&mut app, "Amber");
    assert!(app.player.plays("long", app.now()));
    app.run_until(app.now() + SECOND);
    assert!(app.chat_facts.works);
    assert!(app.player.plays("stop", app.now()));
    app.run_until(app.now() + SECOND);
    assert!(!app.chat_facts.works);
    let last = app.said().pop().expect("a reply").1;
    assert!(last.contains("around the same finish time"), "{last}");
}

/// The app is ended and started anew. The computer still has what was said, under the same versions, and tells only what is new.
#[test]
fn the_world_goes_on_after_the_app_has_ended() {
    let file =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("long-world-{}", std::process::id()));
    let _ = fs::remove_file(&file);
    let mut app = App::open(Player::long(Diary::open(file.clone(), NOW), NOW), 0);
    app.run_until(3 * SECOND);
    opens_the_chat(&mut app, "Amber");
    let held = read(&mut app.player, json!({}));
    assert!(app.player.plays("tools", app.now()));
    app.run_until(app.now() + 12 * SECOND);
    let whole = read(&mut app.player, json!({}));
    drop(app);

    let later = NOW + 3_600 * SECOND;
    let mut again = Player::long(Diary::open(file.clone(), later), later);
    let _ = fs::remove_file(&file);
    let mut now = read(&mut again, json!({}));
    now.at_ms = whole.at_ms;
    assert_eq!(now, whole);
    assert!(whole.as_of > held.as_of);
    assert_eq!(whole.log, held.log);
}

/// A phone that rests asks nothing, and hears only that its watches still stand.
#[test]
fn nothing_happens_while_nobody_does_anything() {
    let mut app = open();
    opens_the_chat(&mut app, "Amber");
    app.run_until(app.now() + 30 * SECOND);
    let (orders, reports) = (app.taken.len(), app.arrived.borrow().len());
    let (rows, facts) = (app.chat.clone(), app.chat_facts.clone());
    app.run_until(app.now() + 60 * SECOND);
    assert_eq!(app.taken.len(), orders, "{:?}", &app.taken[orders..]);
    let signs = app.arrived.borrow().len() - reports;
    assert!((3..=4).contains(&signs), "{signs} reports");
    assert!(app.chat == rows && app.chat_facts == facts);
}

/// Every sort of row that the mix is meant to have.
#[test]
fn the_chat_has_words_and_work() {
    let mut app = open();
    opens_the_chat(&mut app, "Amber");
    let kinds: BTreeSet<String> = (app.chat.iter())
        .map(|row| {
            let whole = format!("{:?}", row.says);
            whole
                .split(['(', ' ', '{'])
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    println!("{} rows: {kinds:?}, {:?}", app.chat.len(), app.chat_facts);
    assert!(
        app.chat
            .iter()
            .any(|row| matches!(row.says, Says::Person(_)))
    );
    assert!(
        app.chat
            .iter()
            .any(|row| matches!(row.says, Says::Words(_)))
    );
}

#[test]
#[ignore = "says how long the world takes, for whoever changes it"]
fn how_long_it_takes() {
    let median = |what: &mut dyn FnMut()| {
        let mut all: Vec<_> = (0..15)
            .map(|_| {
                let before = std::time::Instant::now();
                what();
                before.elapsed()
            })
            .collect();
        all.sort_unstable();
        all[7]
    };
    println!(
        "the world: {:?}",
        median(&mut || drop(Player::test_world(Way::Long)))
    );
    let mut player = Player::test_world(Way::Long);
    println!(
        "a page of 30: {:?}",
        median(&mut || drop(read(
            &mut player,
            json!({"before": "0000005000.00000", "count": 30})
        )))
    );
    println!(
        "the pictures: {:?}",
        median(&mut || drop(player.call(0, &call("agent.avatar_read", &json!({})), 0)))
    );
}
