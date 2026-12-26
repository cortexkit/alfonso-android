//! The list of rooms.

use std::sync::Arc;

use phone_merge::Carried;
use phone_rooms::{
    Count, Fault, HubTrouble, ListedRoom, Making, MakingState, Reads, RoomFacts, RoomKind,
    RoomList, RoomState,
};

use crate::support::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Facts;

impl Carried for Facts {
    type Name = ();
    type Run = ();
    type Place = ();
    type Question = ();
    type Approval = ();
    type Room = Arc<RoomFacts>;
}

fn row(id: &str, at: Option<i64>, room: Value, more: Value) -> phone_merge::RoomRow<Facts> {
    let about = json!({"roomId": id, "title": id, "mode": "channel", "state": "active"});
    let row =
        json!({"room": with(about, room), "unreadCount": 0, "mentionCount": 0, "canPost": true});
    let facts = RoomFacts::read(&bytes(&with(row, more))).expect("a row");
    phone_merge::RoomRow {
        room: id.into(),
        computer: key("mac"),
        silent_since: None,
        head_seq: 1,
        last_activity: at,
        carry: Arc::new(facts),
    }
}

fn ids(rows: &[ListedRoom]) -> Vec<&str> {
    rows.iter().map(|row| row.room.as_str()).collect()
}

#[test]
fn list_member_count_is_reported_not_inferred() {
    let files = [
        (
            include_str!("../../fixtures/desktop-operator-v1/rooms-list-for-user.json"),
            Some(1),
        ),
        (
            include_str!("../../fixtures/desktop-operator-v1/rooms-list-after-dismiss.json"),
            Some(2),
        ),
    ];
    for (file, expected) in files {
        let file: Value = serde_json::from_str(file).expect("recorded answer");
        let facts = &file["reply"]["result"]["rooms"][0];
        let mut room = row("recorded", None, json!({}), json!({}));
        room.carry = Arc::new(RoomFacts::read(&bytes(facts)).expect("recorded row"));
        let list = RoomList::new(&[room], &[], &Reads::default());
        assert_eq!(list.channels[0].member_count, expected);
    }

    for (more, expected) in [
        (json!({}), None),
        (json!({"memberCount": 0}), Some(0)),
        (json!({"memberCount": -1}), None),
    ] {
        let meeting = row("meeting", None, json!({"mode": "meeting"}), more);
        let list = RoomList::new(&[meeting], &[], &Reads::default());
        assert_eq!(list.meetings[0].member_count, expected);
    }
}

#[test]
fn channels_then_meetings_then_what_has_ended_the_newest_first() {
    let rooms = [
        row("old", Some(1), json!({}), json!({})),
        row("never", None, json!({}), json!({})),
        row("new", Some(9), json!({}), json!({})),
        row("same", Some(9), json!({}), json!({})),
        row(
            "later",
            Some(5),
            json!({"mode": "meeting", "state": "convened"}),
            json!({}),
        ),
        row("now", Some(7), json!({"mode": "meeting"}), json!({})),
        row("over", Some(8), json!({"state": "adjourned"}), json!({})),
        row(
            "off",
            Some(9),
            json!({"mode": "meeting", "state": "canceled"}),
            json!({}),
        ),
        row("away", Some(2), json!({"state": "archived"}), json!({})),
        // What isn't known isn't taken for ended.
        row(
            "odd",
            Some(3),
            json!({"mode": "salon", "state": "dreaming"}),
            json!({}),
        ),
    ];
    let list = RoomList::new(&rooms, &[], &Reads::default());
    assert_eq!(ids(&list.channels), ["new", "same", "odd", "old", "never"]);
    assert_eq!(ids(&list.meetings), ["now", "later"]);
    assert_eq!(ids(&list.ended), ["off", "over", "away"]);
    let odd = &list.channels[2];
    assert_eq!(
        (odd.kind, odd.state),
        (RoomKind::Unknown, RoomState::Unknown)
    );
    assert_eq!(list.meetings[1].state, RoomState::Convened);
    assert!(!list.has_dot);
}

