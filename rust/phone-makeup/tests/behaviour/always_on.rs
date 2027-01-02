//! The tools that every Fonso has without a choice: what of them stands on the page, and that nothing of them can be changed or sent.

use std::path::Path;

use crate::support::*;

const BOARD: &str = "prefrontal:board/v1";
const ROOMS: &str = "prefrontal:rooms/v1";

/// The recorded rows with this name.
fn recorded(name: &str) -> Value {
    let file = "fixtures/agent-configuration-v1/always-on.json";
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).expect("a sample");
    let samples: Value = serde_json::from_slice(&bytes).expect("it's JSON");
    assert!(samples[name].is_array(), "{name}");
    samples[name].clone()
}

fn with(always_on: Value) -> Answers {
    let mut answers = Answers::default();
    answers.configuration["alwaysOn"] = always_on;
    answers
}

fn page(always_on: Value) -> Phone {
    Phone::opens(with(always_on), Tab::Tools)
}

#[track_caller]
fn row(phone: &Phone, tag: &str) -> AlwaysOnRow {
    match phone.row(Tab::Tools, &Key::AlwaysOn(tag.into())) {
        Row::AlwaysOn(row) => row,
        other => panic!("{other:?}"),
    }
}

fn missing(always_on: Value, tag: &str) -> Vec<String> {
    let row = row(&page(always_on), tag);
    row.missing.iter().map(ToString::to_string).collect()
}

#[test]
fn the_recorded_rows_say_which_tools_are_missing() {
    let board = AlwaysOnRow {
        name: "Board".into(),
        summary: Some(
            "Keeps a board of open work that the person and other Fonsos can see.".into(),
        ),
        missing: Vec::new(),
    };
    // Before the chat has started, nobody knows what it will have, so nothing is missing.
    for name in ["before_the_chat_started", "in_the_chat"] {
        assert_eq!(row(&page(recorded(name)), BOARD), board, "{name}");
    }
    assert_eq!(missing(recorded("missing_in_the_chat"), BOARD), ["board"]);
    let rooms = row(&page(recorded("one_of_two_missing")), ROOMS);
    assert_eq!(&*rooms.name, "Rooms and meetings");
    assert_eq!(rooms.missing, ["room_wait".into()]);
}

#[test]
fn every_missing_tool_is_named_in_the_order_of_the_answer() {
    let mut rows = recorded("one_of_two_missing");
    rows[0]["tools"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "room_send", "in_chat": false}));
    assert_eq!(missing(rows, ROOMS), ["room_wait", "room_send"]);
}

#[test]
fn the_group_stands_between_those_of_the_persona_and_the_other_tools() {
    let mut rows = recorded("in_the_chat");
    let rooms = recorded("one_of_two_missing")[0].clone();
    rows.as_array_mut().unwrap().push(rooms);
    let phone = page(rows);
    let lines = phone.rows(Tab::Tools);
    let keys: Vec<&Key> = lines.iter().map(|line| &line.key).collect();
    assert_eq!(
        keys,
        [
            &Key::Group(Group::Tools(Need::Mandatory)),
            &Key::Tool("board".into()),
            &Key::Group(Group::Tools(Need::Optional)),
            &Key::Tool("code".into()),
            &Key::Group(Group::AlwaysOn),
            &Key::AlwaysOn(BOARD.into()),
            &Key::AlwaysOn(ROOMS.into()),
            &Key::Group(Group::OtherTools),
            &Key::Tool("web".into()),
        ]
    );
    let count = Row::Group {
        count: Some(2),
        on: None,
    };
    assert_eq!(phone.row(Tab::Tools, &Key::Group(Group::AlwaysOn)), count);
}

#[test]
fn an_older_computer_and_an_empty_list_have_no_group() {
    let older = Phone::open(Tab::Tools).rows(Tab::Tools);
    assert!(
        older
            .iter()
            .all(|line| line.key != Key::Group(Group::AlwaysOn))
    );
    for nothing in [json!([]), Value::Null] {
        assert_eq!(page(nothing).rows(Tab::Tools), older);
    }
}

#[test]
fn a_broken_row_is_left_out_and_counted_like_any_other_tool() {
    let whole = recorded("one_of_two_missing")[0].clone();
    let changed = |member: &str, to: Value| {
        let mut row = whole.clone();
        row["tag"] = "broken".into();
        row[member] = to;
        row
    };
    let broken = [
        json!(5),
        json!({"tag": "broken"}),
        changed("tag", Value::Null),
        changed("title", json!(7)),
        changed("tools", json!("board")),
        changed("tools", json!([{"in_chat": false}])),
        // Something else than yes or no could mean either, so the row says nothing about it.
        changed("tools", json!([{"name": "room", "in_chat": "no"}])),
        whole.clone(),
    ];
    for broken in broken {
        let phone = page(json!([whole, broken]));
        assert_eq!(row(&phone, ROOMS).missing, ["room_wait".into()], "{broken}");
        let count = Row::Group {
            count: Some(1),
            on: None,
        };
        let heading = phone.row(Tab::Tools, &Key::Group(Group::AlwaysOn));
        assert_eq!(heading, count, "{broken}");
        let said = phone.remarks(Tab::Tools);
        assert_eq!(said, [Remark::Unreadable(1)], "{broken}");
        assert!(phone.tool("code").can_change, "{broken}");
    }
}

#[test]
fn nothing_of_it_is_counted_changed_or_saved() {
    let mut phone = Phone::closed(with(recorded("missing_in_the_chat")));
    phone.event(Event::SetupRests);
    phone.answer_all();
    let of_the_persona = Summary {
        tools: 2,
        flows: 2,
        skills: Some(2),
    };
    assert_eq!(phone.updates, [Update::Summary(of_the_persona)]);

    phone.event(Event::Opens(Tab::Tools));
    phone.answer_all();
    // The page has nothing to tap there. If a tap came all the same, it would change nothing.
    let way = Way::Search;
    for tap in [
        check(BOARD, false),
        Tap::Way {
            tag: BOARD.into(),
            way,
        },
    ] {
        phone.tap(tap);
        assert_eq!(phone.bar.changes, 0);
    }
    phone.tap(check("code", false));
    assert_eq!(phone.bar.changes, 1);
    phone.save();
    let (_, call) = phone.step();
    assert_eq!(call.operation, "agent.configure");
    assert!(call.params.contains("\"code\""), "{}", call.params);
    assert!(!call.params.contains(BOARD), "{}", call.params);
    assert!(!call.params.contains("alwaysOn"), "{}", call.params);
    assert_eq!(phone.steps, []);
}
