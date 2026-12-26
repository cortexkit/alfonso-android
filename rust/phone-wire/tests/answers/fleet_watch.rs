use phone_wire::{
    Activity, Conditional, FleetChanges, FleetList, FleetNoticeKind, HoldLayer, ReleaseReason,
    RowGroup, read_fleet_notice, read_fleet_status,
};
use serde_json::{Map, Value, json as value};

use super::{
    bytes,
    fleet_row::{rows, whole},
    json, sample,
};

/// The Fonso of the recorded resync.
const FIRST: &str = "agent_0000000000000001";
/// The Fonso of the recorded patch and removal.
const PATCHED: &str = "agent_0000000000000007";

fn apply(list: &mut FleetList, notice: &Value) -> FleetChanges {
    list.apply(read_fleet_notice(&bytes(notice)).unwrap())
}

fn notice(kind: &str, cursor: &str, last: bool, agents: Value) -> Value {
    value!({ "kind": kind, "cursor": cursor, "final": last, "agents": agents })
}

fn patch(list: &mut FleetList, agents: Value) -> FleetChanges {
    apply(list, &notice("changes", "e:2", true, agents))
}

/// The recorded resync, for the Fonso that the recorded patch and removal are about. They were recorded with another
/// one.
fn resynced() -> FleetList {
    let mut resync = json(sample!("fleet-status-watch/resync.json"));
    resync["agents"][0]["agentId"] = value!(PATCHED);
    let mut list = FleetList::default();
    apply(&mut list, &resync);
    list
}

#[test]
fn a_resync_then_a_patch_then_a_removal() {
    let mut list = resynced();
    assert!(list.is_read());
    let row = &list.rows()[PATCHED];
    assert_eq!(row.board.as_ref().unwrap().status_text, None);
    assert_eq!(row.pending_ask_count, Some(0));

    let changes = apply(&mut list, &json(sample!("fleet-status-watch/changes.json")));
    assert_eq!(changes.agents, [PATCHED]);
    assert!(!changes.replaced);
    let row = &list.rows()[PATCHED];
    let status = row.board.as_ref().unwrap().status_text.as_deref();
    assert_eq!(status, Some("Watching"));
    assert_eq!(row.latest_activity_ms, Some(1_700_000_000_000));
    // What the patch doesn't name stays.
    assert_eq!(row.pending_ask_count, Some(0));
    assert_eq!(
        row.residence.as_ref().unwrap().session.as_deref(),
        Some("ses_caller")
    );

    let changes = apply(&mut list, &json(sample!("fleet-status-watch/removed.json")));
    assert_eq!(changes.agents, [PATCHED]);
    assert!(list.rows().is_empty());
}

#[test]
fn a_null_takes_a_field_away() {
    let mut list = resynced();
    patch(
        &mut list,
        value!([{ "agentId": PATCHED, "pendingAskCount": null }]),
    );
    assert_eq!(
        list.rows()[PATCHED].pending_ask_count,
        None,
        "not known is not the zero held before"
    );
}

#[test]
fn changes_name_only_rows_that_are_different() {
    let mut list = FleetList::default();
    let live = json(sample!("session-ended-v1/fleet-live-again.json"))["row"].clone();
    let mut resync = notice("resync", "e:1", true, value!([live]));
    resync["unreadNoticeCount"] = value!(1);
    let first = apply(&mut list, &resync);
    assert_eq!(first.agents, ["agent_00000001"]);
    assert!(first.unread_notices && first.replaced);

    let again = apply(&mut list, &resync);
    assert!(again.agents.is_empty() && !again.unread_notices && again.replaced);

    resync["unreadNoticeCount"] = value!(2);
    let counted = apply(&mut list, &resync);
    assert!(counted.agents.is_empty() && counted.unread_notices);
    assert_eq!(list.unread_notices(), Some(2));

    // A notice without the count says nothing about it.
    let same = patch(
        &mut list,
        value!([{"agentId": "agent_00000001", "activity": "unknown"}]),
    );
    assert_eq!(same, FleetChanges::default());
    assert_eq!(list.unread_notices(), Some(2));
}

