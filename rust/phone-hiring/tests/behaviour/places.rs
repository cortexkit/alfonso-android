//! The list of places, over several computers.

use phone_hiring::{
    AlsoOn, Around, ComputerThere, Inventory, Machine, Member, PlaceKind, PlaceRow, WorkspaceThere,
    places, read_elsewhere, read_inventory,
};
use serde_json::{Value, json};

use crate::support::{APP, asker, bytes, named, sample, samples};

fn member(id: &str, project: Option<&str>, leads: Option<&str>) -> Member {
    Member {
        fonso: id.into(),
        project: project.map(Into::into),
        project_name: None,
        folders: project
            .map(|id| format!("/work/{id}").into())
            .into_iter()
            .collect(),
        leads: leads.map(Into::into),
        workspace_name: None,
        is_under_another: false,
        has_a_seat: leads.is_some(),
    }
}

fn workspace(is_allowed: bool, folder: Option<&str>) -> WorkspaceThere {
    WorkspaceThere {
        id: "w-harbour".into(),
        name: Some("Harbour".into()),
        folder: folder.map(Into::into),
        is_allowed,
    }
}

fn computer(name: &str) -> ComputerThere {
    ComputerThere {
        key: format!("key-of-{name}").into(),
        name: named(name),
        machine: Some(format!("machine-{name}")),
        answers: true,
        can_hire: true,
        members: Vec::new(),
        inventory: Some(Inventory {
            workspaces: vec![workspace(true, Some("/work"))],
            projects: vec![("p-walk".into(), "Harbour walk".into())],
        }),
        elsewhere: None,
    }
}

/// Juniper leads the project on studio, and Tally the workspace.
fn around() -> Around {
    let mut studio = computer("studio");
    studio.members = vec![
        member("juniper", Some("p-walk"), None),
        Member {
            is_under_another: true,
            ..member("wren", Some("p-walk"), None)
        },
        member("tally", None, Some("w-harbour")),
    ];
    let fonsos = [("juniper", "Juniper"), ("tally", "Tally"), ("wren", "Wren")];
    let fonsos = fonsos.map(|(id, name)| (id.into(), asker(id, name)));
    Around {
        computers: vec![studio],
        holders: ["juniper", "tally", "wren"]
            .map(|id| (id.into(), "key-of-studio".into()))
            .into(),
        fonsos: fonsos.into(),
    }
}

/// Each row in short: its name, its computer, whether it can be chosen, and the others.
fn short(rows: &[PlaceRow]) -> Vec<String> {
    let rows = rows.iter().map(|row| {
        let kind = match &row.place.kind {
            PlaceKind::Project { head, .. } => format!("under {}", head.name.as_deref().unwrap()),
            PlaceKind::Workspace { heads, .. } => format!("beside {}", heads.len()),
        };
        let others = row.also_on.iter().map(|other| {
            let away = if other.is_away { " (away)" } else { "" };
            format!(", also {}{away}", other.name.as_deref().unwrap_or("?"))
        });
        format!(
            "{} {kind} on {}{}{}",
            row.place.name,
            row.computer_name.name,
            if row.can_be_chosen { "" } else { ", grey" },
            others.collect::<String>()
        )
    });
    rows.collect()
}

#[test]
fn a_project_stands_at_its_heads_computer_and_a_workspace_wherever_its_folder_is_allowed() {
    let mut around = around();
    assert_eq!(
        short(&places(&around)),
        [
            "Harbour walk under Juniper on studio",
            "Harbour beside 1 on studio"
        ]
    );
    // Juniper was on the other computer until a moment ago, and that one still lists her.
    let mut attic = computer("attic");
    attic.members = vec![member("juniper", Some("p-walk"), None)];
    around.computers.insert(0, attic);
    assert_eq!(
        short(&places(&around)),
        [
            "Harbour walk under Juniper on studio",
            "Harbour beside 0 on attic",
            "Harbour beside 1 on studio"
        ]
    );
    // While she's moving, nobody can hire under her.
    around.holders.remove(&"juniper".into());
    assert_eq!(places(&around).len(), 2);
}

#[test]
fn a_workspace_without_an_allowed_folder_is_grey_and_only_there_once() {
    let mut around = around();
    around.computers.push(computer("attic"));
    let set = |around: &mut Around, place: usize, workspace: WorkspaceThere| {
        let inventory = around.computers[place].inventory.as_mut().expect("one");
        inventory.workspaces = vec![workspace];
    };
    set(&mut around, 0, workspace(false, Some("/work")));
    assert_eq!(short(&places(&around))[1..], ["Harbour beside 0 on attic"]);
    set(&mut around, 1, workspace(true, None));
    assert_eq!(
        short(&places(&around))[1..],
        ["Harbour beside 1 on studio, grey"]
    );
}

#[test]
fn a_computer_that_is_away_or_lets_nobody_hire_offers_no_place() {
    let mut around = around();
    around.computers[0].answers = false;
    assert_eq!(places(&around), []);
    around.computers[0].answers = true;
    around.computers[0].can_hire = false;
    assert_eq!(places(&around), []);
}

