//! The page of a tool whose maker has drawn none: what it shows, that it waits for what is still read, and that it never jumps.

use phone_chat::fakes::{Makers, READ};
use phone_chat::phone_display::{Part, Shows, StateKind};
use phone_chat::{Event, First, StepAct, StepPage, Whole, refused};
use serde_json::{Value, json};

use crate::desk::{Desk, page_with, whole};
use crate::drawn::words;

const EXACT: &str = "session.transcript_page";
const DONE: i64 = 1_800_000_000_000;

fn sent() -> Value {
    json!({ "action": "send", "title": "Snow at the coast", "body": "Cover the northern gauge." })
}

/// An open chat with one call that has ended or still runs, and its page is asked for.
fn tapped(page: &Value) -> Desk {
    let mut desk = Desk::open("broca", "one", page);
    desk.tap(0);
    desk
}

/// The whole call is here.
fn brings(desk: &mut Desk, whole: &Value) {
    let (number, _) = desk.take(EXACT);
    desk.answer(number, Ok(whole));
}

fn parts(desk: &Desk) -> &[Part] {
    match &desk.step().page {
        StepPage::Card(page) => &page.parts,
        other => panic!("{other:?}"),
    }
}

fn state(desk: &Desk) -> Option<StateKind> {
    parts(desk).iter().find_map(|part| match &part.shows {
        Shows::State(state) => Some(state.kind),
        _ => None,
    })
}

#[test]
fn a_submitted_result_has_a_page_and_no_json() {
    let submitted = json!({
        "status": "completed", "confidence": 95, "commit_sha": "ae245ba957391c0d2e3f4a5b6c7d8e9f00112233",
        "changed_files": ["src/station.rs", "README.md"], "notes": ["Only the **coast** was checked."],
        "least_confident": [], "mutation_evidence": [], "verified": ["`cargo test` passed."],
    });
    let page = page_with(&[("submit_result", "c1", submitted, true)]);
    let mut desk = tapped(&page);
    brings(&mut desk, &whole(&page, &["The result was recorded."]));
    let step = desk.step();
    let all = format!("{:?}", step.page);
    for name in ["changed_files", "commit_sha", "least_confident", "{\\\""] {
        assert!(!all.contains(name), "{name} in {all}");
    }
    let says = words(parts(&desk));
    for word in [
        "Only the **coast** was checked.",
        "`cargo test` passed.",
        "The result was recorded.",
    ] {
        assert!(says.contains(word), "{word} isn't in {says}");
    }
    let captions = parts(&desk).iter().filter_map(|part| match &part.shows {
        Shows::Caption { label, .. } => Some(&**label),
        _ => None,
    });
    let captions: Vec<&str> = captions.collect();
    assert_eq!(captions, ["Notes", "Changed files", "Verified", "Output"]);
    // "Details" has the arguments as they were written, and the answer.
    assert!(matches!(step.first, First::Arguments(_)));
    assert!(step.output.is_some());
}

#[test]
fn a_tool_that_nobody_knows_has_the_plain_page_at_once() {
    let page = page_with(&[("station_lookup", "c1", json!({ "station": "north" }), true)]);
    let mut desk = tapped(&page);
    assert_eq!(desk.step().page, StepPage::Plain);
    brings(&mut desk, &whole(&page, &["17 mm"]));
    assert_eq!(desk.step().page, StepPage::Plain);
    assert_eq!(desk.step().whole, Whole::Here);
}

/// The recorded page of a maker, for a tool that the shared crate knows, too.
#[test]
fn a_makers_page_still_comes_first() {
    let makers = Makers::of_code_tools();
    let arguments = json!({ "pattern": "rain", "path": "src/quay.rs" });
    let mut page = page_with(&[("grep", "c1", arguments, true)]);
    let part = &mut page["result"]["messages"][0]["parts"][0];
    part["schemaPin"] = READ.into();
    part["record"] = json!({
        "outcome": "success", "path": "src/quay.rs", "readKind": "text", "shownStart": 1, "shownEnd": 1, "totalLines": 1,
    });
    // The page is opened before anybody has said whether the maker has one.
    let mut desk = tapped(&page);
    brings(&mut desk, &whole(&page, &["1: fn quay() {}\n"]));
    desk.wait(100);
    assert!(desk.over.step.is_none(), "it isn't known yet");
    let (number, _) = desk.take("display.views");
    let views = json!({ "result": { "views": { READ: makers.views[READ] } } });
    desk.answer(number, Ok(&views));
    while desk
        .asked
        .iter()
        .any(|(_, its, _)| *its == "display.template")
    {
        let (number, params) = desk.take("display.template");
        let template = &makers.templates[params["digest"].as_str().unwrap()];
        desk.answer(number, Ok(&json!({ "result": template })));
    }
    // Only a maker's page has a title of its own.
    let first = &parts(&desk)[0].shows;
    assert!(
        matches!(first, Shows::Title { title, .. } if title == "quay.rs"),
        "{first:?}"
    );
    assert_eq!(desk.over.drawn.len(), 1, "it was shown once");
}

