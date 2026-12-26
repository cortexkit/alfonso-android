//! The cards of the tab "Team".

use phone_setup::{
    ComputerKey, Event, Fonso, Known, Member, Order, Place, ReportsTo, Role, Sign, Standing,
};
use serde_json::{Value, json};

use crate::support::*;

fn in_harbour(more: &Value) -> Value {
    let mut row = json!({"project": {"id": "p1", "name": "Harbour walk"}});
    for (name, value) in more.as_object().expect("an object") {
        row[name] = value.clone();
    }
    row
}

fn names(members: &[Member]) -> Vec<&str> {
    members.iter().map(|member| &*member.name).collect()
}

fn supervisor(phone: &Phone) -> (String, Option<Role>) {
    match phone.page().team.reports_to.expect("somebody") {
        ReportsTo::You => ("you".into(), None),
        ReportsTo::Fonso(member) => (member.name.to_string(), member.role),
    }
}

/// Fay is hired by Ted, who leads the project. So is Uma. Vic is in the project without a head, and Wim has a seat.
fn crew() -> Vec<Fonso> {
    let hired = in_harbour(&json!({"supervisorAgentId": "ag_ted"}));
    let seat = json!({"seat": "workspace_head", "workspace": {"id": "w1", "name": "Harbour"}});
    vec![
        fonso("ag_vic", &in_harbour(&json!({}))),
        fonso(FAY, &hired),
        fonso("ag_uma", &hired),
        fonso("ag_wim", &in_harbour(&seat)),
        fonso(
            "ag_ted",
            &in_harbour(&json!({"dnd_layers": [{"layer": "user_agent"}]})),
        ),
    ]
}

fn opened(fonsos: Vec<Fonso>) -> Phone {
    let mut phone = Phone::new();
    phone.event(Event::Computer(studio(), Standing::Here { lacks: vec![] }));
    phone.list(fonsos);
    phone.front(FAY, Place::Team);
    phone.wait(300);
    phone
}

#[test]
fn the_list_alone_makes_a_first_page() {
    let phone = opened(crew());
    let page = phone.page();
    assert_eq!(page.details, Known::NotYet);
    assert_eq!(page.team.project.as_deref(), Some("Harbour walk"));
    assert_eq!(page.team.project_id.as_deref(), Some("p1"));
    assert_eq!(names(&page.team.in_project), ["ted", "fay", "uma"]);
    assert_eq!(page.team.in_project[0].role, Some(Role::Head));
    assert_eq!(page.team.in_project[0].sign, Some(Sign::DoNotDisturb));
    let role = Some(Role::HeadOfProject {
        name: "Harbour walk".into(),
    });
    assert_eq!(supervisor(&phone), ("ted".into(), role));
}

#[test]
fn a_recorded_project_id_without_a_name_still_reaches_the_team_page() {
    let sample: Value = serde_json::from_str(include_str!(
        "../../fixtures/agent-details-v1/project-report.json"
    ))
    .unwrap();
    let mut phone = opened(vec![fonso(FAY, &json!({}))]);
    let result = &sample["reply"]["result"];
    phone.answers("agent.details", result);
    assert_eq!(
        phone.page().team.project_id.as_deref(),
        Some("project-reef")
    );
    assert_eq!(phone.page().team.project, None);
}

#[test]
fn what_the_details_leave_out_is_over() {
    let link = json!({"agent_id": "ag_wim", "name": "Wim"});
    let mut fonsos = crew();
    fonsos[1] = fonso(FAY, &json!({"reports_to": link}));
    let mut phone = opened(fonsos);
    let role = Some(Role::HeadOfWorkspace {
        name: "Harbour".into(),
    });
    assert_eq!(supervisor(&phone), ("Wim".into(), role));
    // A page without anybody it reports to removes the older one, and there's no head of a project either.
    phone.answers("agent.details", &json!({}));
    assert_eq!(phone.page().team.reports_to, None);

    // The project's head is another thing: the list still counts for that.
    let mut phone = opened(crew());
    phone.answers("agent.details", &json!({}));
    assert_eq!(supervisor(&phone).0, "ted");
    // A head that nobody has hired reports to the person.
    let mut fonsos = crew();
    fonsos[1] = fonso(FAY, &in_harbour(&json!({})));
    let mut phone = opened(fonsos);
    assert_eq!(
        phone.page().team.reports_to,
        None,
        "nobody has said that yet"
    );
    phone.answers("agent.details", &json!({}));
    assert_eq!(phone.page().team.reports_to, Some(ReportsTo::You));
}