#[test]
fn the_other_computers_are_named_and_one_that_may_be_this_one_isnt() {
    let mut around = around();
    let mut attic = computer("attic");
    attic.answers = false;
    around.computers.push(attic);
    let machine = |name: &str, says: Option<&str>| Machine {
        id: format!("machine-{name}"),
        name: says.map(Into::into),
    };
    let all = vec![
        machine("studio", Some("Studio")),
        machine("attic", Some("Attic PC")),
        machine("boat", Some("the boat")),
        machine("nameless", None),
    ];
    around.computers[0].elsewhere = Some(phone_hiring::Elsewhere {
        projects: vec![("p-walk".into(), all)],
        workspaces: Vec::new(),
    });
    let also_on = |around: &Around| places(around)[0].also_on.clone();
    let other = |name: Option<&str>, is_away| AlsoOn {
        name: name.map(Into::into),
        is_away,
    };
    assert_eq!(
        also_on(&around),
        [
            other(None, false),
            other(Some("attic"), true),
            other(Some("the boat"), false)
        ]
    );
    // Now "the boat" could be the computer of this very row.
    around.computers[0].machine = None;
    assert_eq!(also_on(&around), [other(Some("attic"), true)]);
    // After a restore from a backup, nobody can say which of the two is meant.
    around.computers[0].machine = Some("machine-attic".into());
    assert_eq!(
        also_on(&around),
        [
            other(None, false),
            other(Some("Studio"), false),
            other(Some("the boat"), false)
        ]
    );
}

#[test]
fn the_recorded_list_of_computers_is_read() {
    for file in ["fleet.json", "fleet-v1.1.json"] {
        let path = format!(
            "{}/fixtures/project-computers-v1/{file}",
            env!("CARGO_MANIFEST_DIR")
        );
        let whole: Value =
            serde_json::from_slice(&std::fs::read(path).expect("it's there")).expect("JSON");
        let read = read_elsewhere(&bytes(&whole[0]["reply"])).expect("it's one");
        let names = |machines: &[Machine]| -> Vec<Option<String>> {
            machines
                .iter()
                .map(|it| it.name.as_deref().map(Into::into))
                .collect()
        };
        assert_eq!(read.projects[0].0, "pj-field");
        assert_eq!(
            names(&read.projects[0].1),
            [Some("Studio Mac".into()), None]
        );
        assert_eq!(read.workspaces.len(), 2);
    }
    for file in [
        "old-member",
        "old-member-v1.1",
        "sharing-disabled",
        "sharing-disabled-v1.1",
    ] {
        let path = format!(
            "{}/fixtures/project-computers-v1/{file}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let whole: Value =
            serde_json::from_slice(&std::fs::read(path).expect("it's there")).expect("JSON");
        let read = read_elsewhere(&bytes(&whole[0]["reply"])).expect("it's one");
        assert_eq!(
            read.projects.len(),
            usize::from(file.starts_with("sharing"))
        );
    }
    assert_eq!(read_elsewhere(b"{\"code\":\"unknown_method\"}"), None);
}

/// No recorded answer of `enumerate` has reached this repository. Both ways to write a member are taken.
#[test]
fn an_inventory_is_read_with_either_kind_of_names() {
    let one = json!({ "result": {
        "workspaces": [{ "workspace_id": "w", "name": "Harbour", "root": "/work", "approval": { "state": "approved" } }],
        "projects": [{ "project_id": "p", "name": "Harbour walk" }, { "project_id": "q" }],
    } });
    let other = json!({
        "workspaces": [{ "workspaceId": "w", "name": "Harbour", "root": "/work", "approval": { "state": "approved" } }],
        "projects": [{ "projectId": "p", "name": "Harbour walk" }],
    });
    let read = read_inventory(&bytes(&one)).expect("it's one");
    assert_eq!(read_inventory(&bytes(&other)), Some(read.clone()));
    assert_eq!(read.projects, [("p".into(), "Harbour walk".into())]);
    assert!(read.workspaces[0].is_allowed);
    assert_eq!(read_inventory(b"{}"), None);
}

/// The Fonsos of the recorded computer: one leads a workspace, one a project, and the others were hired under that one.
#[test]
fn the_recorded_fonsos_make_a_place_each() {
    assert!(samples(APP).contains_key("fleet-hired-agents"));
    let whole = sample(APP, "fleet-hired-agents");
    let fleet = phone_wire::read_fleet_status(&bytes(&whole["reply"])).expect("a fleet");
    let phone_wire::Conditional::Full(fleet) = fleet else {
        panic!("it's whole");
    };
    let fleet = phone_wire::FleetList::from(fleet);
    let members: Vec<_> = fleet.rows().values().map(|row| Member::of(row)).collect();
    let mut studio = computer("studio");
    studio.members = members;
    studio.inventory = Some(Inventory {
        workspaces: vec![WorkspaceThere {
            id: "workspace-ocean".into(),
            name: None,
            folder: Some("/work".into()),
            is_allowed: true,
        }],
        projects: vec![("project-reef".into(), "Harbour walk".into())],
    });
    let fonsos = [("agent_00000002", "Juniper"), ("agent_00000003", "Tally")];
    let around = Around {
        holders: fonsos.map(|(id, _)| (id.into(), studio.key.clone())).into(),
        fonsos: fonsos.map(|(id, name)| (id.into(), asker(id, name))).into(),
        computers: vec![studio],
    };
    // The name of the workspace comes from the Fonso that leads it.
    assert_eq!(
        short(&places(&around)),
        [
            "Harbour walk under Juniper on studio",
            "Ocean Lab beside 1 on studio"
        ]
    );
    assert_eq!(
        places(&around)[0].place.folders,
        ["/work/hire-app/project".into()]
    );
}
