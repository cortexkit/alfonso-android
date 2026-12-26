//! The page of a tool whose maker has drawn none: whose page it is, when it's shown, and that it stays what it is.

use std::sync::Arc;

use phone_display::*;
use serde_json::json;

use crate::phone::{Phone, Store, chat, studio};
use crate::stranger::page_call;
use crate::support::{template, view, words};

const PIN: &str = "tp1:notify:one:1";
const SENT: &str = r#"{"action":"send","title":"Snow at the coast"}"#;

/// The call of a tool that has ended, with everything of it.
fn call(tool: &str, arguments: &str) -> PageCall {
    let input = serde_json::from_str(arguments).unwrap_or_default();
    PageCall {
        output: Some("Notice 27 sent as attention.".into()),
        tool: Some(Arc::new(ToolCall {
            tool: tool.into(),
            arguments: Some(arguments.into()),
            ..ToolCall::default()
        })),
        pin: Some(PIN.into()),
        ..page_call(input)
    }
}

/// The same while it runs.
fn running(mut call: PageCall) -> PageCall {
    let its = Arc::make_mut(&mut call.call);
    (its.runs, its.end, its.ended, its.output_bytes) = (true, None, None, None);
    call.output = None;
    call
}

fn with(mut call: PageCall, change: impl FnOnce(&mut ToolCall)) -> PageCall {
    change(Arc::make_mut(call.tool.as_mut().unwrap()));
    call
}

/// What the call shows now. Nothing is answered yet.
fn tells(phone: &mut Phone, call: PageCall) -> Page {
    phone.event(Event::Page(chat(), Some(call.into())));
    phone.screen().page.clone().expect("a page")
}

/// A phone at a computer whose maker has this page, or none.
fn phone(page: Option<&str>) -> Phone {
    let page = page.map(|source| template("tool_page", source));
    let digest = page.as_ref().map(|page| page.0.as_str());
    let views = [(PIN.to_owned(), view(1, None, digest))].into();
    let mut phone = Phone::with(views, page.into_iter().collect());
    phone.opens(&[]);
    phone
}

const OURS: &str = "Snow at the coast";

fn is_ours(page: &Page) -> bool {
    let Page::Card(card) = page else { return false };
    card.parts
        .iter()
        .any(|part| matches!(&part.shows, Shows::Source(source) if source.text.contains(OURS)))
}

#[test]
fn the_makers_page_comes_first() {
    let mut phone = phone(Some("<TextContent text=\"By the maker\" />"));
    // Nobody knows yet what the maker has, and then that its template is on the way.
    assert_eq!(tells(&mut phone, call("notify", SENT)), Page::Comes);
    phone.comes_to_rest();
    let Some(Page::Card(card)) = &phone.screen().page else {
        panic!("{:?}", phone.screen().page);
    };
    assert_eq!(words(&card.parts), "By the maker");
}

/// Nothing of such a page can be drawn before its detail is there, and that's asked for only now.
#[test]
fn a_makers_page_that_is_still_empty_is_waited_for() {
    let source = "<TextContent text={view.detail.said ?? \"\"} />";
    let mut phone = phone(Some(source));
    tells(&mut phone, call("notify", SENT));
    phone.comes_to_rest();
    assert_eq!(phone.screen().page, Some(Page::Comes));
    let rest = |rest| PageCall {
        rest,
        ..call("notify", SENT)
    };
    assert_eq!(tells(&mut phone, rest(Rest::Comes)), Page::Comes);
    let detail = Some(Arc::new(json!({ "said": "By the maker" })));
    let whole = PageCall {
        detail,
        ..call("notify", SENT)
    };
    let Page::Card(card) = tells(&mut phone, whole) else {
        panic!("{:?}", phone.screen().page);
    };
    assert_eq!(words(&card.parts), "By the maker");
    // Where there's none, the maker's page is empty for good.
    let mut phone = self::phone(Some(source));
    tells(&mut phone, call("notify", SENT));
    phone.comes_to_rest();
    assert!(is_ours(&tells(&mut phone, rest(Rest::Nothing))));
}

#[test]
fn without_a_page_of_the_maker_it_is_ours() {
    let mut phone = phone(None);
    assert_eq!(tells(&mut phone, call("notify", SENT)), Page::Comes);
    phone.comes_to_rest();
    assert!(is_ours(phone.screen().page.as_ref().unwrap()));
    // The maker is unknown there, or what it has drawn is for another version of the app.
    for (pin, page) in [("tp1:other:one:1", None), (PIN, Some("<Unknown />"))] {
        let mut phone = self::phone(page);
        let call = PageCall {
            pin: Some(pin.into()),
            ..call("notify", SENT)
        };
        tells(&mut phone, call);
        phone.comes_to_rest();
        assert!(is_ours(phone.screen().page.as_ref().unwrap()), "{pin}");
    }
}

