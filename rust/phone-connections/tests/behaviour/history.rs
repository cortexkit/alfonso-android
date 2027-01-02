//! Everything that was done: pages that become one, holes that are said, and one use whole.

use crate::support::*;

/// The page of all uses, with this first answer.
fn history(first: &Value) -> Bench {
    let mut bench = Bench::opened(&row("a"), &plain_policies());
    bench.does(Event::Front(Some(Front::History)));
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    let ask = bench.take("audit.list");
    assert_eq!(ask.params, r#"{"connection_id":"a","limit":50}"#);
    bench.answers(&ask, first);
    bench
}

fn pull(bench: &mut Bench, newest: &Value) {
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    bench.hears("audit.list", newest);
}

fn some(ids: impl IntoIterator<Item = u64>) -> Vec<Option<u64>> {
    ids.into_iter().map(Some).collect()
}

fn more_state(bench: &Bench) -> Option<MoreState> {
    let items = bench.all.history().unwrap().items;
    items.iter().find_map(|item| match item {
        HistoryItem::More { state, .. } => Some(*state),
        HistoryItem::Use(_) => None,
    })
}

#[test]
fn the_pages_follow_each_other_to_the_end() {
    let mut bench = history(&uses((51..=100).rev(), Some(51)));
    assert_eq!(bench.history().len(), 51);
    assert_eq!(more_state(&bench), Some(MoreState::Waiting));
    bench.does(Event::MoreUses(Some(UseId(51))));
    let ask = bench.take("audit.list");
    assert_eq!(
        ask.params,
        r#"{"connection_id":"a","limit":50,"cursor":51}"#
    );
    assert_eq!(more_state(&bench), Some(MoreState::Reading));
    // Coming near once more asks nothing.
    bench.does(Event::MoreUses(Some(UseId(51))));
    assert_eq!(bench.asked(), [""; 0]);
    bench.answers(&ask, &uses((1..=50).rev(), None));
    assert_eq!(bench.history(), some((1..=100).rev()));
}

#[test]
fn a_page_that_fails_is_asked_for_again_from_the_same_place() {
    let mut bench = history(&uses([9, 8], Some(8)));
    bench.does(Event::MoreUses(Some(UseId(8))));
    bench.is_silent("audit.list");
    assert_eq!(more_state(&bench), Some(MoreState::CantRead));
    bench.does(Event::MoreUses(Some(UseId(8))));
    let ask = bench.take("audit.list");
    assert_eq!(params(&ask.params)["cursor"], 8);
    // An answer without a word about the rest is none.
    bench.answers(&ask, &json!({"entries": []}));
    assert_eq!(more_state(&bench), Some(MoreState::CantRead));
    assert_eq!(bench.history(), [Some(9), Some(8), None]);
}

/// While the person reads, new ones come at the top.
#[test]
fn new_uses_join_at_the_top_and_nothing_stands_there_twice() {
    let mut bench = history(&uses([9, 8, 7], Some(7)));
    pull(&mut bench, &uses([11, 10, 9], Some(9)));
    assert_eq!(
        bench.history(),
        [Some(11), Some(10), Some(9), Some(8), Some(7), None]
    );
    bench.does(Event::MoreUses(Some(UseId(7))));
    bench.hears("audit.list", &uses([6, 5], None));
    assert_eq!(bench.history(), some([11, 10, 9, 8, 7, 6, 5]));
}

/// More was done than fits into one answer. Without a word about the hole, the history would look complete.
#[test]
fn a_hole_in_the_middle_is_said_and_can_be_filled() {
    let mut bench = history(&uses([9, 8], Some(8)));
    pull(&mut bench, &uses([20, 19], Some(19)));
    assert_eq!(
        bench.history(),
        [Some(20), Some(19), None, Some(9), Some(8), None]
    );
    // Both places can be read, in any order.
    bench.does(Event::MoreUses(Some(UseId(8))));
    bench.does(Event::MoreUses(Some(UseId(19))));
    bench.hears("audit.list", &uses([7], None));
    assert_eq!(
        bench.history(),
        [Some(20), Some(19), None, Some(9), Some(8), Some(7)]
    );
    bench.hears("audit.list", &uses([18, 17], Some(17)));
    bench.does(Event::MoreUses(Some(UseId(17))));
    bench.hears("audit.list", &uses([16, 9], Some(9)));
    assert_eq!(bench.history(), some([20, 19, 18, 17, 16, 9, 8, 7]));
}

/// The hole can be nothing but a hole in the numbers: they count the uses of all connections.
#[test]
fn a_hole_without_anything_in_it_closes() {
    let mut bench = history(&uses([9, 8], Some(8)));
    pull(&mut bench, &uses([20], Some(20)));
    bench.does(Event::MoreUses(Some(UseId(20))));
    bench.hears("audit.list", &uses([9], Some(9)));
    assert_eq!(bench.history(), [Some(20), Some(9), Some(8), None]);
}

#[test]
fn what_the_computer_has_forgotten_stays_while_the_page_is_open() {
    let mut bench = history(&uses([9, 8], None));
    pull(&mut bench, &uses([20], None));
    assert_eq!(bench.history(), some([20, 9, 8]));
}

/// How a use has ended is written down later than the use itself.
#[test]
fn a_use_shows_the_end_that_was_read_last() {
    let mut bench = history(&uses([1], None));
    assert_eq!(
        bench.all.one_use(UseId(1)).unwrap().row.ending,
        Ending::NotRecorded
    );
    let done = with(one_use(1), json!({"outcome_code": "completed"}));
    pull(&mut bench, &json!({"entries": [done], "next_cursor": null}));
    assert_eq!(
        bench.all.one_use(UseId(1)).unwrap().row.ending,
        Ending::Completed
    );
    assert_eq!(bench.history(), [Some(1)]);
}

#[test]
fn a_place_that_comes_twice_ends_the_paging_and_the_person_begins_anew() {
    let mut bench = history(&uses([9, 8], Some(8)));
    bench.does(Event::MoreUses(Some(UseId(8))));
    bench.hears("audit.list", &uses([7], Some(8)));
    assert_eq!(more_state(&bench), Some(MoreState::Circles));
    bench.does(Event::MoreUses(Some(UseId(7))));
    assert_eq!(bench.asked(), [""; 0]);
    bench.does(Event::HistoryAnew);
    assert_eq!(
        bench.history().len(),
        4,
        "they stay until the new ones are there"
    );
    bench.hears("audit.list", &uses([9, 8, 7], None));
    assert_eq!(bench.history(), some([9, 8, 7]));
}

#[test]
fn the_last_five_and_the_whole_history_are_one() {
    let mut bench = Bench::opened(&row("a"), &plain_policies());
    bench.does(Event::Pull);
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    bench.hears("audit.list", &uses([9, 8, 7, 6, 5], Some(5)));
    assert_eq!(bench.page().uses.len(), 5);
    bench.does(Event::Front(Some(Front::History)));
    // The five stand there at once.
    assert_eq!(bench.history().len(), 6);
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    bench.hears("audit.list", &uses((1..=11).rev(), None));
    assert_eq!(bench.history(), some((1..=11).rev()));
    let five: Vec<u64> = bench.page().uses.iter().map(|one| one.id.0).collect();
    assert_eq!(five, [11, 10, 9, 8, 7]);
}

#[test]
fn nothing_was_done_only_when_the_computer_says_so() {
    let bench = history(&uses([], None));
    assert!(bench.all.history().unwrap().state.nothing);
    let bench = history(&json!({"entries": [{}], "next_cursor": null}));
    let state = bench.all.history().unwrap().state;
    assert!(!state.nothing && state.some_unreadable);
    let mut bench = Bench::opened(&row("a"), &plain_policies());
    bench.does(Event::Front(Some(Front::History)));
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    bench.is_silent("audit.list");
    let state = bench.all.history().unwrap().state;
    assert!(state.cant_read && !state.nothing);
}

/// That a call was let through says nothing about what the service answered, so the row says both.
#[test]
fn a_row_says_how_its_use_has_ended() {
    let one = |id, verdict: &str, outcome: Value| {
        let codes = json!({"verdict_code": verdict, "outcome_code": outcome});
        with(one_use(id), codes)
    };
    let entries = [
        one(7, "allowed", json!("completed")),
        one(6, "allowed", json!("failed")),
        one(5, "allowed", json!("not_sent")),
        one(4, "allowed", json!(null)),
        one(3, "allowed", json!("a word of a later version")),
        one(2, "refused", json!(null)),
        // What wasn't let through can't have been done, whatever the computer says.
        one(1, "refused", json!("completed")),
    ];
    let mut bench = history(&json!({"entries": entries, "next_cursor": null}));
    let of = |row: &UseRow| (row.verdict, row.ending);
    let items = bench.all.history().unwrap().items;
    let rows = items.iter().map(|item| match item {
        HistoryItem::Use(row) => of(row),
        HistoryItem::More { .. } => panic!("the computer has no older ones"),
    });
    let expected = [
        (Verdict::Allowed, Ending::Completed),
        (Verdict::Allowed, Ending::Failed),
        (Verdict::Allowed, Ending::NotSent),
        (Verdict::Allowed, Ending::NotRecorded),
        (Verdict::Allowed, Ending::Unknown),
        (Verdict::Refused, Ending::NotRecorded),
        (Verdict::Refused, Ending::Unknown),
    ];
    assert_eq!(rows.collect::<Vec<_>>(), expected);
    // The last five on the page of the connection are the same rows.
    bench.does(Event::Front(Some(Front::Connection)));
    let five: Vec<_> = bench.page().uses.iter().map(of).collect();
    assert_eq!(five, expected[..5]);
}

/// Only codes are read. The texts that the computer makes of them can name more than the page shows.
#[test]
fn one_use_whole() {
    let one = with(
        one_use(1),
        json!({
            "title": "Send mail", "verdict_code": "refused", "reason_code": "target_denied",
            "holder": {"kind": "paired", "label": "Mila's Mac"},
            "outcome_code": "completed", "outcome": "a secret", "reason": "a secret",
            "targets": [
                {"kind": "email", "value": "bob@x.test", "rule_id": "r1"},
                {"kind": "email", "value": "ada@x.test", "rule_id": "r2"},
                {"kind": "phone", "value": "555"},
            ],
        }),
    );
    let mut bench = history(&json!({"entries": [one], "next_cursor": null}));
    // The rule is still there, and the other one isn't.
    bench.does(Event::Front(Some(Front::Connection)));
    bench.hears("connections.overview", &overview("d1", &[row("a")]));
    bench.hears(
        "policies.list",
        &policies(&[], &[rule("r1", "deny", "bob@x.test")]),
    );
    let page = bench.all.one_use(UseId(1)).expect("a use");
    assert!(!format!("{page:?}").contains("secret"));
    assert_eq!(page.row.verdict, Verdict::Refused);
    assert_eq!(page.row.because, Some(RefusedBecause::Rule));
    assert_eq!(words(page.code.as_ref()), Some("target_denied"));
    assert_eq!(
        page.row.ending,
        Ending::Unknown,
        "what was refused can't have been done"
    );
    assert_eq!(page.row.who, Who::OtherComputer { name: None });
    assert_eq!(page.row.reached, Reached::Several { count: 3 });
    let rules: Vec<_> = (page.targets.iter())
        .map(|target| target.by_rule.as_ref().map(|rule| rule.now.is_some()))
        .collect();
    assert_eq!(rules, [Some(true), Some(false), None]);
    assert_eq!(
        (page.targets[2].kind, &page.targets[2].value),
        (None, &None)
    );
    assert!(bench.all.one_use(UseId(2)).is_none());
}

#[test]
fn what_a_use_has_reached_in_one_line() {
    let reached = |targets: Value| {
        let one = with(one_use(1), json!({ "targets": targets }));
        let bench = history(&json!({"entries": [one], "next_cursor": null}));
        bench.all.one_use(UseId(1)).unwrap().row.reached
    };
    let to = |kind: &str| json!({"kind": kind, "value": "x"});
    assert_eq!(reached(json!([])), Reached::Nothing);
    assert!(matches!(
        reached(json!([to("email")])),
        Reached::One { name: Some(_) }
    ));
    assert_eq!(reached(json!([to("phone")])), Reached::One { name: None });
    assert_eq!(
        reached(json!([to("email"), to("email")])),
        Reached::Addresses { count: 2 }
    );
    assert_eq!(
        reached(json!([to("web.host"), to("web.host")])),
        Reached::Sites { count: 2 }
    );
    assert_eq!(
        reached(json!([to("web.host"), to("email")])),
        Reached::Several { count: 2 }
    );
}
