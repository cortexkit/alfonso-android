use phone_wire::{read_room, read_rooms};
use serde_json::json as value;

use super::{bytes, json, raw, sample};

#[test]
fn a_recorded_list_gives_each_room() {
    let answer = json(sample!("desktop-operator-v1/rooms-list-for-user.json"));
    let read = read_rooms(&bytes(&answer["reply"])).unwrap().rooms;
    assert_eq!(read.unreadable, []);
    let [room] = &read.rows[..] else {
        panic!("one room")
    };
    assert_eq!(
        (room.id.as_str(), room.title.as_deref()),
        ("rm_desktop_channel", Some("Desktop channel"))
    );
    assert_eq!((room.head_seq, room.can_post), (1, true));
    assert_eq!(room.updated_at_ms, Some(1_800_000_000_000));
}

#[test]
fn a_list_reads_with_rooms_that_are_still_being_made_or_damaged() {
    for (sample, writable, being_made) in [
        (
            sample!("shared-rooms-replies-v1/rooms-operator-v1/lifecycle/list.json"),
            &[true, true, true][..],
            0,
        ),
        (
            sample!("shared-rooms-replies-v1/rooms-operator-v1/lifecycle/list-create-sending.json"),
            &[true],
            1,
        ),
        (
            sample!(
                "shared-rooms-replies-v1/rooms-operator-v1/lifecycle/list-create-rejected.json"
            ),
            &[false, true, true, true],
            1,
        ),
        (
            sample!("shared-rooms-replies-v1/room-repair-v1/gapped-list.json"),
            &[false, false, true],
            0,
        ),
    ] {
        let answer = read_rooms(&bytes(&json(sample)["reply"])).unwrap();
        assert_eq!(answer.pending.unreadable, []);
        assert_eq!(answer.pending.rows.len(), being_made);
        let read = answer.rooms;
        assert_eq!(read.unreadable, []);
        let can_post: Vec<_> = read.rows.iter().map(|room| room.can_post).collect();
        assert_eq!(can_post, writable);
    }
}

#[test]
fn an_empty_list_is_a_list_and_a_missing_one_is_not() {
    let empty = read_rooms(br#"{"rooms":[]}"#).unwrap();
    assert!(empty.rooms.rows.is_empty() && empty.pending.rows.is_empty());
    for other in [r#"{"pending":[]}"#, r#"{"rooms":null}"#, r#""rooms""#, "[]"] {
        assert!(read_rooms(other.as_bytes()).is_err(), "{other}");
    }
}

#[test]
fn a_count_that_is_not_kept_is_not_zero() {
    let counts = |sample: &str| {
        let room = read_room(&raw(&json(sample))).unwrap();
        (room.unread_count, room.mention_count)
    };
    let unread = sample!("rooms-operator-read-v1/rooms-list-unread.json");
    assert_eq!(counts(unread), (Some(3), Some(1)));
    let read = sample!("rooms-operator-read-v1/rooms-list-after-mark-read.json");
    assert_eq!(counts(read), (Some(1), Some(0)));
    let mut row = json(unread);
    row.as_object_mut().unwrap().remove("unreadCount");
    row.as_object_mut().unwrap().remove("mentionCount");
    row["room"]["title"] = value!(null);
    let room = read_room(&raw(&row)).unwrap();
    assert_eq!((room.unread_count, room.mention_count), (None, None));
    assert_eq!(room.title, None);
}

#[test]
fn a_broken_room_is_returned_beside_the_two_others() {
    let mut answer = json(sample!(
        "shared-rooms-replies-v1/rooms-operator-v1/lifecycle/list.json"
    ))["reply"]
        .clone();
    answer["rooms"][2]["canPost"] = value!("sometimes");
    let read = read_rooms(&bytes(&answer)).unwrap().rooms;
    assert_eq!(read.rows.len(), 2);
    let [broken] = &read.unreadable[..] else {
        panic!("one broken row")
    };
    assert_eq!(broken.id.as_deref(), Some("rm_foreign_lifecycle"));
    assert_eq!(broken.agent_id, None);
}

#[test]
fn a_room_keeps_its_bytes() {
    let row = r#"{"headSeq":1, "canPost":false,"room":{ "roomId":"rm" }}"#;
    let read = read_rooms(format!(r#"{{"rooms":[{row}]}}"#).as_bytes())
        .unwrap()
        .rooms;
    assert_eq!(read.rows[0].raw.get(), row);
}
