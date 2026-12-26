//! The cards that the makers of the tools have drawn, on their way into the rows of a chat: a computer serves its list and its cards, and rows
//! come out.

use std::collections::BTreeMap;

use phone_chat::fakes::{BASH, Chat, Computer, Makers, READ};
use phone_chat::phone_display::{Below, Form};
use phone_chat::{Aim, Call, CallState, CardJob, Event, Notice, Says, StepAct, StepPage};
use serde_json::{Map, Value, json};

use crate::drawn::{Shelf, end, form, words};
use crate::phone::{PAGE, Phone};
use crate::world::World;

/// A Fonso that has read a file and run a command, and is at another file.
fn at_work() -> Chat {
    let mut chat = Chat::new("ses", "one");
    chat.has_cards = true;
    chat.person("Please look");
    chat.call("docs/ramp.rs");
    chat.store_step();
    chat.end_call();
    chat.run("make harbour", "foreground");
    chat.prints("two quays\n");
    chat.store_step();
    chat.end_call();
    chat.call("docs/quay.rs");
    chat
}

fn computer(chat: Chat) -> Computer {
    Computer {
        makers: Makers::of_code_tools(),
        ..Computer::with(chat)
    }
}

/// The app has started, and its store has these.
fn started(computer: Computer, shelf: Shelf) -> World {
    let mut world = World::new(computer);
    let found = shelf.found();
    world.phone.shelf = shelf;
    world.phone.shelf.jobs.clear();
    world.give(Event::CardsFound(found));
    world
}

/// Runs until the screen has rows, and says how long that took. Then the screen says what it shows.
fn opens(world: &mut World) -> i64 {
    let began = world.phone.now.display;
    world.open(Aim::Usual);
    world.phone.fetch();
    for _ in 0..2_000 {
        if !world.phone.screen.rows.is_empty() {
            let last = world.phone.screen.rows.len() - 1;
            world.sees(0, last, true);
            return world.phone.now.display - began;
        }
        world.run(1);
    }
    panic!("the page never comes");
}

/// The call whose plain row says this.
fn call(world: &World, says: &str) -> Call {
    let mut calls = world
        .phone
        .screen
        .rows
        .iter()
        .filter_map(|row| match &row.says {
            Says::Call(call) => Some(&**call),
            _ => None,
        });
    let its = |call: &&Call| format!("{} {}", call.title, call.detail).contains(says);
    let found = calls.find(its).cloned();
    found.unwrap_or_else(|| panic!("no {says} in {:#?}", world.phone.text()))
}

fn forms(world: &World) -> BTreeMap<String, Form> {
    let rows = world.phone.screen.rows.iter();
    let forms = rows.filter_map(|row| Some((row.key.to_string(), form(row)?)));
    forms.collect()
}

/// The left side of a card and its end.
fn card(call: &Call) -> (String, String, Option<String>) {
    let card = call.card.as_ref().expect("a card");
    (card.title.clone(), card.detail.clone(), end(card))
}

fn asked(world: &World, operation: &str) -> usize {
    let asked = world.asked.iter();
    asked.filter(|(its, _)| its == operation).count()
}

#[test]
fn a_card_comes_soon_or_late_and_no_row_jumps() {
    for (delay, soon) in [(10, 40), (100, 400)] {
        let mut world = started(computer(at_work()), Shelf::default());
        opens(&mut world);
        // The chat is there. From now on everything takes this long, there and back, once for the views and once for the templates.
        assert_eq!(call(&world, "ramp.rs").card, None);
        world.disconnect(crate::phone::STUDIO);
        world.link(crate::phone::STUDIO).delay = delay;
        world.connect(crate::phone::STUDIO);
        let before = forms(&world);
        assert_eq!(before.len(), 3);
        world.run(soon - 2);
        assert_eq!(call(&world, "ramp.rs").card, None, "after {delay}");
        world.run(soon);
        let read = call(&world, "ramp.rs");
        let expected = ("ramp.rs".into(), "docs".into(), Some("40 lines".into()));
        assert_eq!(card(&read), expected, "after {delay}");
        assert_eq!(forms(&world), before, "after {delay}");
        // Everything that the plain row says is still there.
        assert_eq!(read.state, CallState::Over);
        assert!(!read.title.is_empty());
        // One that runs has the word of the plain row at its end.
        let runs = call(&world, "quay.rs");
        assert_eq!(runs.state, CallState::Runs);
        assert_eq!(card(&runs), ("quay.rs".into(), "docs".into(), None));
        // Two versions of tools in one question, and then their two rows, and later their pages.
        assert_eq!(asked(&world, "display.views"), 2, "in two sessions");
        world.write(|chat| chat.end_live_call());
        world.run(1_000);
        assert_eq!(
            card(&call(&world, "quay.rs")).2.as_deref(),
            Some("40 lines")
        );
        assert_eq!(forms(&world), before);
        assert_eq!(asked(&world, "display.views"), 2);
    }
}

