//! The person's own messages among the rows, from the tap to their place in the chat.

use alfonso_chat::chat_levels::Level;
use chat_outbox::{FileId, MessageId, State, Why};
use phone_chat::fakes::{Chat, Computer};
use phone_chat::{
    Aim, Change, Event, File, FileKey, FileOpens, OnRefused, Own, Person, Says, Stands,
};

use crate::phone::{PAGE, STUDIO, WORKSHOP, address, everything};
use crate::world::World;

fn world(chat: impl FnOnce(&mut Chat)) -> World {
    let mut its = Chat::new("ses", "one");
    chat(&mut its);
    let mut world = World::new(Computer::with(its));
    let key = world.studio().chat().key.clone();
    world.lives(STUDIO, &key);
    world.open(Aim::Usual);
    world.run(1_000);
    world
}

fn asks_and_answers(chat: &mut Chat) {
    chat.person("w1");
    chat.words("w2");
    chat.rest();
}

fn rows(world: &World) -> Vec<String> {
    world.phone.text()
}

/// The changes of the last batches, as their kinds and keys.
fn changes(world: &World, since: usize) -> Vec<String> {
    let batches = world.phone.screen.batches[since..].iter();
    let change = |change: &Change| match change {
        Change::Put { row, was, .. } => format!("put {} for {was:?}", row.key),
        Change::Replace { row } => format!("replace {}", row.key),
        Change::Remove { key } => format!("remove {key}"),
        Change::Words { key, .. } | Change::Typed { key, .. } => format!("words {key}"),
        Change::Beside { row } => format!("beside {}", row.key),
    };
    let all = batches.flat_map(|batch| batch.changes.iter().map(change));
    all.filter(|change| !change.contains("now")).collect()
}

/// The keys of the rows of the person's messages, from this row on.
fn keys(world: &World, from: usize) -> Vec<String> {
    let rows = world.phone.screen.rows[from..].iter();
    rows.map(|row| row.key.to_string()).collect()
}

fn count(world: &World, operation: &str) -> usize {
    let asked = world.asked.iter();
    asked.filter(|(asked, _)| asked == operation).count()
}

#[test]
fn a_message_stands_there_from_the_tap_to_its_place_in_the_chat() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    world.phone.fetch();
    assert_eq!(rows(&world), ["person: w1", "said: w2", "own: w3 …"]);
    let key = keys(&world, 2);
    world.run(500);
    assert_eq!(rows(&world)[2], "own: w3 (taken)");
    let since = world.phone.screen.batches.len();
    world.write(Chat::takes_the_next);
    world.run(500);
    assert_eq!(rows(&world)[2], "person: w3");
    // The row stays from the tap to the end, and only says something else.
    let replaced = format!("replace {}", key[0]);
    let changes = changes(&world, since);
    assert!(
        changes.iter().all(|change| *change == replaced),
        "{changes:?}"
    );
    assert_eq!(keys(&world, 2)[0], key[0]);
    assert!(
        world.phone.sender.messages(PAGE).is_empty(),
        "the outbox knows it"
    );
}

#[test]
fn what_waits_stands_below_everything_in_the_order_of_sending() {
    let mut world = world(|chat| {
        chat.person("w1");
        chat.words("w2 ");
    });
    world.send("one", "w3");
    world.send("two", "w4");
    world.run(500);
    world.write(|chat| chat.words("w5 "));
    world.write(|chat| chat.call("a.rs"));
    world.write(Chat::store_step);
    world.write(|chat| chat.words("w6 "));
    world.run(1_000);
    let below = |world: &World| rows(world)[3..].to_vec();
    assert_eq!(
        below(&world),
        ["said: w6 …", "own: w3 (taken)", "own: w4 (taken)", "now "]
    );
    // The run takes the first one after this step.
    world.write(Chat::takes_the_next);
    world.write(|chat| chat.words("w7 "));
    world.run(1_000);
    assert_eq!(
        below(&world),
        [
            "said: w6",
            "person: w3",
            "said: w7 …",
            "own: w4 (taken)",
            "now "
        ]
    );
}

#[test]
fn the_first_batch_of_a_kept_chat_has_them() {
    let mut world = world(asks_and_answers);
    world.disconnect(STUDIO);
    world.send("one", "w3");
    world.give(Event::Left);
    let kept = std::mem::take(&mut world.phone.kept);
    let disk = std::mem::take(&mut world.phone.sender.disk);
    let now = world.phone.now;
    world.phone = crate::phone::Phone::new();
    world.phone.now = now;
    world.phone.kept = kept;
    world.phone.sender = crate::sender::Sender::new(disk, now.steady, now.real);
    world.tell_own();
    world.open(Aim::Usual);
    let first = world.phone.fetch_one().expect("a batch");
    assert!(first.is_new);
    let says: Vec<bool> = (first.changes.iter())
        .map(|change| matches!(change, Change::Put { row, .. } if matches!(row.says, Says::Own(_))))
        .collect();
    assert_eq!(says, [false, false, true]);
}

