use phone_wire::{ListChanges, PendingRoomState, RoomList, read_room_notice, read_rooms};
use serde_json::{Value, json as value};

use super::{bytes, json, sample};

fn apply(list: &mut RoomList, notice: &Value) -> ListChanges {
    list.apply(read_room_notice(&bytes(notice)).unwrap())
}

fn reread(list: &mut RoomList, answer: &Value) -> ListChanges {
    assert!(list.must_be_read());
    let read = list.begin_read();
    list.replace(read, read_rooms(&bytes(answer)).unwrap())
}

/// The beginning of the watch that `notice` belongs to. None of the recordings has one.
fn beginning(notice: &Value) -> Value {
    let mut cursor = notice["cursor"].clone();
    cursor["seq"] = value!(0);
    value!({"kind": "resync", "cursor": cursor})
}

fn row(id: &str, head_seq: u64) -> Value {
    value!({"room": {"roomId": id}, "headSeq": head_seq, "canPost": true})
}

fn changes(seq: u64, changed: &[Value], ids: &[&str]) -> Value {
    let changed: Vec<_> = changed
        .iter()
        .map(|row| value!({"row": row, "version": seq}))
        .collect();
    value!({
        "kind": "changes", "changed": changed, "ids": ids, "removed": [],
        "cursor": {"incarnation": "run", "scope": "s", "seq": seq},
    })
}

fn ids(list: &RoomList) -> Vec<&str> {
    list.rows().keys().map(String::as_str).collect()
}

/// Rooms "a" and "b", with the watch open.
fn followed() -> RoomList {
    let mut list = RoomList::default();
    apply(&mut list, &beginning(&changes(1, &[], &[])));
    reread(&mut list, &value!({"rooms": [row("a", 1), row("b", 1)]}));
    list
}

fn pending(list: &RoomList) -> Vec<(&str, Option<&str>, &PendingRoomState)> {
    (list.pending().rows.iter())
        .map(|room| (room.id.as_str(), room.title.as_deref(), &room.state))
        .collect()
}

/// Three notices recorded one after the other, and the whole answer at the first and at the last.
#[test]
fn a_recorded_watch_ends_with_the_list_of_a_whole_answer() {
    let first = json(sample!("rooms-operator-hub-v1/not_set_up-list-watch.json"));
    let mut list = RoomList::default();
    apply(&mut list, &beginning(&first["notice"]));
    let answer = json(sample!("rooms-operator-hub-v1/not_set_up-list.json"));
    reread(&mut list, &answer["reply"]);
    for (notice, pending) in [
        (first, false),
        (
            json(sample!("rooms-operator-hub-v1/unreachable-list-watch.json")),
            true,
        ),
        (
            json(sample!("rooms-operator-hub-v1/moving-list-watch.json")),
            true,
        ),
    ] {
        let changes = apply(&mut list, &notice["notice"]);
        assert_eq!((changes.ids.len(), changes.pending), (0, pending));
    }
    let answer = json(sample!("rooms-operator-hub-v1/moving-list.json"));
    let mut whole = RoomList::default();
    reread(&mut whole, &answer["reply"]);
    assert_eq!(list.rows().len(), 2);
    assert_eq!(list.rows(), whole.rows());
    assert_eq!(list.pending(), whole.pending());
    assert!(!list.must_be_read());
}

#[test]
fn a_recorded_room_comes_and_another_one_replaces_it() {
    let first = json(sample!("phone-watch-v1.3/rooms-changes.json"));
    let mut list = RoomList::default();
    apply(&mut list, &beginning(&first));
    reread(&mut list, &value!({"rooms": []}));
    assert_eq!(apply(&mut list, &first).ids, ["rm_watch_one"]);
    let second = json(sample!("phone-watch-v1.3/rooms-removed.json"));
    let mut changed = apply(&mut list, &second).ids;
    changed.sort();
    assert_eq!(changed, ["rm_watch_one", "rm_watch_two"]);
    assert_eq!(ids(&list), ["rm_watch_two"]);
}

/// A room is asked for and refused, then another one is asked for and made.
#[test]
fn a_recorded_room_that_is_being_made_is_not_a_room_yet() {
    let notice = |text: &str| json(text)["notice"].clone();
    let sending = notice(sample!(
        "shared-rooms-replies-v1/rooms-operator-v1/lifecycle/watch-create-sending.json"
    ));
    let rejected = notice(sample!(
        "shared-rooms-replies-v1/rooms-operator-v1/lifecycle/watch-create-rejected.json"
    ));
    let committed = notice(sample!(
        "shared-rooms-replies-v1/rooms-operator-v1/lifecycle/watch-create-committed.json"
    ));
    let mut list = RoomList::default();
    apply(&mut list, &beginning(&sending));
    reread(&mut list, &value!({"rooms": [row("rm_shared_release", 3)]}));

    let changes = apply(&mut list, &sending);
    assert!(changes.pending && changes.ids.is_empty());
    let title = Some("Pending room");
    let id = "<watch-rejected-room-id>";
    assert_eq!(pending(&list), [(id, title, &PendingRoomState::Sending)]);
    assert_eq!(ids(&list), ["rm_shared_release"]);

    assert!(apply(&mut list, &rejected).pending);
    assert_eq!(pending(&list), [(id, title, &PendingRoomState::Rejected)]);
    assert!(!apply(&mut list, &rejected).pending, "the same again");

    let changes = apply(&mut list, &committed);
    assert!(changes.pending);
    assert_eq!(changes.ids, ["<watch-committed-room-id>"]);
    assert!(list.pending().rows.is_empty());
    assert_eq!(list.rows().len(), 2);
}

