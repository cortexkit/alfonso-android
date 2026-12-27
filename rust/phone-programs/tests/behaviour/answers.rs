//! Answers that aren't as they should be.

use crate::support::*;

#[test]
fn an_answer_that_cannot_be_read_says_nothing() {
    for body in [
        "",
        "[]",
        "{}",
        r#"{"result": 5}"#,
        r#"{"harnesses": {}}"#,
        "\u{0}",
    ] {
        let mut phone = Phone::new();
        phone.opens(Program::ClaudeCode);
        phone.read(Came::Answer(body.into()));
        assert_eq!(
            (phone.page(), phone.notes),
            (&Page::NotReached, 1),
            "{body}"
        );
        // After a press it's as good as a lost one, and is read about.
        let mut phone = Phone::pressed();
        phone.ended(End::Answer(body.into()));
        assert_eq!(
            (phone.page(), phone.reads, phone.notes),
            (&Page::Asked, 2, 1)
        );
    }
    let mut phone = Phone::pressed();
    phone.ended(row(json!({"harness": "antigravity", "state": "ready"})));
    assert_eq!((phone.page(), phone.notes), (&Page::Asked, 1));
}

#[test]
fn a_row_that_cannot_be_read_does_not_cost_its_neighbours() {
    let rows = [
        json!(5),
        json!({"harness": "claude-code"}),
        json!({"state": "ready"}),
        json!({"harness": "antigravity", "state": "ready", "sign_ins": 7}),
        // Of two about the same program, the first one counts.
        json!({"harness": "antigravity", "state": "not_installed"}),
    ];
    for (program, page) in [
        (Program::Antigravity, Page::Ready),
        (Program::ClaudeCode, Page::NoInstall(NoInstall::There)),
    ] {
        let mut phone = Phone::new();
        phone.opens(program);
        phone.hears(&rows);
        assert_eq!(phone.page(), &page);
    }
}

#[test]
fn numbers_that_make_no_sense_make_no_bar() {
    for (received, total, bar) in [
        (json!(-1), json!(5), Bar::Starting),
        (json!("7"), json!(5), Bar::Starting),
        (json!(7), json!(5), Bar::Checking),
        (
            json!(7),
            json!(0),
            Bar::Loading {
                received: 7,
                total: None,
            },
        ),
        (
            json!(7),
            json!(null),
            Bar::Loading {
                received: 7,
                total: None,
            },
        ),
    ] {
        let counts = json!({"received_bytes": received, "total_bytes": total, "download_bytes": 9});
        let phone = Phone::with_sheet(with(claude("installing"), counts));
        assert_eq!(phone.page(), &Page::Runs(bar));
    }
}

#[test]
fn the_calls_are_those_of_the_list_of_operations() {
    use phone_wire::operations::{Kind, kind_of};

    let mut programs = Programs::new();
    let studio = key("studio");
    let _ = programs.handle(Event::Paired(vec![studio.clone()]), 0);
    let _ = programs.handle(Event::SessionUp(studio.clone()), 0);
    let _ = programs.handle(Event::Offers(studio.clone(), OPEN), 0);
    let open = Event::Open {
        computer: studio,
        program: Program::OpenCode,
    };
    let orders = programs.handle(open, 0);
    let [Order::Read { id, call, .. }] = &orders[..] else {
        panic!("{orders:?}");
    };
    assert_eq!(kind_of(call.service, call.operation), Some(Kind::Question));
    let rows = [json!({"harness": "opencode", "state": "not_installed"})];
    let _ = programs.handle(Event::Read(*id, Came::Answer(status(&rows))), 0);
    let page = programs.sheet().expect("a sheet").id;
    let orders = programs.handle(Event::Press(page, Button::Install), 0);
    let [Order::Install { call, .. }] = &orders[..] else {
        panic!("{orders:?}");
    };
    assert_eq!(kind_of(call.service, call.operation), Some(Kind::Change));
}

/// Every word that a computer has for a program leads to one name and one service, and the word that the phone keeps leads back to the same program.
#[test]
fn a_program_is_known_by_each_of_its_words() {
    let all = [
        ("opencode", "OpenCode 2", "thalamus-harness"),
        ("opencode2", "OpenCode 2", "thalamus-harness"),
        ("claude-code", "Claude Code", "thalamus-harness"),
        ("antigravity", "Antigravity", "thalamus-harness"),
        ("pi", "Pi", "thalamus-harness"),
        ("broca", "Model Runner", "broca"),
    ];
    for (word, name, module) in all {
        let program = Program::named(word);
        assert_eq!(
            (program.name(), program.module()),
            (Some(name), Some(module))
        );
        assert_eq!(Program::named(program.word()), program);
    }
    assert!(Program::are_one("opencode", "opencode2"));
    assert!(!Program::are_one("opencode2", "pi"));
    let new = Program::named("loom");
    assert_eq!((new.name(), new.module(), new.word()), (None, None, "loom"));
}
