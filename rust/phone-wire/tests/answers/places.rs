use phone_wire::{Listed, MoveSide, MoveStep, Place, PlaceStatus, Presence, read_where_many};
use serde_json::{Value, json as value};

use super::{bytes, json, sample};

fn many(sample: &str, index: usize) -> Listed<Place> {
    read_where_many(&bytes(&json(sample)[index]["reply"])).unwrap()
}

/// A recorded `agent.where`, which answers for one Fonso and doesn't name it, as the row of a list.
fn single(row: &Value) -> Place {
    let mut row = row["reply"]["result"].clone();
    row["agent_id"] = value!("agent_0000000000000040");
    let mut read = read_where_many(&bytes(&value!({ "agents": [row] }))).unwrap();
    assert_eq!(read.unreadable, []);
    read.rows.remove(0)
}

fn by<'a>(read: &'a Listed<Place>, id: &str) -> &'a Place {
    read.rows.iter().find(|place| place.agent_id == id).unwrap()
}

/// The sample asks for three ids, the last of which the computer doesn't know.
#[test]
fn an_unknown_fonso_has_no_row() {
    let read = many(sample!("agent-sessions-v1/where-many-hub-mixed.json"), 0);
    assert_eq!((read.rows.len(), read.unreadable.len()), (2, 0));
    let away = by(&read, "agent_0000000000000041");
    assert_eq!(away.status, PlaceStatus::HeldElsewhere);
    assert_eq!(away.holder_name.as_deref(), Some("Workshop machine"));
    assert_eq!(
        away.holder_box.as_deref(),
        Some("0123456789abcdef0123456789abcdef")
    );
    assert!(!away.stale);
    let here = by(&read, "agent_0000000000000040");
    assert_eq!(here.status, PlaceStatus::HeldHere);
}

/// An archived Fonso runs nowhere, so its row names no holder. The computer that wrote the archive is another fact.
#[test]
fn an_archived_fonso_names_its_archive_and_no_holder() {
    let read = many(sample!("agent-sessions-v1/where-many-archived.json"), 0);
    assert_eq!(read.rows.len(), 3);
    let listed = by(&read, "agent_0000000000000042");
    let alone = single(&json(sample!("agent-sessions-v1/where-archived.json"))[0]);
    for place in [listed, &alone] {
        assert_eq!(place.status, PlaceStatus::Archived);
        assert_eq!((&place.holder_name, &place.holder_box), (&None, &None));
        assert_eq!(
            place.archive_id.as_deref(),
            Some("11223344556677889900aabbccddeeff")
        );
        assert_eq!(
            place.archived_on.as_deref(),
            Some("fedcba9876543210fedcba9876543210")
        );
        assert_eq!(place.archived_on_name, None);
    }
}

#[test]
fn an_archive_keeps_the_name_of_the_computer_that_wrote_it() {
    let trace = json(sample!("agent-archive-v1/roundtrip.json"));
    let archived = trace
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["op"] == "agent.where" && row["reply"]["result"]["status"] == "archived")
        .unwrap();
    let place = single(archived);
    assert_eq!(place.archived_on_name.as_deref(), Some("Computer A"));
    assert_eq!(place.holder_name, None);
}

/// A computer may have no recorded name. An older claim names its holder in another form than a box id.
#[test]
fn a_holder_without_a_name_is_still_a_holder() {
    let read = many(sample!("agent-sessions-v1/where-many-hub.json"), 0);
    assert_eq!(read.rows.len(), 2);
    for place in &read.rows {
        assert_eq!(place.status, PlaceStatus::HeldElsewhere);
        assert_eq!((&place.holder_name, place.stale), (&None, false));
    }
    let older = by(&read, "agent_0000000000000040");
    assert_eq!((older.epoch, &older.holder_box), (5, &None));
    assert_eq!(
        older.holder.as_deref(),
        Some("engram:11111111111111111111111111111111")
    );
}