/// A computer that can't read a part of a row leaves its fields out or sends null for them. That isn't news.
#[test]
fn a_part_the_computer_could_not_read_keeps_its_last_value() {
    let mut list = FleetList::default();
    apply(
        &mut list,
        &json(sample!("fleet-status-watch/degraded-resync.json")),
    );
    let row = &list.rows()["agent-a"];
    assert_eq!(
        (&row.board, row.pending_ask_count),
        (&None, None),
        "there is no last value yet"
    );
    assert_eq!(row.unavailable_groups, [RowGroup::Board, RowGroup::Asks]);

    let recovered = json(sample!("fleet-status-watch/recovered-changes.json"));
    apply(&mut list, &recovered);
    assert_eq!(list.rows()["agent-a"].unavailable_groups, []);
    for degraded in [
        sample!("fleet-status-watch/degraded-changes.json"),
        sample!("fleet-status-watch/degraded-resync.json"),
    ] {
        apply(&mut list, &json(degraded));
        let row = &list.rows()["agent-a"];
        let status = row.board.as_ref().unwrap().status_text.as_deref();
        assert_eq!(status, Some("ses-a"));
        assert_eq!(row.pending_ask_count, Some(1));
        assert_eq!(row.latest_activity_ms, Some(1_700_000_000_000));
        assert_eq!(row.unavailable_groups, [RowGroup::Board, RowGroup::Asks]);
    }
    apply(&mut list, &recovered);
    assert_eq!(list.rows()["agent-a"].unavailable_groups, []);

    // A null for a field outside of the named parts still takes it away.
    patch(
        &mut list,
        value!([{"agentId": "agent-a", "pendingAskCount": null, "unavailableGroups": ["board"]}]),
    );
    assert_eq!(list.rows()["agent-a"].pending_ask_count, None);
}

#[test]
fn a_whole_answer_keeps_the_last_value_of_an_unreadable_part_too() {
    let mut list = FleetList::default();
    apply(
        &mut list,
        &json(sample!("fleet-status-watch/degraded-resync.json")),
    );
    apply(
        &mut list,
        &json(sample!("fleet-status-watch/recovered-changes.json")),
    );
    let mut patched = list.clone();
    apply(
        &mut patched,
        &json(sample!("fleet-status-watch/degraded-changes.json")),
    );

    let answer = bytes(&json(sample!(
        "fleet-status-v1/response.degraded-head.json"
    )));
    let Ok(phone_wire::Conditional::Full(full)) = phone_wire::read_fleet_status(&answer) else {
        panic!("a whole answer")
    };
    list.replace(full);
    assert_eq!(list.rows()["agent-a"].pending_ask_count, Some(1));
    assert_eq!(list.rows(), patched.rows());
    assert_eq!(list.cursor(), None);
}

#[test]
fn a_resync_in_parts_replaces_the_list_with_its_last_part() {
    let mut list = FleetList::default();
    apply(&mut list, &json(sample!("fleet-status-watch/resync.json")));
    let held = list.cursor().map(str::to_owned);
    assert!(held.is_some());

    // The recorded batch is one of changes. As a resync, its first part says so and the others don't.
    let mut parts = json(sample!("fleet-status-watch/split.json"));
    parts[0]["kind"] = value!("resync");
    assert_eq!(parts[1]["kind"], "changes");
    let first = apply(&mut list, &parts[0]);
    assert_eq!(first, FleetChanges::default());
    assert_eq!(list.rows().keys().collect::<Vec<_>>(), [FIRST]);
    assert_eq!(
        list.cursor().map(str::to_owned),
        held,
        "not before the last part"
    );

    let last = apply(&mut list, &parts[1]);
    assert!(last.replaced);
    assert_eq!(last.agents.len(), 801, "800 have come and one has left");
    assert_eq!(list.rows().len(), 800);
    assert_eq!(list.cursor(), parts[1]["cursor"].as_str());

    // The next change is one to the new list.
    let id = parts[0]["agents"][0]["agentId"].clone();
    let left = patch(&mut list, value!([{ "agentId": id, "removed": true }]));
    assert_eq!((left.agents.len(), list.rows().len()), (1, 799));
}

