use phone_wire::{
    ApprovalList, ApprovalNoticeKind, ListChanges, ReadMark, read_approval_notice, read_approvals,
};
use serde_json::{Value, json as value};

use super::{bytes, json, sample};

fn apply(list: &mut ApprovalList, notice: &Value) -> ListChanges {
    list.apply(read_approval_notice(&bytes(notice)).unwrap())
}

fn page(list: &mut ApprovalList, read: ReadMark, answer: &Value) -> ListChanges {
    list.take_page(read, read_approvals(&bytes(answer)).unwrap())
}

fn reread(list: &mut ApprovalList, answer: &Value) -> ListChanges {
    assert!(list.must_be_read());
    let read = list.begin_read();
    assert!(!list.must_be_read(), "one call is enough");
    page(list, read, answer)
}

fn card(id: &str, round: u64, state: &str) -> Value {
    value!({"elicitationId": id, "round": round, "state": state})
}

fn cursor(version: u64) -> Value {
    value!({"instance": "store", "version": version})
}

fn changed(version: u64, card: &Value) -> Value {
    value!({"type": "changed", "card": card, "cursor": cursor(version)})
}

fn removed(version: u64, id: &str) -> Value {
    value!({"type": "removed", "elicitation_id": id, "cursor": cursor(version)})
}

fn answer(revision: &str, cards: &[Value]) -> Value {
    value!({"records": cards, "revision": revision})
}

fn ids(list: &ApprovalList) -> Vec<&str> {
    list.rows().keys().map(String::as_str).collect()
}

fn sent(list: &ApprovalList) -> Value {
    serde_json::from_str(list.cursor().unwrap().get()).unwrap()
}

/// Approvals "a" and "b", with the watch open.
fn followed() -> ApprovalList {
    let mut list = ApprovalList::default();
    apply(&mut list, &value!({"type": "reread"}));
    let cards = [card("a", 0, "pending"), card("b", 1, "pending")];
    reread(&mut list, &answer("r1", &cards));
    list
}

/// Two approvals are asked for while the watch is open, and the whole answer after them was recorded too.
#[test]
fn a_recorded_watch_ends_with_the_list_of_a_whole_answer() {
    let mut list = ApprovalList::default();
    apply(
        &mut list,
        &json(sample!("consent-watch-pending-v1/live-01-reread.json")),
    );
    reread(&mut list, &answer("r", &[]));
    for notice in [
        sample!("session-cards-v1/access-watch-created.json"),
        sample!("session-cards-v1/sandbox-watch-created.json"),
    ] {
        assert_eq!(apply(&mut list, &json(notice)).ids.len(), 1);
    }
    let mut whole = ApprovalList::default();
    reread(
        &mut whole,
        &json(sample!("session-cards-v1/desktop-list-reply.json")),
    );
    assert_eq!(list.rows().len(), 2);
    assert_eq!(list.rows(), whole.rows());
}

#[test]
fn every_recorded_notice_does_what_it_says() {
    let mut list = ApprovalList::default();
    let reread_first = json(sample!("consent-watch-pending-v1/live-01-reread.json"));
    apply(&mut list, &reread_first);
    assert!(list.must_be_read() && !list.is_read());
    assert_eq!(list.cursor(), None);
    reread(&mut list, &answer("r", &[]));
    assert!(list.is_read() && list.rows().is_empty() && !list.must_be_read());

    let created = json(sample!("consent-watch-pending-v1/live-02-created.json"));
    assert_eq!(apply(&mut list, &created).ids, ["el_1"]);
    assert_eq!(
        list.rows()["el_1"].title.as_deref(),
        Some("Allow app access")
    );

    let answered = json(sample!("consent-watch-pending-v1/live-03-answered.json"));
    assert_eq!(apply(&mut list, &answered).ids, ["el_1"]);
    assert!(list.rows().is_empty());
    // The service recorded the request that goes on from here.
    let replay = json(sample!("consent-watch-pending-v1/replay-request.json"));
    assert_eq!(sent(&list), replay["params"]["cursor"]);

    // Both are gone already.
    for notice in [
        sample!("consent-watch-pending-v1/live-05-withdrawn.json"),
        sample!("consent-watch-pending-v1/live-06-pruned.json"),
    ] {
        assert_eq!(apply(&mut list, &json(notice)), ListChanges::default());
    }
    assert!(!list.must_be_read(), "a gap in the versions means nothing");
}

