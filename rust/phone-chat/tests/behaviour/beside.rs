//! What the maker's page of a call reads beside the call: a detail, what its command prints, and what its view declares to be read.

use phone_chat::fakes::{BASH, Chat, Computer, Makers, READ, with_a_live_page};
use phone_chat::phone_display::{Holds, Shows};
use phone_chat::{Aim, DetailState, Event, Says, Step, StepAct, StepPage, Whole, refused};
use serde_json::{Value, json};

use crate::desk::Desk;
use crate::drawn::words;
use crate::phone::STUDIO;
use crate::world::World;

/// A Fonso that has run a command that has printed nothing itself, and has read a file. Gives the keys of both calls.
fn at_work() -> (Chat, String, String) {
    let mut chat = Chat::new("ses", "one");
    chat.has_cards = true;
    chat.person("Please look");
    let command = chat.run("make harbour", "foreground");
    chat.store_step();
    chat.end_call();
    let file = chat.call("docs/ramp.rs");
    chat.store_step();
    chat.end_call();
    chat.rest();
    (chat, command, file)
}

fn kept() -> Value {
    json!({ "stdout": "two quays\n" })
}

fn started(chat: Chat, makers: Makers) -> World {
    let mut world = World::new(Computer {
        makers,
        ..Computer::with(chat)
    });
    world.open(Aim::Usual);
    world.run(3_000);
    let last = world.phone.screen.rows.len() - 1;
    world.sees(0, last, true);
    world.run(3_000);
    world
}

fn tap(world: &mut World, says: &str) {
    let mut rows = world.phone.screen.rows.iter();
    let call = rows.find_map(|row| match &row.says {
        Says::Call(call) => {
            let is_it = format!("{} {}", call.title, call.detail).contains(says);
            call.call.clone().filter(|_| is_it)
        }
        _ => None,
    });
    let call = call.unwrap_or_else(|| panic!("no {says} in {:#?}", world.phone.text()));
    world.give(Event::Step(StepAct::Open { call }));
    world.phone.fetch();
}

fn step(world: &World) -> &Step {
    world.phone.over.step.as_ref().expect("a step")
}

fn says(step: &Step) -> String {
    match &step.page {
        StepPage::Card(page) => words(&page.parts),
        other => panic!("{other:?}"),
    }
}

fn asked(world: &World, operation: &str) -> usize {
    let asked = world.asked.iter();
    asked.filter(|(its, _)| its == operation).count()
}

const NOTHING: &str = "No output was kept.";

#[test]
fn a_page_waits_a_moment_for_its_detail_and_says_nothing_untrue() {
    // So long is one way, and then the first showing comes after so long.
    for (delay, first, detail) in [
        (100, 200, DetailState::Here),
        (400, 500, DetailState::Reading),
    ] {
        let (mut chat, command, _) = at_work();
        chat.details.insert(command, kept());
        let mut world = started(chat, Makers::of_code_tools());
        world.link(STUDIO).delay = delay;
        tap(&mut world, "make harbour");
        world.run(first - 1);
        assert!(world.phone.over.step.is_none(), "after {delay}");
        world.run(1);
        let shown = step(&world);
        assert_eq!(shown.detail, detail, "after {delay}");
        assert_eq!(
            says(shown).contains("two quays"),
            detail == DetailState::Here
        );
        assert_eq!(says(shown).contains(NOTHING), detail != DetailState::Here);
        world.run(5_000);
        let shown = step(&world);
        assert_eq!(
            (shown.detail, shown.whole),
            (DetailState::Here, Whole::Here)
        );
        assert!(says(shown).contains("two quays"), "{}", says(shown));
        assert_eq!(asked(&world, "session.tool_detail"), 1);
    }
}

/// The fake computer stops the test when a page asks for a detail that its template doesn't read.
#[test]
fn a_page_that_reads_no_detail_asks_for_none() {
    let (mut chat, _, file) = at_work();
    chat.details.insert(file, kept());
    let mut world = started(chat, Makers::of_code_tools());
    tap(&mut world, "ramp.rs");
    world.run(5_000);
    assert_eq!(step(&world).detail, DetailState::None);
    assert!(matches!(step(&world).page, StepPage::Card(_)));
    assert_eq!(asked(&world, "session.tool_detail"), 0);
    assert_eq!(asked(&world, "session.view_read"), 0);
}