#[test]
fn a_resync_that_was_given_up_leaves_nothing_behind() {
    let part = |cursor: &str, last, id: &str| {
        notice(
            "resync",
            cursor,
            last,
            value!([{ "agentId": id, "activity": "idle" }]),
        )
    };
    // The watch opened again.
    let mut list = FleetList::default();
    apply(&mut list, &part("e:1", false, "agent_lost"));
    list.watch_opened();
    apply(&mut list, &part("e:1", true, "agent_a"));
    assert_eq!(list.rows().keys().collect::<Vec<_>>(), ["agent_a"]);
    // The computer began another one.
    let mut list = FleetList::default();
    apply(&mut list, &part("e:1", false, "agent_lost"));
    apply(&mut list, &part("e:2", true, "agent_a"));
    assert_eq!(list.rows().keys().collect::<Vec<_>>(), ["agent_a"]);
    // Parts that all say resync still belong together.
    let mut list = FleetList::default();
    apply(&mut list, &part("e:1", false, "agent_b"));
    apply(&mut list, &part("e:1", true, "agent_a"));
    assert_eq!(list.rows().len(), 2);
}

#[test]
fn holds_follow_the_recorded_notices() {
    let begin = |id: &str| {
        let row = value!({"agentId": id, "residence": null, "activity": "idle"});
        rows(value!([row]))
    };
    let layers = |list: &FleetList, id: &str| -> Vec<_> {
        let holds = &list.rows()[id].holds;
        holds.iter().map(|hold| hold.layer.clone()).collect()
    };
    let id = "agent_0000000000000005";
    let mut list = begin(id);
    apply(&mut list, &json(sample!("fleet-status-watch/dnd-set.json")));
    assert_eq!(layers(&list, id), [HoldLayer::UserAgent]);
    apply(
        &mut list,
        &json(sample!("fleet-status-watch/dnd-partial-expiry.json")),
    );
    assert_eq!(
        layers(&list, id),
        [HoldLayer::UserAgent, HoldLayer::AgentSelf]
    );
    apply(
        &mut list,
        &json(sample!("fleet-status-watch/dnd-clear.json")),
    );
    assert_eq!(layers(&list, id), []);
    apply(&mut list, &json(sample!("fleet-status-watch/dnd-set.json")));
    apply(
        &mut list,
        &json(sample!("fleet-status-watch/dnd-full-expiry.json")),
    );
    assert_eq!(layers(&list, id), []);

    let id = "agent_0000000000000004";
    let mut list = begin(id);
    apply(
        &mut list,
        &json(sample!("fleet-status-watch/dnd-move-hold-set.json")),
    );
    assert_eq!(layers(&list, id), [HoldLayer::MoveHold]);
    assert_eq!(list.rows()[id].holds[0].held_by.len(), 1);
    apply(
        &mut list,
        &json(sample!("fleet-status-watch/dnd-move-hold-clear.json")),
    );
    assert_eq!(layers(&list, id), []);
}

#[test]
fn a_move_to_another_harness_leaves_the_row_when_it_closes() {
    let notices = json(sample!("harness-switch-app-v1/fleet-status-watch.json"));
    let mut list = FleetList::default();
    apply(&mut list, &notices["replies"][0]);
    assert!(list.rows()["switch-app-head"].switch.is_some());
    apply(&mut list, &notices["replies"][1]);
    assert_eq!(list.rows()["switch-app-head"].switch, None);
}

/// Sent once, and with a list that says "nobody" apart from no list.
#[test]
fn reporting_links_are_patched_one_by_one() {
    let mut list = resynced();
    let mut send = |mut row: Value| {
        row["agentId"] = value!(PATCHED);
        patch(&mut list, value!([row]));
        list.rows()[PATCHED].clone()
    };
    let row = send(value!({"reports_to": {"agent_id": "lead", "name": "Workspace head"}}));
    assert_eq!(row.reports_to.as_ref().unwrap().agent_id, "lead");
    assert_eq!(row.reports, None);
    let row = send(value!({"reports": []}));
    assert!(row.reports_to.is_some());
    assert_eq!(row.reports, Some(Vec::new()));
    let row = send(value!({"reports_to": null}));
    assert_eq!((&row.reports_to, &row.reports), (&None, &Some(Vec::new())));
    let row = send(value!({"reports": [{"name": "missing id"}]}));
    assert_eq!((&row.reports, row.pending_ask_count), (&None, Some(0)));
    assert_eq!(row.left_out, ["reports"]);
}