#[test]
fn a_reread_keeps_the_rows_and_the_cursor() {
    let mut list = followed();
    apply(&mut list, &changed(7, &card("c", 0, "pending")));
    let again = json(sample!("consent-watch-pending-v1/stale-cursor-reread.json"));
    assert_eq!(apply(&mut list, &again), ListChanges::default());
    assert!(list.must_be_read());
    assert_eq!(ids(&list), ["a", "b", "c"]);
    assert_eq!(sent(&list), cursor(7));
    let changes = reread(&mut list, &answer("r2", &[card("a", 0, "pending")]));
    assert_eq!(
        (changes.ids, changes.replaced),
        (vec!["b".into(), "c".into()], true)
    );
    assert_eq!(sent(&list), cursor(7));
}

#[test]
fn pages_are_shown_when_the_last_is_there() {
    let next = value!({"created_at_ms": 5, "elicitation_id": "c", "later": 1.5});
    let mut first = answer("r2", &[card("c", 0, "pending")]);
    first["continuation"] = next.clone();
    let last = answer("r2", &[card("d", 0, "pending")]);

    let mut list = followed();
    apply(&mut list, &value!({"type": "reread"}));
    let read = list.begin_read();
    assert_eq!(list.next_page(), None);
    assert_eq!(page(&mut list, read, &first), ListChanges::default());
    assert_eq!(ids(&list), ["a", "b"]);
    let sent: Value = serde_json::from_str(list.next_page().unwrap().get()).unwrap();
    assert_eq!(sent, next, "sent back as it came");
    let changes = page(&mut list, read, &last);
    assert_eq!(changes.ids, ["a", "b", "c", "d"]);
    assert_eq!(ids(&list), ["c", "d"]);
    assert_eq!((list.next_page(), list.revision()), (None, Some("r2")));

    // The list changed between two pages, so they don't belong together.
    let read = list.begin_read();
    page(&mut list, read, &first);
    let mut other = last.clone();
    other["revision"] = value!("r3");
    assert_eq!(page(&mut list, read, &other), ListChanges::default());
    assert_eq!(ids(&list), ["c", "d"]);
    assert!(list.must_be_read());

    // A first page alone is no list.
    let mut list = ApprovalList::default();
    let read = list.begin_read();
    page(&mut list, read, &first);
    assert!(!list.is_read() && list.rows().is_empty());
    list.read_failed(read);
    assert!(list.must_be_read());
    assert_eq!(list.next_page(), None);
}

#[test]
fn a_reread_between_two_pages_begins_the_reading_again() {
    let mut first = answer("r2", &[card("c", 0, "pending")]);
    first["continuation"] = value!({"elicitation_id": "c"});
    let mut list = followed();
    let read = list.begin_read();
    page(&mut list, read, &first);
    apply(&mut list, &value!({"type": "reread"}));
    assert!(list.must_be_read());
    assert_eq!(list.next_page(), None);
    let again = list.begin_read();
    let ignored = page(&mut list, read, &answer("r2", &[]));
    assert_eq!(ignored, ListChanges::default());
    page(&mut list, again, &answer("r2", &[]));
    assert!(list.rows().is_empty() && !list.must_be_read());
}

#[test]
fn what_notices_say_during_a_reading_is_applied_on_top() {
    let mut list = ApprovalList::default();
    apply(&mut list, &value!({"type": "reread"}));
    let read = list.begin_read();
    apply(&mut list, &changed(1, &card("a", 0, "answered")));
    apply(&mut list, &changed(2, &card("c", 0, "pending")));
    assert!(!list.is_read() && list.rows().is_empty(), "no list yet");
    let older = answer("r1", &[card("a", 0, "pending"), card("b", 0, "pending")]);
    page(&mut list, read, &older);
    assert_eq!(ids(&list), ["b", "c"]);
    assert_eq!(list.revision(), None);

    // A list that has been read once goes on changing while it is read again.
    apply(&mut list, &value!({"type": "reread"}));
    list.begin_read();
    assert_eq!(apply(&mut list, &removed(3, "b")).ids, ["b"]);
    assert_eq!(ids(&list), ["c"]);
}

#[test]
fn an_approval_leaves_in_every_way_but_not_by_an_older_round() {
    for word in ["answered", "expired", "withdrawn", "a new word"] {
        let mut list = followed();
        assert_eq!(
            apply(&mut list, &changed(1, &card("a", 0, word))).ids,
            ["a"]
        );
        assert_eq!(ids(&list), ["b"], "{word}");
    }
    let mut list = followed();
    assert_eq!(apply(&mut list, &removed(1, "a")).ids, ["a"]);
    // "b" has been asked for again, and this is still about the first time.
    for state in ["pending", "answered"] {
        let old = apply(&mut list, &changed(2, &card("b", 0, state)));
        assert_eq!(old, ListChanges::default());
        assert_eq!(list.rows()["b"].round, 1);
    }
    assert_eq!(
        apply(&mut list, &changed(4, &card("b", 2, "pending"))).ids,
        ["b"]
    );
    assert_eq!(list.rows()["b"].round, 2);
}