/// A computer writes a detail after the record of a call, and the list says it with the call's entry.
#[test]
fn a_detail_that_is_kept_later_comes_into_the_open_page() {
    let (chat, command, _) = at_work();
    let mut world = started(chat, Makers::of_code_tools());
    tap(&mut world, "make harbour");
    world.run(5_000);
    assert_eq!(step(&world).detail, DetailState::None);
    assert!(says(step(&world)).contains(NOTHING));
    assert_eq!(asked(&world, "session.tool_detail"), 0);
    world.write(|chat| chat.details.insert(command, kept()));
    world.run(5_000);
    assert_eq!(step(&world).detail, DetailState::Here);
    assert!(says(step(&world)).contains("two quays"));
    assert_eq!(asked(&world, "session.tool_detail"), 1);
}

#[test]
fn a_detail_that_cannot_be_read_says_so_and_is_tried_again_by_hand() {
    let (mut chat, command, _) = at_work();
    chat.details.insert(command, kept());
    let mut makers = Makers::of_code_tools();
    makers.refuses_details = Some(refused("internal", "no", None));
    let mut world = started(chat, makers);
    tap(&mut world, "make harbour");
    world.run(60_000);
    assert_eq!(step(&world).detail, DetailState::Failed);
    // Everything else of the page is there.
    assert_eq!(step(&world).whole, Whole::Here);
    assert!(says(step(&world)).contains("make harbour"));
    assert_eq!(asked(&world, "session.tool_detail"), 1);
    world.studio().makers.refuses_details = None;
    world.give(Event::Step(StepAct::Again));
    world.run(5_000);
    assert_eq!(step(&world).detail, DetailState::Here);
    assert!(says(step(&world)).contains("two quays"));
    assert_eq!(asked(&world, "session.tool_detail"), 2);
    // What is here isn't read again.
    world.give(Event::Step(StepAct::Again));
    world.disconnect(STUDIO);
    world.connect(STUDIO);
    world.run(5_000);
    assert_eq!(asked(&world, "session.tool_detail"), 2);
}

#[test]
fn a_page_that_was_hidden_while_its_detail_was_on_the_way_asks_again() {
    let (mut chat, command, _) = at_work();
    chat.details.insert(command, kept());
    let mut world = started(chat, Makers::of_code_tools());
    tap(&mut world, "make harbour");
    assert_eq!(asked(&world, "session.tool_detail"), 1);
    world.give(Event::Back);
    world.run(60_000);
    assert_eq!(asked(&world, "session.tool_detail"), 1);
    world.give(Event::Front);
    world.run(5_000);
    assert_eq!(asked(&world, "session.tool_detail"), 2);
    assert_eq!(step(&world).detail, DetailState::Here);
}

/// The recorded view of a command whose maker writes its live output. The world of the tests allows one watch for what a command prints.
#[test]
fn a_running_command_prints_into_the_makers_page_from_the_one_watch() {
    let mut chat = Chat::new("ses", "one");
    chat.has_cards = true;
    chat.person("Please run it");
    let mut makers = Makers::of_code_tools();
    with_a_live_page(&mut makers);
    let command = chat.run("make harbour", "foreground");
    let mut world = started(chat, makers);
    tap(&mut world, "make harbour");
    for nth in 1..=5 {
        // The end of an output is held back until more comes, so each line has enough behind its first words.
        let line = format!("quay {nth} {}\n", "is long ".repeat(200));
        world.write(|chat| chat.prints(&line));
        world.run(1_000);
        let shown = step(&world);
        assert!(says(shown).contains(&format!("quay {nth}")), "{shown:#?}");
        assert!(shown.output.is_some(), "the plain page has it, too");
    }
    assert_eq!(asked(&world, "shells.output"), 1);
    assert_eq!(asked(&world, "session.tool_detail"), 0);
    // It ends, and what the maker has kept takes the place of what it printed.
    world.write(|chat| {
        chat.details
            .insert(command, json!({ "output": "all five quays\n" }));
        chat.store_step();
        chat.end_call();
    });
    world.run(5_000);
    assert!(says(step(&world)).contains("all five quays"));
    let mut watches = world.watches.values();
    assert!(watches.all(|(_, operation)| *operation != "shells.output"));
}