#[test]
fn a_refused_message_stays_with_its_words_until_the_person_decides_and_then_goes_on_all_devices() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    world.run(500);
    let key = keys(&world, 2);
    world.write(Chat::gives_up);
    world.run(500);
    assert_eq!(rows(&world)[2], "own: w3 (not sent)");
    assert_eq!(keys(&world, 2), key);
    // Nothing takes it back while the person hasn't decided.
    world.run(60_000);
    assert_eq!(count(&world, "session.chat_take_back"), 0);
    world.phone.deleted.insert(3);
    world.outbox(chat_outbox::Event::Delete(MessageId::new("one")));
    world.phone.fetch();
    assert_eq!(
        rows(&world).len(),
        2,
        "gone at once, though the computer still has it"
    );
    world.run(1_000);
    assert_eq!(count(&world, "session.chat_take_back"), 1);
    assert!(world.studio().chat().sends.waiting.is_empty());
    assert_eq!(rows(&world).len(), 2);
}

#[test]
fn sent_again_under_another_id_its_row_goes_on_and_the_old_one_is_taken_back() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    world.run(500);
    world.write(Chat::gives_up);
    world.run(500);
    let old = keys(&world, 2)[0].clone();
    let since = world.phone.screen.batches.len();
    world.outbox(chat_outbox::Event::SendAgain {
        id: MessageId::new("one"),
        new_id: MessageId::new("two"),
    });
    world.run(2_000);
    assert_eq!(rows(&world)[2..], ["own: w3 (taken)"]);
    let new = keys(&world, 2)[0].clone();
    let named = format!("put {new} for {:?}", Some(old.as_str()));
    let changes = changes(&world, since);
    assert_eq!(changes.first(), Some(&named), "{changes:?}");
    assert!(!changes.contains(&format!("remove {old}")), "{changes:?}");
    let waiting = &world.studio().chat().sends.waiting;
    let ids: Vec<&str> = waiting.iter().map(|its| its.id.as_str()).collect();
    assert_eq!(ids, ["two"]);
}

#[test]
fn a_copy_from_before_the_refusal_doesnt_show_a_message_twice() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    world.run(35_000);
    let kept = world.phone.kept.clone();
    assert_eq!(kept.len(), 1);
    world.write(Chat::gives_up);
    world.run(500);
    world.disconnect(STUDIO);
    world.outbox(chat_outbox::Event::SendAgain {
        id: MessageId::new("one"),
        new_id: MessageId::new("two"),
    });
    let disk = std::mem::take(&mut world.phone.sender.disk);
    let now = world.phone.now;
    world.phone = crate::phone::Phone::new();
    world.phone.now = now;
    world.phone.kept = kept;
    world.phone.sender = crate::sender::Sender::new(disk, now.steady, now.real);
    let key = world.studio().chat().key.clone();
    world.lives(STUDIO, &key);
    world.tell_own();
    world.open(Aim::Usual);
    world.phone.fetch();
    let text = rows(&world);
    assert_eq!(
        text.iter().filter(|row| row.contains("w3")).count(),
        1,
        "{text:?}"
    );
}

#[test]
fn a_message_that_is_sent_again_stays_above_the_line_that_says_what_the_fonso_does() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    world.run(500);
    world.write(Chat::gives_up);
    world.run(500);
    world.hang(STUDIO, true);
    world.outbox(chat_outbox::Event::SendAgain {
        id: MessageId::new("one"),
        new_id: MessageId::new("two"),
    });
    world.run(500);
    world.hang(STUDIO, false);
    world.write(|chat| chat.person("w4"));
    world.run(50);
    world.write(|chat| chat.call("a.rs"));
    // The screen's page is held against one that is made from the top, each time.
    world.run(5_000);
    let there = ["person: w4", "call: a.rs runs", "own: w3 (taken)", "now "];
    assert_eq!(rows(&world)[2..], there);
}

