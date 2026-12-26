//! What the row of a Fonso says beside its standing and its mood.

use phone_views::{Input, Lanes, PairedComputer, Part, Quiet, Reach, RowPart, Speech, Unsent};

use crate::support::*;

fn ada_with(more: Value) -> phone_views::HomeRow {
    let mut phone = studio(&["ada"]);
    phone.reads("studio", Part::Fleet, &fleet(&[with(runs("ada"), more)]));
    phone.fonso("ada")
}

#[test]
fn a_project_has_its_name_or_the_last_part_of_its_folder() {
    let in_names = |project: Value| {
        let mut phone = studio(&["ada"]);
        let run = with(
            runs("ada"),
            value!({"project": {"id": "p", "name": "From the fleet"}}),
        );
        phone.reads("studio", Part::Fleet, &fleet(&[run]));
        let row = with(name("ada"), value!({ "project": project }));
        phone.reads("studio", Part::Names, &names(2, &[row]));
        phone.fonso("ada").project
    };
    for (project, expected) in [
        (value!({"id": "p", "name": "Reef"}), "Reef"),
        (
            value!({"id": "p", "name": "", "canonicalRoot": "/work/sea/reef/"}),
            "reef",
        ),
        (
            value!({"id": "p", "name": "", "canonicalRoot": "C:\\work\\reef"}),
            "reef",
        ),
        (value!({"id": "p", "name": ""}), "From the fleet"),
    ] {
        assert_eq!(in_names(project).as_deref(), Some(expected));
    }
    let only_a_folder = ada_with(value!({"project": {"id": "p", "roots": ["/work/reef"]}}));
    assert_eq!(only_a_folder.project.as_deref(), Some("reef"));
    assert_eq!(ada_with(value!({})).project, None);
}

/// A page of its own can need any member of the row, so it gets the whole one, and only the one of the computer that the Fonso is on.
#[test]
fn a_fonso_has_the_row_of_its_computer() {
    let mut phone = studio(&["ada", "ben"]);
    let workspace = |name: &str| value!({"workspace": {"id": "w", "name": name}});
    let rows = |name: &str| fleet(&[with(runs("ada"), workspace(name))]);
    phone.reads("studio", Part::Fleet, &rows("Reef"));
    let row =
        |phone: &Phone, at: usize| phone.views.known_fonsos().nth(at).expect("it's known").row;
    let named = |row: Option<std::sync::Arc<phone_wire::FleetRow>>| {
        row.and_then(|row| row.workspace.as_ref()?.name.clone())
    };
    let places = |phone: &Phone| {
        let known = phone.views.known_fonsos();
        let ids: Vec<_> = known.map(|its| its.fonso.to_string()).collect();
        ["ada", "ben"].map(|id| ids.iter().position(|its| its == id).expect("it's there"))
    };
    let [ada, ben] = places(&phone);
    let first = row(&phone, ada);
    assert_eq!(named(first.clone()).as_deref(), Some("Reef"));
    assert!(row(&phone, ben).is_none(), "nobody has a row of it");
    phone.reads("studio", Part::Fleet, &rows("Reef"));
    let same = row(&phone, ada).expect("it's still there");
    assert!(
        std::sync::Arc::ptr_eq(&first.expect("it was there"), &same),
        "nothing is copied"
    );
    phone.reads("studio", Part::Fleet, &rows("Harbor"));
    assert_eq!(named(row(&phone, ada)).as_deref(), Some("Harbor"));
}

/// Two projects can have the same name, and only the head leads one.
#[test]
fn a_fonso_names_its_project_and_says_whether_it_leads_it() {
    let mut phone = studio(&["ada", "ben", "cleo"]);
    let project = |id: &str| value!({"id": id, "name": "Reef"});
    let rows = [
        with(name("ada"), value!({"project": project("p1")})),
        with(
            name("ben"),
            value!({"project": project("p2"), "role": "hiree"}),
        ),
        with(name("cleo"), value!({"role": "workspace_head"})),
    ];
    phone.reads("studio", Part::Names, &names(2, &rows));
    let known = phone.views.known_fonsos();
    let mut known: Vec<_> = known
        .map(|its| (its.project, its.project_id, its.leads))
        .collect();
    known.sort();
    let reef = Some("Reef".into());
    let expected = [
        (None, None, false),
        (reef.clone(), Some("p1".into()), true),
        (reef, Some("p2".into()), false),
    ];
    assert_eq!(known, expected);
}

