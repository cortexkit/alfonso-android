//! New tools of a server, and switching a tool off and on.

use crate::support::*;

fn waits(name: &str, revision: u32) -> Value {
    tool(name, revision, "held")
}

fn chosen(bench: &Bench) -> Vec<String> {
    let is_chosen =
        |row: &&ToolRow| matches!(row.standing, ToolStanding::Waits { chosen: true, .. });
    let tools = bench.tools();
    let names = tools
        .waiting
        .iter()
        .filter(is_chosen)
        .map(|row| row.key.as_ref().unwrap());
    names.map(|key| key.name.to_string()).collect()
}

fn read_again(bench: &mut Bench, rows: &[Value]) {
    bench.does(Event::Pull);
    bench.hears(
        "connections.overview",
        &overview("d2", &[server_row("docs", 1)]),
    );
    bench.hears("connections.tools", &tools(rows));
}

fn key_of(bench: &Bench, name: &str) -> ToolKey {
    let tools = bench.tools();
    let mut all = tools.waiting.iter().chain(&tools.others);
    let row = all.find(|row| row.key.as_ref().is_some_and(|key| *key.name == *name));
    row.expect("a tool").key.clone().unwrap()
}

/// Goes out with the list as it was.
fn goes_out(bench: &mut Bench) -> Call {
    bench.hears(
        "connections.overview",
        &overview("d1", &[server_row("docs", 1)]),
    );
    bench.call()
}

#[test]
fn what_waits_stands_first_with_the_words_of_the_server() {
    let changed = with(
        waits("edit", 2),
        json!({"held_reason": "tool_changed_requires_approval", "label": "destructive"}),
    );
    let bench = Bench::with_tools(&[tool("read", 1, "active"), waits("new", 1), changed]);
    let tools = bench.tools();
    assert_eq!((tools.waiting.len(), tools.others.len()), (2, 1));
    let row = &tools.waiting[1];
    assert_eq!(
        words(row.description.as_ref()),
        Some("What the server says")
    );
    assert_eq!(row.label, ToolLabel::Changes { destroys: true });
    let standing = ToolStanding::Waits {
        because: WaitsBecause::Changed,
        can_be_approved: true,
        chosen: true,
        is_new_here: false,
    };
    assert_eq!(row.standing, standing);
    assert_eq!((tools.approve.chosen, tools.approve.goes), (2, 2));
    assert_eq!(row.switch, None);
}

#[test]
fn an_approval_names_each_tool_with_its_revision() {
    let mut bench = Bench::with_tools(&[waits("a", 1), waits("b", 7), waits("c", 1)]);
    let tool_a = key_of(&bench, "a");
    bench.does(Event::Choose(tool_a, false));
    let approve = bench.tools().approve;
    assert_eq!(approve.goes, 2);
    bench.does(Event::Approve(approve.stamp));
    let call = goes_out(&mut bench);
    assert_eq!(call.operation, Operation::ApproveTools);
    assert!(call.may_ask_the_person);
    let sent = json!({"connection_id": "docs", "tools": [
        {"name": "b", "revision": "sha256:b7"}, {"name": "c", "revision": "sha256:c1"},
    ]});
    assert_eq!(params(&call.params), sent);
    bench.ends(&call, &json!({"outcome": "approved", "tools": ["b", "c"]}));
    // The number of those that wait stands in the list, so that one is read first.
    bench.hears(
        "connections.overview",
        &overview("d2", &[server_row("docs", 1)]),
    );
    let after = [
        waits("a", 1),
        tool("b", 7, "active"),
        tool("c", 1, "active"),
    ];
    bench.hears("connections.tools", &tools(&after));
    assert_eq!(bench.state(), Some(ChangeState::Saved));
    assert_eq!(
        chosen(&bench),
        [""; 0],
        "the one that was left out stays so"
    );
}