/// The end of a call reaches its row when the words above it have appeared. Its card doesn't say it before that.
#[test]
fn a_card_doesnt_say_that_a_call_has_ended_before_its_row_does() {
    let mut chat = at_work();
    chat.store_step();
    // Words above the call come so quickly that they have to appear one after the other.
    let mut world = started(computer(chat), Shelf::default());
    opens(&mut world);
    world.run(5_000);
    assert_eq!(card(&call(&world, "quay.rs")).2, None);
    let words = "Many more words than anybody can read in a moment. ".repeat(20);
    let mut seen = Vec::new();
    world.write(|chat| {
        chat.words(&words);
        chat.call("docs/pier.rs");
        chat.end_live_call();
    });
    for _ in 0..400 {
        world.run(20);
        let rows = world.phone.screen.rows.iter();
        let pier = rows.filter_map(|row| match &row.says {
            Says::Call(call) if format!("{} {}", call.title, call.detail).contains("pier") => {
                Some((
                    call.state == CallState::Runs,
                    call.card.as_ref().and_then(|its| end(its)),
                ))
            }
            _ => None,
        });
        seen.extend(pier);
    }
    assert!(!seen.iter().any(|(runs, end)| *runs && end.is_some()));
    assert_eq!(seen.last(), Some(&(false, Some("40 lines".into()))));
}

#[test]
fn a_computer_that_knows_no_cards_is_asked_once_and_nothing_else_changes() {
    let mut with = started(computer(at_work()), Shelf::default());
    with.studio().makers.is_old = true;
    let mut without = started(computer(at_work()), Shelf::default());
    without.write(|chat| chat.has_cards = false);
    for world in [&mut with, &mut without] {
        opens(world);
        world.run(60_000);
        for its in ["ramp.rs", "make harbour", "quay.rs"] {
            assert_eq!(call(world, its).card, None);
        }
    }
    assert_eq!(with.phone.screen.rows, without.phone.screen.rows);
    assert_eq!(
        (
            asked(&with, "display.views"),
            asked(&without, "display.views")
        ),
        (1, 0)
    );
    assert_eq!(asked(&with, "display.template"), 0);
}

#[test]
fn a_broken_template_leaves_its_rows_plain_and_the_others_have_their_cards() {
    let mut computer = computer(at_work());
    let row = computer.makers.views[READ]["row"].as_str().unwrap();
    let template = computer.makers.templates.get_mut(row).unwrap();
    // Its digest names other bytes.
    template["template"]["source"] = "<ToolHeader icon=\"terminal\" title=\"Paid\" />".into();
    let mut world = started(computer, Shelf::default());
    opens(&mut world);
    let before = forms(&world);
    world.run(10_000);
    assert_eq!(call(&world, "ramp.rs").card, None);
    assert_eq!(card(&call(&world, "make harbour")).0, "make harbour");
    assert_eq!(forms(&world), before);
    let kept = world.phone.shelf.templates.values();
    let kept: Vec<_> = kept
        .filter(|its| String::from_utf8_lossy(its).contains("Paid"))
        .collect();
    assert!(kept.is_empty(), "it's kept nowhere");
}

#[test]
fn a_chat_that_is_closed_while_a_question_is_out_gives_it_up() {
    let mut world = started(computer(at_work()), Shelf::default());
    world.link(crate::phone::STUDIO).delay = 300;
    opens(&mut world);
    world.run(100);
    assert_eq!(asked(&world, "display.views"), 1);
    world.give(Event::Left);
    // The answer comes, and nobody waits for it.
    world.run(20_000);
    assert_eq!(asked(&world, "display.template"), 0);
    let made = world.phone.chats.cards_made();
    assert_eq!(made, 0);
    opens(&mut world);
    world.run(5_000);
    assert_eq!(card(&call(&world, "ramp.rs")).0, "ramp.rs");
}