#[test]
fn the_head_of_a_workspace_has_reports_and_no_project_card() {
    let mut fonsos = crew();
    let workspace = json!({"id": "w1", "name": "Harbour"});
    fonsos[1] = fonso(
        FAY,
        &json!({"seat": "workspace_head", "workspace": workspace}),
    );
    let to_fay = json!({"reports_to": {"agent_id": FAY, "name": "fay"}});
    fonsos[4] = fonso("ag_ted", &in_harbour(&to_fay));
    let mut phone = opened(fonsos);
    let team = phone.page().team;
    assert_eq!(names(&team.reports), ["ted"]);
    assert_eq!(
        team.reports[0].role,
        Some(Role::HeadOfProject {
            name: "Harbour walk".into()
        })
    );
    assert_eq!(team.workspace_memory.as_deref(), Some("Harbour"));
    assert_eq!(team.in_project, []);

    let reports =
        json!([{"agent_id": "ag_wim", "name": "Wim"}, {"agent_id": "ag_gone", "name": "Gil"}]);
    // The same workspace without its name keeps the one from the list.
    phone.answers(
        "agent.details",
        &json!({"reports": reports, "workspace": {"id": "w1"}}),
    );
    let team = phone.page().team;
    assert_eq!(names(&team.reports), ["Wim", "Gil"]);
    assert_eq!(team.reports[0].role, Some(Role::WorkspaceHead));
    assert_eq!(team.reports[1].role, None);
    assert_eq!(team.workspace_memory.as_deref(), Some("Harbour"));
    assert_eq!(team.reports_to, Some(ReportsTo::You));

    // Another one doesn't.
    phone.event(Event::ReadAnew);
    phone.answers(
        "agent.details",
        &json!({"reports": [], "workspace": {"id": "w2"}}),
    );
    assert_eq!(phone.page().team.workspace_memory, None);
}

#[test]
fn the_purposes_are_read_one_after_the_other_and_ten_at_most() {
    let mut fonsos = crew();
    let hired = in_harbour(&json!({"supervisorAgentId": "ag_ted"}));
    fonsos.extend((0..12).map(|number| fonso(&format!("ag_n{number:02}"), &hired)));
    let mut phone = opened(fonsos);
    assert_eq!(
        phone.wants(),
        ["agent.details"],
        "the page itself comes first"
    );
    phone.answers("agent.details", &json!({"purpose": " Walks the harbour. "}));
    let mut asked = Vec::new();
    while !phone.asked.is_empty() {
        assert_eq!(phone.asked.len(), 1);
        let its = phone.take("agent.details");
        assert_eq!(its.params["limit"], 1);
        let id = its.params["agentId"].as_str().expect("an id").to_owned();
        let came = match asked.len() {
            1 => phone_setup::Came::Nothing,
            _ => phone_setup::Came::Answer(json!({"purpose": id}).to_string().into_bytes()),
        };
        asked.push(id);
        phone.event(Event::Read(its.id, came));
    }
    assert_eq!(asked.len(), 10);
    // The head's line says "Head", so nobody asks for more about it.
    assert!(!asked.contains(&"ag_ted".to_owned()));
    let team = phone.page().team;
    let purpose = |name: &str| {
        let member = team.in_project.iter().find(|member| &*member.name == name);
        member.expect("it's there").purpose.clone()
    };
    assert_eq!(purpose("fay").as_deref(), Some("Walks the harbour."));
    assert_eq!(purpose("uma").as_deref(), Some("ag_uma"));
    assert_eq!(purpose("n00"), None, "the one that brought nothing");
    assert_eq!(phone.wait(MINUTE), []);
}

#[test]
fn a_purpose_is_asked_for_where_that_fonso_runs() {
    let attic = ComputerKey::from("attic");
    let mut fonsos = crew();
    fonsos[2].on = Some(attic.clone());
    let mut phone = opened(fonsos);
    phone.answers("agent.details", &json!({}));
    assert_eq!(phone.wants(), [""; 0], "nobody can be asked there yet");
    phone.event(Event::Computer(
        attic.clone(),
        Standing::Here { lacks: vec![] },
    ));
    assert_eq!(phone.take("agent.details").computer, attic);
    // Its answer is given up after a while, and then nobody waits for it.
    let said = phone.wait(MINUTE);
    assert!(matches!(said[..], [Order::Forget(_)]), "{said:?}");
}