/// The person has read the list by then. What comes later was never read.
#[test]
fn a_tool_that_comes_or_changes_while_the_page_is_open_is_not_chosen() {
    let mut bench = Bench::with_tools(&[waits("a", 1), waits("b", 1)]);
    let stamp = bench.tools().approve.stamp;
    read_again(&mut bench, &[waits("a", 1), waits("b", 2), waits("c", 1)]);
    assert_eq!(chosen(&bench), ["a"]);
    let new: Vec<bool> = (bench.tools().waiting.iter())
        .map(|row| {
            matches!(
                row.standing,
                ToolStanding::Waits {
                    is_new_here: true,
                    ..
                }
            )
        })
        .collect();
    assert_eq!(new, [false, true, true]);
    assert_eq!(bench.tools().approve.goes, 1);
    bench.orders.clear();
    bench.does(Event::Approve(stamp));
    assert_eq!(bench.orders, [], "the button counted two");
    let tool_b = key_of(&bench, "b");
    bench.does(Event::Choose(tool_b, true));
    assert_eq!(chosen(&bench), ["a", "b"]);
    // The same through the back, and through another reading.
    bench.does(Event::Front(None));
    bench.does(Event::Front(Some(Front::Tools)));
    bench.hears(
        "connections.overview",
        &overview("d2", &[server_row("docs", 1)]),
    );
    let list = [waits("a", 1), waits("b", 2), waits("c", 1), waits("d", 1)];
    bench.hears("connections.tools", &tools(&list));
    assert_eq!(chosen(&bench), ["a", "b"]);
    // Whoever opens the page anew looks at all of it anew.
    bench.does(Event::Front(Some(Front::Connection)));
    bench.does(Event::Front(Some(Front::Tools)));
    bench.orders.clear();
    read_again(&mut bench, &list);
    assert_eq!(chosen(&bench).len(), 4);
}