/// Half a second at most, then a wheel. When the call is here, its page comes, and nothing takes its place any more.
#[test]
fn a_call_that_is_still_read_waits_and_then_does_not_jump() {
    let page = page_with(&[("notify", "c1", sent(), true)]);
    let answer = whole(&page, &["Notice 27 sent as attention."]);
    // It comes in time, so the page is there at once and whole.
    let mut desk = tapped(&page);
    desk.wait(499);
    assert!(desk.over.step.is_none());
    brings(&mut desk, &answer);
    assert!(words(parts(&desk)).contains("Snow at the coast"));
    assert_eq!(desk.over.drawn.len(), 1);

    let mut desk = tapped(&page);
    desk.wait(500);
    assert_eq!(desk.step().page, StepPage::Comes);
    desk.wait(5_000);
    assert_eq!(desk.over.drawn.len(), 1, "a wheel is drawn once");
    brings(&mut desk, &answer);
    let shown = desk.step().page.clone();
    assert!(words(parts(&desk)).contains("Snow at the coast"));
    // Nothing that happens now changes it, nor does the time.
    desk.write(|chat| _ = chat.person("And now?"));
    desk.wait(60_000);
    assert_eq!(desk.step().page, shown);
}

/// It can't be read. What the chat has is shown then, and it's still a page of the tool when the whole call comes after all.
#[test]
fn a_call_that_cannot_be_read_has_a_page_all_the_same() {
    let page = page_with(&[("grep", "c1", json!({ "pattern": "rain" }), true)]);
    let mut desk = tapped(&page);
    let (number, _) = desk.take(EXACT);
    desk.answer(number, Err(refused("internal", "no", None)));
    assert_eq!(desk.step().whole, Whole::Failed);
    let shown = desk.step().page.clone();
    assert!(!parts(&desk).is_empty());
    desk.give(Event::Step(StepAct::Again));
    assert_eq!(desk.step().page, shown);
    let found = "src/north.rs\n7: rain angle\n\nFound 1 match across 1 file";
    brings(&mut desk, &whole(&page, &[found]));
    assert_eq!(desk.step().whole, Whole::Here);
    assert!(parts(&desk).len() > 1 && desk.step().page != shown);
}

/// The message is stored while its call runs, so its whole arguments are here before the answer.
#[test]
fn a_page_follows_a_call_that_ends_while_it_is_open() {
    let long = "Cover the northern gauge. ".repeat(300);
    let long = long.trim();
    let sent = json!({ "action": "send", "title": "Snow at the coast", "body": long });
    let mut page = page_with(&[("notify", "c1", sent, false)]);
    // The chat's own copy has only the beginning of what was sent.
    let mut cut = page.clone();
    let part = &mut cut["result"]["messages"][0]["parts"][0];
    let shortened = json!({ "action": "send", "title": "Snow at the coast", "body": "Cover…" });
    part["arguments"] = shortened.to_string().into();
    part["argumentsTruncated"] = true.into();
    let mut desk = tapped(&cut);
    assert!(
        desk.over.step.is_none(),
        "the whole arguments are on their way"
    );
    let mut unfinished = page["result"].clone();
    unfinished["fullContentUnavailable"] = "result_pending".into();
    brings(&mut desk, &json!({ "result": unfinished }));
    assert_eq!(desk.step().whole, Whole::NotStored);
    assert_eq!(state(&desk), Some(StateKind::Runs));
    assert!(words(parts(&desk)).contains(long));

    let while_it_runs = desk.step().page.clone();
    desk.write(|chat| {
        let part = &mut chat.messages[0]["parts"][0];
        part["finishedAtMs"] = DONE.into();
        part["outputBytes"] = 28.into();
        chat.busy = false;
    });
    assert_eq!(desk.step().page, while_it_runs, "its answer is on the way");
    page["result"]["messages"][0]["parts"][0]["finishedAtMs"] = DONE.into();
    brings(&mut desk, &whole(&page, &["Notice 27 sent as attention."]));
    assert_ne!(state(&desk), Some(StateKind::Runs));
    assert!(words(parts(&desk)).contains(long));
}

