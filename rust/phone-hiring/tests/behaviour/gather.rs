//! Where the names of a proposal come from, and what its page says as long as some are missing.

use std::sync::Arc;

use phone_hiring::{
    Ask, CannotHire, Inventory, Lacks, Listed, Names, Proposal, Proposed, ToHire, ToRetire,
    read_inventory, read_model_names, read_purpose,
};
use phone_wire::{Conditional, FleetList, FleetRow, read_fleet_status};
use serde_json::{Value, json};

use crate::support::{APP, asker, bytes, names, sample};

const MODEL: &str = "anthropic/claude-opus-4-7";

fn proposal(place: usize) -> Proposal {
    let list = sample(APP, "ask-list-open-proposals")["reply"]["result"].clone();
    Proposal::read(&list[place]).expect("a proposal")
}

fn to_hire(names: &Names) -> ToHire {
    match proposal(0).page(names).proposed {
        Proposed::Hire(hire) => *hire,
        Proposed::Retire(_) => panic!("it hires"),
    }
}

fn to_retire(names: &Names) -> ToRetire {
    match proposal(1).page(names).proposed {
        Proposed::Retire(retire) => retire,
        Proposed::Hire(_) => panic!("it retires"),
    }
}

/// A row as a computer sends it.
fn row(id: &str, members: Value) -> Arc<FleetRow> {
    let mut row = json!({ "agentId": id, "activity": "idle" });
    let Value::Object(members) = members else {
        panic!("members");
    };
    row.as_object_mut().expect("an object").extend(members);
    let body = json!({ "unchanged": false, "token": "t", "agents": [row] });
    let Ok(Conditional::Full(fleet)) = read_fleet_status(&bytes(&body)) else {
        panic!("{body}");
    };
    FleetList::from(fleet).rows()[id].clone()
}

fn listed<'a>(id: &str, name: &str, row: &'a FleetRow) -> Listed<'a> {
    Listed {
        asker: asker(id, name),
        project_id: None,
        project: None,
        leads: false,
        row: Some(row),
    }
}

fn harbour() -> Inventory {
    let body = json!({ "result": {
        "workspaces": [{ "workspace_id": "workspace-ocean", "name": "Harbour" }],
        "projects": [{ "project_id": "project-reef", "name": "Harbour walk" }],
    } });
    read_inventory(&bytes(&body)).expect("an inventory")
}

#[test]
fn a_yes_waits_for_the_names_and_a_model_can_do_without_one() {
    let can = |change: &dyn Fn(&mut Names)| {
        let mut names = names();
        change(&mut names);
        to_hire(&names).can_hire
    };
    let no_place = |names: &mut Names| names.projects.clear();
    let no_head = |names: &mut Names| names.fonsos.clear();
    let no_model = |names: &mut Names| names.models.clear();
    for (lacks, afterwards) in [
        (
            &no_place as &dyn Fn(&mut Names),
            Err(CannotHire::NotAllShown),
        ),
        (&no_head, Err(CannotHire::NotAllShown)),
        (&no_model, Ok(())),
    ] {
        assert_eq!(can(lacks), afterwards);
        let reading = |names: &mut Names| {
            lacks(names);
            names.is_reading = true;
        };
        assert_eq!(can(&reading), Err(CannotHire::StillReading));
    }
    assert_eq!(can(&|names| names.is_reading = true), Ok(()));

    // What no name can mend is said at once.
    let mut record = sample(APP, "ask-list-open-proposals")["reply"]["result"][0].clone();
    record["hireDecision"]["salary"] = 3.into();
    let reading = Names {
        is_reading: true,
        ..Names::default()
    };
    let page = Proposal::read(&record).expect("one").page(&reading);
    let Proposed::Hire(hire) = page.proposed else {
        panic!("it hires");
    };
    assert_eq!(hire.can_hire, Err(CannotHire::NotAllShown));
}

#[test]
fn a_retirement_is_about_whoever_has_the_id_and_not_the_name_in_the_proposal() {
    let mut names = names();
    let shown = to_retire(&names);
    // Nobody here knows this one, so there's only what the proposal calls it.
    assert_eq!((&*shown.name, shown.can_retire), ("hiree", false));
    let signs = asker("agent_00000004", "Harbour-signs");
    names.fonsos.insert(signs.fonso.clone(), signs);
    names.is_reading = true;
    let shown = to_retire(&names);
    assert_eq!(&*shown.name, "Harbour-signs");
    assert!(shown.is_reading && !shown.can_retire);
    names.is_reading = false;
    assert!(to_retire(&names).can_retire);
}

#[test]
fn only_what_is_missing_is_asked_for() {
    let (hire, retire) = (proposal(0), proposal(1));
    let place = Lacks::Place("project-reef".into());
    let model = Lacks::Model(MODEL.into());
    let all = Names::default();
    assert_eq!(hire.lacks(&all, None), [place.clone(), model.clone()]);
    assert!(hire.lacks_a_fonso(&all));
    assert_eq!(hire.lacks(&names(), None), []);
    assert!(!hire.lacks_a_fonso(&names()));

    let row = row(
        "agent_00000004",
        json!({ "project": { "id": "project-reef" } }),
    );
    let its = listed("agent_00000004", "Harbour-signs", &row);
    let purpose = Lacks::Purpose("agent_00000004".into());
    assert_eq!(
        retire.lacks(&all, Some(&its)),
        [place.clone(), purpose.clone()]
    );
    let mut known = names();
    known.looks_at(&its, Some("The signs.".into()));
    assert_eq!(retire.lacks(&known, Some(&its)), []);
    assert!(retire.lacks_a_fonso(&known), "it has a place and no name");

    let asks = [place, model, purpose].map(|it| {
        let Ask {
            service,
            operation,
            params,
        } = it.ask();
        format!("{service} {operation} {params}")
    });
    assert_eq!(
        asks,
        [
            "entorhinal enumerate {}",
            r#"occipital display.model_names {"ids":["anthropic/claude-opus-4-7"]}"#,
            r#"prefrontal agent.details {"agentId":"agent_00000004","limit":1}"#,
        ]
    );
}