#[test]
fn a_batch_that_was_refused_because_one_has_changed_is_read_anew() {
    let mut bench = Bench::with_tools(&[waits("a", 1), waits("b", 1)]);
    let stamp = bench.tools().approve.stamp;
    bench.does(Event::Approve(stamp));
    let call = goes_out(&mut bench);
    let detail = Some(&br#"{"tool":"b"}"#[..]);
    let code = "tool_revision_changed";
    bench.does(Event::Ended(
        call.id,
        End::Refused {
            code,
            detail,
            message: None,
        },
    ));
    let Some(ChangeState::Refused(Refused::ToolChanged { tool })) = bench.state() else {
        panic!("{:?}", bench.state());
    };
    assert_eq!(words(tool.as_ref()), Some("b"));
    bench.hears(
        "connections.overview",
        &overview("d1", &[server_row("docs", 1)]),
    );
    bench.hears("connections.tools", &tools(&[waits("a", 1), waits("b", 2)]));
    assert_eq!(chosen(&bench), ["a"]);
    assert!(!bench.has_call());
}

#[test]
fn after_a_doubt_an_approval_counts_only_when_each_tool_is_let_through() {
    for (after, state) in [
        (
            vec![tool("a", 1, "active"), tool("b", 1, "off")],
            ChangeState::Saved,
        ),
        (
            vec![tool("a", 1, "active"), waits("b", 1)],
            ChangeState::NotKnown,
        ),
        (
            vec![tool("a", 1, "active"), tool("b", 2, "active")],
            ChangeState::NotKnown,
        ),
        (vec![tool("a", 1, "active")], ChangeState::NotKnown),
    ] {
        let mut bench = Bench::with_tools(&[waits("a", 1), waits("b", 1)]);
        let stamp = bench.tools().approve.stamp;
        bench.does(Event::Approve(stamp));
        let call = goes_out(&mut bench);
        bench.does(Event::Ended(call.id, End::NotKnown));
        assert_eq!(bench.state(), Some(ChangeState::Checking));
        bench.hears(
            "connections.overview",
            &overview("d1", &[server_row("docs", 1)]),
        );
        bench.hears("connections.tools", &tools(&after));
        assert_eq!(bench.state(), Some(state));
        assert!(!bench.has_call());
    }
}

/// The computer takes 1,024 at once, and asks the person for each batch.
#[test]
fn more_tools_than_the_computer_takes_go_in_batches_of_their_own() {
    let rows: Vec<Value> = (0..1_500)
        .map(|at| waits(&format!("t{at:04}"), 1))
        .collect();
    let mut bench = Bench::with_tools(&rows);
    let approve = bench.tools().approve;
    assert_eq!((approve.chosen, approve.goes), (1_500, 1_024));
    bench.does(Event::Approve(approve.stamp));
    let call = goes_out(&mut bench);
    let sent = params(&call.params);
    assert_eq!(sent["tools"].as_array().unwrap().len(), 1_024);
    bench.ends(&call, &json!({"outcome": "approved", "tools": []}));
    bench.hears(
        "connections.overview",
        &overview("d2", &[server_row("docs", 1)]),
    );
    let after = rows.iter().enumerate().map(|(at, row)| match at {
        0..1_024 => with(
            without(row.clone(), "held_reason"),
            json!({"status": "active"}),
        ),
        _ => row.clone(),
    });
    bench.hears("connections.tools", &tools(&after.collect::<Vec<_>>()));
    let approve = bench.tools().approve;
    assert_eq!((approve.chosen, approve.goes), (476, 476));
    assert!(!bench.has_call(), "the rest waits for another tap");
}

#[test]
fn what_no_approval_lets_through_can_not_be_chosen() {
    let held = |name: &str, reason: &str| with(waits(name, 1), json!({"held_reason": reason}));
    let mut bench = Bench::with_tools(&[
        held("keys", "credential_returning_tool"),
        held("whom", "recipient_schema_requires_review"),
        held("what", "a new word"),
        without(waits("which", 1), "revision"),
        waits("good", 1),
    ]);
    assert_eq!(chosen(&bench), ["good"]);
    let tool_keys = key_of(&bench, "keys");
    bench.does(Event::Choose(tool_keys, true));
    let tools = bench.tools();
    assert_eq!(tools.approve.goes, 1);
    let because: Vec<_> = (tools.waiting.iter())
        .map(|row| match row.standing {
            ToolStanding::Waits {
                because,
                can_be_approved,
                ..
            } => (because, can_be_approved),
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(
        because,
        [
            (WaitsBecause::GivesOutKeys, false),
            (WaitsBecause::RecipientsUnclear, false),
            (WaitsBecause::Other, false),
            (WaitsBecause::New, false),
            (WaitsBecause::New, true),
        ]
    );
}

/// The program itself is another one, and only somebody at the computer can say yes to that.
#[test]
fn a_server_whose_program_has_changed_is_approved_on_its_computer() {
    let changed = json!({"kind": "local", "server": "docs", "state": "degraded", "start_error": "server_changed"});
    let mut bench = Bench::new(1);
    bench.opens(0, "docs");
    bench.does(Event::Front(Some(Front::Tools)));
    bench.orders.clear();
    bench.does(Event::Pull);
    let row = with(server_row("docs", 1), changed);
    bench.hears("connections.overview", &overview("d1", &[row]));
    bench.hears("connections.tools", &tools(&[waits("a", 1)]));
    let approve = bench.tools().approve;
    assert!(approve.only_on_the_computer);
    assert_eq!((approve.chosen, approve.goes), (0, 0));
    bench.does(Event::Approve(approve.stamp));
    assert_eq!(bench.asked(), [""; 0]);
}

#[test]
fn a_tool_is_switched_off_at_once_and_on_after_the_check() {
    let mut bench = Bench::with_tools(&[tool("a", 1, "active"), tool("b", 2, "off")]);
    let switches: Vec<_> = bench.tools().others.iter().map(|row| row.switch).collect();
    assert_eq!(switches, [Some(ToolSwitch::Off), Some(ToolSwitch::On)]);
    let (a, b) = (key_of(&bench, "a"), key_of(&bench, "b"));
    // It is so already.
    bench.does(Event::SwitchTool(a.clone(), true));
    assert_eq!(bench.asked(), [""; 0]);
    bench.does(Event::SwitchTool(a, false));
    let call = goes_out(&mut bench);
    assert_eq!(
        call.params,
        r#"{"connection_id":"docs","tool":"a","off":true}"#
    );
    assert!(!call.may_ask_the_person);
    bench.ends(&call, &json!({"outcome": "updated", "tool": "a"}));
    bench.hears(
        "connections.overview",
        &overview("d2", &[server_row("docs", 1)]),
    );
    bench.hears(
        "connections.tools",
        &tools(&[tool("a", 1, "off"), tool("b", 2, "off")]),
    );
    assert_eq!(bench.state(), Some(ChangeState::Saved));

    bench.does(Event::SwitchTool(b, true));
    let call = goes_out(&mut bench);
    let sent = r#"{"connection_id":"docs","tool":"b","off":false,"revision":"sha256:b2"}"#;
    assert_eq!(call.params, sent);
    assert!(call.may_ask_the_person);
    // It's switched on, and still waits for an approval.
    bench.does(Event::Ended(call.id, End::NotKnown));
    bench.hears(
        "connections.overview",
        &overview("d2", &[server_row("docs", 1)]),
    );
    bench.hears(
        "connections.tools",
        &tools(&[tool("a", 1, "off"), waits("b", 2)]),
    );
    assert_eq!(bench.state(), Some(ChangeState::Saved));
}

#[test]
fn a_list_that_is_not_there_yet_or_not_whole_says_so() {
    for (word, listing) in [
        ("pending", Listing::Pending),
        ("failed", Listing::Failed),
        ("a new word", Listing::Unknown),
    ] {
        let mut bench = Bench::with_tools(&[]);
        bench.does(Event::Pull);
        bench.hears(
            "connections.overview",
            &overview("d1", &[server_row("docs", 1)]),
        );
        bench.hears("connections.tools", &json!({"listing": word, "tools": []}));
        assert_eq!(bench.tools().listing, listing);
    }
    let bench = Bench::with_tools(&[waits("a", 1), waits("a", 2), json!({}), waits("b", 1)]);
    assert_eq!(
        (bench.tools().unreadable, chosen(&bench)),
        (3, vec!["b".into()])
    );
}

/// Somebody at the computer has accepted a changed program. Until the server's own list is here, its tools are those from before.
#[test]
fn tools_that_wait_only_for_the_servers_list_can_not_be_approved() {
    let changed = with(
        waits("edit", 2),
        json!({"held_reason": "tool_changed_requires_approval"}),
    );
    let mut bench = Bench::with_tools(std::slice::from_ref(&changed));
    let stamp = bench.tools().approve.stamp;
    for word in ["pending", "failed"] {
        bench.does(Event::Pull);
        bench.hears(
            "connections.overview",
            &overview(word, &[server_row("docs", 1)]),
        );
        bench.hears(
            "connections.tools",
            &json!({"listing": word, "tools": [changed]}),
        );
        let tools = bench.tools();
        assert_eq!(tools.waiting.len(), 1, "{word}");
        assert!(
            matches!(
                tools.waiting[0].standing,
                ToolStanding::Waits {
                    can_be_approved: false,
                    chosen: false,
                    ..
                }
            ),
            "{word}: {tools:?}"
        );
        assert_eq!((tools.approve.chosen, tools.approve.goes), (0, 0), "{word}");
        // A tap on the button of the page before.
        bench.does(Event::Approve(stamp));
        assert_eq!(bench.tools().approve.goes, 0, "{word}");
        assert!(!bench.has_call(), "{word}");
    }
    // It's still as it was approved.
    read_again(&mut bench, &[tool("edit", 2, "active")]);
    assert_eq!(bench.tools().waiting, []);
}

/// The tap was on the tools, and the person has gone back by the time its answer comes.
#[test]
fn a_change_of_a_tool_is_settled_on_the_page_of_the_connection_too() {
    let mut bench = Bench::with_tools(&[tool("a", 1, "active")]);
    let a = key_of(&bench, "a");
    bench.does(Event::SwitchTool(a, false));
    let call = goes_out(&mut bench);
    bench.does(Event::Front(Some(Front::Connection)));
    bench.orders.clear();
    bench.ends(&call, &json!({"outcome": "updated"}));
    bench.hears(
        "connections.overview",
        &overview("d2", &[server_row("docs", 1)]),
    );
    assert!(bench.asked().contains(&"connections.tools"));
    bench.hears("connections.tools", &tools(&[tool("a", 1, "off")]));
    assert_eq!(bench.state(), Some(ChangeState::Saved));
}

/// The person approves and goes back to the list, which has said that a tool waits. No notice tells of the change where nothing is watched.
#[test]
fn the_list_hears_of_an_approval_also_without_a_watch() {
    for is_watched in [true, false] {
        let mut bench = Bench::with_tools(&[waits("new", 1)]);
        if !is_watched {
            let mut watches = bench.orders.iter().filter_map(|order| match order {
                Order::Watch { id, .. } => Some(*id),
                _ => None,
            });
            let watch = watches.next_back().expect("it's watched");
            bench.does(Event::WatchEnded(watch, WatchEnd::Refused));
        }
        let stamp = bench.tools().approve.stamp;
        bench.does(Event::Approve(stamp));
        let call = goes_out(&mut bench);
        bench.does(Event::Close);
        bench.does(Event::Front(Some(Front::List)));
        bench.hears(
            "connections.overview",
            &overview("d1", &[server_row("docs", 1)]),
        );
        bench.orders.clear();
        bench.ends(&call, &json!({"outcome": "approved"}));
        let asked: &[&str] = match is_watched {
            true => &[],
            false => &["connections.overview"],
        };
        assert_eq!(bench.asked(), asked);
    }
}
