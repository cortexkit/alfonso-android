use phone_wire::{
    ApprovalPage, ApprovalRow, ApprovalState, Conditional, read_approval, read_approvals,
};
use serde_json::{Value, json as value};

use super::{json, raw, sample};

fn page(answer: &str) -> ApprovalPage {
    match read_approvals(answer.as_bytes()).unwrap() {
        Conditional::Full(page) => page,
        Conditional::Unchanged => panic!("a whole page"),
    }
}

#[test]
fn a_recorded_page_gives_every_approval() {
    let page = page(sample!("consent-phone-v1/other-list-pending.json"));
    assert_eq!(page.approvals.unreadable, []);
    let titles: Vec<_> = page
        .approvals
        .rows
        .iter()
        .map(|row| (row.id.as_str(), row.title.as_deref().unwrap()))
        .collect();
    assert_eq!(
        titles,
        [
            ("el_1", "Install morning summary"),
            ("el_2", "Choose a summary destination"),
            ("el_3", "Allow browser access"),
        ]
    );
    assert_eq!(page.approvals.rows[0].agent_id, None, "an automation asks");
    let row = &page.approvals.rows[2];
    assert_eq!(row.agent_id.as_deref(), Some("agent-alf"));
    assert_eq!((row.round, &row.state), (0, &ApprovalState::Pending));
    assert_eq!(
        (row.created_at_ms, row.expires_at_ms),
        (Some(10_000), Some(70_000))
    );
    assert_eq!(row.block_until_ms, None);
    assert!(page.revision.is_some());
    assert_eq!(page.continuation, None);
}

/// Automations files such an approval itself, so its subject names no Fonso.
#[test]
fn an_automation_stands_with_the_fonso_that_wrote_it() {
    let author = |file: &str| json(file)["params"]["flow_install"]["author"].clone();
    let of_a_fonso = author(sample!("basal-flow-install-cards-v1.10/agent.json"));
    let asks = |kind: &str, subject: Value, author: &Value| {
        let card = value!({
            "elicitationId": "el_1", "state": "pending", "kind": kind, "subject": subject,
            "flowInstall": {"flow_id": "agent-queue", "author": author},
        });
        read_approval(&raw(&card)).unwrap().agent_id
    };
    let program = value!({"label": "reserved:basal"});
    assert_eq!(
        asks("flow_install", program.clone(), &of_a_fonso).as_deref(),
        Some("ag_vector_sample")
    );
    // Nobody has asked for one that came with a move, and it stands with its Fonso all the same.
    let moved = author(sample!("basal-flow-install-cards-v1.13/moved.json"));
    assert_eq!(
        asks("flow_install", program.clone(), &moved).as_deref(),
        Some("ag_vector_sample")
    );
    let lark = value!({"agentId": "agent-lark", "headAgentId": "agent-lark"});
    assert_eq!(
        asks("flow_install", lark, &of_a_fonso).as_deref(),
        Some("agent-lark"),
        "the subject says who asked"
    );
    for (kind, author) in [
        (
            "flow_install",
            author(sample!("basal-flow-install-cards-v1.10/local.json")),
        ),
        ("flow_install", value!({"agent_id": ""})),
        ("flow_install", value!("ag_vector_sample")),
        ("consent", of_a_fonso),
    ] {
        assert_eq!(
            asks(kind, program.clone(), &author),
            None,
            "{kind} {author}"
        );
    }
}

/// What a computer lists for a card with a text to read first. Its row is like that of any other card with a draft.
#[test]
fn a_card_with_a_text_reads_as_any_other_row() {
    let row = |mark: Value| {
        let mut card = value!({
            "elicitationId": "el_1", "state": "pending", "kind": "consent", "title": "Send an email",
            "prompt": "Send this email?", "createdAtMs": 10_000, "expiresAtMs": 70_000,
            "requesterLabel": "reserved:plexus", "subject": {"agentId": "agent-alf"},
            "options": [{"id": "send", "label": "Send", "effect": "grant", "once": true}],
        });
        if !mark.is_null() {
            card["transientPreview"] = mark;
        }
        let answer = value!({"result": {"records": [card], "revision": "r"}}).to_string();
        let page = page(&answer);
        assert_eq!(page.approvals.unreadable, []);
        let mut row = page.approvals.rows[0].clone();
        row.raw = raw(&Value::Null).into();
        row
    };
    let mark = value!({"label": "Email", "bytes": 119, "complete": true});
    let plain = row(Value::Null);
    let with_text = row(mark);
    assert_eq!(with_text.draft_label.as_deref(), Some("Email"));
    assert_eq!(
        ApprovalRow {
            draft_label: None,
            ..with_text
        },
        plain
    );
}

