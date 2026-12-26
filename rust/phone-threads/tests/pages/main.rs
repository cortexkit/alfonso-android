//! Pages made from recorded conversations, and individual paging and refresh rules.

use std::fs;
use std::path::Path;

use phone_threads::{
    Action, End, Event, OnThread, Phase, Position, Query, Route, Routes, Thread, ThreadPage,
};
use phone_words::Target;
use serde_json::{Value, json};

mod reading;

fn recorded(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/peer-thread-v2")
        .join(name);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn hear(thread: &mut Thread, event: Event) -> Vec<Action> {
    thread.handle(event, 0)
}

fn opening(other: &str, at: Option<&str>, alternate: Option<Route>) -> (Thread, u64, Query) {
    opening_pair("agent_a", other, at, alternate)
}

fn opening_pair(
    agent: &str,
    other: &str,
    at: Option<&str>,
    alternate: Option<Route>,
) -> (Thread, u64, Query) {
    let mut thread = Thread::new(agent.into(), other.into(), at.map(str::to_owned));
    let (ticket, _, query) = asks(hear(
        &mut thread,
        Event::Routes(Routes {
            primary: Route::Ready(1),
            alternate,
        }),
    ));
    (thread, ticket, query)
}

fn asks(actions: Vec<Action>) -> (u64, u64, Query) {
    let [Action::Ask(ticket, session, query)]: [Action; 1] = actions.try_into().expect("one read")
    else {
        panic!("expected a read");
    };
    (ticket, session, query)
}

fn answers(thread: &mut Thread, ticket: u64, reply: &Value) -> Vec<Action> {
    hear(
        thread,
        Event::Answered(ticket, End::Body(reply.to_string().into_bytes())),
    )
}

fn ids(page: &ThreadPage) -> Vec<&str> {
    page.groups
        .iter()
        .flat_map(|group| group.messages.iter().map(|message| &*message.id))
        .collect()
}

#[test]
fn a_retained_message_lends_out_its_source_and_displayed_words() {
    let (mut thread, ticket, _) = opening("agent_b", None, None);
    let mut reply = recorded("first-page.json")["reply"].clone();
    let source =
        "/work/garden.md and <https://example.test/>\n\n```mermaid\ngraph TD; A --> B\n```";
    reply["result"]["messages"][0]["body"] = source.into();
    answers(&mut thread, ticket, &reply);
    assert!(thread.words_of_message("pm_missing").is_none());
    let (raw, words) = thread.words_of_message("pm_07").unwrap();
    let page = thread.page();
    let message = page
        .groups
        .iter()
        .flat_map(|group| &group.messages)
        .find(|message| &*message.id == "pm_07")
        .unwrap();
    assert_eq!(raw, source);
    assert!(std::ptr::eq(words, &*message.words));
    assert!(matches!(words.targets().as_slice(), [Target::Web { .. }]));
}

#[test]
fn every_recorded_answer_has_a_page() {
    // The snapshots name ids in screen order and both independently paged edges.
    let cases: &[(&str, Phase, &[&str], bool, bool)] = &[
        (
            "around-newer-page.json",
            Phase::Read,
            &["pm_05", "pm_06"],
            false,
            true,
        ),
        (
            "around-newest.json",
            Phase::Read,
            &["pm_05", "pm_06", "pm_07"],
            true,
            false,
        ),
        (
            "around-next-page.json",
            Phase::Read,
            &["pm_01"],
            false,
            false,
        ),
        (
            "around-page.json",
            Phase::Read,
            &["pm_02", "pm_03", "pm_04"],
            true,
            true,
        ),
        (
            "first-page.json",
            Phase::Read,
            &["pm_03", "pm_04", "pm_05", "pm_06", "pm_07"],
            true,
            false,
        ),
        (
            "next-page.json",
            Phase::Read,
            &["pm_01", "pm_02"],
            false,
            false,
        ),
        (
            "refused-around-outside-pair.json",
            Phase::Refused,
            &[],
            false,
            false,
        ),
        (
            "refused-around-with-before.json",
            Phase::Refused,
            &[],
            false,
            false,
        ),
        (
            "refused-cursor-direction.json",
            Phase::Refused,
            &[],
            false,
            false,
        ),
        (
            "refused-discarded-around.json",
            Phase::Read,
            &[],
            false,
            false,
        ),
        (
            "refused-non-operator.json",
            Phase::Refused,
            &[],
            false,
            false,
        ),
        (
            "refused-unknown-around.json",
            Phase::Read,
            &[],
            false,
            false,
        ),
        (
            "two-way.json",
            Phase::Read,
            &[
                "pm_01", "pm_02", "pm_03", "pm_04", "pm_05", "pm_06", "pm_07",
            ],
            false,
            false,
        ),
        ("unknown-agent.json", Phase::Read, &[], false, false),
    ];
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/peer-thread-v2");
    let mut disk: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .filter(|file| file.ends_with(".json"))
        .collect();
    disk.sort_unstable();
    assert_eq!(disk, cases.iter().map(|case| case.0).collect::<Vec<_>>());

    for (name, phase, expected, older, newer) in cases {
        let vector = recorded(name);
        let params = &vector["request"]["params"];
        let target = params["around"].as_str();
        let (mut thread, ticket, _) = opening_pair(
            params["agent_a"].as_str().unwrap(),
            params["agent_b"].as_str().unwrap(),
            target,
            None,
        );
        let mut actions = answers(&mut thread, ticket, &vector["reply"]);
        let mut anchor = target.filter(|id| expected.contains(id));
        if matches!(
            *name,
            "refused-discarded-around.json" | "refused-unknown-around.json"
        ) {
            let (ticket, _, query) = asks(actions);
            assert_eq!(query.position, Position::Newest);
            actions = answers(&mut thread, ticket, &json!({"messages": []}));
            anchor = None;
        }
        assert!(actions.is_empty(), "{name}");
        let page = thread.page();
        assert_eq!(
            (
                page.phase,
                ids(&page).as_slice(),
                page.more_older,
                page.more_newer,
                page.anchor.as_deref()
            ),
            (*phase, *expected, *older, *newer, anchor),
            "{name}"
        );
    }
}

#[test]
fn recorded_anchor_reads_both_ways_without_gaps_in_either_scroll_order() {
    let around = recorded("around-page.json");
    let first = recorded("first-page.json");
    let older = recorded("around-next-page.json");
    let newer = recorded("around-newer-page.json");
    let all = recorded("two-way.json");
    let expected = [
        "pm_01", "pm_02", "pm_03", "pm_04", "pm_05", "pm_06", "pm_07",
    ];
    for directions in [
        [OnThread::Older, OnThread::Newer],
        [OnThread::Newer, OnThread::Older],
    ] {
        let (mut thread, ticket, query) = opening("agent_b", Some("pm_03"), None);
        assert_eq!(query.position, Position::Around("pm_03".into()));
        assert_eq!(query.params()["limit"], 50);
        answers(&mut thread, ticket, &around["reply"]);
        for direction in directions {
            let (ticket, _, query) = asks(hear(&mut thread, Event::Input(direction.clone())));
            assert!(hear(&mut thread, Event::Input(OnThread::Older)).is_empty());
            let vector = if direction == OnThread::Older {
                &older
            } else {
                &newer
            };
            let param = if direction == OnThread::Older {
                "before"
            } else {
                "after"
            };
            assert_eq!(query.params()[param], vector["request"]["params"][param]);
            answers(&mut thread, ticket, &vector["reply"]);
            if direction == OnThread::Newer {
                let (ticket, _, query) = asks(hear(&mut thread, Event::Input(direction)));
                assert_eq!(query.params()["after"], newer["reply"]["result"]["newer"]);
                // This final continuation has no recording; only the newest recorded message follows pm_06.
                answers(
                    &mut thread,
                    ticket,
                    &json!({"messages": [first["reply"]["result"]["messages"][0]]}),
                );
            }
        }
        let page = thread.page();
        assert_eq!(ids(&page), expected);
        assert!(!page.more_older && !page.more_newer);
        assert_eq!(page.anchor.as_deref(), Some("pm_03"));

        let (mut whole, ticket, _) = opening("agent_b", None, None);
        answers(&mut whole, ticket, &all["reply"]);
        assert_eq!(page.groups, whole.page().groups);
        assert!(
            page.groups
                .windows(2)
                .all(|pair| pair[0].side != pair[1].side)
        );
        assert!(
            page.groups
                .iter()
                .all(|group| group.messages.last().unwrap().sent_at == group.sent_at)
        );
    }

    let (mut thread, ticket, _) = opening("agent_b", None, None);
    answers(&mut thread, ticket, &first["reply"]);
    let (ticket, _, query) = asks(hear(&mut thread, Event::Input(OnThread::Older)));
    let next = recorded("next-page.json");
    assert_eq!(
        query.params()["before"],
        next["request"]["params"]["before"]
    );
    answers(&mut thread, ticket, &next["reply"]);
    assert_eq!(ids(&thread.page()), expected);
}
