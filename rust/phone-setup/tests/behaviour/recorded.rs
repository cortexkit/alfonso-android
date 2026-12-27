//! Every recorded answer, and what the page makes of it, as a text that a person can read through.

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use phone_setup::{
    Came, End, Event, ModelList, MoveCard, MoveSheet, Order, Page, Place, PlanSheet, Refusal,
    Target, Until,
};
use phone_wire::{Conditional, FleetList, FleetRow, read_fleet_notice, read_fleet_status};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::support::*;

fn here() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_owned()
}

/// The names of all recorded files, in their order.
fn names() -> Vec<String> {
    let folder = here().join("fixtures");
    let mut names = Vec::new();
    for entry in fs::read_dir(&folder).expect("the folder") {
        let path = entry.expect("an entry").path();
        if !path.is_dir() {
            continue;
        }
        for file in fs::read_dir(&path).expect("a folder") {
            let path = file.expect("a file").path();
            let name = path.strip_prefix(&folder).expect("below it");
            names.push(name.to_str().expect("a name").replace('\\', "/"));
        }
    }
    names.sort();
    names
}

#[test]
fn the_files_are_the_recorded_ones() {
    let sums = fs::read_to_string(here().join("fixtures/SHA256SUMS")).expect("the checksums");
    let (mut listed, mut found) = (Vec::new(), Vec::new());
    for line in sums.lines() {
        listed.push((line[66..].to_owned(), line[..64].to_owned()));
    }
    for name in names() {
        let bytes = fs::read(here().join("fixtures").join(&name)).expect("a file");
        let digest = Sha256::digest(&bytes);
        let digest: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        found.push((name, digest));
    }
    listed.sort();
    assert_eq!(listed, found);
}