/// The person deletes a refused message while the computer is away, and the app ends before that one hears of it.
#[test]
fn a_deleted_message_doesnt_come_back_with_a_new_app() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    world.run(500);
    world.write(Chat::gives_up);
    world.run(35_000);
    let kept = world.phone.kept.clone();
    assert_eq!(kept.len(), 1);
    world.disconnect(STUDIO);
    world.outbox(chat_outbox::Event::Delete(MessageId::new("one")));
    let disk = std::mem::take(&mut world.phone.sender.disk);
    let now = world.phone.now;
    world.phone = crate::phone::Phone::new();
    world.phone.now = now;
    world.phone.kept = kept;
    world.phone.sender = crate::sender::Sender::new(disk, now.steady, now.real);
    world.tell_own();
    world.open(Aim::Usual);
    world.phone.fetch();
    assert_eq!(rows(&world), ["person: w1", "said: w2"]);
    world.connect(STUDIO);
    world.run(5_000);
    assert_eq!(rows(&world), ["person: w1", "said: w2"]);
    let key = world.studio().chat().key.clone();
    assert!(world.studio().chats[&key].sends.waiting.is_empty());
    assert_eq!(count(&world, "session.chat_take_back"), 1);
}

/// The app ends between "Send again" and the moment in which the computer hears of it.
#[test]
fn a_new_app_still_takes_back_what_was_sent_again_under_another_id() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    world.run(500);
    world.write(Chat::gives_up);
    world.run(500);
    world.disconnect(STUDIO);
    world.outbox(chat_outbox::Event::SendAgain {
        id: MessageId::new("one"),
        new_id: MessageId::new("two"),
    });
    let disk = std::mem::take(&mut world.phone.sender.disk);
    let now = world.phone.now;
    world.phone = crate::phone::Phone::new();
    world.phone.now = now;
    world.phone.sender = crate::sender::Sender::new(disk, now.steady, now.real);
    let key = world.studio().chat().key.clone();
    world.lives(STUDIO, &key);
    world.tell_own();
    world.connect(STUDIO);
    world.open(Aim::Usual);
    world.run(5_000);
    assert_eq!(rows(&world)[2..], ["own: w3 (taken)"]);
    let waiting = &world.studio().chat().sends.waiting;
    assert_eq!(waiting.len(), 1);
}

#[test]
fn a_message_to_a_fonso_whose_chat_isnt_known_yet_stands_on_its_page() {
    let mut chat = Chat::new("ses", "one");
    asks_and_answers(&mut chat);
    let mut world = World::new(Computer::with(chat));
    let key = world.studio().chat().key.clone();
    world.give(Event::Open {
        page: PAGE.into(),
        at: None,
        level: everything(),
        aim: Aim::Usual,
    });
    world.send("one", "w3");
    world.phone.fetch();
    assert_eq!(rows(&world), ["own: w3 …"]);
    let row = keys(&world, 0);
    // Now its chat is known, and stands above the message.
    world.lives(STUDIO, &key);
    world.give(Event::Moved {
        page: PAGE.into(),
        at: Some(address(STUDIO, &key)),
    });
    world.run(1_000);
    assert_eq!(rows(&world), ["person: w1", "said: w2", "own: w3 (taken)"]);
    assert_eq!(keys(&world, 2), row);
}

#[test]
fn a_message_of_another_device_says_how_it_stands_and_can_be_taken_back() {
    let mut world = world(asks_and_answers);
    let send = |chat: &mut Chat, id: &str, text: &str| {
        chat.takes(&serde_json::json!({"clientMessageId": id, "text": text}));
    };
    world.write(|chat| send(chat, "other", "w3"));
    world.run(500);
    assert_eq!(rows(&world)[2..], ["person: w3 (Waiting)"]);
    world.write(Chat::gives_up);
    world.run(500);
    let row = world.phone.screen.rows[2].clone();
    let Says::Person(person) = &row.says else {
        panic!("{row:?}");
    };
    assert_eq!(person.stands, Stands::Failed);
    assert!(person.says.is_some(), "{person:?}");
    world.phone.deleted.insert(3);
    world.give(Event::TakesBack {
        page: PAGE.into(),
        key: row.key,
    });
    world.phone.fetch();
    assert_eq!(rows(&world).len(), 2);
    world.run(1_000);
    assert!(world.studio().chat().sends.waiting.is_empty());
}

#[test]
fn what_another_device_took_back_while_the_app_was_closed_goes() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    world.run(500);
    world.write(Chat::gives_up);
    world.run(500);
    world.give(Event::Back);
    world.phone.deleted.insert(3);
    world.write(|chat| chat.settles("one"));
    // The service has started anew since, so its watch tells nothing of that.
    world.studio().restart(false);
    world.send_notices(STUDIO);
    world.asked.clear();
    world.give(Event::Front);
    world.run(3_000);
    let asks = world
        .asked
        .iter()
        .filter(|(_, params)| params["ids"].is_array());
    assert_eq!(
        asks.count(),
        1,
        "once for each time that the watch is opened"
    );
    assert!(world.phone.sender.messages(PAGE).is_empty());
    assert_eq!(rows(&world).len(), 2);
}

