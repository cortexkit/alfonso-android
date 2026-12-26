//! What the maker's page of a call reads beside the call, and what an empty place on it says until that's here.

use phone_display::*;
use serde_json::{Value, json};

use crate::iphone::PIN;
use crate::phone::{Phone, chat};
use crate::stranger::{page, page_call};
use crate::support::{Set, aft, magic_context, providers, template, view};

/// What the page of this call says that it reads.
fn needs(set: &Set, pin: &str) -> Vec<Needs> {
    let mut phone = Phone::of(set);
    opens(&mut phone, pin);
    phone.screen().needs.clone()
}

fn opens(phone: &mut Phone, pin: &str) {
    phone.opens(&[pin]);
    phone.comes_to_rest();
    let call = PageCall {
        pin: Some(pin.into()),
        ..page_call(json!({}))
    };
    // More of the call comes, and nothing is said once more.
    for output in [None, Some("one")] {
        let output = output.map(std::sync::Arc::from);
        let call = PageCall {
            output,
            ..call.clone()
        };
        phone.event(Event::Page(chat(), Some(call.into())));
        phone.comes_to_rest();
    }
}

fn pin(set: &Set, tool: &str) -> String {
    let mut pins = set.views.keys().map(String::as_str);
    let found = pins.find(|pin| pin.contains(&format!(":{tool}:")));
    found.expect("a recorded view").to_owned()
}

fn some(output: bool, detail: bool, live: bool, reads: &[&str]) -> Vec<Needs> {
    let reads = reads.iter().map(|&name| name.to_owned()).collect();
    vec![Needs {
        output,
        detail,
        live,
        reads,
    }]
}

#[test]
fn recorded_pages_say_what_they_read() {
    let (code_tools, commands, context) = (aft(), providers(), magic_context());
    assert_eq!(
        needs(&code_tools, &pin(&code_tools, "grep")),
        some(true, false, false, &[])
    );
    assert_eq!(
        needs(&commands, &pin(&commands, "bash")),
        some(true, true, false, &[])
    );
    assert_eq!(
        needs(&context, &pin(&context, "ctx_search")),
        some(true, true, false, &[])
    );
    let notes = needs(&context, &pin(&context, "ctx_note"));
    assert_eq!(notes, some(true, false, false, &["notes"]));
}

/// The set has one more read, without a name. No app asks for that one.
#[test]
fn a_page_reads_what_its_view_declares() {
    let file = |name: &str| {
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/fixtures/phone-reader-view-read-v2"
        );
        std::fs::read(format!("{folder}/{name}.json")).unwrap()
    };
    let views: Value = serde_json::from_slice(&file("10-views")).unwrap();
    let (pin, view) = views["result"]["views"]
        .as_object()
        .unwrap()
        .iter()
        .next()
        .unwrap();
    let digest = view["page"].as_str().unwrap().to_owned();
    let templates = [(digest, file("12-template-page"))].into();
    let mut phone = Phone::with([(pin.clone(), view.clone())].into(), templates);
    opens(&mut phone, pin);
    let declared = ["output", "files", "summary", "slow", "audit"];
    assert_eq!(phone.screen().needs, some(true, false, false, &declared));
}

/// A page of which nothing can be drawn yet has to say it, too, or nothing would ever come.
#[test]
fn a_page_without_a_word_says_what_it_waits_for() {
    let source = "<TextContent text={view.detail.output ?? view.live.output ?? \"\"} />";
    let made = template("tool_page", source);
    let views = [(PIN.to_owned(), view(1, None, Some(&made.0)))].into();
    let mut phone = Phone::with(views, [made].into());
    opens(&mut phone, PIN);
    assert_eq!(phone.screen().page, Some(Page::Plain));
    assert_eq!(phone.screen().needs, some(false, true, true, &[]));
}

#[test]
fn an_empty_place_says_whether_something_comes() {
    let source = "<CardHeader title=\"Search\" />

<Slot width=\"fill\" lines={2} needs={view.detail}>
<Badge text=\"Found\" />
</Slot>";
    let made = |rest: Rest, detail: Option<Value>, runs: bool| {
        let mut call = PageCall {
            rest,
            detail: detail.map(Into::into),
            ..page_call(json!({}))
        };
        if runs {
            let call = std::sync::Arc::make_mut(&mut call.call);
            (call.end, call.runs) = (None, true);
        }
        let Page::Card(card) = page(source, call) else {
            panic!("the maker's page");
        };
        card.parts[1].shows.clone()
    };
    let place = |holds| Shows::Slot {
        lines: 2,
        code: false,
        holds,
    };
    assert_eq!(made(Rest::Comes, None, false), place(Holds::Comes));
    assert_eq!(made(Rest::Nothing, None, false), place(Holds::NotKept));
    assert_eq!(made(Rest::Unread, None, false), place(Holds::Parts));
    // The maker can still write it.
    assert_eq!(made(Rest::Nothing, None, true), place(Holds::Comes));
    let is_filled = made(Rest::Comes, Some(json!({ "a": 1 })), false);
    assert!(matches!(is_filled, Shows::Group(_)), "{is_filled:?}");
}