/// What a phone has kept when its app ends.
fn kept() -> (crate::phone::Disk, Shelf) {
    let mut world = started(computer(at_work()), Shelf::default());
    opens(&mut world);
    world.run(5_000);
    assert!(call(&world, "ramp.rs").card.is_some());
    world.give(Event::Left);
    world.run(5_000);
    let shelf = world.phone.shelf.clone();
    assert_eq!((shelf.views.len(), shelf.templates.len()), (2, 4));
    assert_eq!(world.phone.kept.len(), 1);
    (world.phone.kept.clone(), shelf)
}

/// A new start with no way to any computer.
fn starts_alone(shelf: Shelf) -> World {
    let mut world = started(computer(at_work()), shelf);
    world.disconnect(crate::phone::STUDIO);
    world.asked.clear();
    world
}

#[test]
fn after_a_new_start_the_first_batch_has_the_cards_from_the_store() {
    let (chats, shelf) = kept();
    let mut world = starts_alone(shelf);
    world.phone.kept = chats;
    assert_eq!(opens(&mut world), 0, "at once");
    let first = &world.phone.screen.batches[0];
    assert!(first.is_new);
    assert_eq!(
        card(&call(&world, "ramp.rs")).2.as_deref(),
        Some("40 lines")
    );
    assert_eq!(card(&call(&world, "make harbour")).0, "make harbour");
    assert_eq!(world.asked, []);
    // With the computer the phone asks whether the makers have made one better, and gets nothing that it has.
    world.connect(crate::phone::STUDIO);
    world.run(5_000);
    assert_eq!(asked(&world, "display.views"), 1);
    assert_eq!(asked(&world, "display.template"), 0);
}

#[test]
fn a_slow_storage_holds_a_chat_back_for_50_ms_at_most() {
    let (chats, mut shelf) = kept();
    shelf.is_slow = true;
    let mut world = starts_alone(shelf);
    world.phone.kept = chats;
    let took = opens(&mut world);
    assert!((1..=50).contains(&took), "{took}");
    assert_eq!(call(&world, "ramp.rs").card, None);
    let before = forms(&world);
    let read = world.phone.shelf.reads();
    assert_eq!(read.len(), 1);
    for stored in read {
        world.give(Event::CardsRead(Box::new(stored)));
    }
    world.phone.fetch();
    assert_eq!(card(&call(&world, "ramp.rs")).0, "ramp.rs");
    assert_eq!(forms(&world), before);
}

#[test]
fn cards_that_were_thrown_away_are_asked_for_again() {
    let (chats, _) = kept();
    let mut world = started(computer(at_work()), Shelf::default());
    world.phone.kept = chats;
    opens(&mut world);
    world.run(5_000);
    assert!(call(&world, "ramp.rs").card.is_some());
    assert_eq!(asked(&world, "display.views"), 1);
    assert_eq!(world.phone.shelf.views.len(), 2);
}

#[test]
fn in_the_back_and_in_a_chat_that_was_left_no_card_is_made() {
    let mut world = started(computer(at_work()), Shelf::default());
    opens(&mut world);
    world.run(5_000);
    let made = world.phone.chats.cards_made();
    assert!(made > 0);
    for (goes, comes) in [(Event::Back, Some(Event::Front)), (Event::Left, None)] {
        let before = world.phone.chats.cards_made();
        world.give(goes);
        world.run(100);
        world.write(|chat| {
            chat.end_live_call();
            chat.call("docs/pier.rs");
        });
        world.run(5_000);
        assert_eq!(world.phone.chats.cards_made(), before);
        match comes {
            Some(front) => world.give(front),
            None => _ = opens(&mut world),
        }
        world.run(5_000);
        assert_eq!(card(&call(&world, "pier.rs")).0, "pier.rs");
    }
}