#[test]
fn the_page_of_a_finished_command_follows_no_output() {
    let (mut chat, command, _) = at_work();
    chat.details
        .insert(command, json!({ "output": "all five quays\n" }));
    let mut makers = Makers::of_code_tools();
    with_a_live_page(&mut makers);
    let mut world = started(chat, makers);
    tap(&mut world, "make harbour");
    world.run(10_000);
    assert!(says(step(&world)).contains("all five quays"));
    assert_eq!(asked(&world, "shells.output"), 0);
}

/* ----------------------------------------- the first showing, by the numbers */

const PAGE: &str = "session.transcript_page";
const DETAIL: &str = "session.tool_detail";

/// A chat in which one call has ended, with what the list says of its output, and its page is open. Nothing about the call itself is answered.
fn opened(says: &str, makers: &Makers, size: Option<u64>) -> Desk {
    let (mut chat, command, _) = at_work();
    let is_command = says == "make harbour";
    for message in &mut chat.messages {
        for part in message["parts"].as_array_mut().unwrap() {
            if part["type"] != "tool" {
                continue;
            }
            let pin = if part["callKey"] == command.as_str() {
                BASH
            } else {
                READ
            };
            part["schemaPin"] = pin.into();
            part["detail"] = (pin == BASH).into();
            part["record"] = json!({ "outcome": "success" });
            part["outputBytes"] = json!(size);
        }
    }
    let page = json!({ "result": { "messages": chat.messages } });
    let mut desk = Desk::open("ses", "one", &page);
    desk.wait(1_000);
    let (number, params) = desk.take("display.views");
    let pins = params["pins"].as_array().unwrap().iter();
    let views = pins.map(|pin| {
        let pin = pin.as_str().unwrap();
        (pin.to_owned(), makers.views[pin].clone())
    });
    let views: serde_json::Map<_, _> = views.collect();
    desk.answer(number, Ok(&json!({ "result": { "views": views } })));
    while desk
        .asked
        .iter()
        .any(|(_, its, _)| *its == "display.template")
    {
        let (number, params) = desk.take("display.template");
        let template = &makers.templates[params["digest"].as_str().unwrap()];
        desk.answer(number, Ok(&json!({ "result": template })));
    }
    let rows = desk.chats.rows();
    let call = rows.iter().find_map(|row| match &row.says {
        Says::Call(call) if format!("{} {}", call.title, call.detail).contains(says) => {
            call.call.clone()
        }
        _ => None,
    });
    let call = call.expect("a row that opens");
    desk.give(Event::Step(StepAct::Open { call }));
    let detail = desk.asked.iter().any(|(_, its, _)| *its == DETAIL);
    assert_eq!(detail, is_command, "only the command has one");
    desk
}

/// Answers the question for the whole call. `output` is `None` for a call that has given back nothing.
fn brings_the_call(desk: &mut Desk, output: Option<&str>) {
    let (number, params) = desk.take(PAGE);
    let ordinal = params["messageOrdinal"].as_u64().unwrap();
    let mut answer = desk.chat.exact(ordinal).unwrap();
    for part in answer["messages"][0]["parts"].as_array_mut().unwrap() {
        if part["type"] == "tool" {
            part["content"] = json!(output);
        }
    }
    desk.answer(number, Ok(&json!({ "result": answer })));
}

/// When the page was shown first, if the whole call and the detail come so long after the opening.
fn shown_after(desk: &mut Desk, whole: Option<i64>, detail: Option<i64>) -> i64 {
    for ms in 0..=2_000 {
        if whole == Some(ms) {
            brings_the_call(desk, Some("three quays\n"));
        }
        if detail == Some(ms) {
            let (number, _) = desk.take(DETAIL);
            desk.answer(number, Ok(&json!({ "result": { "detail": kept() } })));
        }
        if desk.over.step.is_some() {
            return ms;
        }
        desk.wait(1);
    }
    panic!("it's never shown");
}