/// Not read, not readable, empty and not there: the page says something else for each.
#[test]
fn a_board_that_isnt_there_says_why() {
    let mut phone = Phone::with(&["studio"]);
    phone.reads("studio", Part::Names, &names(1, &[name("ada")]));
    let row = phone.fonso("ada");
    assert_eq!(
        (row.speech, row.lanes),
        (Speech::NotReadYet, Lanes::NotReadYet)
    );

    let row = ada_with(value!({}));
    assert_eq!(
        (row.speech, row.lanes),
        (Speech::NothingPosted, Lanes::NoBoard)
    );

    let row = ada_with(value!({"board": {"statusText": " ", "lanes": []}}));
    let (lanes, more) = ([].into(), false);
    let empty = Lanes::Listed { lanes, more };
    assert_eq!((row.speech, row.lanes), (Speech::NothingPosted, empty));

    let row = ada_with(value!({"unavailableGroups": ["board"]}));
    assert_eq!(
        (row.speech, row.lanes),
        (Speech::CouldntBeRead, Lanes::CouldntBeRead)
    );
    assert_eq!(row.unreadable_parts[..], [RowPart::Board]);

    let row = ada_with(value!({"activity": 7}));
    assert_eq!(
        (row.speech, row.lanes),
        (Speech::CouldntBeRead, Lanes::CouldntBeRead)
    );
}

#[test]
fn a_part_that_couldnt_be_read_for_the_moment_keeps_its_last_value_and_is_named() {
    let mut phone = studio(&["ada"]);
    let board = value!({"board": {"statusText": "Diving", "lanes": []}, "pendingAskCount": 0});
    phone.notice("studio", Part::Fleet, &resync(&[with(runs("ada"), board)]));
    let gone = value!({
        "agentId": "ada", "board": null, "pendingAskCount": null,
        "unavailableGroups": ["board", "asks", "work", "weather"],
    });
    phone.notice("studio", Part::Fleet, &patch(&[gone]));
    let row = phone.fonso("ada");
    assert_eq!(row.speech, says("Diving"));
    assert_eq!(
        row.unreadable_parts[..],
        [RowPart::Board, RowPart::Questions, RowPart::Work]
    );
}

#[test]
fn a_lane_counts_each_item_once() {
    let lane = value!({
        "laneId": "l", "title": "Reef", "pending": 1, "active": 2, "blocked": 5, "done": 4, "onUser": 3,
    });
    let board = value!({"board": {"lanes": [lane, 7], "truncated": false}});
    let Lanes::Listed { lanes, more } = ada_with(board).lanes else {
        panic!("a lane")
    };
    let [lane] = &lanes[..] else {
        panic!("one lane")
    };
    assert_eq!((lane.pending, lane.active, lane.done), (1, 2, 4));
    assert_eq!((lane.waiting_for_others, lane.waiting_for_person), (2, 3));
    assert!(more, "one lane couldn't be read");
}

#[test]
fn the_strongest_reason_for_quiet_counts() {
    let held_by = |claims: &[&str]| {
        let claims: Vec<Value> = claims.iter().map(|its| value!({ "claim": its })).collect();
        value!({"layer": "move_hold", "held_by": claims})
    };
    let calm = value!({"layer": "user_agent"});
    for (holds, quiet) in [
        (
            vec![calm.clone(), held_by(&["restart", "person"])],
            Some(Quiet::Asleep),
        ),
        (
            vec![calm.clone(), held_by(&["restart"])],
            Some(Quiet::AsleepForRestart),
        ),
        (
            vec![held_by(&["move"]), calm.clone()],
            Some(Quiet::DoNotDisturb),
        ),
        (
            vec![value!({"layer": "user_fleet"})],
            Some(Quiet::DoNotDisturb),
        ),
        (
            vec![value!({"layer": "agent_self"})],
            Some(Quiet::DoNotDisturb),
        ),
        (vec![held_by(&["move"])], None),
        (vec![held_by(&["tide"])], Some(Quiet::Asleep)),
        (vec![value!({"layer": "tide"})], None),
        (vec![], None),
    ] {
        assert_eq!(
            ada_with(value!({ "dnd_layers": holds })).quiet,
            quiet,
            "{holds:?}"
        );
    }
}