#[test]
fn a_damaged_room_that_is_being_made_is_kept() {
    let mut list = followed();
    let mut notice = changes(2, &[], &["a", "b"]);
    notice["pending"] = value!([
        {"roomId": "c", "title": 7, "state": "sending"},
        {"roomId": "d", "state": "on hold"},
    ]);
    assert!(apply(&mut list, &notice).pending);
    let on_hold = PendingRoomState::Other("on hold".into());
    assert_eq!(pending(&list), [("d", None, &on_hold)]);
    assert_eq!(list.pending().unreadable[0].id.as_deref(), Some("c"));
}

#[test]
fn a_notice_that_does_not_follow_is_not_applied() {
    let mut other_run = changes(3, &[row("a", 9)], &["a", "b"]);
    other_run["cursor"]["incarnation"] = value!("next run");
    for (what, notice) in [
        (
            "names a room nobody sent",
            changes(3, &[row("a", 9)], &["a", "b", "c"]),
        ),
        ("comes from another run", other_run),
        (
            "is older than the last",
            changes(1, &[row("a", 9)], &["a", "b"]),
        ),
    ] {
        let mut list = followed();
        apply(&mut list, &changes(2, &[], &["a", "b"]));
        assert_eq!(apply(&mut list, &notice), ListChanges::default(), "{what}");
        assert_eq!(list.rows()["a"].head_seq, 1, "{what}");
        assert!(list.must_be_read(), "{what}");
    }
}

/// The numbers of the rooms' watch count what was written, and some changes write nothing.
#[test]
fn two_notices_with_the_same_number_are_both_applied() {
    let mut list = followed();
    apply(&mut list, &changes(2, &[row("a", 2)], &["a", "b"]));
    let mut same = changes(2, &[], &["a", "b"]);
    same["pending"] = value!([{"roomId": "c", "state": "sending"}]);
    assert!(apply(&mut list, &same).pending);
    assert!(!list.must_be_read());
}

/// An answer about the rooms doesn't say when it was made, so what the notices said since it was asked for counts.
#[test]
fn a_notice_that_came_during_the_reading_is_applied_on_top() {
    let mut list = followed();
    apply(&mut list, &beginning(&changes(1, &[], &[])));
    let read = list.begin_read();
    let mut notice = changes(3, &[row("a", 7)], &["a"]);
    notice["pending"] = value!([{"roomId": "c", "state": "sending"}]);
    apply(&mut list, &notice);
    assert_eq!((ids(&list).len(), list.rows()["a"].head_seq), (2, 1));
    let answer = value!({"rooms": [row("a", 6), row("b", 1)]});
    let changes = list.replace(read, read_rooms(&bytes(&answer)).unwrap());
    assert!(changes.replaced && changes.pending);
    assert_eq!(changes.ids, ["a", "b"]);
    assert_eq!((ids(&list), list.rows()["a"].head_seq), (vec!["a"], 7));
}

#[test]
fn an_unreadable_room_stays_until_it_is_repaired_or_leaves() {
    let broken = value!({"room": {"roomId": "b"}, "headSeq": "many", "canPost": true});
    let mut list = followed();
    apply(
        &mut list,
        &changes(2, std::slice::from_ref(&broken), &["a", "b"]),
    );
    assert_eq!(ids(&list), ["a"]);
    assert!(list.unreadable().contains_key("b"));
    apply(&mut list, &changes(3, &[row("b", 4)], &["a", "b"]));
    assert_eq!((ids(&list).len(), list.unreadable().len()), (2, 0));
    apply(&mut list, &changes(4, &[broken], &["a", "b"]));
    assert_eq!(apply(&mut list, &changes(5, &[], &["a"])).ids, ["b"]);
    assert!(list.unreadable().is_empty());
}

/// The phone keeps the list while the app isn't running.
#[test]
fn a_list_written_as_a_body_reads_as_the_same_list() {
    let mut list = followed();
    let broken = value!({"room": {"roomId": "b"}, "headSeq": "many", "canPost": true});
    let mut notice = changes(2, &[broken, row("c", 7)], &["a", "b", "c"]);
    notice["pending"] = value!([{"roomId": "d", "state": "sending"}, {"state": "sending"}]);
    apply(&mut list, &notice);

    let mut kept = RoomList::from(read_rooms(&list.to_body()).unwrap());
    assert_eq!(kept.rows(), list.rows());
    assert_eq!(kept.unreadable(), list.unreadable());
    assert_eq!(kept.pending(), list.pending());
    assert!(kept.is_read());
    assert!(
        kept.must_be_read() && kept.cursor().is_none(),
        "it is no beginning for a watch"
    );
    apply(&mut kept, &changes(3, &[row("a", 9)], &["a", "b", "c"]));
    assert_eq!(kept.rows(), list.rows(), "nor for a notice");
}