#[test]
fn the_page_of_a_step_is_the_makers_page_and_the_plain_one_is_behind_it() {
    let mut world = started(computer(at_work()), Shelf::default());
    opens(&mut world);
    world.run(5_000);
    let name = call(&world, "make harbour").call.unwrap();
    world.give(Event::Step(StepAct::Open { call: name }));
    world.phone.fetch();
    world.run(5_000);
    let step = world.phone.over.step.clone().expect("a step");
    let StepPage::Card(page) = &step.page else {
        panic!("{:?}", step.page);
    };
    let says = words(&page.parts);
    assert!(says.contains("make harbour"), "{says}");
    // The whole call was read for the plain page, and the maker's page has its output from there.
    assert!(says.contains("two quays"), "{says}");
    assert_eq!(asked(&world, "session.transcript_page"), 1);
    // The plain page has everything that it had without the card.
    assert!(matches!(step.first, phone_chat::First::Command { .. }));
    assert!(step.output.is_some());
    world.give(Event::Step(StepAct::Closed));
    world.studio().makers = Makers {
        is_old: true,
        ..Makers::default()
    };
    // Without cards there's only the plain one, and it isn't waited for.
    let mut plain = started(computer(at_work()), Shelf::default());
    plain.studio().makers.is_old = true;
    opens(&mut plain);
    let name = call(&plain, "make harbour").call.unwrap();
    plain.give(Event::Step(StepAct::Open { call: name }));
    plain.phone.fetch();
    assert_eq!(
        plain.phone.over.step.as_ref().unwrap().page,
        StepPage::Plain
    );
}

#[test]
fn a_message_of_a_module_has_the_card_of_its_maker_and_a_page() {
    let mut chat = at_work();
    let id = chat.message(
        "user",
        json!([{"type": "text", "text": "A command has ended.", "partIndex": 0, "partKey": "0"}]),
    );
    let message = chat.messages.last_mut().unwrap();
    message["sentBy"] = json!({"module": "aft"});
    let data = json!({
        "kind": "finished", "command": "cargo test", "status": "completed", "exit_code": 0, "duration_ms": 65_000,
        "task_id": "bash-1", "output_preview": "all good\n", "output_cut": false,
    });
    message["noticeRecord"] =
        json!({"sender": "aft", "view": "nv1:aft:bash_finished:1", "data": data});
    // The same record from somebody who hasn't written it is nobody's card.
    chat.message(
        "user",
        json!([{"type": "text", "text": "Another word.", "partIndex": 0, "partKey": "0"}]),
    );
    let mut other = chat.messages[chat.messages.len() - 2].clone();
    other["sentBy"] = json!({"module": "stranger"});
    let last = chat.messages.last_mut().unwrap();
    for member in ["sentBy", "noticeRecord"] {
        last[member] = other[member].take();
    }
    let mut world = started(computer(chat), Shelf::default());
    opens(&mut world);
    let before = forms(&world);
    world.run(5_000);
    let rows = &world.phone.screen.rows;
    let notices: Vec<&Notice> = (rows.iter())
        .filter_map(|row| match &row.says {
            Says::Notice(notice) => Some(&**notice),
            _ => None,
        })
        .collect();
    let [notice] = notices[..] else {
        panic!("{:#?}", world.phone.text());
    };
    let its = notice.card.as_ref().expect("a card");
    assert_eq!(its.title, "cargo test");
    assert_eq!(
        crate::phone::words_of(&notice.letter.words),
        "cargo test · 1 m 05 s",
        "the plain form, by the same record"
    );
    assert_eq!(notice.call, id);
    let own = forms(&world).into_iter();
    let own = own.filter(|(key, _)| before.contains_key(key));
    assert_eq!(own.collect::<BTreeMap<_, _>>(), before);

    world.give(Event::Step(StepAct::Open {
        call: notice.call.clone(),
    }));
    world.phone.fetch();
    world.run(5_000);
    let step = world.phone.over.step.clone().expect("a page");
    assert!(matches!(step.page, StepPage::Card(_)), "{:?}", step.page);
    assert_eq!(step.place, None, "it stands between no other steps");
    assert_eq!(asked(&world, "session.transcript_page"), 0);
}

/* ------------------------------------------------------- the recordings */