#[test]
fn every_kind_of_approval_reads_as_a_row() {
    let decisions = page(sample!("flow-decision-phone-v1/list-pending.json"));
    assert_eq!(decisions.approvals.rows.len(), 3);
    assert_eq!(decisions.approvals.unreadable, []);
    // A quick chat sends the ids of its Fonso empty, and one of its approvals has no end.
    let quick = page(sample!("session-cards-v1/desktop-list-reply.json"));
    let [access, sandbox] = &quick.approvals.rows[..] else {
        panic!("two approvals")
    };
    assert_eq!((&access.agent_id, access.expires_at_ms), (&None, None));
    assert_eq!(
        (&sandbox.agent_id, sandbox.expires_at_ms),
        (&None, Some(610_000))
    );
}

#[test]
fn nothing_changed_is_not_an_empty_list() {
    let unchanged = sample!("consent-phone-v1/list-unchanged.json");
    assert_eq!(
        read_approvals(unchanged.as_bytes()),
        Ok(Conditional::Unchanged)
    );
    for other in [
        "{}",
        r#"{"result":{"revision":"r"}}"#,
        "[]",
        r#"{"records":7}"#,
    ] {
        assert!(read_approvals(other.as_bytes()).is_err(), "{other}");
    }
}

#[test]
fn a_page_says_how_to_ask_for_the_next() {
    let next = r#"{ "after":"el_9", "n":1.0 }"#;
    let page = page(&format!(
        r#"{{"result":{{"records":[],"continuation":{next}}}}}"#
    ));
    assert_eq!(page.continuation.unwrap().get(), next);
}

fn row() -> Value {
    json(sample!("consent-phone-v1/other-list-pending.json"))["result"]["records"][2].clone()
}

/// No recorded sample has a round or the time until which the asking call waits, so this row is invented.
#[test]
fn a_row_has_its_round_and_the_time_its_caller_waits() {
    let mut row = row();
    row["round"] = value!(3);
    row["blockUntilMs"] = value!(40_000);
    let read = read_approval(&raw(&row)).unwrap();
    assert_eq!((read.round, read.block_until_ms), (3, Some(40_000)));
    for broken in [Value::Null, value!(-1), value!("3"), value!(1_u64 << 53)] {
        row["round"] = broken;
        let unreadable = read_approval(&raw(&row)).unwrap_err();
        assert_eq!(unreadable.id.as_deref(), Some("el_3"));
        assert_eq!(unreadable.agent_id.as_deref(), Some("agent-alf"));
    }
}

#[test]
fn a_workers_approval_counts_for_the_fonso_it_works_for() {
    let mut row = row();
    row["subject"]["agentId"] = value!("agent-worker");
    let read = read_approval(&raw(&row)).unwrap();
    assert_eq!(read.agent_id.as_deref(), Some("agent-alf"));
    assert!(read.by_worker);
    // As the computers send it: both ids name the Fonso, and only the mark says that a worker asks.
    let mut row = self::row();
    assert!(!read_approval(&raw(&row)).unwrap().by_worker);
    row["subject"]["viaWorker"] = value!(true);
    let read = read_approval(&raw(&row)).unwrap();
    assert_eq!(read.agent_id.as_deref(), Some("agent-alf"));
    assert!(read.by_worker);
}

#[test]
fn an_approval_warns_of_damage_and_names_its_draft_but_never_quotes_it() {
    let read = read_approval(&raw(&row())).unwrap();
    assert_eq!(read.material_damage, Some(true));
    assert_eq!(read.draft_label.as_deref(), Some("Page preview"));

    let mut row = row();
    row["preview"] = value!({"text": "Documentation index"});
    row["materialDamage"] = value!(false);
    let read = read_approval(&raw(&row)).unwrap();
    assert_eq!(
        (read.material_damage, read.draft_label),
        (Some(false), None)
    );
    row["materialDamage"] = value!("no");
    assert!(
        read_approval(&raw(&row)).is_err(),
        "without its warning it would look harmless"
    );
}