/// Nobody else can be asked about it: the old place doesn't have the chat any more.
#[test]
fn the_new_place_is_asked_for_what_the_old_one_was_given() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    world.run(1_000);
    let is_taken = |world: &World| {
        let own = world.phone.sender.messages(PAGE);
        matches!(own[0].message.state, State::Taken { .. })
    };
    assert!(is_taken(&world));
    // The Fonso moves, and the chat at the new place never had the message.
    let key = world.studio().chat().key.clone();
    let mut chat = world.studio().chats.remove(&key).unwrap();
    chat.sends = Default::default();
    let chat = chat.moved_to(&key.0, "elsewhere");
    let new = chat.key.clone();
    world.studio().chats.insert(new.clone(), chat);
    world.asked.clear();
    world.lives(STUDIO, &new);
    world.give(Event::Moved {
        page: PAGE.into(),
        at: Some(crate::phone::address(STUDIO, &new)),
    });
    world.run(2_000);
    let asks = world.asked.iter();
    let asks = asks.filter(|(_, params)| params["ids"].is_array());
    assert_eq!(asks.count(), 1);
    let own = world.phone.sender.messages(PAGE);
    let state = &own[0].message.state;
    assert!(
        matches!(state, State::Stopped { why, .. } if *why == Why::MayHaveArrived),
        "{state:?}"
    );
}

/// The page has drawn it at its place in the chat, and was left. Then the computer gives it up while the person wants it back, so its words
/// are only here, and the Fonso goes away and comes back.
#[test]
fn unsent_words_stay_when_the_chat_comes_back_without_them() {
    let mut world = world(|chat| {
        chat.gives_back = true;
        asks_and_answers(chat);
    });
    world.send("one", "w3");
    world.run(500);
    assert_eq!(rows(&world)[2], "own: w3 (taken)");
    world.give(Event::Left);
    world.outbox(chat_outbox::Event::Edit(MessageId::new("one")));
    world.write(Chat::gives_up);
    world.run(500);
    world.add(WORKSHOP, Computer::default());
    let key = world.studio().chat().key.clone();
    for (from, to) in [(STUDIO, WORKSHOP), (WORKSHOP, STUDIO)] {
        let chat = world.link(from).computer.chats.remove(&key).unwrap();
        let chat = chat.moved_to(&key.0, &key.1);
        world.link(to).computer.chats.insert(key.clone(), chat);
        world.lives(to, &key);
        world.give(Event::Moved {
            page: PAGE.into(),
            at: Some(address(to, &key)),
        });
        world.run(2_000);
    }
    world.open(Aim::Usual);
    world.run(2_000);
    assert_eq!(
        rows(&world),
        ["person: w1", "said: w2", "own: w3 (not sent)"]
    );
}

/// The page still draws the chat at the old place, whose list never had the message. The new place has it, and says in its first answer that it
/// couldn't be delivered. So the outbox stops the message in the same moment in which the page goes over to the new place.
#[test]
fn a_message_that_was_refused_at_the_new_place_stands_there_once() {
    let mut world = world(asks_and_answers);
    world.loses_notices = 1_000;
    world.send("one", "w3");
    world.run(500);
    assert_eq!(rows(&world), ["person: w1", "said: w2", "own: w3 (taken)"]);
    world.loses_notices = 0;
    world.add(WORKSHOP, Computer::default());
    let mut chat = world.studio().chat().moved_to("ses", "other");
    assert!(chat.gives_up());
    let key = chat.key.clone();
    world
        .link(WORKSHOP)
        .computer
        .chats
        .insert(key.clone(), chat);
    world.lives(WORKSHOP, &key);
    world.give(Event::Moved {
        page: PAGE.into(),
        at: Some(address(WORKSHOP, &key)),
    });
    // With something open over it, the page is drawn only now and then. So the outbox hears of the message first.
    world.give(Event::Covered(true));
    world.run(2_000);
    assert_eq!(
        rows(&world),
        ["person: w1", "said: w2", "own: w3 (not sent)"]
    );
}

#[test]
fn delivered_and_never_in_the_history_it_goes() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    world.run(500);
    world.disconnect(STUDIO);
    // The chat has lost it without a trace.
    world.phone.deleted.insert(3);
    world.studio().chat().forgets("one");
    world.studio().restart(false);
    world.connect(STUDIO);
    world.run(3_000);
    assert_eq!(rows(&world), ["person: w1", "said: w2"]);
    assert!(world.phone.sender.messages(PAGE).is_empty());
}