/// A recorded chat, with a computer that has its recorded cards. The answers are taken as they are.
fn recorded(set: &str, records: &str) -> Computer {
    let folder = format!(
        "{}/../phone-display/fixtures/{set}",
        env!("CARGO_MANIFEST_DIR")
    );
    let read = |name: &str| -> Value {
        let text = std::fs::read_to_string(format!("{folder}/{name}.json")).expect(name);
        serde_json::from_str(&text).unwrap()
    };
    let mut views = read("02-views");
    let mut makers = Makers {
        views: views["result"]["views"].as_object_mut().unwrap().clone(),
        ..Makers::default()
    };
    for file in std::fs::read_dir(&folder).unwrap() {
        let name = file.unwrap().file_name().into_string().unwrap();
        let Some(name) = name.strip_suffix(".request.json") else {
            continue;
        };
        if name.contains("template") {
            let digest = read(&format!("{name}.request"))["params"]["digest"].clone();
            let digest = digest.as_str().unwrap().to_owned();
            makers.templates.insert(digest, read(name)["result"].take());
        }
    }
    let mut chat = Chat::new("ses", "one");
    chat.messages = read("01-page")["result"]["messages"]
        .as_array()
        .unwrap()
        .clone();
    // The list has the records in the entries of their calls.
    let records = read(records)["result"]["calls"].clone();
    let parts = chat.messages.iter_mut();
    for part in parts.flat_map(|its| its["parts"].as_array_mut().unwrap()) {
        let key = part["callKey"].as_str().or(part["callId"].as_str());
        let Some(its) = key.map(|key| records[key].clone()) else {
            continue;
        };
        let part = part.as_object_mut().unwrap();
        for name in ["start", "record", "completion"] {
            if its[name].is_object() {
                part.insert(name.into(), its[name].clone());
            }
        }
    }
    Computer {
        makers,
        ..Computer::with(chat)
    }
}

/// Each call of the chat with what its card says.
fn told(computer: Computer) -> Vec<String> {
    let mut world = started(computer, Shelf::default());
    opens(&mut world);
    // More rows than fit on a screen: the person goes through them, and each has its card when it comes into sight.
    let mut first = 0;
    while first < world.phone.screen.rows.len() {
        let end = world.phone.screen.rows.len() - 1;
        let last = (first + 10).min(end);
        world.sees(first, last, last == end);
        world.run(2_000);
        first += 10;
    }
    let rows = world.phone.screen.rows.iter();
    let calls = rows.filter_map(|row| match &row.says {
        Says::Call(call) => Some(call),
        _ => None,
    });
    let line = |call: &Call| match &call.card {
        None => "plain".to_owned(),
        Some(its) => {
            let sign = if its.failed { "!" } else { "" };
            let end = end(its).unwrap_or_else(|| "(the plain word)".into());
            format!("{sign}{} | {} | {end}", its.title, its.detail)
        }
    };
    calls.map(|call| line(call)).collect()
}

fn is_same(rows: &[String], expected: &str) {
    let expected: Vec<&str> = expected.trim().lines().map(str::trim).collect();
    assert_eq!(rows, expected, "\n{}\n", rows.join("\n"));
}

#[test]
fn the_recorded_calls_of_code_tools_have_their_cards_in_the_chat() {
    is_same(
        &told(recorded("phone-reader-aft-read-side-v2", "03-records")),
        "
        Finish a short synthetic command |  | Already finished
        Wait for a task whose outcome is unknown |  | Not stopped
        Wait in the background for the samples |  | Stopped
        Finish a short synthetic command |  | Exit 0
        Finish a short synthetic command |  | Exit 101
        !bash-0000000000000000 |  | Not found
        Wait in the background for the samples |  | Running
        Wait in the background for the samples |  | Stopped
        Finish after a short wait |  | Exit 0
        Print a line, then keep running |  | Still running
        Wait in the background for the samples |  | Timed out
        **/*.rs |  | 1 file
        **/*.zig |  | 0+ files
        fn  | src | 3 matches in 1 file
        never_present_needle |  | No matches
        display.rs | src | 3 symbols
        src |  | 2 files
        src |  | 1+ files
        !missing.rs | src | Not found
        !display.rs | src | Failed
        display.rs | src | 40 lines
        src |  | 2 entries
        Issue #1919 | cortexkit/aft | 12 comments
        display.rs | src | lines 10–20
        !notes.txt | srv/shared | Not allowed
        !missing.rs | src | Not found
        display.rs | src | line 5
        shot.png | docs | 4×3
        Pull request #1966 | cortexkit/aft | 1 comment
        never_present_needle | src | 0+ results
        retire | src | 1+ results
        publish and 2 more | display.rs | 3 symbols
        ",
    );
}

#[test]
fn the_recorded_commands_and_changes_have_their_cards_in_the_chat() {
    is_same(
        &told(recorded("phone-reader-provider-views-v1", "03-records")),
        "
        Finish a synthetic background command successfully |  | (the plain word)
        !Finish a synthetic background command with exit 23 |  | (the plain word)
        Emit synthetic output and wait for the running sample |  | (the plain word)
        Wait until the person stops this synthetic command |  | (the plain word)
        example.txt | src | +1 −1
        after.txt |  | rename
        before.txt |  | +1 −1
        2 files |  | +0 −2
        new.txt | src | +2 −0
        plain
        2 files |  | +2 −2
        Navigate | finished.example.test | Done
        !Navigate | refused.example.test | Refused
        Type | syntheticnotes | Done
        !Press | syntheticnotes | Refused
        ",
    );
}

