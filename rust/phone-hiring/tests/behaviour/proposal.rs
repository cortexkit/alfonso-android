//! What of a proposal can be approved. Everything starts from a recorded one, and each case breaks one thing in it.

use phone_hiring::{
    CannotHire, Ended, PartKind, PersonaShown, Proposal, ProposalPage, Proposed, ToHire,
};
use serde_json::{Value, json};

use crate::support::{APP, PERSONA, asker, names, sample};

fn hire() -> Value {
    sample(APP, "ask-list-open-proposals")["reply"]["result"][0].clone()
}

fn retire() -> Value {
    sample(APP, "ask-list-open-proposals")["reply"]["result"][1].clone()
}

fn written() -> Value {
    sample(PERSONA, "phone-pending-compose")["reply"]["result"][0].clone()
}

fn page(record: &Value) -> ProposalPage {
    Proposal::read(record).expect("a proposal").page(&names())
}

fn shown(record: &Value) -> ToHire {
    match page(record).proposed {
        Proposed::Hire(hire) => *hire,
        Proposed::Retire(_) => panic!("it hires"),
    }
}

/// The record with this member of its proposal.
fn with(mut record: Value, member: &str, value: Value) -> Value {
    record["hireDecision"][member] = value;
    record
}

#[test]
fn a_whole_proposal_can_be_approved_and_shows_every_value() {
    let hire = shown(&hire());
    assert_eq!(hire.can_hire, Ok(()));
    assert_eq!(&*hire.name, "proposed-alfonso");
    assert_eq!(hire.known_as, None);
    let name =
        |named: &Option<phone_hiring::Named>| named.as_ref()?.name.as_deref().map(str::to_owned);
    assert_eq!(name(&hire.place).as_deref(), Some("Harbour walk"));
    assert_eq!(name(&hire.reports_to).as_deref(), Some("Juniper"));
    assert_eq!(name(&hire.runner).as_deref(), Some("OpenCode"));
    assert_eq!(name(&hire.model).as_deref(), Some("Opus 4.7"));
    assert_eq!(hire.starts_in.as_deref(), Some("/work/hire-app/project"));
    assert_eq!(
        hire.purpose.expect("one").as_str(),
        "Triage new GitHub issues for this project."
    );
}

/// A proposal can have either word of a program, and no list of the phone has the other one.
#[test]
fn a_runner_has_its_name_by_each_of_its_words() {
    for word in ["opencode", "opencode2"] {
        let record = with(hire(), "harness", json!(word));
        let read = Proposal::read(&record).expect("a proposal");
        let page = read.page(&phone_hiring::Names::default());
        let Proposed::Hire(hire) = page.proposed else {
            panic!("it hires");
        };
        let runner = hire.runner.expect("a runner");
        assert_eq!(
            (&*runner.id, runner.name.as_deref()),
            (word, Some("OpenCode 2"))
        );
    }
}

