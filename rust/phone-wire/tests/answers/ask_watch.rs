use phone_wire::{
    AskList, ListChanges, Listed, NoticeKind, ReadMark, WatchNotice, read_ask_notice, read_asks,
};
use serde_json::{Value, json as value};

use super::{bytes, json, sample};

fn apply(list: &mut AskList, notice: &Value) -> ListChanges {
    list.apply(read_ask_notice(&bytes(notice)).unwrap())
}

fn answer(list: &mut AskList, read: ReadMark, rows: &Value) -> ListChanges {
    list.replace(read, read_asks(&bytes(rows)).unwrap())
}

/// Reads the whole list as the caller does when the list asks for it.
fn reread(list: &mut AskList, rows: &Value) -> ListChanges {
    assert!(list.must_be_read());
    let read = list.begin_read();
    assert!(!list.must_be_read(), "one call is enough");
    answer(list, read, rows)
}

fn row(id: &str, question: &str) -> Value {
    value!({"requestID": id, "question": question, "askedAt": 1})
}

/// The same row as the list gives it, which also says when the service looked at it.
fn stamped(id: &str, question: &str, seq: u64) -> Value {
    let mut row = row(id, question);
    row["asOf"] = value!({"incarnation": "run", "seq": seq});
    row
}

fn resync(run: &str, seq: u64) -> Value {
    value!({
        "kind": "resync", "asOf": {"incarnation": run, "seq": seq},
        "cursor": {"incarnation": run, "scope": "s", "seq": seq / 2},
    })
}

fn changes(seq: u64, changed: &[Value], ids: &[&str]) -> Value {
    let changed: Vec<_> = changed
        .iter()
        .map(|row| value!({"row": row, "version": seq}))
        .collect();
    let mut notice = resync("run", seq);
    notice["kind"] = value!("changes");
    notice["changed"] = value!(changed);
    notice["ids"] = value!(ids);
    notice
}

fn ids(list: &AskList) -> Vec<&str> {
    list.rows().keys().map(String::as_str).collect()
}

/// A list of "a" and "b" as of 5, with its watch open.
fn followed() -> AskList {
    let mut list = AskList::default();
    apply(&mut list, &resync("run", 1));
    reread(
        &mut list,
        &value!([stamped("a", "A?", 5), stamped("b", "B?", 5)]),
    );
    assert!(!list.must_be_read());
    list
}

/// Plays the recorded watch from its beginning: nothing waits, a question comes, and it is answered.
#[test]
fn a_recorded_watch_ends_with_the_list_of_a_whole_answer() {
    let mut list = AskList::default();
    apply(
        &mut list,
        &json(sample!("phone-watch-v1.3/asks-resync.json")),
    );
    reread(&mut list, &value!([]));

    let change = json(sample!("phone-watch-v1.3/asks-changes.json"));
    let changes = apply(&mut list, &change);
    assert_eq!(changes.ids, ["ask-one"]);
    let mut listed = change["changed"][0]["row"].clone();
    listed["asOf"] = value!({"incarnation": "0".repeat(32), "seq": 3});
    let mut whole = AskList::default();
    reread(&mut whole, &value!([listed]));
    assert_eq!(ids(&whole), ids(&list));
    // The answer has `asOf` in the row and the notice hasn't. Nothing else is different.
    let read = list.begin_read();
    let same = answer(&mut list, read, &value!([listed]));
    assert_eq!((same.replaced, same.ids.len()), (true, 0));

    // The answered question comes once more, and isn't on the list any more.
    let changes = apply(
        &mut list,
        &json(sample!("phone-watch-v1.3/asks-terminal.json")),
    );
    assert_eq!(changes.ids, ["ask-one"]);
    assert!(list.rows().is_empty() && list.is_read() && !list.must_be_read());
}

#[test]
fn a_recorded_beginning_asks_for_the_whole_list() {
    let served = json(sample!("fed-app-reads-v1/ask.watch_pending_for_user.json"));
    let listed = json(sample!("fed-app-reads-v1/ask.list_pending_for_user.json"));
    let notice = read_ask_notice(&bytes(&served["reply"])).unwrap();
    assert_eq!(notice.kind(), &NoticeKind::Resync);
    let mut list = AskList::default();
    assert!(list.must_be_read() && !list.is_read());
    assert_eq!(list.apply(notice), ListChanges::default());
    assert!(list.must_be_read() && !list.is_read());
    let changes = reread(&mut list, &listed["reply"]);
    assert_eq!((changes.ids.len(), changes.replaced), (4, true));
    assert_eq!(list.rows().len(), 4);
    let cursor: Value = serde_json::from_str(list.cursor().unwrap().get()).unwrap();
    assert_eq!(cursor, served["reply"]["cursor"]);
}