/// A computer that has better cards than the store: the old ones are drawn, and the new ones take their places without a row that jumps.
#[test]
fn a_better_card_comes_with_the_next_opening() {
    let (chats, mut shelf) = kept();
    for view in &mut shelf.views {
        view.revision -= 1;
    }
    let mut world = started(computer(at_work()), shelf);
    world.phone.kept = chats;
    opens(&mut world);
    world.run(5_000);
    assert_eq!(asked(&world, "display.views"), 1);
    assert_eq!(card(&call(&world, "make harbour")).0, "make harbour");
    let jobs = world.phone.shelf.jobs.iter();
    let kept = jobs.filter(|job| matches!(job, CardJob::KeepView(_)));
    assert!(kept.count() <= 2);
    let views: Map<String, Value> = Makers::of_code_tools().views;
    let bash = world.phone.shelf.views.iter();
    let mut bash = bash.filter(|view| *view.pin == *BASH);
    let revision = views[BASH]["templateRevision"].as_u64().unwrap();
    assert_eq!(bash.next().unwrap().revision, revision);
}

#[test]
fn the_names_of_all_fonsos_on_the_page_are_told_once() {
    let mut chat = at_work();
    chat.arrives("agent_1", "First");
    chat.arrives("agent_1", "Second");
    chat.arrives("agent_2", "Third");
    chat.person("And?");
    chat.words("Ask @Juniper about it.");
    chat.rest();
    let mut world = started(computer(chat), Shelf::default());
    opens(&mut world);
    world.give(Event::Names(vec![
        ("agent_1".into(), Some("Rowan".into())),
        ("agent_3".into(), Some("Juniper".into())),
    ]));
    world.run(1_000);
    let named = |world: &World| -> Vec<(String, Option<String>)> {
        let fonsos = world.phone.screen.facts.fonsos.iter();
        fonsos
            .map(|its| (its.id.clone(), its.name.clone()))
            .collect()
    };
    let rowan = ("agent_1".to_owned(), Some("Rowan".to_owned()));
    // A message between two Fonsos names both of them.
    let ada = (PAGE.to_owned(), None);
    let third = ("agent_2".to_owned(), None);
    assert_eq!(named(&world), [ada.clone(), rowan.clone(), third.clone()]);
    // Somebody finds out who is called that.
    world.give(Event::Called(vec![(
        "juniper".into(),
        Some("agent_3".into()),
    )]));
    world.run(1_000);
    let juniper = ("agent_3".to_owned(), Some("Juniper".to_owned()));
    assert_eq!(named(&world), [ada.clone(), rowan.clone(), third, juniper]);
    // The last four messages go, from the third letter on, and with them everybody whom no other row names.
    world.write(|chat| chat.undo(4));
    world.run(5_000);
    assert_eq!(named(&world), [ada, rowan]);
}

/// The words of a row change, and with them who is named in it.
#[test]
fn a_fonso_that_the_words_dont_name_any_more_goes() {
    let mut chat = Chat::new("ses", "one");
    chat.person("Who knows it?");
    chat.words("Ask @Juniper about it.");
    chat.rest();
    let mut world = started(computer(chat), Shelf::default());
    opens(&mut world);
    world.give(Event::Called(vec![(
        "juniper".into(),
        Some("agent_3".into()),
    )]));
    world.run(1_000);
    let named = |world: &World| world.phone.screen.facts.fonsos.len();
    assert_eq!(named(&world), 1);
    world.write(|chat| chat.rewrite(0, "Nobody knows it."));
    world.run(5_000);
    assert!(world.phone.text().iter().any(|its| its.contains("Nobody")));
    assert_eq!(named(&world), 0);
}

/// The phone of a test starts with an empty store.
#[test]
fn a_start_with_an_empty_store_does_nothing() {
    let mut phone = Phone::new();
    let orders = phone.give(Event::CardsFound(Shelf::default().found()));
    assert!(orders.is_empty() && phone.shelf.jobs.is_empty());
    assert_eq!(Form::default().below, Below::Nothing);
}