#[test]
fn anything_that_isnt_on_the_page_takes_the_yes_away() {
    let change =
        |change: Value| json!([{ "kind": "skill", "id": "tides", "checked": true }, change]);
    for (member, value) in [
        // A member that this version has never heard of, wherever it stands.
        ("salary", json!(3)),
        (
            "placement",
            json!({ "project_id": "project-reef", "hire": true, "desk": 4 }),
        ),
        (
            "model",
            json!({ "provider": "anthropic", "model": "claude-opus-4-7", "effort": "high" }),
        ),
        (
            "persona",
            json!({ "package": "@cortexkit/persona-swe-head", "patch": "x" }),
        ),
        // A value of another kind than it has to be.
        (
            "placement",
            json!({ "project_id": "project-reef", "workspace_id": "workspace-ocean" }),
        ),
        (
            "placement",
            json!({ "role": "captain", "workspace_id": "workspace-ocean" }),
        ),
        (
            "placement",
            json!({ "project_id": "project-reef", "hire": "yes" }),
        ),
        ("persona", json!(7)),
        ("persona", json!(null)),
        ("persona", json!("swe\u{202e}head")),
        ("harness", json!(null)),
        ("model", json!({ "provider": "anthropic" })),
        ("tag", json!(["a"])),
        ("purpose", json!({ "text": "x" })),
        // Somebody or something without a name.
        (
            "placement",
            json!({ "project_id": "project-unknown", "hire": true }),
        ),
        (
            "placement",
            json!({ "role": "workspace_head", "workspace_id": "workspace-unknown" }),
        ),
        (
            "placement",
            json!({ "role": "workspace_head", "workspace_id": "workspace-ocean", "reports_to": "agent_unknown" }),
        ),
        // A folder that nobody can read for what it is.
        ("start_folder", json!("work/harbour")),
        ("start_folder", json!("/work/\u{200b}harbour")),
        ("start_folder", json!(5)),
        // Changes.
        ("configuration", json!({ "code.read/v1": false })),
        (
            "configuration",
            change(json!({ "kind": "autonomy", "level": "high" })),
        ),
        (
            "configuration",
            change(
                json!({ "kind": "capability", "id": "code.read/v1", "checked": true, "delivery": "by_post" }),
            ),
        ),
        (
            "configuration",
            change(json!({ "kind": "capability", "checked": false })),
        ),
        (
            "configuration",
            change(json!({ "kind": "flow", "id": "tidy" })),
        ),
        (
            "configuration",
            change(json!({ "kind": "flow", "id": "tidy", "checked": true, "title": 5 })),
        ),
        ("configuration", change(json!("code.read/v1"))),
    ] {
        let hire = shown(&with(hire(), member, value.clone()));
        assert_eq!(
            hire.can_hire,
            Err(CannotHire::NotAllShown),
            "{member}: {value}"
        );
        let is_a_change = member == "configuration" || member == "start_folder";
        assert_eq!(hire.hidden, usize::from(is_a_change), "{member}: {value}");
    }
}

#[test]
fn what_is_null_isnt_there() {
    for member in ["configuration", "start_folder", "picks", "tag", "salary"] {
        assert_eq!(
            shown(&with(hire(), member, Value::Null)).can_hire,
            Ok(()),
            "{member}"
        );
    }
}

#[test]
fn a_folder_on_windows_is_a_whole_path_too() {
    let hire = shown(&with(hire(), "start_folder", json!(r"C:\work\harbour")));
    assert_eq!(
        (hire.starts_in.as_deref(), hire.can_hire),
        (Some(r"C:\work\harbour"), Ok(()))
    );
}

/// No recorded change has a title yet. This one is made up by the words of the service's owner: optional, for capabilities, flows
/// and skills.
#[test]
fn a_change_is_called_by_its_title_and_without_one_by_its_id() {
    let changes = json!([
        { "kind": "capability", "id": "code.read/v1", "checked": false, "title": "Code reading" },
        { "kind": "flow", "id": "@example/tides", "checked": true },
        { "kind": "skill", "id": "knots", "checked": true, "title": " " },
    ]);
    let hire = shown(&with(hire(), "configuration", changes));
    assert_eq!(hire.can_hire, Ok(()));
    let changes = hire.changes.iter().map(|it| (it.kind, &*it.title, it.on));
    assert_eq!(
        changes.collect::<Vec<_>>(),
        [
            (PartKind::Capability, "Code reading", false),
            (PartKind::Flow, "@example/tides", true),
            (PartKind::Skill, "knots", true)
        ]
    );
}

#[test]
fn another_word_for_the_fonso_is_named() {
    let hire = shown(&with(hire(), "tag", json!("issue-triage")));
    assert_eq!(
        (hire.known_as.as_deref(), hire.can_hire),
        (Some("issue-triage"), Ok(()))
    );
}