#[test]
fn a_move_names_its_side_its_step_and_the_other_computer() {
    for (sample, status, side, peer) in [
        (
            sample!("agent-sessions-v1/where-moving-hub-source.json"),
            PlaceStatus::HeldHere,
            MoveSide::Source,
            "Studio",
        ),
        (
            sample!("agent-sessions-v1/where-moving-hub-receiver.json"),
            PlaceStatus::HeldElsewhere,
            MoveSide::Receiver,
            "Workshop",
        ),
        (
            sample!("agent-sessions-v1/where-moving-hold-message.json"),
            PlaceStatus::HeldHere,
            MoveSide::Source,
            "Studio",
        ),
    ] {
        let place = single(&json(sample)[0]);
        assert_eq!(place.status, status);
        let moving = place.moving.expect("a move is open");
        assert_eq!(moving.side, side);
        assert_eq!(moving.peer_name.as_deref(), Some(peer));
    }
    let held = single(&json(sample!("agent-sessions-v1/where-moving-hold-message.json"))[0]);
    let moving = held.moving.unwrap();
    assert_eq!(moving.step, MoveStep::Preparing);
    let Presence::Present(hold) = moving.hold else {
        panic!("a service holds the move up")
    };
    assert_eq!(hold["code"], "unavailable");
}

#[test]
fn an_answer_soon_after_a_start_is_marked_as_unconfirmed() {
    let read = many(sample!("agent-sessions-v1/where-many-hub-startup.json"), 1);
    assert_eq!(read.rows.len(), 2);
    assert!(read.rows.iter().all(|place| place.stale));
}

#[test]
fn a_fonso_that_nobody_claimed_has_no_holder() {
    let place = single(&json(sample!("agent-sessions-v1/where-sharing-off.json"))[0]);
    assert_eq!(place.status, PlaceStatus::Unclaimed);
    assert_eq!(
        (place.holder, place.holder_name, place.holder_box),
        (None, None, None)
    );
    assert_eq!(place.moving, None);
}

#[test]
fn a_broken_place_is_returned_beside_the_two_others() {
    let mut answer =
        json(sample!("agent-sessions-v1/where-many-archived.json"))[0]["reply"].clone();
    answer["result"]["agents"][1]["stale"] = value!("perhaps");
    let read = read_where_many(&bytes(&answer)).unwrap();
    let ids: Vec<_> = read.rows.iter().map(|p| p.agent_id.as_str()).collect();
    assert_eq!(ids, ["agent_0000000000000042", "agent_0000000000000041"]);
    let [broken] = &read.unreadable[..] else {
        panic!("one broken row")
    };
    assert_eq!(broken.agent_id.as_deref(), Some("agent_0000000000000040"));
    assert!(broken.raw.get().contains("perhaps"));
    assert!(!broken.reason.contains("perhaps"), "{}", broken.reason);

    // A broken field of the archive counts as well.
    let mut answer =
        json(sample!("agent-sessions-v1/where-many-archived.json"))[0]["reply"].clone();
    answer["result"]["agents"][0]["archive_id"] = value!(7);
    let read = read_where_many(&bytes(&answer)).unwrap();
    assert_eq!((read.rows.len(), read.unreadable.len()), (2, 1));
}

#[test]
fn unknown_words_and_fields_are_no_obstacle() {
    let mut answer =
        json(sample!("agent-sessions-v1/where-many-hub-mixed.json"))[0]["reply"].clone();
    answer["result"]["agents"][0]["status"] = value!("lent_out");
    answer["result"]["agents"][0]["later"] = value!({"x": 1});
    let read = read_where_many(&bytes(&answer)).unwrap();
    assert_eq!(read.rows[0].status, PlaceStatus::Other("lent_out".into()));
    assert_eq!(read.rows[0].status.as_str(), "lent_out");
}

#[test]
fn only_another_shape_fails_as_a_whole() {
    for body in [
        "",
        "[]",
        "7",
        "{}",
        r#"{"result":{}}"#,
        r#"{"agents":{}}"#,
        r#"{"code":"invalid_request","message":"no"}"#,
    ] {
        assert!(read_where_many(body.as_bytes()).is_err(), "{body}");
    }
    let read = read_where_many(br#"{"agents":[7, []]}"#).unwrap();
    assert_eq!((read.rows.len(), read.unreadable.len()), (0, 2));
    assert_eq!(read.unreadable[0].id, None);
}