/// There's one wait for all, and it's counted from the opening of the page.
#[test]
fn the_first_showing_waits_for_the_output_and_the_detail_together() {
    let makers = Makers::of_code_tools();
    let never = None;
    for (whole, first) in [(Some(300), 300), (Some(800), 500), (never, 500)] {
        let mut desk = opened("ramp.rs", &makers, Some(12));
        assert_eq!(shown_after(&mut desk, whole, never), first, "{whole:?}");
        let is_here = first == 300;
        let shown = desk.step();
        assert_eq!(shown.whole == Whole::Here, is_here);
        assert_eq!(says(shown).contains("three quays"), is_here);
    }
    for (whole, detail, first) in [
        (Some(300), Some(100), 300),
        (Some(100), Some(300), 300),
        (Some(400), Some(800), 500),
        (Some(800), Some(400), 500),
        (never, Some(300), 500),
        (Some(300), never, 500),
        (never, never, 500),
    ] {
        let mut desk = opened("make harbour", &makers, Some(12));
        let shown = shown_after(&mut desk, whole, detail);
        assert_eq!(shown, first, "{whole:?} {detail:?}");
    }
    // The list says that there's none, or it doesn't say that there's any.
    for size in [Some(0), None] {
        let mut desk = opened("ramp.rs", &makers, size);
        assert_eq!(shown_after(&mut desk, never, never), 0, "{size:?}");
    }
}

/// A page with one box, for the output of its call.
fn with_a_box() -> Makers {
    // The checksum of the template below. A wrong one leaves the page plain.
    let digest = "sha256:e9925e59cf79019ac0eb55c2ad457746839c1470e8c161a97b1be4ce1487704d";
    let mut makers = Makers::of_code_tools();
    makers.views[READ]["page"] = digest.into();
    let source = "<CardHeader title=\"Search\" />\n\n<Slot width=\"fill\" needs={view.output}>\n\
                  <Badge text=\"Found\" />\n</Slot>\n";
    let catalog = "sha256:91c70fc8da7937f8c1acfa4d7b41c0ac4a716fde3a224d14124b65bcaaedc0e1";
    let template = json!({
        "schema": "occipital.template/1", "profile": "tool_page", "executionDialect": "1.0", "reads": [],
        "catalog": { "version": "1.1", "digest": catalog }, "source": source,
    });
    makers
        .templates
        .insert(digest.into(), json!({ "template": template }));
    makers
}

/// What the box has in it. `None` once the output is there.
fn holds(desk: &Desk) -> Option<Holds> {
    let StepPage::Card(page) = &desk.step().page else {
        panic!("{:?}", desk.step().page);
    };
    page.parts.iter().find_map(|part| match part.shows {
        Shows::Slot { holds, .. } => Some(holds),
        _ => None,
    })
}

#[test]
fn nothing_was_kept_is_only_said_when_the_computer_has_said_so() {
    let makers = with_a_box();
    let mut desk = opened("ramp.rs", &makers, Some(12));
    desk.wait(499);
    assert!(desk.over.step.is_none());
    desk.wait(1);
    assert_eq!(holds(&desk), Some(Holds::Comes));
    // It's refused. Something is there, but nobody can say what.
    let (number, _) = desk.take(PAGE);
    desk.answer(number, Err(refused("internal", "no", None)));
    assert_eq!(desk.step().whole, Whole::Failed);
    assert_eq!(holds(&desk), Some(Holds::Parts));
    desk.give(Event::Step(StepAct::Again));
    assert_eq!(holds(&desk), Some(Holds::Comes));
    // The whole call is here, and there's nothing in it.
    brings_the_call(&mut desk, None);
    assert_eq!(desk.step().whole, Whole::Here);
    assert_eq!(holds(&desk), Some(Holds::NotKept));

    let mut desk = opened("ramp.rs", &makers, Some(12));
    brings_the_call(&mut desk, Some("three quays\n"));
    assert_eq!(holds(&desk), None, "it's there with the first showing");

    // The list has said it already, so nobody needs to wait for the whole call.
    let desk = opened("ramp.rs", &makers, Some(0));
    assert_eq!(desk.step().whole, Whole::Reading);
    assert_eq!(holds(&desk), Some(Holds::NotKept));
    // It says nothing about it.
    let desk = opened("ramp.rs", &makers, None);
    assert_eq!(holds(&desk), Some(Holds::Comes));
}

/* ------------------------------------------------------------ the reads */

macro_rules! recorded {
    ($set:literal, $name:literal) => {
        serde_json::from_str::<Value>(include_str!(concat!(
            "../../../phone-display/fixtures/",
            $set,
            "/",
            $name,
            ".json"
        )))
        .expect("a recorded answer")
    };
}

