//! The fourth tab: the commands, with what the work of the workers is called.

use std::sync::Arc;

use phone_details::ShellsPage;
use phone_shells::{Choice, Commands, ComputerId, Event, ListState, Now, Order, Pages};

use crate::support::*;

const NOW: Now = Now {
    steady: 0,
    real: 1_800_000_010_000,
};

/// The list of the commands with these holders, as the crate below gives it.
fn list(fonso: &str, holders: &[Value]) -> Commands {
    let mut pages = Pages::new(Choice::WithWorkers);
    let computer = ComputerId(1);
    pages.handle(
        Event::Session {
            computer,
            session: Some(1),
        },
        NOW,
    );
    let at = Some(computer);
    let fonso: Arc<str> = fonso.into();
    let orders = pages.handle(Event::Opened { fonso, at }, NOW);
    let [Order::Watch { number, .. }] = orders[..] else {
        panic!("{orders:?}")
    };
    let rows = holders.iter().enumerate().map(|(nth, holder)| {
        json!({"task_id": format!("t{nth}"), "revision": 1, "holder": holder["holder"], "session": holder["session"],
            "command": "make", "kind": "background", "state": "running", "started_at_ms": 1_800_000_000_000_i64 - nth as i64})
    });
    let whole =
        json!({"type": "resync", "part": 0, "final": true, "rows": rows.collect::<Vec<_>>()});
    let body = whole.to_string().into_bytes();
    pages.handle(Event::Notice { number, body }, NOW);
    pages.take_news().list.expect("a list")
}

fn worker(execution: &str, session: &str) -> Value {
    json!({"holder": {"kind": "worker", "agent_id": "ag_fay", "execution_id": execution}, "session": session})
}

fn titles(page: &ShellsPage) -> Vec<Option<&str>> {
    let title = page.rows.iter().map(|line| line.worker.as_ref());
    title
        .map(|title| title.map(|words| words.as_str()))
        .collect()
}

#[test]
fn a_command_of_a_worker_has_the_title_of_its_work() {
    // The second piece of work was given to the session of the first one, which is over.
    let first = with(
        done("w1", 1_000),
        json!({"session": {"runner": "broca", "session": "ses_1"}}),
    );
    let second = with(
        runs("w2", 90_000),
        json!({"session": {"runner": "broca", "session": "ses_1"}}),
    );
    let released = with(
        done("w3", 500),
        json!({"executions": [{"runner": "broca", "session": "alfonso:s3", "rawSession": "s3", "released": true}]}),
    );
    let nameless = with(runs("w4", 400), json!({"title": null}));
    let running = [second.clone(), nameless.clone()];
    let phone = Phone::with(&newest(
        &[second, first, released, nameless],
        None,
        &running,
        &[],
    ));

    let list = list(
        "ag_fay",
        &[
            json!({"holder": {"kind": "agent", "agent_id": "ag_fay"}, "session": "ses_fay"}),
            worker("w1", "ses_1"),
            worker("bg_other", "ses_1"),
            worker("s3", "none"),
            worker("bg_other", "alfonso:s3"),
            worker("w4", "none"),
            worker("bg_other", "none"),
        ],
    );
    let page = phone.details.shells(&list).expect("the same Fonso");
    assert_eq!(
        titles(&page),
        [
            None,
            Some("about w1"),
            Some("about w2"),
            Some("about w3"),
            Some("about w3"),
            None,
            None
        ]
    );
    assert_eq!((page.runs, page.state), (Some(7), ListState::Current));
}

#[test]
fn a_title_that_is_read_later_comes_to_its_command() {
    let list = list("ag_fay", &[worker("w1", "none")]);
    let mut phone = Phone::new();
    let before = phone.details.shells(&list).expect("a page");
    assert_eq!(titles(&before), [None]);
    phone.reads(&newest(&[], None, &[runs("w1", 1_000)], &[]));
    let after = phone.details.shells(&list).expect("a page");
    assert_eq!(titles(&after), [Some("about w1")]);
    // The row itself is the same, so only its line is new.
    assert!(Arc::ptr_eq(&before.rows[0].row, &after.rows[0].row));
}

#[test]
fn no_command_stands_under_the_name_of_another_fonso() {
    let list = list("ag_ivy", &[]);
    assert_eq!(Phone::new().details.shells(&list), None);
}