#[test]
fn a_written_persona_needs_its_file_and_names_all_that_it_brings() {
    let hire = shown(&written());
    assert_eq!(hire.can_hire, Ok(()));
    let Some(PersonaShown::Written(persona)) = hire.persona else {
        panic!("it's written");
    };
    assert_eq!(
        (&*persona.title, persona.based_on.as_deref()),
        ("Issue Triage", Some("@cortexkit/persona-swe-head"))
    );
    assert_eq!(persona.files, [0]);
    assert_eq!(
        (persona.parts[0].kind, &*persona.parts[0].title),
        (PartKind::Capability, "code.read/v1")
    );

    let mut without = written();
    without["attachments"] = json!([{ "kind": "file", "mime": "image/png", "title": "x" }]);
    assert_eq!(shown(&without).can_hire, Err(CannotHire::NotAllShown));
    for (member, value) in [
        ("voice", json!("deep")),
        ("prompt", json!(null)),
        ("capabilities", json!([{ "need": "mandatory" }])),
        ("title", json!("")),
    ] {
        let mut other = written();
        other["hireDecision"]["persona"]["compose"][member] = value;
        assert_eq!(
            shown(&other).can_hire,
            Err(CannotHire::NotAllShown),
            "{member}"
        );
    }
}

#[test]
fn without_the_options_there_is_neither_a_yes_nor_a_no() {
    let mut record = hire();
    record["options"] = json!([]);
    assert_eq!(shown(&record).can_hire, Err(CannotHire::NotOffered));
    assert!(!page(&record).can_decline);
    record = retire();
    record["options"] = json!([{ "label": "Decline" }]);
    let page = page(&record);
    let Proposed::Retire(retire) = page.proposed else {
        panic!("it retires");
    };
    assert!(!retire.can_retire && page.can_decline);
}

#[test]
fn a_retirement_names_the_fonso_and_what_it_does() {
    let mut names = names();
    names.fonsos.insert(
        "agent_00000004".into(),
        asker("agent_00000004", "Harbour-signs"),
    );
    let at_work = phone_hiring::AtWork {
        purpose: Some("The signs.".into()),
        ..Default::default()
    };
    names
        .working
        .insert("agent_00000004".into(), at_work.clone());
    let Proposed::Retire(shown) = Proposal::read(&retire())
        .expect("one")
        .page(&names)
        .proposed
    else {
        panic!("it retires");
    };
    assert!(shown.can_retire);
    assert_eq!(
        (shown.at_work, shown.fonso.and_then(|it| it.name).as_deref()),
        (at_work, Some("Harbour-signs"))
    );
    // Nobody would know who is meant.
    let without = with(retire(), "agentId", json!(""));
    let Proposed::Retire(shown) = page(&without).proposed else {
        panic!("it retires");
    };
    assert!(!shown.can_retire);
}

#[test]
fn heads_that_still_report_to_it_are_named() {
    let mut record = retire();
    record["resolution"] = json!("has_reports");
    record["detail"] = json!({ "reports": ["Juniper", { "name": "Wren" }, { "agent_id": "x" }] });
    let names = vec!["Juniper".into(), "Wren".into()];
    assert_eq!(page(&record).ended, Some(Ended::HasReports { names }));
}

#[test]
fn how_a_proposal_ends_is_only_said_when_the_computer_has_said_it() {
    let ended = |mut record: Value, members: Value| {
        let from = members.as_object().expect("members").clone();
        record.as_object_mut().expect("a record").extend(from);
        page(&record).ended
    };
    let yes = |resolution: Value| json!({ "answer": "Approve", "answeredAt": 5, "resolution": resolution });
    assert_eq!(ended(hire(), json!({})), None);
    assert_eq!(ended(hire(), yes(Value::Null)), Some(Ended::UnderWay));
    // Nobody was hired as far as the computer says, so nobody is named.
    let stopped = Some(Ended::Stopped {
        code: "start_failed".into(),
        there: None,
    });
    assert_eq!(ended(hire(), yes(json!("start_failed"))), stopped);
    assert_eq!(
        ended(retire(), yes(json!("store_error"))),
        Some(Ended::NotRetired)
    );
    let dismissed = json!({ "canceledAt": 5, "resolution": "dismissed", "answer": "not now" });
    assert_eq!(ended(hire(), dismissed), Some(Ended::Closed));
}

#[test]
fn a_proposal_of_another_kind_isnt_read_at_all() {
    assert_eq!(
        Proposal::read(&with(hire(), "action", json!("promote"))),
        None
    );
    assert_eq!(Proposal::read(&with(hire(), "name", json!(" "))), None);
    let mut record = hire();
    record["hireDecision"] = Value::Null;
    assert_eq!(Proposal::read(&record), None);
}