#[test]
fn a_recorded_question_that_changes_is_replaced() {
    let mut list = AskList::default();
    let first = json(sample!(
        "phone-watch-vectors-v1/ask.watch_pending_for_user/attachment-partially-revised.json"
    ));
    let mut begin = first.clone();
    begin["kind"] = value!("resync");
    begin["asOf"]["seq"] = value!(7);
    apply(&mut list, &begin);
    reread(&mut list, &value!([]));
    apply(&mut list, &first);
    assert_eq!(list.rows()["ask-lineage"].revision, 3);
    let second = json(sample!(
        "phone-watch-vectors-v1/ask.watch_pending_for_user/attachment-revised-twice.json"
    ));
    assert_eq!(apply(&mut list, &second).ids, ["ask-lineage"]);
    assert_eq!(list.rows()["ask-lineage"].revision, 4);
}

/// The recording leaves the numbers of these two notices out, so the test puts some in.
#[test]
fn a_recorded_change_beside_the_question_is_a_change_of_its_row() {
    let numbered = |text: &str, seq: u64| {
        let mut notice = json(text)["watch_pending_for_user"].clone();
        notice["asOf"]["seq"] = value!(seq);
        notice["changed"][0]["version"] = value!(seq);
        notice
    };
    let mut list = AskList::default();
    let first = numbered(
        sample!("ask-thread-delivered-v1/mixed-thread-not-landed.json"),
        2,
    );
    let mut begin = first.clone();
    begin["kind"] = value!("resync");
    begin["asOf"]["seq"] = value!(1);
    apply(&mut list, &begin);
    reread(&mut list, &value!([]));
    apply(&mut list, &first);
    let landed = numbered(
        sample!("ask-thread-delivered-v1/watch-change-landed.json"),
        3,
    );
    let id = "ask:thread-delivered-placeholder";
    let revision = list.rows()[id].revision;
    assert_eq!(apply(&mut list, &landed).ids, [id]);
    assert_eq!(list.rows()[id].revision, revision);
    assert!(list.rows()[id].raw.get().contains("deliveredMs"));
}

#[test]
fn unread_and_empty_and_unchanged_are_three_things() {
    let mut list = AskList::default();
    assert!(!list.is_read() && list.must_be_read());
    let empty = reread(&mut list, &value!([]));
    assert!(empty.replaced && empty.ids.is_empty());
    assert!(list.is_read() && list.rows().is_empty() && !list.must_be_read());

    let mut list = followed();
    let nothing = apply(&mut list, &changes(6, &[], &["a", "b"]));
    assert_eq!(nothing, ListChanges::default());
    assert_eq!(ids(&list), ["a", "b"]);
}

#[test]
fn the_rows_stay_until_the_new_answer_is_there() {
    let mut list = followed();
    apply(&mut list, &resync("run", 6));
    assert_eq!(ids(&list), ["a", "b"]);
    let read = list.begin_read();
    // This one changes a list that isn't here yet.
    let quiet = apply(&mut list, &changes(8, &[row("d", "D?")], &["c", "d"]));
    assert_eq!(quiet, ListChanges::default());
    assert_eq!(ids(&list), ["a", "b"]);
    let changes = answer(
        &mut list,
        read,
        &value!([stamped("b", "B?", 7), stamped("c", "C?", 7)]),
    );
    assert_eq!(changes.ids, ["a", "b", "c", "d"]);
    assert_eq!(ids(&list), ["c", "d"], "the answer, and then the notice");
    assert!(!list.must_be_read());
}

#[test]
fn a_question_that_came_during_the_first_reading_is_not_shown_alone() {
    let mut list = AskList::default();
    apply(&mut list, &resync("run", 1));
    let read = list.begin_read();
    apply(&mut list, &changes(3, &[row("b", "B?")], &["a", "b"]));
    assert!(!list.is_read() && list.rows().is_empty());
    answer(&mut list, read, &value!([stamped("a", "A?", 2)]));
    assert_eq!(ids(&list), ["a", "b"]);
}

