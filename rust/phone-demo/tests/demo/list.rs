//! Whether the chats of a world hold together, by the rule with which all apps keep the one list of a chat.
//!
//! Only the entries of an answer count, by their versions. So a world can make two mistakes that no look at a single file shows: a
//! version that doesn't rise, and then the app goes on showing what was there before, and an id that comes twice, and then
//! one of the two entries is gone.

use std::collections::BTreeSet;

use occipital_chat_list::{Answer, Entry, Held, Taken, View};
use phone_demo::Player;
use serde_json::{Value, json};

use crate::files::{Folder, call};
use crate::format::Phone;

const MINUTE: i64 = 60_000;

/// Goes through all chats of a world, and through everything that a person can do in it.
fn all_chats_of(folder: &Folder) -> usize {
    let world = folder.world(0).expect("a world without a mistake");
    let watches = world.watches().into_iter();
    let watches = watches.filter_map(|(at, call)| {
        let session = call.strip_prefix("session.chat_watch ")?.to_owned();
        Some((at, session))
    });
    let chats: Vec<(usize, String)> = watches.collect();
    for (at, session) in &chats {
        assert_eq!(*at, 0, "this test only looks at the first computer");
        ends_as_its_list_says(folder, session);
    }
    chats.len()
}

fn ends_as_its_list_says(folder: &Folder, session: &str) {
    let mut phone = Phone::new(folder, 0);
    let chat = json!({"session": session});
    let mut now = MINUTE;
    phone.watches(1, call("session.chat_watch", &chat), now);
    // Each message that has an answer of its own, two more, and everything else that somebody can do in this world. The second one
    // comes while the first one is still being answered.
    let send = format!("session.enqueue_user_message {session}");
    let world = phone.player.world();
    let times = world.answered_times(0, &send).map_or(0, |times| times + 2);
    let others: Vec<String> = world.changed_by(0).map(str::to_owned).collect();
    for number in 1..=times {
        let message = json!({
            "session": session, "text": format!("Message {number}"), "clientMessageId": format!("m-{number}-of-a-person"),
        });
        let send = call("session.enqueue_user_message", &message);
        phone.player.call(0, &send, now).expect("it's taken");
        now += 1_500;
    }
    for other in others.iter().filter(|other| **other != send) {
        let _ = phone.player.call(0, &as_a_call(folder, other), now);
        now += MINUTE;
    }
    now += 10 * MINUTE;
    phone.hears(now);

    let mut held = Held::new();
    let answers = phone.heard[&1].iter().map(answer);
    for (number, answer) in answers.enumerate() {
        let taken = match number {
            0 => held.opened(&answer),
            _ => held.noticed(&answer),
        };
        assert_eq!(taken, Taken::Done, "notice {number} of {session}");
    }
    let opening = open_anew(&mut phone.player, session, now);
    let mut listed: Vec<&Entry> = opening.entries.iter().filter(is_listed).collect();
    assert!(!listed.is_empty(), "{session} has no entry");
    let mut ids = BTreeSet::new();
    for entry in &listed {
        assert!(
            ids.insert(&entry.id),
            "{session}: the id {} comes twice",
            entry.id
        );
    }
    for entry in &listed {
        assert!(
            !entry.place.is_empty(),
            "{session}: {} stands nowhere",
            entry.id
        );
        // With a version that didn't rise, whoever listened still has what was there before.
        let mine = held.entry(&entry.id);
        assert_eq!(
            mine,
            Some(*entry),
            "{session}: the version of {} didn't rise",
            entry.id
        );
    }
    // An app sorts by the place, so the list has to be in that order, too, or a page would turn around when it's opened anew.
    listed.sort_by(|a, b| (&a.place, &a.id).cmp(&(&b.place, &b.id)));
    let runs = held.runs(View::Full);
    assert_eq!(runs.len(), 1, "{session} has a hole");
    let mine = runs[0].entries.iter().copied().filter(is_listed);
    assert_eq!(
        mine.collect::<Vec<_>>(),
        listed,
        "{session}: something is left over"
    );
    let in_order = opening.entries.iter().filter(is_listed);
    assert_eq!(
        in_order.collect::<Vec<_>>(),
        listed,
        "{session}: the order of the list"
    );
}

/// The chat's own state isn't in the list.
fn is_listed(entry: &&Entry) -> bool {
    entry.id != "chat"
}

fn answer(body: &Value) -> Answer {
    serde_json::from_value(body.clone()).expect("an answer of Chat Views")
}

/// What somebody gets who opens the chat now.
fn open_anew(player: &mut Player, session: &str, now: i64) -> Answer {
    let read = call("session.chat_read", &json!({"session": session}));
    let body = player.call(0, &read, now).expect("the chat can be read");
    let body: Value = serde_json::from_slice(&body).expect("it's JSON");
    answer(&body["result"])
}

/// A call from the way in which the index writes it.
fn as_a_call(folder: &Folder, written: &str) -> phone_core::Call {
    let Some((operation, thing)) = written.split_once(' ') else {
        return call(written, &json!({}));
    };
    let names = &folder.json("index.json")["names"];
    let name = names[operation].as_str().expect("it names a thing");
    call(operation, &json!({name: thing}))
}

#[test]
fn a_chat_that_was_listened_to_is_the_one_in_its_list() {
    assert_eq!(all_chats_of(&Folder::read("alfonso")), 3);
}

fn fails_with(what: &str, breaks: impl FnOnce(&mut Folder)) {
    let mut folder = Folder::read("alfonso");
    breaks(&mut folder);
    let failed = std::panic::catch_unwind(|| all_chats_of(&folder)).expect_err("a mistake");
    let said = failed.downcast_ref::<String>().expect("a sentence");
    assert!(said.contains(what), "{said}");
}

#[test]
fn a_version_that_does_not_rise_shows() {
    fails_with("the version of juniper-reply-1 didn't rise", |folder| {
        let mut entry = folder.json("chats/juniper/reply-1.json");
        entry["rev"] = json!(1);
        folder.put("chats/juniper/reply-1.json", entry.to_string());
    });
}

#[test]
fn an_id_that_comes_twice_shows() {
    fails_with("the id juniper-reply-1 comes twice", |folder| {
        let mut entry = folder.json("chats/juniper/reply-2.json");
        entry["id"] = json!("juniper-reply-1");
        folder.put("chats/juniper/reply-2.json", entry.to_string());
    });
}