#[test]
fn the_files_stay_as_they_were_sent() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    let file = |name: &str, mime: &str| File {
        name: name.into(),
        mime: Some(mime.into()),
        bytes: Some(7),
        size: Some((30, 40)),
        sha256: None,
        own: Some(FileId::new(name)),
        sent: None,
        opens: None,
    };
    let files = vec![file("a.jpg", "image/jpeg"), file("notes.txt", "text/plain")];
    let id = MessageId::new("one");
    world.phone.sender.files.insert(id, files.clone());
    world.tell_own();
    world.run(500);
    // The computer has them as a picture without a name and as a line in the text.
    world.write(|chat| {
        chat.sends.waiting.clear();
        chat.person("w3\n\nUploaded file: /work/notes.txt");
        let stored = chat.messages.last_mut().unwrap();
        stored["clientMessageId"] = "one".into();
        let picture = serde_json::json!({
            "type": "file", "mime": "image/jpeg", "sha256": "abc", "bytes": 7, "partIndex": 1, "partKey": "1",
        });
        stored["parts"].as_array_mut().unwrap().push(picture);
    });
    world.run(500);
    let Says::Person(person) = &world.phone.screen.rows[2].says else {
        panic!("{:?}", rows(&world));
    };
    assert_eq!(person.text, "w3");
    let mut expected = files;
    expected[0].sha256 = Some("abc".into());
    // A tap opens the photo at the computer. The other file is one of the project now, and only the text says where.
    expected[0].opens = Some(Box::new(FileOpens {
        by: FileKey::Checksum("abc".into()),
        name: Some("a.jpg".into()),
        mime: Some("image/jpeg".into()),
    }));
    assert_eq!(person.files, expected);
    // Another level makes the row anew, and it's the same.
    world.give(Event::Shows {
        page: PAGE.into(),
        level: Level::Conversation,
    });
    world.phone.fetch();
    world.give(Event::Shows {
        page: PAGE.into(),
        level: everything(),
    });
    world.phone.fetch();
    let texts = rows(&world);
    assert!(texts.contains(&"person: w3".to_owned()), "{texts:?}");
}

#[test]
fn a_message_that_was_written_anew_says_what_the_history_says() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    world.run(500);
    world.write(Chat::takes_the_next);
    world.run(500);
    assert_eq!(rows(&world)[2], "person: w3");
    world.phone.deleted.insert(3);
    world.write(|chat| chat.rewrite(0, "w4"));
    world.run(3_000);
    assert_eq!(rows(&world)[2], "person: w4");
}

/// The new words can begin with the old ones, or have them in the middle. A photo that was sent without a word is in the same place:
/// no words stand in every text.
#[test]
fn words_that_were_written_anew_show_also_when_the_sent_ones_stand_in_them() {
    let sent_and_anew = [
        ("w3", "w34"),
        ("w3", "w3 w4"),
        ("w3", "w4 w3"),
        ("w3", "w3\n\nw4"),
        ("", "w4"),
    ];
    for (sent, anew) in sent_and_anew {
        let mut world = world(asks_and_answers);
        world.send("one", sent);
        world.run(500);
        world.write(|chat| {
            chat.takes_the_next();
            chat.rest();
        });
        world.run(500);
        world.phone.deleted.insert(3);
        world.write(|chat| chat.rewrite(0, anew));
        world.run(3_000);
        assert_eq!(rows(&world)[2], format!("person: {anew}"), "after {sent:?}");
    }
}

#[test]
fn a_word_costs_the_same_with_messages_that_wait() {
    let cost = |waiting: usize| {
        let mut world = world(|chat| {
            chat.fill(100, || "word".into());
            chat.person("w1");
            chat.words("w2 ");
        });
        for nth in 0..waiting {
            world.send(&format!("m{nth}"), "words");
        }
        world.run(35_000);
        let work = |world: &World| world.phone.chats.work();
        let start = work(&world);
        world.write(|chat| chat.words("w3 "));
        world.run(500);
        let word = work(&world);
        world.write(|chat| chat.call("a.rs"));
        world.run(500);
        let call = work(&world);
        [(start, word), (word, call)].map(|(before, after)| {
            (
                after.named - before.named,
                after.made - before.made,
                after.letters - before.letters,
                after.passed - before.passed,
            )
        })
    };
    let [word, call] = cost(5);
    assert_eq!((word.0, word.1, word.2), (1, 0, 3));
    assert_eq!([word, call], cost(0), "the messages that wait cost nothing");
}

/// Another device has sent "w3", and it couldn't be delivered. Its entry says this beside the rest.
fn refused_elsewhere(more: serde_json::Value, parts: serde_json::Value) -> World {
    let mut world = world(asks_and_answers);
    world.write(|chat| {
        chat.takes(&serde_json::json!({"clientMessageId": "other", "text": "w3", "parts": parts}));
        assert!(chat.gives_up_because(more));
    });
    world.run(500);
    world
}