#[test]
fn an_older_version_never_replaces_a_newer_one() {
    // The answer looked at the list after the notice did, and comes first.
    let mut list = followed();
    let late = apply(&mut list, &changes(4, &[row("a", "Old?")], &["a", "x"]));
    assert_eq!(late, ListChanges::default());
    assert_eq!(list.rows()["a"].question, "A?");
    assert!(!list.must_be_read(), "the answer has it all");

    // The other way round: the notice is newer than the answer.
    let read = list.begin_read();
    apply(&mut list, &changes(9, &[row("a", "New?")], &["a"]));
    assert_eq!(ids(&list), ["a"], "a list that is right goes on");
    let older = value!([stamped("a", "A?", 8), stamped("b", "B?", 8)]);
    let changes = answer(&mut list, read, &older);
    assert_eq!(changes.ids, [""; 0]);
    assert_eq!(list.rows()["a"].question, "New?");
    assert_eq!(ids(&list), ["a"]);
}

/// A notice gathers what has changed since the last one, so it can be newer than the list held and still carry a row
/// that is older.
#[test]
fn an_older_row_in_a_newer_notice_never_replaces_a_newer_one() {
    let mut list = followed();
    let mut notice = changes(9, &[row("a", "Old?"), row("b", "New?")], &["a", "b"]);
    notice["changed"][0]["version"] = value!(4);
    assert_eq!(apply(&mut list, &notice).ids, ["b"]);
    assert_eq!(list.rows()["a"].question, "A?");
    assert_eq!(list.rows()["b"].question, "New?");
    assert!(!list.must_be_read());
}

/// Each of these notices shows that one is missing.
#[test]
fn a_notice_that_does_not_follow_is_not_applied() {
    let mut other_run = changes(6, &[row("a", "New?")], &["a", "b"]);
    other_run["asOf"]["incarnation"] = value!("next run");
    let mut no_version = changes(6, &[row("a", "New?")], &["a", "b"]);
    no_version["changed"][0]["version"] = Value::Null;
    for (what, notice) in [
        (
            "names a row nobody sent",
            changes(6, &[row("a", "New?")], &["a", "b", "c"]),
        ),
        ("comes from another run", other_run),
        ("has a change without a version", no_version),
    ] {
        let mut list = followed();
        assert_eq!(apply(&mut list, &notice), ListChanges::default(), "{what}");
        assert_eq!(list.rows()["a"].question, "A?", "{what}");
        assert_eq!(ids(&list), ["a", "b"], "{what}");
        assert!(list.must_be_read(), "{what}");
    }
}

#[test]
fn a_late_notice_shows_that_it_was_missing() {
    let mut list = followed();
    let newer = changes(9, &[row("b", "New?")], &["a", "b"]);
    apply(&mut list, &newer);
    let cursor = list.cursor().cloned();
    apply(&mut list, &changes(8, &[row("a", "Late?")], &["a", "b"]));
    assert_eq!(list.rows()["a"].question, "A?");
    assert!(list.must_be_read());
    assert_eq!(list.cursor().cloned(), cursor, "never back");
}

#[test]
fn a_gap_in_the_numbers_means_nothing() {
    let mut list = followed();
    apply(&mut list, &changes(600, &[row("a", "New?")], &["a", "b"]));
    assert_eq!(list.rows()["a"].question, "New?");
    assert!(!list.must_be_read());
}

#[test]
fn an_answer_from_before_a_loss_is_shown_and_asked_for_again() {
    let mut list = followed();
    apply(&mut list, &resync("run", 6));
    let read = list.begin_read();
    list.notice_lost();
    assert!(list.must_be_read());
    let changes = answer(&mut list, read, &value!([stamped("a", "A?", 7)]));
    assert!(changes.replaced);
    assert_eq!(ids(&list), ["a"]);
    assert!(list.must_be_read());
    reread(&mut list, &value!([stamped("a", "A?", 8)]));
    assert!(!list.must_be_read());
}

#[test]
fn only_the_answer_to_the_last_call_counts() {
    let mut list = followed();
    apply(&mut list, &resync("run", 6));
    let first = list.begin_read();
    apply(&mut list, &resync("run", 8));
    let second = list.begin_read();
    let ignored = answer(&mut list, first, &value!([stamped("x", "X?", 7)]));
    assert_eq!(ignored, ListChanges::default());
    assert_eq!(ids(&list), ["a", "b"]);
    list.read_failed(first);
    assert!(!list.must_be_read(), "the second is still on its way");
    list.read_failed(second);
    assert!(list.must_be_read());
}