#[test]
fn the_names_come_from_the_rows_and_from_what_the_computers_say() {
    let juniper = row(
        "agent_00000002",
        json!({ "project": { "id": "project-reef", "name": "An old name" } }),
    );
    let tally = row(
        "agent_00000003",
        json!({ "seat": "workspace_head", "workspace": { "id": "workspace-ocean" } }),
    );
    let signs = row(
        "agent_00000004",
        json!({
            "project": { "id": "project-reef" }, "supervisorAgentId": "agent_00000002", "activity": "busy",
        }),
    );
    let fonsos = [
        listed("agent_00000002", "Juniper", &juniper),
        listed("agent_00000003", "Tally", &tally),
        listed("agent_00000004", "Harbour-signs", &signs),
    ];
    let models = [(MODEL.into(), "Opus 4.7".into())];
    let models = models.iter().map(|(id, name)| (id, name));
    let mut names = Names::gather(fonsos.clone(), [&harbour()], models);
    assert_eq!(to_hire(&names).can_hire, Ok(()));
    let shown = to_hire(&names);
    let named = |it: Option<phone_hiring::Named>| it.expect("one").name.expect("a name");
    assert_eq!(
        [
            named(shown.place),
            named(shown.reports_to),
            named(shown.model),
            named(shown.runner)
        ],
        ["Harbour walk", "Juniper", "Opus 4.7", "OpenCode 2"].map(Arc::from)
    );

    names.looks_at(&fonsos[2], Some("The signs.".into()));
    let at_work = to_retire(&names).at_work;
    assert_eq!(at_work.purpose, Some("The signs.".into()));
    assert_eq!(at_work.place.as_deref(), Some("Harbour walk"));
    assert_eq!(at_work.reports_to.as_deref(), Some("Juniper"));
    assert_eq!((at_work.is_workspace, at_work.is_busy), (false, Some(true)));
    names.looks_at(&fonsos[1], None);
    let its = &names.working[&"agent_00000003".into()];
    assert_eq!(
        (its.place.as_deref(), its.is_workspace),
        (Some("Harbour"), true)
    );
    assert_eq!((&its.reports_to, its.is_busy), (&None, Some(false)));

    // The page keeps only what stands on it, and says the same.
    let page = proposal(1).page(&names);
    let its_own = proposal(1).its_names(names.clone());
    assert_eq!(proposal(1).page(&its_own), page);
    assert_eq!(its_own.fonsos.len(), 1);
    let its_own = proposal(0).its_names(names.clone());
    assert_eq!(proposal(0).page(&its_own), proposal(0).page(&names));
    assert_eq!((its_own.fonsos.len(), its_own.workspaces.len()), (1, 0));
}

#[test]
fn a_mood_makes_no_other_proposal_and_a_name_does() {
    let signs = row("agent_00000004", json!({}));
    let its = listed("agent_00000004", "Harbour-signs", &signs);
    let mut names = Names::gather([its.clone()], [], []);
    names.looks_at(&its, None);
    let before = proposal(1).page(&names);
    let mut now = names.clone();
    let working = now.working.values_mut().next().expect("one");
    working.is_busy = Some(true);
    let fonso = now.fonsos.values_mut().next().expect("one");
    fonso.face.file = Some("another".into());
    let after = proposal(1).page(&now);
    assert!(before != after && before.proposes_the_same(&after));
    let fonso = now.fonsos.values_mut().next().expect("one");
    fonso.name = Some("Tally".into());
    assert!(!before.proposes_the_same(&proposal(1).page(&now)));
}

#[test]
fn an_answer_that_isnt_one_is_told_from_one_without_a_name() {
    let answer = json!({ "result": { "models": {
        MODEL: { "name": "Opus 4.7", "provider": "Anthropic" }, "openai/sol": { "name": " " },
    } } });
    let names = read_model_names(&bytes(&answer)).expect("an answer");
    assert_eq!(names.len(), 1);
    assert_eq!(&*names[MODEL].name, "Opus 4.7");
    assert_eq!(names[MODEL].provider.as_deref(), Some("Anthropic"));
    assert_eq!(read_model_names(b"{\"result\":{}}"), None);

    let purpose = |body: Value| read_purpose(&bytes(&json!({ "result": body })));
    assert_eq!(
        purpose(json!({ "purpose": "The signs." })),
        Some(Some("The signs.".into()))
    );
    for without in [
        json!({}),
        json!({ "purpose": null }),
        json!({ "purpose": "" }),
    ] {
        assert_eq!(purpose(without), Some(None));
    }
    for other in [json!([]), json!({ "purpose": 5 })] {
        assert_eq!(purpose(other), None);
    }
}