const VIEW_READ: &str = "session.view_read";

/// The recorded chat, whose view declares five reads by their names. The page of the call that goes on in the background is open.
fn desk() -> Desk {
    let mut page = recorded!("phone-reader-view-read-v2", "01-page");
    // The first call has answered, as the set says. A page of the old form has only the size of its answer for that.
    page["result"]["messages"][1]["parts"][0]["finishedAtMs"] = 1_793_500_002_000_i64.into();
    let mut desk = Desk::open("broca", "alfonso:head", &page);
    desk.wait(1_000);
    let (number, _) = desk.take("display.views");
    let views = recorded!("phone-reader-view-read-v2", "10-views");
    desk.answer(number, Ok(&views));
    for _ in 0..2 {
        let (number, params) = desk.take("display.template");
        let row = recorded!("phone-reader-view-read-v2", "11-template-row");
        let its_page = recorded!("phone-reader-view-read-v2", "12-template-page");
        let of_row = recorded!("phone-reader-view-read-v2", "11-template-row.request");
        let is_row = params == of_row["params"];
        desk.answer(number, Ok(if is_row { &row } else { &its_page }));
    }
    opens(&mut desk, "ck_tests");
    desk
}

fn opens(desk: &mut Desk, call: &str) {
    let rows = desk.chats.rows();
    let its = rows.iter().find_map(|row| match &row.says {
        Says::Call(says) => says.call.clone().filter(|its| {
            let entries = desk.chat.entries();
            let mut entries = entries.iter().filter(|entry| entry.id == *its);
            entries.any(|entry| entry.content.get("callKey") == Some(&json!(call)))
        }),
        _ => None,
    });
    let call = its.unwrap_or_else(|| panic!("no {call} in {rows:#?}"));
    desk.give(Event::Step(StepAct::Open { call }));
}

/// The names of the reads that are on their way.
fn away(desk: &Desk) -> Vec<String> {
    let reads = desk.asked.iter().filter(|(_, its, _)| *its == VIEW_READ);
    let names = reads.map(|(_, _, params)| params["read"].as_str().unwrap().to_owned());
    let mut names: Vec<String> = names.collect();
    names.sort();
    names
}

fn take(desk: &mut Desk, name: &str) -> phone_chat::Number {
    let is_it = |params: &Value| params["read"] == name;
    let mut asked = desk.asked.iter();
    let at = asked.position(|(_, its, params)| *its == VIEW_READ && is_it(params));
    let at = at.unwrap_or_else(|| panic!("no {name} in {:?}", desk.asked));
    desk.asked.remove(at).0
}

fn refuses(desk: &mut Desk, name: &str, answer: &Value) {
    let number = take(desk, name);
    let code = answer["code"].as_str().unwrap();
    let refusal = refused(code, "no", answer.get("detail").cloned());
    desk.answer(number, Err(refusal));
}

#[test]
fn a_page_asks_for_what_its_view_declares_in_the_recorded_words() {
    let mut desk = desk();
    let requests = [
        recorded!("phone-reader-view-read-v2", "02-read-record-ids.request"),
        recorded!("phone-reader-view-read-v2", "03-read-input-ids.request"),
        recorded!("phone-reader-view-read-v2", "05-ids-absent.request"),
        recorded!(
            "phone-reader-view-read-v2",
            "07-provider-unavailable.request"
        ),
        recorded!("phone-reader-view-read-v2", "08-provider-refused.request"),
    ];
    let mut seen = Vec::new();
    // Four at once, and the next one when one of them is there.
    assert_eq!(away(&desk).len(), 4);
    while desk.asked.iter().any(|(_, its, _)| *its == VIEW_READ) {
        let (number, params) = desk.take(VIEW_READ);
        assert!(
            requests.iter().any(|request| request["params"] == params),
            "{params}"
        );
        seen.push(params["read"].as_str().unwrap().to_owned());
        desk.answer(number, Ok(&json!({ "result": null })));
        assert!(away(&desk).len() <= 4);
    }
    seen.sort();
    assert_eq!(seen, ["audit", "files", "output", "slow", "summary"]);
    // Nothing is read twice while nothing changes.
    desk.wait(120_000);
    assert_eq!(away(&desk), Vec::<String>::new());
}