/// The title of a signed approval, its warning and its draft aren't part of what is signed, so no list may show them.
#[test]
fn a_signed_approval_offers_nothing_unsigned() {
    assert!(!read_approval(&raw(&row())).unwrap().signed);
    for (member, content) in [
        ("kind", value!("grant")),
        ("grant", value!({"record": "…"})),
        ("grant", Value::Null),
        ("grant", value!("damaged")),
        ("kind", value!("config_plan")),
        ("kind", value!("secret_use")),
        ("kind", value!("vault_access")),
        ("configPlan", value!({})),
        ("secretUse", Value::Null),
        ("vaultAccess", value!([])),
        // An automation without a readable part of its own: what it asks for may be in it.
        ("kind", value!("flow_install")),
    ] {
        let mut row = row();
        row[member] = content;
        let read = read_approval(&raw(&row)).unwrap();
        assert_eq!((read.signed, &read.title), (true, &None), "{member}");
        assert_eq!(
            (read.material_damage, &read.draft_label),
            (None, &None),
            "{member}"
        );
    }
}

/// An automation that asks for something to sign has a title that nobody has signed. One that asks for nothing is an ordinary
/// approval, and its title says what it's about.
#[test]
fn only_an_automation_with_something_to_sign_is_signed() {
    for (install, signed) in [
        (value!({"flow": "morning-summary"}), false),
        (value!({"secrets": []}), true),
        (value!({"secrets": [{"request_id": "1"}]}), true),
        (value!({"secrets": null}), true),
        (value!("damaged"), true),
        (Value::Null, true),
    ] {
        let mut row = row();
        row["kind"] = value!("flow_install");
        row["flowInstall"] = install.clone();
        let read = read_approval(&raw(&row)).unwrap();
        assert_eq!(
            (read.signed, read.title.is_none()),
            (signed, signed),
            "{install}"
        );
    }
}

/// The signed part of an approval is checked against its bytes, so not one may change.
#[test]
fn a_row_keeps_its_bytes() {
    let row = r#"{"state":"pending", "elicitationId":"el_1","grant":{ "b":1.0,"a":"\u00e9" }}"#;
    let page = page(&format!(r#"{{"result":{{"records":[{row}]}}}}"#));
    assert_eq!(page.approvals.rows[0].raw.get(), row);
}

#[test]
fn an_approval_that_names_itself_twice_is_unreadable() {
    let twice = r#"{"elicitationId":"el_1","elicitationId":"el_2","state":"pending"}"#;
    let page = page(&format!(r#"{{"records":[{twice}]}}"#));
    assert!(page.approvals.rows.is_empty());
    assert_eq!(page.approvals.unreadable[0].id, None, "neither id counts");
}

#[test]
fn a_broken_approval_is_returned_beside_the_two_others() {
    let mut answer = json(sample!("consent-phone-v1/other-list-pending.json"));
    answer["result"]["records"][2]["expiresAtMs"] = value!("soon");
    let page = page(&answer.to_string());
    assert_eq!(page.approvals.rows.len(), 2);
    let [broken] = &page.approvals.unreadable[..] else {
        panic!("one broken row")
    };
    assert_eq!(broken.id.as_deref(), Some("el_3"));
    assert_eq!(broken.agent_id.as_deref(), Some("agent-alf"));
    assert!(!broken.reason.contains("soon"));
}

#[test]
fn every_state_reads_and_an_unknown_one_is_kept() {
    let mut row = row();
    for (word, state) in [
        ("answered", ApprovalState::Answered),
        ("expired", ApprovalState::Expired),
        ("withdrawn", ApprovalState::Withdrawn),
        ("paused", ApprovalState::Other("paused".into())),
    ] {
        row["state"] = value!(word);
        let read = read_approval(&raw(&row)).unwrap();
        assert_eq!(read.state, state);
        assert_eq!(read.state.as_str(), word);
    }
}