/// `pages.txt` has what the page makes of each file. After a change that is meant, `PHONE_SETUP_PAGES=write` writes it anew, and
/// the difference is read like any other code.
#[test]
fn every_recorded_answer_makes_its_page() {
    let mut pages = String::new();
    for name in names().iter().filter(|name| name.ends_with(".json")) {
        let text = fs::read_to_string(here().join("fixtures").join(name)).expect("a file");
        let sample: Value = serde_json::from_str(&text).expect("JSON");
        writeln!(pages, "== {name}\n{}\n", shown(&sample).trim_end()).expect("a text");
    }
    let path = here().join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_SETUP_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &pages).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in pages.split("\n== ").zip(expected.split("\n== ")) {
        assert!(
            one == other,
            "another page:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

/// The answers of a file: some have one, and some have several in their order.
fn replies(sample: &Value) -> Vec<Value> {
    if let Some(replies) = sample["replies"].as_array() {
        return replies.clone();
    }
    for name in ["reply", "result"] {
        if let Some(reply) = sample.get(name) {
            return vec![reply.clone()];
        }
    }
    vec![sample.clone()]
}

/// What the way of a tap makes of a recorded answer, in short. `phone-changes` has the tests for that.
fn end(reply: &Value, switch: Option<&str>) -> End {
    match reply["code"].as_str() {
        Some("agent_moving") => End::Refused(Refusal::FonsoMoves),
        Some(code) => refused(code),
        None => End::Done {
            switch: switch.map(Into::into),
        },
    }
}

fn shown(sample: &Value) -> String {
    let replies = replies(sample);
    let params = &sample["request"]["params"];
    let fonso = (params["agentId"].as_str())
        .or(params["agent_id"].as_str())
        .unwrap_or("switch-app-head");
    match sample["request"]["method"].as_str() {
        Some("agent.details") => details(fonso, &replies[0]),
        Some("runner_head.pending_changes") => {
            let mut phone = phone(fonso, &json!({}));
            phone.answers("runner_head.pending_changes", &replies[0]);
            let row = phone.tab().plan;
            phone.event(Event::OpenPlan);
            format!("row {row:?}\n{}", sheet(&phone.page()))
        }
        Some("runner_head.flush") if params.get("agent_ids").is_some() => {
            "a list of Fonsos in one request, which this app never sends".into()
        }
        Some("runner_head.flush") => flush(fonso, params, &replies[0]),
        Some("agent.switch_targets") => {
            let mut phone = phone(fonso, &json!({}));
            phone.answers("agent.switch_status", &json!({"switch": null}));
            phone.answers("agent.switch_targets", &replies[0]);
            let can_move = phone.tab().can_move;
            phone.event(Event::OpenMove);
            let mut text = format!("the row is there: {can_move}\n");
            if let Some(MoveSheet::Harnesses { targets }) = phone.tab().move_sheet {
                for target in targets.iter() {
                    writeln!(text, "{}", harness(target)).expect("a text");
                }
            }
            text
        }
        Some("agent.switch_harness") => start(fonso, params, &replies[0]),
        Some("agent.switch_harness_cancel") => cancel(&replies[0]),
        Some("agent.switch_status") => {
            let mut phone = phone(fonso, &json!({}));
            // It ran a moment ago, so its end is news, too.
            let mut before = replies[0].clone();
            before["switch"]["state"] = "running".into();
            phone.answers("agent.switch_status", &before);
            phone.wait(5 * SECOND);
            phone.answers("agent.switch_status", &replies[0]);
            card(phone.tab().card)
        }
        Some("agent.switch_status_watch") => {
            let running = json!({"switch": {"switchId": "00000000000000000000000000000001",
                "state": "running", "to": {"harness": "claude-code"}}});
            let mut phone = phone(fonso, &running);
            let watch = phone.said.iter().find_map(|order| match order {
                Order::Watch { id, .. } => Some(*id),
                _ => None,
            });
            let watch = watch.expect("something moves");
            let mut text = String::new();
            for reply in &replies {
                phone.event(Event::Notice(watch, reply.to_string().into_bytes()));
                writeln!(text, "{}", card(phone.tab().card)).expect("a text");
            }
            text
        }
        Some("fleet.status") => {
            let body = replies[0].to_string();
            let Ok(Conditional::Full(fleet)) = read_fleet_status(body.as_bytes()) else {
                panic!("a list");
            };
            list(&FleetList::from(fleet))
        }
        Some("fleet.status_watch") => watched(&replies),
        Some(method @ ("dnd.set" | "dnd.clear")) => quiet(method, params, &replies[0]),
        // These were recorded without their request.
        None if sample.get("agents").is_some() && sample.get("kind").is_none() => {
            let body = sample.to_string();
            let Ok(Conditional::Full(fleet)) = read_fleet_status(body.as_bytes()) else {
                panic!("a list");
            };
            list(&FleetList::from(fleet))
        }
        // A notice of a watch that the computers don't have any more. Its rows are today's.
        None if sample.get("changed").is_some() => {
            let changed = sample["changed"].as_array().expect("a list");
            let rows: Vec<&Value> = changed.iter().map(|one| &one["row"]).collect();
            let body = json!({ "agents": rows }).to_string();
            let Ok(Conditional::Full(fleet)) = read_fleet_status(body.as_bytes()) else {
                panic!("a list");
            };
            list(&FleetList::from(fleet))
        }
        method => panic!("nothing is known about {method:?}: {sample}"),
    }
}

/// The page of this Fonso with "Setup" in front, after it has rested.
fn phone(id: &str, more: &Value) -> Phone {
    let mut phone = Phone::new();
    let lacks = Vec::new();
    phone.event(Event::Computer(
        studio(),
        phone_setup::Standing::Here { lacks },
    ));
    phone.list(vec![fonso(id, more)]);
    phone.front(id, Place::Setup);
    phone.wait(300);
    phone
}

fn details(id: &str, reply: &Value) -> String {
    let harness = (reply["result"]["runnerModule"].as_str()).filter(|its| *its == "broca");
    let harness = harness.unwrap_or("opencode2");
    let residence = json!({"residence": {"harness": harness, "state": "active"}});
    let mut phone = phone(id, &residence);
    phone.answers("agent.details", reply);
    let page = phone.page();
    format!(
        "{:?}\nharness {:?}\nmodel {:?}",
        page.team, page.setup.harness, page.setup.model
    )
}

#[test]
fn setup_exposes_the_persona_title_and_package_from_details() {
    let file = include_str!("../../fixtures/agent-details-v1/workspace-report.json");
    let answer: Value = serde_json::from_str(file).expect("recorded details");
    let mut setup = phone(
        "juniper",
        &json!({"residence": {"harness": "opencode2", "state": "active"}}),
    );
    setup.answers("agent.details", &answer["reply"]);
    let persona = setup.tab().persona.expect("recorded persona");
    assert_eq!(persona.title.as_deref(), Some("SWE head"));
    assert_eq!(
        persona.source,
        Some(phone_wire::PersonaSource::Package {
            name: "@cortexkit/persona-swe-head".into(),
            version: Some("1.2.3".into()),
        })
    );
}

#[test]
fn cached_persona_titles_keep_their_answering_computer_after_a_move() {
    let fixture = include_str!(
        "../../../phone-details/fixtures/agent-persona-v1/details-pending-catalog.json"
    );
    let answer: Value = serde_json::from_str(fixture).expect("recorded details");
    let residence = json!({"residence": {"harness": "opencode2", "state": "active"}});
    let mut phone = phone("juniper", &residence);
    phone.answers("agent.details", &answer["reply"]);
    let mut moved = fonso("juniper", &residence);
    moved.on = Some("attic".into());
    phone.list(vec![moved]);

    let (_, computer, active, pending) =
        phone.setup.persona_details().next().expect("cached titles");
    assert_eq!(computer, &studio());
    assert_eq!(active.and_then(|it| it.title.as_deref()), Some("SWE head"));
    assert_eq!(pending.and_then(|it| it.title.as_deref()), Some("Notes"));
}

fn sheet(page: &Page) -> String {
    let Some(PlanSheet::Waits(plan)) = &page.setup.plan_sheet else {
        return format!("{:?}", page.setup.plan_sheet);
    };
    let changes = &plan.changes;
    let mut text = format!(
        "plan {:?} begins {:?}, buttons {:?}, cannot wait {}, may lose thinking {}, internal {}",
        plan.generation,
        plan.begins,
        plan.buttons,
        plan.cannot_wait,
        plan.may_lose_thinking,
        plan.is_internal,
    );
    write!(text, "\nmodel {:?}, now {:?}", changes.model, plan.sees_now).expect("a text");
    for tool in &changes.tools {
        write!(text, "\n{tool:?}").expect("a text");
    }
    for part in &changes.instructions {
        write!(text, "\n{part:?}").expect("a text");
    }
    write!(text, "\nnotices {}, news {:?}", changes.notices, plan.news).expect("a text");
    text
}

fn flush(fonso: &str, params: &Value, reply: &Value) -> String {
    let mut phone = phone(fonso, &json!({}));
    let generation = params["pending_generation"].as_u64().unwrap_or(1);
    let waits = |generation: u64| {
        json!({"agent_id": fonso, "pending": true, "generation": generation,
            "apply_mode": "free_points", "next_view_supported": true})
    };
    phone.answers("runner_head.pending_changes", &waits(generation));
    phone.event(Event::OpenPlan);
    phone.answers("runner_head.pending_changes", &waits(generation));
    let when = match params["when"].as_str() {
        Some("next_view") => phone_setup::When::NextReduction,
        _ => phone_setup::When::Now,
    };
    phone.event(Event::Apply { generation, when });
    let (id, tap) = phone.tapped();
    phone.ends(id, end(reply, None));
    // Another plan is there if the computer says so, and otherwise the same.
    let now = reply["detail"]["pending_generation"].as_u64();
    phone.answers(
        "runner_head.pending_changes",
        &waits(now.unwrap_or(generation)),
    );
    format!("{tap:?}\n{}", sheet(&phone.page()))
}

fn harness(target: &Target) -> String {
    let name = target.harness.name.as_deref();
    format!(
        "{} {name:?} by {}: {:?}",
        target.harness.id, target.module, target.offer
    )
}

fn card(card: Option<MoveCard>) -> String {
    let Some(card) = card else {
        return "no card".into();
    };
    let mut text = format!(
        "{:?} to {:?}, stop {}, try again {}",
        card.state, card.to.name, card.can_stop, card.can_try_again
    );
    for step in card.steps.iter() {
        write!(
            text,
            "\n  {:?} {:?} {:?}",
            step.name, step.state, step.count
        )
        .expect("a text");
    }
    text
}

fn start(fonso: &str, params: &Value, reply: &Value) -> String {
    let harness = params["harness"].as_str().expect("a harness");
    // It comes from another one, because nobody moves to where they are.
    let from = ["opencode2", "pi"].into_iter().find(|its| *its != harness);
    let residence = json!({"residence": {"harness": from, "state": "active"}});
    let mut phone = phone(fonso, &residence);
    phone.answers("agent.switch_status", &json!({"switch": null}));
    phone.answers(
        "agent.switch_targets",
        &json!({"targets": [{"harness": harness, "runnerModule": "m", "title": "There",
            "offered": true, "history": "copy"}]}),
    );
    phone.event(Event::OpenMove);
    phone.event(Event::ChooseHarness(harness.into()));
    let Some(Order::ReadModels { id, .. }) = phone
        .said
        .iter()
        .rev()
        .find(|order| matches!(order, Order::ReadModels { .. }))
        .cloned()
    else {
        panic!("it wants the models");
    };
    let model: phone_setup::Model =
        serde_json::from_value(params["model"].clone()).expect("a model");
    let models = ModelList::Models {
        models: [model.clone()].into(),
    };
    phone.event(Event::Models(id, models));
    phone.event(Event::ChooseModel(model));
    let Some(MoveSheet::Question(question)) = phone.tab().move_sheet else {
        panic!("a question");
    };
    phone.event(Event::Confirm(question.id));
    let (id, tap) = phone.tapped();
    phone.ends(id, end(reply, reply["switchId"].as_str()));
    let tab = phone.tab();
    let sheet = tab.move_sheet.is_some();
    format!(
        "{tap:?}\n{:?}, the sheet is open: {sheet}\n{}",
        tab.start,
        card(tab.card)
    )
}

fn cancel(reply: &Value) -> String {
    let id = "00000000000000000000000000000001";
    let mut phone = phone("switch-app-head", &json!({}));
    let model = json!({"provider": "anthropic", "model": "claude"});
    let running = json!({"switch": {"switchId": id, "agentId": "switch-app-head", "state": "running",
        "cancellable": true, "step": "hold", "steps": [], "startedAtMs": 1,
        "from": {"harness": "opencode2", "model": model}, "to": {"harness": "claude-code", "model": model}}});
    phone.answers("agent.switch_status", &running);
    phone.event(Event::StopMove(id.into()));
    let (tap_id, tap) = phone.tapped();
    phone.ends(tap_id, end(reply, None));
    let mut now = running;
    now["switch"]["cancellable"] = false.into();
    let now = if reply.get("switch").is_some() {
        reply
    } else {
        &now
    };
    phone.answers("agent.switch_status", now);
    let tab = phone.tab();
    let news = tab.card.as_ref().and_then(|card| card.stop_news.clone());
    format!("{tap:?}\nnews {news:?}\n{}", card(tab.card))
}

fn of_the_list(row: &FleetRow) -> String {
    let mut phone = Phone::new();
    let mut its = fonso(&row.agent_id, &json!({}));
    its.row = Some(std::sync::Arc::new(row.clone()));
    phone.list(vec![its]);
    phone.front(&row.agent_id, Place::Setup);
    let tab = phone.tab();
    let sign = phone.page().team.in_project;
    let sign = sign.first().and_then(|member| member.sign);
    format!(
        "{}: plan {:?}, quiet {:?}, asleep {:?}, moves {}, sign {sign:?}",
        row.agent_id,
        tab.plan,
        tab.quiet[0].state,
        tab.quiet[1].state,
        row.switch.is_some(),
    )
}

fn list(list: &FleetList) -> String {
    let rows = list.rows().values().map(|row| of_the_list(row));
    rows.collect::<Vec<_>>().join("\n")
}

fn watched(notices: &[Value]) -> String {
    let mut fleet = FleetList::default();
    let mut text = Vec::new();
    for notice in notices {
        let notice = read_fleet_notice(notice.to_string().as_bytes());
        fleet.apply(notice.expect("a notice"));
        text.push(list(&fleet));
    }
    text.join("\n")
}

fn quiet(method: &str, params: &Value, reply: &Value) -> String {
    let id = params["scope"]["agent_id"]
        .as_str()
        .filter(|id| !id.is_empty());
    let sleeps = params["scope"]["kind"] == "agent_move";
    let kind = match sleeps {
        true => phone_setup::QuietKind::Sleep,
        false => phone_setup::QuietKind::DoNotDisturb,
    };
    let id = id.unwrap_or("agent_1");
    let on = json!({"dnd_layers": [{"layer": "user_agent"},
        {"layer": "move_hold", "held_by": [{"claim": "person"}]}]});
    let is_end = method == "dnd.clear";
    let mut phone = phone(id, &if is_end { on } else { json!({}) });
    phone.event(match is_end {
        true => Event::EndQuiet(kind),
        false => Event::Quieten(kind, Until::IEndIt),
    });
    let (tap_id, tap) = phone.tapped();
    phone.ends(tap_id, end(reply, None));
    let row = phone.tab().quiet[usize::from(sleeps)].clone();
    format!("{tap:?}\nstate {:?}, news {:?}", row.state, row.news)
}

#[test]
fn an_answer_that_cannot_be_read_is_told_and_tried_again() {
    for (operation, body) in [
        ("agent.details", json!([])),
        (
            "runner_head.pending_changes",
            json!({"agent_id": "ag_ted", "pending": false}),
        ),
        (
            "runner_head.pending_changes",
            json!({"agent_id": FAY, "pending": true, "generation": 1, "pending_generation": 2}),
        ),
        (
            "agent.switch_targets",
            json!({"targets": [{"harness": "pi"}]}),
        ),
        // Without the member it doesn't say that nothing moves.
        ("agent.switch_status", json!({})),
    ] {
        let mut phone = Phone::at(Place::Setup, &json!({}));
        phone.answers(operation, &body);
        let is_told =
            |order: &Order| matches!(order, Order::Unreadable(its, _) if *its == operation);
        assert!(
            phone.said.iter().any(is_told),
            "{operation}: {:?}",
            phone.said
        );
        phone.wait(10 * SECOND - 1);
        assert!(!phone.wants().contains(&operation));
        phone.wait(1);
        assert!(phone.wants().contains(&operation), "{operation}");
    }
    let mut phone = Phone::at(Place::Setup, &json!({}));
    phone.brings("agent.details", Came::Nothing);
    assert_eq!(phone.page().details, phone_setup::Known::Failed);
}