fn plain() -> World {
    refused_elsewhere(serde_json::json!({}), serde_json::json!([]))
}

fn person(world: &World) -> &Person {
    match &world.phone.screen.rows[2].says {
        Says::Person(person) => person,
        other => panic!("{other:?}"),
    }
}

fn own(world: &World) -> &Own {
    match &world.phone.screen.rows[2].says {
        Says::Own(own) => own,
        other => panic!("{other:?}"),
    }
}

/// The person taps "Edit", or "Send again", as the core tells it to the outbox.
fn takes_over(world: &mut World, new_id: Option<&str>) {
    let id = person(world).id.clone().expect("something is offered");
    let refused = world.phone.chats.refused_elsewhere(&id).expect("its words");
    let at = refused.at.expect("its chat");
    world.outbox(chat_outbox::Event::TakeOver {
        letter: chat_outbox::Letter {
            id,
            to: chat_outbox::To::Fonso {
                fonso: chat_outbox::FonsoId::new(PAGE),
                mode: None,
            },
            text: refused.text.into(),
            files: Vec::new(),
            written: refused.written.unwrap_or_default(),
        },
        chat: crate::sender::address(at.computer.unwrap(), &(at.harness, at.session)),
        new_id: new_id.map(MessageId::new),
    });
}

#[test]
fn a_refused_message_of_another_device_says_why_and_what_can_be_done() {
    use OnRefused::{ChooseModel, Delete, Edit, SendAgain};
    use serde_json::json;
    // Chat Views has no recording yet of a held message ending with just the model runner's code.
    let gone = |code: &str| json!({"reason": "error", "runnerCode": code});
    let folder = json!({
        "reason": "runner_refused", "runnerCode": "invalid_params", "cause": "workdir_missing",
    });
    let a_file = json!([{"type": "file", "name": "plan.pdf", "mime": "application/pdf"}]);
    let cases = [
        (
            json!({}),
            json!([]),
            "This Fonso was restarting and didn’t come back in time.",
            vec![SendAgain, Edit, Delete],
        ),
        (
            folder,
            json!([]),
            "This chat’s folder isn’t there any more. Put it back, then send again.",
            vec![SendAgain, Edit, Delete],
        ),
        (
            gone("provider_not_signed_in"),
            json!([]),
            "No key or sign-in is left for this Fonso’s model.",
            vec![SendAgain, ChooseModel, Edit, Delete],
        ),
        (
            gone("model_unknown"),
            json!([]),
            "This Fonso’s model isn’t available any more.",
            vec![SendAgain, ChooseModel, Edit, Delete],
        ),
        // The file is on the other device, so only the words can go anywhere.
        (
            json!({}),
            a_file,
            "This Fonso was restarting and didn’t come back in time.",
            vec![Edit, Delete],
        ),
        // The list has two of three hundred bytes.
        (
            json!({"length": 300}),
            json!([]),
            "This Fonso was restarting and didn’t come back in time.",
            vec![Delete],
        ),
        (
            json!({"text": "", "length": 0}),
            json!([{"type": "file", "name": "plan.pdf", "mime": "application/pdf"}]),
            "This Fonso was restarting and didn’t come back in time.",
            vec![Delete],
        ),
    ];
    for (more, parts, why, offers) in cases {
        let world = refused_elsewhere(more.clone(), parts);
        let person = person(&world);
        assert_eq!(person.stands, Stands::Failed);
        assert_eq!(person.says.as_deref(), Some("Couldn’t be sent"));
        assert_eq!(person.why.as_deref(), Some(why), "{more}");
        assert_eq!(person.offers, offers, "{more}");
        let id = person.id.clone().expect("the message");
        let words = world.phone.chats.refused_elsewhere(&id);
        assert_eq!(words.is_some(), offers.contains(&Edit), "{more}");
    }
    // Nothing of it for one that waits, and for what the Fonso has.
    let mut world = world(asks_and_answers);
    world.write(|chat| {
        chat.takes(&json!({"clientMessageId": "other", "text": "w3"}));
    });
    world.run(500);
    assert_eq!(person(&world).offers, []);
    assert_eq!(person(&world).id, None);
}

/// Another device has sent these words, they couldn't be delivered, and the list has the first ten bytes of them.
fn cut_elsewhere(text: &str, piece: usize) -> World {
    let mut world = world(asks_and_answers);
    world.write(|chat| {
        (chat.sends.shows_at_most, chat.sends.piece) = (Some(10), Some(piece));
        chat.takes(&serde_json::json!({"clientMessageId": "other", "text": text}));
        assert!(chat.gives_up());
    });
    world
}