/// It runs, its message isn't stored, and the chat has only a part of its arguments. That can take minutes, so the plain page shows what
/// there is, and it stays.
#[test]
fn a_running_call_with_shortened_arguments_is_plain_and_stays_so() {
    let mut page = page_with(&[("notify", "c1", sent(), false)]);
    let answer = whole(&page, &["Notice 27 sent as attention."]);
    let message = &mut page["result"]["messages"][0];
    message.as_object_mut().unwrap().remove("ordinal");
    message["parts"][0]["argumentsTruncated"] = true.into();
    let mut desk = tapped(&page);
    assert_eq!(desk.step().page, StepPage::Plain);
    desk.write(|chat| {
        chat.messages[0]["ordinal"] = 7.into();
        let part = &mut chat.messages[0]["parts"][0];
        part["finishedAtMs"] = DONE.into();
        part["outputBytes"] = 28.into();
        chat.busy = false;
    });
    brings(&mut desk, &answer);
    assert_eq!(desk.step().whole, Whole::Here);
    assert_eq!(desk.step().page, StepPage::Plain);
    // The next opening has the page of the tool.
    desk.give(Event::Step(StepAct::Closed));
    desk.tap(0);
    brings(&mut desk, &answer);
    assert!(!parts(&desk).is_empty());
}

/// The Fonso still writes the arguments, so they are no whole object. There's the wheel, and then the page.
#[test]
fn half_written_arguments_are_waited_for() {
    let mut page = page_with(&[("notify", "c1", sent(), false)]);
    let message = &mut page["result"]["messages"][0];
    message.as_object_mut().unwrap().remove("ordinal");
    let part = &mut message["parts"][0];
    let written = part["arguments"].take();
    part["arguments"] = "{\"action\":\"send\",\"title\":\"Sn".into();
    let mut desk = tapped(&page);
    desk.wait(500);
    assert_eq!(desk.step().page, StepPage::Comes);
    desk.write(|chat| chat.messages[0]["parts"][0]["arguments"] = written);
    assert_eq!(state(&desk), Some(StateKind::Runs));
    assert!(words(parts(&desk)).contains("Snow at the coast"));
}

/// The chat says that it has ended, but its message was never stored. Nobody will say so, and a wheel may not turn for ever.
#[test]
fn a_call_that_is_never_stored_is_waited_for_only_a_while() {
    for (ended, shown) in [(DONE, StepPage::Comes), (DONE - 60_000, StepPage::Plain)] {
        let mut page = page_with(&[("notify", "c1", sent(), true)]);
        let message = &mut page["result"]["messages"][0];
        message.as_object_mut().unwrap().remove("ordinal");
        message["parts"][0]["finishedAtMs"] = ended.into();
        let mut desk = tapped(&page);
        desk.wait(500);
        assert_eq!(desk.step().page, shown);
        desk.wait(20_000);
        assert_eq!(desk.step().page, StepPage::Plain);
    }
}

/// No tool gives its pictures a name. They show on the page by their checksums, whichever tool it was.
#[test]
fn a_picture_without_a_name_shows_on_the_page() {
    let checksum = "a94a8fe5ccb19ba61c4c0873d391e987982fbbd3a94a8fe5ccb19ba61c4c0873";
    let arguments = json!({ "target": "coast.png" });
    let page = page_with(&[("aft_outline", "c1", arguments, true)]);
    let mut desk = tapped(&page);
    let mut answer = whole(&page, &["Read image attachment"]);
    answer["result"]["messages"][0]["parts"][0]["media"] = json!([{
        "type": "file", "mime": "image/png", "byteCount": 48_210, "sha256": checksum, "width": 1_280, "height": 800,
    }]);
    brings(&mut desk, &answer);
    let shown = parts(&desk).iter().filter_map(|part| match &part.shows {
        Shows::Picture { name } => Some(&**name),
        _ => None,
    });
    assert_eq!(shown.collect::<Vec<_>>(), [checksum]);
    // By the same name the page has what is needed to load it.
    let [picture] = &desk.step().pictures[..] else {
        panic!("{:?}", desk.step().pictures);
    };
    let key = phone_documents::PictureKey::Checksum(checksum.into());
    assert_eq!(picture.key, key);
}

#[test]
fn a_fonso_on_the_page_is_named_as_the_phone_calls_it() {
    let wren = "agent_a1a1a1a1a1a1a1a1";
    let arguments = json!({ "action": "read", "pmid": "pm_1234567890abcdef" });
    let page = page_with(&[("peer_inbox", "c1", arguments, true)]);
    let mut desk = tapped(&page);
    let message = format!(
        "pmid=pm_1234567890abcdef from={wren} urgency=low sent=11m ago state=already-read\n\nThe lid is open."
    );
    brings(&mut desk, &whole(&page, &[&message]));
    let named = |desk: &Desk| {
        let mut fonsos = desk.step().fonsos.iter();
        let its = fonsos.find(|its| its.id == wren);
        its.expect("it has a creature").name.clone()
    };
    assert_eq!(named(&desk), None, "an id is no name");
    let juniper = vec![(wren.into(), Some("Juniper".into()))];
    desk.give(Event::Names(juniper));
    assert_eq!(named(&desk).as_deref(), Some("Juniper"));
    let from = parts(&desk).iter().find_map(|part| match &part.shows {
        Shows::Parties { from, .. } => Some(&**from),
        _ => None,
    });
    assert_eq!(from, Some(wren), "the creature is drawn by the id");
}