#[test]
fn a_row_can_break_and_be_repaired_by_a_patch() {
    let mut list = resynced();
    let broken = patch(&mut list, value!([{ "agentId": PATCHED, "activity": 7 }]));
    assert_eq!(broken.agents, [PATCHED]);
    assert!(list.rows().is_empty());
    assert!(list.unreadable().contains_key(PATCHED));
    let repaired = patch(
        &mut list,
        value!([{ "agentId": PATCHED, "activity": "busy" }]),
    );
    assert_eq!(repaired.agents, [PATCHED]);
    assert!(list.unreadable().is_empty());
    let row = &list.rows()[PATCHED];
    assert_eq!(
        (&row.activity, row.pending_ask_count),
        (&Activity::Busy, Some(0))
    );
}

#[test]
fn a_patch_for_a_fonso_not_in_the_list_is_not_lost() {
    let mut list = resynced();
    patch(
        &mut list,
        value!([{ "agentId": "agent_new", "pendingAskCount": 2 }]),
    );
    let unreadable = &list.unreadable()["agent_new"];
    assert!(unreadable.reason.contains("activity"));
    assert!(unreadable.raw.get().contains("pendingAskCount"));
}

#[test]
fn a_notice_of_an_unknown_kind_changes_no_row() {
    let mut list = resynced();
    let before = list.rows().clone();
    let later = notice(
        "later",
        "e:9",
        true,
        value!([{ "agentId": PATCHED, "removed": true }]),
    );
    let read = read_fleet_notice(&bytes(&later)).unwrap();
    assert_eq!(read.kind(), &FleetNoticeKind::Other("later".into()));
    assert!(read.is_last());
    assert_eq!(list.apply(read), FleetChanges::default());
    assert_eq!(list.rows(), &before);
    assert_eq!(list.cursor(), Some("e:9"));
}

#[test]
fn a_notice_of_another_shape_fails() {
    for broken in [
        "",
        "[]",
        "{}",
        r#"{"kind":"changes","cursor":"e:1","final":true}"#,
    ] {
        assert!(read_fleet_notice(broken.as_bytes()).is_err(), "{broken}");
    }
}

/// The entries of the notice that leads from one whole answer to the next, by the rules the service follows: whole
/// rows for new Fonsos, only what is different for the others with null for what is gone, and `removed`.
fn difference(before: &Value, after: &Value) -> Value {
    let by_id = |answer: &Value| -> Map<String, Value> {
        let rows = answer["agents"].as_array().unwrap();
        rows.iter()
            .map(|row| (row["agentId"].as_str().unwrap().to_owned(), row.clone()))
            .collect()
    };
    let (before, after) = (by_id(before), by_id(after));
    let mut entries = Vec::new();
    for (id, row) in &after {
        let Some(old) = before.get(id) else {
            entries.push(row.clone());
            continue;
        };
        let (old, new) = (old.as_object().unwrap(), row.as_object().unwrap());
        let mut entry = Map::new();
        for (name, value) in new {
            if old.get(name) != Some(value) {
                entry.insert(name.clone(), value.clone());
            }
        }
        for name in old.keys().filter(|name| !new.contains_key(*name)) {
            entry.insert(name.clone(), Value::Null);
        }
        if !entry.is_empty() {
            entry.insert("agentId".into(), value!(id));
            entries.push(entry.into());
        }
    }
    for id in before.keys().filter(|id| !after.contains_key(*id)) {
        entries.push(value!({ "agentId": id, "removed": true }));
    }
    entries.into()
}