/// How long after each refusal the next question goes out, in seconds.
#[test]
fn only_what_passes_is_tried_again() {
    let mut desk = desk();
    for name in ["files", "output", "slow"] {
        let number = take(&mut desk, name);
        desk.answer(number, Ok(&json!({ "result": {} })));
    }
    let refusal = recorded!("phone-reader-view-read-v2", "08-provider-refused");
    refuses(&mut desk, "audit", &refusal);
    let passes = recorded!("phone-reader-view-read-v2", "07-provider-unavailable");
    assert_eq!(away(&desk), ["summary"]);
    for pause in [2, 4, 8, 16, 30, 30] {
        refuses(&mut desk, "summary", &passes);
        desk.wait(pause * 1_000 - 1);
        assert_eq!(away(&desk), Vec::<String>::new(), "before {pause} s");
        desk.wait(1);
        assert_eq!(away(&desk), ["summary"], "after {pause} s");
    }
    // The same code without the word that it passes is final.
    refuses(&mut desk, "summary", &json!({ "code": "read_unavailable" }));
    desk.wait(120_000);
    assert_eq!(away(&desk), Vec::<String>::new());
}

/// The call changes: it has a completion now, and with it what one of the reads is about.
#[test]
fn a_change_of_the_call_reads_once_more_and_never_twice_at_once() {
    let mut desk = desk();
    let absent = recorded!("phone-reader-view-read-v2", "05-ids-absent");
    let refusal = recorded!("phone-reader-view-read-v2", "08-provider-refused");
    let ready = recorded!("phone-reader-view-read-v2", "02-read-record-ids");
    refuses(&mut desk, "audit", &refusal);
    refuses(&mut desk, "summary", &absent);
    for name in ["files", "slow"] {
        let number = take(&mut desk, name);
        desk.answer(number, Ok(&ready));
    }
    // One is still on its way while the call changes twice.
    assert_eq!(away(&desk), ["output"]);
    for exit in [0, 1] {
        let record = json!({ "taskId": "bg_7f3a", "exitCode": exit });
        desk.write(|chat| _ = chat.records.insert("ck_tests".into(), record));
    }
    assert_eq!(away(&desk), ["files", "output", "slow", "summary"]);
    let number = take(&mut desk, "output");
    desk.answer(number, Ok(&ready));
    // It's asked for once more, because its answer can be older than the change. What was refused for good isn't.
    assert_eq!(away(&desk), ["files", "output", "slow", "summary"]);
    for name in ["files", "output", "slow", "summary"] {
        let number = take(&mut desk, name);
        desk.answer(number, Ok(&ready));
        desk.wait(1_000);
    }
    // The three others were away in the second change.
    assert_eq!(away(&desk), ["files", "slow", "summary"]);
    for name in away(&desk) {
        let number = take(&mut desk, &name);
        desk.answer(number, Ok(&ready));
    }
    desk.wait(60_000);
    assert_eq!(away(&desk), Vec::<String>::new());
}

/// Nobody could read it, so nothing is asked for before it has answered.
#[test]
fn a_call_that_still_runs_is_not_read() {
    let mut desk = desk();
    desk.give(Event::Step(StepAct::Closed));
    assert_eq!(away(&desk), Vec::<String>::new());
    opens(&mut desk, "ck_build");
    desk.wait(60_000);
    assert_eq!(away(&desk), Vec::<String>::new());
}

/// The same call once more is another opening, and what comes for the last one is too old for it.
#[test]
fn a_late_answer_is_nothing_for_the_next_opening() {
    let mut desk = desk();
    let old = desk.asked.clone();
    let old: Vec<_> = old.iter().filter(|(_, its, _)| *its == VIEW_READ).collect();
    desk.give(Event::Step(StepAct::Closed));
    for (number, ..) in &old {
        assert!(desk.given_up.contains(number));
    }
    opens(&mut desk, "ck_tests");
    let now = away(&desk);
    assert_eq!(now.len(), 4);
    for (number, ..) in &old {
        desk.answer(*number, Ok(&json!({ "result": { "lines": ["old"] } })));
    }
    // An answer that counted would make room for the fifth one.
    assert_eq!(away(&desk), now);
}