#[test]
fn a_name_that_cant_be_read_doesnt_hide_its_fonso() {
    let broken = |fonso: &str| value!({"agentId": fonso, "displayName": 7});
    let mut phone = studio(&["ada"]);
    phone.reads(
        "studio",
        Part::Names,
        &names(2, &[broken("ada"), broken("bo")]),
    );
    assert_eq!(
        phone.fonso("ada").name.as_deref(),
        Some("ADA"),
        "its last name"
    );
    assert_eq!(phone.fonso("bo").name, None);
    phone.pairs(&["studio", "workshop"]);
    phone.reads("workshop", Part::Names, &names(1, &[name("bo")]));
    assert_eq!(
        phone.fonso("bo").name.as_deref(),
        Some("BO"),
        "the name that another one knows"
    );
}

/// Two computers read the common log of names at their own pace, and now one is ahead, now the other.
#[test]
fn a_row_doesnt_change_when_another_computer_has_the_newest_names() {
    let mut phone = Phone::with(&["studio", "workshop"]);
    settle(&mut phone, "studio", 1, &[]);
    let face = value!({"avatar": {"type": "creature.classic", "version": 2, "fingerprint": "f"}});
    let ada = [with(name("ada"), face)];
    phone.reads("studio", Part::Names, &names(1, &ada));
    phone.reads("workshop", Part::Names, &names(2, &ada));
    phone.draws();
    let portraits = phone.views.portraits().clone();
    let revision = phone.views.portraits_revision();
    let picture = portraits.dock[0].picture.as_ref().expect("a picture");
    assert_eq!(
        (picture.kind.as_ref(), picture.version),
        ("creature.classic", Some(2))
    );
    assert_eq!(picture.computers[..], ["studio".into(), "workshop".into()]);
    for (computer, position) in [("studio", 3), ("workshop", 4), ("studio", 5)] {
        phone.reads(computer, Part::Names, &names(position, &ada));
        assert_eq!(phone.draws(), 0);
        assert_eq!(phone.views.portraits_revision(), revision);
    }
}

#[test]
fn two_computers_with_one_name_get_a_mark() {
    let named = |key: &str, name: &str| PairedComputer {
        name: name.to_owned(),
        ..paired(key)
    };
    let marks = |computers: &[(&str, &str)]| -> Vec<Option<String>> {
        let mut phone = Phone::with(&[]);
        let paired = computers
            .iter()
            .map(|(key, name)| named(key, name))
            .collect();
        phone.handle(Input::Computers(paired));
        for (key, _) in computers {
            phone.reach(key, Reach::Silent { last_answer: None });
        }
        phone.draws();
        let silent = phone.bell.facts.silent.iter();
        silent
            .map(|its| its.name.mark.as_deref().map(str::to_owned))
            .collect()
    };
    let mark = |text: &str| Some(text.to_owned());
    let three = [
        ("a1b2c3", "Studio"),
        ("d4e5f6", "Studio"),
        ("0a0b0c", "Workshop"),
    ];
    assert_eq!(marks(&three), [mark("a1b2"), mark("d4e5"), None]);
    let alike = [("a1b2c3", "Studio"), ("a1b2d4", "Studio")];
    assert_eq!(
        marks(&alike),
        [mark("a1b2c"), mark("a1b2d")],
        "long enough to tell them apart"
    );
}

#[test]
fn the_page_says_no_fonso_only_when_names_were_read() {
    let mut phone = Phone::with(&[]);
    phone.draws();
    assert!(!phone.home.facts.paired && !phone.home.facts.names_read);
    phone.pairs(&["studio"]);
    phone.draws();
    assert!(phone.home.facts.paired && !phone.home.facts.names_read);
    phone.reads("studio", Part::Names, &names(1, &[]));
    phone.draws();
    assert!(phone.home.facts.names_read && phone.home.rows.is_empty());
}

#[test]
fn a_row_says_that_a_message_to_its_fonso_has_not_left() {
    let mut phone = crate::support::studio(&["ada", "bo"]);
    phone.draws();
    let says = |phone: &mut crate::support::Phone, unsent: &[(&str, Unsent)]| {
        let unsent = unsent.iter().map(|(fonso, how)| ((*fonso).into(), *how));
        phone.handle(Input::Unsent(unsent.collect()));
    };
    says(&mut phone, &[("ada", Unsent::Waits)]);
    assert_eq!(phone.draws(), 1, "one changed row");
    assert_eq!(phone.fonso("ada").unsent, Some(Unsent::Waits));
    assert_eq!(phone.fonso("bo").unsent, None);
    says(&mut phone, &[("ada", Unsent::Waits)]);
    assert_eq!(phone.draws(), 0);
    says(&mut phone, &[]);
    assert_eq!(phone.fonso("ada").unsent, None);
}