/// "Edit" would put the beginning into the field, and the rest would be nowhere any more.
#[test]
fn a_long_refused_message_of_another_device_is_offered_once_all_of_it_is_there() {
    let text = "w3 and a very long story about a garden";
    let mut world = cut_elsewhere(text, 12);
    world.link(STUDIO).delay = 200;
    let mut offers = Vec::new();
    for _ in 0..200 {
        world.run(20);
        if world.phone.screen.rows.len() < 3 {
            continue;
        }
        let person = person(&world);
        let id = person.id.clone().expect("it can be deleted");
        let words = world.phone.chats.refused_elsewhere(&id);
        let is_offered = person.offers.contains(&OnRefused::Edit);
        assert_eq!(is_offered, person.offers.contains(&OnRefused::SendAgain));
        assert!(!is_offered || words.is_some(), "never without the words");
        assert!(words.is_none_or(|words| words.text == text), "never cut");
        offers.push(is_offered);
    }
    assert_eq!((offers.first(), offers.last()), (Some(&false), Some(&true)));
    let pieces = world
        .asked
        .iter()
        .filter(|(_, params)| params["text"] == "other");
    let from: Vec<_> = pieces.map(|(_, params)| params["from"].as_u64()).collect();
    assert_eq!(from, [Some(10), Some(22), Some(34)]);

    takes_over(&mut world, Some("again"));
    world.run(10_000);
    let chat = world.studio().chat();
    let sent = &chat.sends.waiting[0];
    assert_eq!((sent.id.as_str(), sent.text.as_str()), ("again", text));
}

#[test]
fn the_rest_of_a_refused_message_is_read_only_while_its_row_is_on_the_screen() {
    let mut its = Chat::new("ses", "one");
    its.fill(40, || "some words".into());
    let mut world = World::new(Computer::with(its));
    let key = world.studio().chat().key.clone();
    world.lives(STUDIO, &key);
    world.open(Aim::Usual);
    world.run(1_000);
    world.sees(0, 3, false);
    world.write(|chat| {
        chat.sends.shows_at_most = Some(4);
        chat.takes(&serde_json::json!({"clientMessageId": "other", "text": "a long story"}));
        assert!(chat.gives_up());
    });
    world.run(5_000);
    let is_read = |world: &World| {
        let mut asked = world.asked.iter();
        asked.any(|(_, params)| params["text"] == "other")
    };
    assert!(!is_read(&world));
    let last = world.phone.screen.rows.len() - 1;
    world.sees(last - 3, last, true);
    world.run(1_000);
    assert!(is_read(&world));
}

#[test]
fn the_words_of_another_device_come_only_after_the_computer_has_let_go_of_them() {
    let mut world = plain();
    let key = keys(&world, 2);
    world.hang(STUDIO, true);
    takes_over(&mut world, None);
    world.run(1_000);
    assert_eq!(rows(&world)[2], "own: w3 (being taken back)");
    assert_eq!(keys(&world, 2), key, "it's the same row");
    assert_eq!(own(&world).offers, chat_outbox::Offers::default());
    assert!(world.phone.sender.field.is_empty());
    world.hang(STUDIO, false);
    world.run(10_000);
    assert_eq!(rows(&world)[2], "own: w3 (not sent)");
    assert!(world.studio().chat().sends.waiting.is_empty());
    let replied = |world: &World| {
        let last = world.phone.sender.replies.last().expect("a reply");
        (last.1, last.2.clone())
    };
    let done = chat_outbox::Answer::Done(MessageId::new("other"));
    assert_eq!(replied(&world), (chat_outbox::Command::Edit, done.clone()));
    // The screen asks for them itself, as for a message of its own.
    world.phone.deleted.insert(3);
    world.outbox(chat_outbox::Event::Edit(MessageId::new("other")));
    world.run(1_000);
    assert_eq!(world.phone.sender.field, ["w3"]);
    assert_eq!(rows(&world), ["person: w1", "said: w2"]);
    // The outbox may ask more than once as long as it has no answer, and the page asks nothing beside that.
    assert!(world.sent.iter().all(|its| its == "session.chat_take_back"));
    assert_eq!(count(&world, "session.chat_take_back"), 0);
}