#[test]
fn the_watch_goes_on_from_the_last_notice() {
    let mut list = AskList::default();
    assert_eq!(list.cursor(), None);
    let mut notice = resync("run", 1);
    notice["cursor"]["later"] = value!(1.5);
    apply(&mut list, &notice);
    reread(&mut list, &value!([stamped("a", "A?", 2)]));
    let sent =
        |list: &AskList| -> Value { serde_json::from_str(list.cursor().unwrap().get()).unwrap() };
    assert_eq!(sent(&list), notice["cursor"], "sent back as it came");
    let next = changes(20, &[], &["a"]);
    apply(&mut list, &next);
    assert_eq!(sent(&list), next["cursor"]);
    // The watch was opened again with it, and brings what came meanwhile.
    apply(&mut list, &changes(30, &[row("b", "B?")], &["a", "b"]));
    assert_eq!(ids(&list), ["a", "b"]);
    assert!(!list.must_be_read());
}

#[test]
fn an_unreadable_question_stays_until_it_is_repaired_or_leaves() {
    let broken = value!({"requestID": "b", "question": 7, "askedAt": 1, "headAgentId": "agent"});
    let mut list = followed();
    let changed = apply(
        &mut list,
        &changes(6, std::slice::from_ref(&broken), &["a", "b"]),
    );
    assert_eq!(changed.ids, ["b"]);
    assert_eq!(ids(&list), ["a"]);
    assert_eq!(list.unreadable()["b"].agent_id.as_deref(), Some("agent"));
    assert!(!list.must_be_read(), "it is there, only not readable");

    let repaired = apply(&mut list, &changes(7, &[row("b", "B?")], &["a", "b"]));
    assert_eq!(repaired.ids, ["b"]);
    assert_eq!(ids(&list), ["a", "b"]);
    assert!(list.unreadable().is_empty());

    apply(&mut list, &changes(8, &[broken], &["a", "b"]));
    assert_eq!(apply(&mut list, &changes(9, &[], &["a"])).ids, ["b"]);
    assert!(list.unreadable().is_empty());
}

#[test]
fn a_question_without_an_id_does_not_make_the_list_ask_for_ever() {
    let mut list = AskList::default();
    apply(&mut list, &resync("run", 1));
    let twice = br#"[{"requestID":"x","requestID":"x","question":"?","askedAt":1}]"#;
    let read = list.begin_read();
    let listed: Listed<_> = read_asks(twice).unwrap();
    assert_eq!(list.replace(read, listed).nameless.len(), 1);
    apply(&mut list, &changes(3, &[row("a", "A?")], &["a", "x"]));
    assert_eq!(ids(&list), ["a"]);
    assert!(!list.must_be_read());
}

#[test]
fn an_unknown_kind_is_passed_over_and_a_damaged_notice_is_an_error() {
    let mut list = followed();
    let cursor = list.cursor().cloned();
    let unknown = value!({"kind": "greeting", "cursor": 7});
    let notice = read_ask_notice(&bytes(&unknown)).unwrap();
    assert_eq!(notice.kind(), &NoticeKind::Other("greeting".into()));
    assert_eq!(list.apply(notice), ListChanges::default());
    assert_eq!(list.cursor().cloned(), cursor);
    assert!(!list.must_be_read());

    for missing in ["kind", "asOf", "cursor", "changed", "ids"] {
        let mut notice = changes(6, &[], &["a", "b"]);
        notice.as_object_mut().unwrap().remove(missing);
        let read: Result<WatchNotice<_>, _> = read_ask_notice(&bytes(&notice));
        assert!(read.is_err(), "{missing}");
    }
}

#[test]
fn a_notice_with_an_entry_that_doesnt_say_what_it_changes_names_the_reason() {
    let whole = changes(6, &[row("c", "Private?")], &["a", "b", "c"]);
    let unreadable_row = changes(6, &[value!({"requestID": 7})], &["a", "b"]);
    let mut broken = whole.clone();
    broken["changed"][0]["version"] = value!("Private");
    let mut missing = whole.clone();
    missing["changed"] = value!([{"version": 6}, "Private"]);
    for (notice, reason) in [
        (whole, None),
        (unreadable_row, None),
        (resync("run", 6), None),
        (value!({"kind": "news"}), None),
        (
            broken,
            Some("changed: a value of another kind than expected"),
        ),
        (missing, Some("changed: missing field `row`")),
    ] {
        let mut list = followed();
        let is_resync = notice["kind"] == "resync";
        let notice = read_ask_notice(&bytes(&notice)).unwrap();
        let is = notice.unusable().map(str::to_owned);
        assert_eq!(
            is.as_deref().and_then(|is| is.split(" (").next()),
            reason,
            "{is:?}"
        );
        list.apply(notice);
        assert_eq!(list.must_be_read(), is_resync || reason.is_some());
    }
}