#[test]
fn an_older_notice_never_replaces_a_newer_one() {
    let mut list = followed();
    apply(&mut list, &changed(5, &card("a", 0, "answered")));
    for old in [4, 5] {
        let late = apply(&mut list, &changed(old, &card("a", 0, "pending")));
        assert_eq!(late, ListChanges::default());
    }
    assert_eq!(ids(&list), ["b"]);
    assert_eq!(sent(&list), cursor(5));
}

#[test]
fn unchanged_keeps_the_list_and_is_believed_only_after_its_revision() {
    let unchanged = json(sample!("consent-phone-v1/list-unchanged.json"));
    let mut list = followed();
    assert_eq!(list.revision(), Some("r1"));
    apply(&mut list, &value!({"type": "reread"}));
    let read = list.begin_read();
    assert_eq!(page(&mut list, read, &unchanged), ListChanges::default());
    assert!(!list.must_be_read() && list.is_read());
    assert_eq!((ids(&list), list.revision()), (vec!["a", "b"], Some("r1")));

    // A notice makes another list of it, which no revision names.
    apply(&mut list, &removed(1, "a"));
    assert_eq!(list.revision(), None);
    let read = list.begin_read();
    page(&mut list, read, &unchanged);
    assert!(list.must_be_read());
    assert_eq!(ids(&list), ["b"]);

    let mut list = ApprovalList::default();
    let read = list.begin_read();
    page(&mut list, read, &unchanged);
    assert!(!list.is_read() && list.must_be_read());
}

#[test]
fn an_unreadable_approval_stays_until_it_is_repaired_or_leaves() {
    let mut broken = card("b", 1, "pending");
    broken["createdAtMs"] = value!("soon");
    let mut list = followed();
    assert_eq!(apply(&mut list, &changed(1, &broken)).ids, ["b"]);
    assert_eq!(ids(&list), ["a"]);
    assert!(list.unreadable().contains_key("b") && !list.must_be_read());
    apply(&mut list, &changed(2, &card("b", 1, "pending")));
    assert_eq!((ids(&list).len(), list.unreadable().len()), (2, 0));
    apply(&mut list, &changed(3, &broken));
    assert_eq!(apply(&mut list, &removed(4, "b")).ids, ["b"]);
    apply(&mut list, &changed(5, &broken));
    // It can't be read, and still says that it no longer waits.
    broken["state"] = value!("answered");
    apply(&mut list, &changed(6, &broken));
    assert!(list.unreadable().is_empty());
}

#[test]
fn a_notice_that_names_no_approval_makes_the_list_be_read() {
    let mut list = followed();
    let changes = apply(&mut list, &changed(1, &value!({"state": "answered"})));
    assert_eq!((changes.ids.len(), changes.nameless.len()), (0, 1));
    assert_eq!(ids(&list), ["a", "b"]);
    assert!(list.must_be_read());
}

#[test]
fn an_unknown_kind_is_passed_over_and_a_damaged_notice_is_an_error() {
    let mut list = followed();
    let notice = read_approval_notice(br#"{"type":"greeting","cursor":7}"#).unwrap();
    assert_eq!(notice.kind(), &ApprovalNoticeKind::Other("greeting".into()));
    assert_eq!(list.apply(notice), ListChanges::default());
    assert!(!list.must_be_read());
    for missing in ["type", "card", "cursor"] {
        let mut notice = changed(1, &card("a", 0, "pending"));
        notice.as_object_mut().unwrap().remove(missing);
        assert!(read_approval_notice(&bytes(&notice)).is_err(), "{missing}");
    }
    assert!(read_approval_notice(&bytes(&removed(1, " "))).is_err());
    list.notice_lost();
    assert!(list.must_be_read());
}

#[test]
fn unchanged_is_an_answer_only_to_a_reading_that_named_a_revision() {
    let mut list = ApprovalList::default();
    let first = list.begin_read();
    assert!(!list.may_be_unchanged(first), "nothing is held yet");
    page(&mut list, first, &answer("r1", &[card("a", 1, "pending")]));

    let second = list.begin_read();
    assert!(list.may_be_unchanged(second) && !list.may_be_unchanged(first));
    let mut in_pages = answer("r2", &[]);
    in_pages["continuation"] = value!({"after": "a"});
    page(&mut list, second, &in_pages);
    assert!(!list.may_be_unchanged(second), "a page has come already");
}