#[test]
fn patches_lead_to_the_same_list_as_the_next_whole_answer() {
    let mut steps = vec![
        json(sample!("fleet-two-call-v3/core-served.json"))["full"]["result"].clone(),
        json(sample!("harness-switch-app-v1/fleet-status.json"))["replies"][0].clone(),
        json(sample!(
            "fleet-status-v1/response.pending-plan-internal-only.json"
        )),
        json(sample!(
            "fleet-status-v1/response.pending-plan-idle-apply-now.json"
        )),
        value!({ "agents": [json(sample!("session-ended-v1/fleet-live-again.json"))["row"]] }),
        value!({ "agents": [json(sample!("session-ended-v1/fleet-held-elsewhere.json"))["row"]] }),
        json(sample!(
            "fleet-status-v1/response.dnd-three-layers-active.json"
        )),
        json(sample!("agent-dnd-v1/fleet-user-layers-indefinite.json"))["result"].clone(),
        json(sample!("fleet-status-v1/response.reporting-tree.json")),
    ];
    // The way back takes away what the way there has brought.
    let back: Vec<Value> = steps.iter().rev().skip(1).cloned().collect();
    steps.extend(back);
    let mut patched = whole(&steps[0]);
    for (index, step) in steps.windows(2).enumerate() {
        let entries = difference(&step[0], &step[1]);
        let count = entries.as_array().unwrap().len();
        let changes = patch(&mut patched, entries);
        assert_eq!(changes.agents.len(), count, "step {index}");
        let fresh = whole(&step[1]);
        assert_eq!(patched.rows(), fresh.rows(), "step {index}");
        assert_eq!(patched.unreadable(), fresh.unreadable(), "step {index}");
        assert!(!patched.rows().is_empty());
    }
}

#[test]
fn a_release_is_set_and_cleared_by_patches() {
    let live = json(sample!("session-ended-v1/fleet-live-again.json"))["row"].clone();
    let away = json(sample!("session-ended-v1/fleet-held-elsewhere.json"))["row"].clone();
    let id = "agent_00000001";
    let mut list = rows(value!([live]));
    patch(
        &mut list,
        value!([{ "agentId": id, "releasedHere": away["releasedHere"], "residence": null }]),
    );
    let row = &list.rows()[id];
    assert_eq!(row.residence, None);
    let reason = &row.released_here.as_ref().unwrap().reason;
    assert_eq!(reason, &ReleaseReason::HeldElsewhere);
    patch(&mut list, value!([{ "agentId": id, "releasedHere": null }]));
    assert_eq!(list.rows()[id].released_here, None);
}

/// The phone keeps the list while the app isn't running, holes and unreadable rows included.
#[test]
fn a_list_written_as_a_body_reads_as_the_same_list() {
    let mut list = FleetList::default();
    apply(
        &mut list,
        &json(sample!("fleet-status-watch/degraded-resync.json")),
    );
    apply(
        &mut list,
        &json(sample!("fleet-status-watch/recovered-changes.json")),
    );
    apply(
        &mut list,
        &json(sample!("fleet-status-watch/degraded-changes.json")),
    );
    patch(&mut list, value!([{ "agentId": "agent-b", "activity": 7 }]));
    let mut counted = notice("changes", "e:4", true, value!([]));
    counted["unreadNoticeCount"] = value!(3);
    apply(&mut list, &counted);
    let row = &list.rows()["agent-a"];
    assert!(row.board.is_some() && row.unavailable_groups.contains(&RowGroup::Board));
    assert!(list.unreadable().contains_key("agent-b"));

    let Ok(Conditional::Full(kept)) = read_fleet_status(&list.to_body()) else {
        panic!("a whole answer")
    };
    let kept = FleetList::from(kept);
    assert_eq!(kept.rows(), list.rows());
    assert_eq!(kept.unreadable(), list.unreadable());
    assert_eq!(kept.unread_notices(), Some(3));
    assert!(kept.is_read());
    assert_eq!(kept.cursor(), None, "a watch begins from nothing");
    assert_eq!(kept.to_body(), list.to_body());
}

#[test]
fn a_turn_that_ends_well_takes_the_failed_one_away() {
    let mut list = whole(&json(sample!(
        "fleet-status-v1/response.last-turn-failed.json"
    )));
    patch(
        &mut list,
        value!([{ "agentId": "agent-a", "activity": "busy" }]),
    );
    assert!(list.rows()["agent-a"].last_turn_failed.is_some());
    patch(
        &mut list,
        value!([{ "agentId": "agent-a", "last_turn_failed": null }]),
    );
    assert_eq!(list.rows()["agent-a"].last_turn_failed, None);
}