/// Nobody can say soon whether the maker has a page, so nobody waits for it. When it comes after all, the person reads the other one.
#[test]
fn without_a_computer_nothing_is_waited_for() {
    let page = template("tool_page", "<TextContent text=\"By the maker\" />");
    let computer = crate::phone::Computer {
        views: [(PIN.to_owned(), view(1, None, Some(&page.0)))].into(),
        templates: [page].into(),
    };
    let mut phone = Phone::new([(studio(), computer)].into(), Store::default());
    phone.opens(&[]);
    let shown = tells(&mut phone, call("notify", SENT));
    assert!(is_ours(&shown), "{shown:?}");
    phone.event(Event::Answers(studio()));
    phone.comes_to_rest();
    assert_eq!(phone.screen().page, Some(shown));
    // The next opening has it.
    phone.event(Event::Page(chat(), None));
    tells(&mut phone, call("notify", SENT));
    phone.comes_to_rest();
    let Some(Page::Card(card)) = &phone.screen().page else {
        panic!("{:?}", phone.screen().page);
    };
    assert_eq!(words(&card.parts), "By the maker");
}

#[test]
fn a_tool_that_nobody_knows_and_those_with_pages_of_our_own_are_plain_at_once() {
    for (tool, arguments) in [
        ("station_lookup", r#"{"station":"north"}"#),
        ("bash", r#"{"command":"ls"}"#),
        ("mcp__aft__read", r#"{"path":"src/quay.rs"}"#),
        ("edit", r#"{"path":"src/quay.rs"}"#),
    ] {
        let mut phone = phone(None);
        assert_eq!(
            tells(&mut phone, call(tool, arguments)),
            Page::Plain,
            "{tool}"
        );
        phone.comes_to_rest();
        assert_eq!(phone.screen().page, Some(Page::Plain), "{tool}");
    }
    // The program that runs a Fonso can put a word of its own before a tool's name.
    let mut phone = phone(None);
    let known = call("functions.notify", SENT);
    assert_ne!(tells(&mut phone, known), Page::Plain);
}

/// It runs, ends, is read, and gets its answer. All the time it's the page of its tool, and it never goes back.
#[test]
fn a_page_follows_its_call_to_the_end() {
    let mut phone = phone(None);
    let whole = call("notify", SENT);
    tells(&mut phone, running(whole.clone()));
    phone.comes_to_rest();
    let while_it_runs = phone.screen().page.clone().unwrap();
    assert!(is_ours(&while_it_runs));
    let state = |page: &Page| match page {
        Page::Card(card) => card.parts.iter().find_map(|part| match &part.shows {
            Shows::State(state) => Some(state.kind),
            _ => None,
        }),
        other => panic!("{other:?}"),
    };
    assert_eq!(state(&while_it_runs), Some(StateKind::Runs));
    // It has ended, and its answer is on the way.
    let ended = PageCall {
        output: None,
        ..whole.clone()
    };
    let shown = tells(&mut phone, with(ended.clone(), |tool| tool.comes = true));
    assert_eq!(shown, while_it_runs);
    // It couldn't be read. What is known is still a page of its tool, and nothing in it runs any more.
    let lost = tells(&mut phone, ended);
    assert_eq!(state(&lost), None);
    let shown = tells(&mut phone, whole);
    assert!(
        is_ours(&shown) && state(&shown) != Some(StateKind::Runs),
        "{shown:?}"
    );
}

/// The arguments are shortened, and the whole ones can't be read before the end. The plain page has what there is, and stays.
#[test]
fn a_plain_page_that_stands_stays_plain() {
    let mut phone = phone(None);
    tells(&mut phone, call("station_lookup", "{}"));
    phone.comes_to_rest();
    phone.event(Event::Page(chat(), None));
    let whole = call("notify", SENT);
    let cut = with(running(whole.clone()), |tool| tool.is_cut = true);
    assert_eq!(tells(&mut phone, cut), Page::Plain);
    assert_eq!(tells(&mut phone, whole.clone()), Page::Plain);
    // The call can get its pin only now. It's the same page all the same.
    let other = PageCall {
        pin: None,
        ..whole.clone()
    };
    assert_eq!(tells(&mut phone, other), Page::Plain);
    phone.event(Event::Page(chat(), None));
    assert!(is_ours(&tells(&mut phone, whole)));
}