#[test]
fn numbers_go_up_to_ninety_nine_and_the_dot_is_only_for_a_name() {
    let numbered = |unread, names| {
        let more = json!({"unreadCount": unread, "mentionCount": names});
        let list = RoomList::new(&[row("a", None, json!({}), more)], &[], &Reads::default());
        (
            list.channels[0].unread,
            list.channels[0].names_you,
            list.has_dot,
        )
    };
    assert_eq!(numbered(json!(0), json!(0)), (None, None, false));
    // A post to everybody is unread and names nobody.
    assert_eq!(
        numbered(json!(1), json!(0)),
        (Some(Count::Exactly(1)), None, false)
    );
    let names = (Some(Count::Exactly(99)), Some(Count::Exactly(2)), true);
    assert_eq!(numbered(json!(99), json!(2)), names);
    assert_eq!(
        numbered(json!(100), json!(300)),
        (Some(Count::Over99), Some(Count::Over99), true)
    );
    assert_eq!(numbered(json!(null), json!("many")), (None, None, false));

    let ended = row(
        "a",
        None,
        json!({"state": "adjourned"}),
        json!({"mentionCount": 1}),
    );
    assert!(RoomList::new(&[ended], &[], &Reads::default()).has_dot);
}

#[test]
fn a_room_that_cant_sync_says_so() {
    let fault = |room, more| {
        let list = RoomList::new(&[row("a", None, room, more)], &[], &Reads::default());
        list.channels[0].fault
    };
    assert_eq!(fault(json!({}), json!({})), None);
    assert_eq!(
        fault(json!({}), json!({"hubFault": "gapped"})),
        Some(Fault::Gapped)
    );
    assert_eq!(
        fault(json!({"hubFault": "collided"}), json!({})),
        Some(Fault::Collided)
    );
    assert_eq!(
        fault(json!({}), json!({"hubFault": "melted"})),
        Some(Fault::Unknown)
    );
}

#[test]
fn a_room_that_is_being_made_stands_on_top_until_it_exists() {
    let making = |id: &str, more| {
        let one = json!({"roomId": id, "title": id, "kind": "channel", "state": "sending", "sendId": "s"});
        Making::read(&key("mac"), &bytes(&with(one, more))).expect("an entry")
    };
    let all = [
        making("a", json!({})),
        making("b", json!({"waiting": "moving"})),
        making("b", json!({})),
        making(
            "c",
            json!({"state": "rejected", "reason": "already_exists"}),
        ),
        making("d", json!({"state": "dreaming"})),
        making("here", json!({})),
    ];
    let list = RoomList::new(
        &[row("here", None, json!({}), json!({}))],
        &all,
        &Reads::default(),
    );
    let states: Vec<_> = list
        .making
        .iter()
        .map(|one| (one.room.as_str(), one.state.clone()))
        .collect();
    let on_its_way = |waits_for| MakingState::OnItsWay { waits_for };
    let refused = MakingState::Refused {
        reason: Some("already_exists".into()),
    };
    let expected = [
        ("a", on_its_way(None)),
        ("b", on_its_way(Some(HubTrouble::Moving))),
        ("c", refused),
        ("d", MakingState::Unknown),
    ];
    assert_eq!(states, expected);
    assert!(Making::read(&key("mac"), b"{\"title\": \"a\"}").is_err());
}

#[test]
fn what_is_no_row_is_refused_and_a_broken_member_is_only_missing() {
    assert!(RoomFacts::read(b"[]").is_err());
    assert!(RoomFacts::read(b"{\"headSeq\": 1}").is_err());
    let odd = json!({"title": 7, "mode": [], "state": null});
    let list = RoomList::new(
        &[row("a", None, odd, json!({"canPost": "yes"}))],
        &[],
        &Reads::default(),
    );
    let row = &list.channels[0];
    assert_eq!((&row.title, row.can_post), (&None, None));
}