#[test]
fn another_devices_message_goes_again_as_one_of_this_phone_and_stands_there_once() {
    let mut world = plain();
    let old = keys(&world, 2)[0].clone();
    let since = world.phone.screen.batches.len();
    takes_over(&mut world, Some("mine"));
    world.run(2_000);
    assert_eq!(rows(&world)[2..], ["own: w3 (taken)"]);
    let new = keys(&world, 2)[0].clone();
    let changes = changes(&world, since);
    let named = format!("put {new} for {:?}", Some(old.as_str()));
    assert!(changes.contains(&named), "{changes:?}");
    assert!(!changes.contains(&format!("remove {old}")), "{changes:?}");
    let waiting = &world.studio().chat().sends.waiting;
    let ids: Vec<&str> = waiting.iter().map(|its| its.id.as_str()).collect();
    assert_eq!(ids, ["mine"]);
    assert_eq!(
        world.sent,
        ["session.chat_take_back", "session.enqueue_user_message"]
    );
    assert_eq!(count(&world, "session.chat_take_back"), 0);
}

/// The computer doesn't let go of it. So nothing is sent and nothing comes into the field, and the entry isn't settled: it stands there with the
/// same buttons.
#[test]
fn when_the_computer_keeps_it_the_message_of_another_device_stays_as_it_was() {
    for new_id in [None, Some("mine")] {
        let mut world = plain();
        let before = world.phone.screen.rows[2].clone();
        world.disconnect(STUDIO);
        takes_over(&mut world, new_id);
        world.run(10_000);
        assert_eq!(rows(&world)[2], "own: w3 (being taken back)");
        world.run(30_000);
        assert_eq!(world.phone.screen.rows[2], before);
        assert!(world.phone.sender.disk.is_empty() && world.phone.sender.field.is_empty());
        let (_, _, answer) = world.phone.sender.replies.last().expect("a reply");
        assert_eq!(*answer, chat_outbox::Answer::NotTakenBack);
        world.connect(STUDIO);
        world.run(60_000);
        assert_eq!(world.phone.screen.rows[2], before);
        assert_eq!(count(&world, "session.chat_take_back"), 0);
        assert!(world.sent.is_empty(), "{:?}", world.sent);
        // And now it works.
        takes_over(&mut world, Some("again"));
        world.run(2_000);
        assert_eq!(rows(&world)[2..], ["own: w3 (taken)"]);
    }
}

/// The app ends while the wish is on its way, and the next one finishes it.
#[test]
fn a_new_app_still_sends_what_was_taken_over() {
    let mut world = plain();
    world.hang(STUDIO, true);
    takes_over(&mut world, Some("mine"));
    let disk = std::mem::take(&mut world.phone.sender.disk);
    let now = world.phone.now;
    world.phone = crate::phone::Phone::new();
    world.phone.now = now;
    world.phone.sender = crate::sender::Sender::new(disk, now.steady, now.real);
    world.hang(STUDIO, false);
    let key = world.studio().chat().key.clone();
    world.lives(STUDIO, &key);
    world.tell_own();
    world.connect(STUDIO);
    world.open(Aim::Usual);
    world.run(10_000);
    assert_eq!(rows(&world)[2..], ["own: w3 (taken)"]);
    let waiting = &world.studio().chat().sends.waiting;
    assert_eq!(waiting.len(), 1);
}

/// This phone's own message ends in the same way, and beside "Send again" there's the way to another model.
#[test]
fn a_message_of_this_phone_leads_to_the_models_when_its_model_is_gone() {
    let mut world = world(asks_and_answers);
    world.send("one", "w3");
    world.run(500);
    assert!(!own(&world).offers_models);
    world.write(|chat| {
        let more = serde_json::json!({"reason": "error", "runnerCode": "model_unknown"});
        assert!(chat.gives_up_because(more));
    });
    world.run(500);
    let own = own(&world);
    assert!(own.offers_models && own.offers.send_again && own.offers.edit && own.offers.delete);
    assert!(matches!(
        &own.state,
        chat_outbox::State::Stopped {
            why: chat_outbox::Why::ModelGone {
                provider: None,
                model: None,
                ..
            },
            ..
        }
    ));
}

#[test]
fn a_run_that_has_ended_because_its_model_is_gone_says_so_itself() {
    for (code, says) in [
        (
            "provider_not_signed_in",
            "No answer: no key or sign-in is left for this Fonso’s model.",
        ),
        (
            "model_unknown",
            "No answer: this Fonso’s model isn’t available any more.",
        ),
    ] {
        let world = world(|chat| {
            chat.person("w1");
            chat.rest();
            let error = serde_json::json!({
                "class": "permanent", "providerCode": code,
                "detail": {"provider": "openai-platform", "model": "gpt-6-luna"},
            });
            let run = serde_json::json!({"runId": "r1", "state": "error", "error": error});
            chat.says.insert("lastRun".into(), run);
        });
        assert_eq!(rows(&world), ["person: w1", &format!("note: {says}")]);
    }
}
