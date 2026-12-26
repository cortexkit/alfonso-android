//! What can't be read, and what it costs.

use phone_board::{Bead, Meta, Reading, read_board};

use crate::support::*;

fn refused(answer: &str) -> String {
    read_board(answer.as_bytes())
        .expect_err("not a board")
        .reason()
        .to_owned()
}

#[test]
fn an_unchanged_board_is_not_an_empty_one() {
    let read = |answer: Value| read_board(answer.to_string().as_bytes()).expect("an answer");
    for answer in [
        json!({"unchanged": true, "version": "bv2-7"}),
        json!({"result": {"unchanged": true, "version": "bv2-7"}}),
    ] {
        let Reading::Unchanged { version } = read(answer) else {
            panic!("unchanged");
        };
        assert_eq!(version.as_deref(), Some("bv2-7"));
    }
    let Reading::Board(board) = read(json!({"result": answer(&[])})) else {
        panic!("a board");
    };
    assert_eq!(board.version(), Some("bv2-1"));
    assert_eq!(board.fonso().expect("a Fonso").as_str(), "ag_owner");
}

#[test]
fn what_is_no_board_says_why_and_quotes_nothing() {
    assert_eq!(refused("{\"secret"), "broken JSON (line 1, column 8)");
    assert_eq!(refused("[\"secret\"]"), "not an object");
    assert_eq!(refused("{\"result\": \"secret\"}"), "not an object");
    let no_lanes = "the list `laneBlocks` is missing or not a list";
    // Shown as an empty board, each of these would say that there is nothing to do.
    for answer in [
        "{}",
        "{\"laneBlocks\": null}",
        "{\"laneBlocks\": {}}",
        "{\"laneBlocks\": [], \"laneBlocks\": []}",
        "{\"unchanged\": false}",
    ] {
        assert_eq!(refused(answer), no_lanes, "{answer}");
    }
}

#[test]
fn a_broken_lane_costs_itself_and_is_counted() {
    let good = lane("good", NOW, &[item("1", "active")]);
    let page = page_at(
        NOW,
        &[
            json!(7),
            json!(null),
            json!(["id", "title"]),
            with(good.clone(), json!({"id": null})),
            with(good.clone(), json!({"id": "a", "title": " "})),
            with(good.clone(), json!({"id": "b", "items": null})),
            with(good.clone(), json!({"id": "c", "items": {}})),
            good.clone(),
            // A list on the screen can't have two rows of the same id.
            with(good, json!({"title": "Another one"})),
        ],
    );
    assert_eq!(ids(&page.lanes), ["good"]);
    assert_eq!(page.lanes[0].title.as_str(), "Lane good");
    assert_eq!(page.unreadable_lanes, 8);
}

#[test]
fn a_broken_item_costs_itself_and_is_counted_in_its_lane() {
    let good = item("1", "done");
    let lane = lane_at(
        NOW,
        lane(
            "l",
            NOW,
            &[
                json!("item"),
                with(good.clone(), json!({"id": 7})),
                with(good.clone(), json!({"id": "2", "text": null})),
                good.clone(),
                good,
            ],
        ),
    );
    assert_eq!(lane.items.len(), 1);
    assert_eq!((lane.finished, lane.unreadable_items), (1, 4));
}

#[test]
fn other_broken_members_are_as_if_they_were_not_there() {
    let odd = json!({"status": 7, "updated_at_ms": "noon", "attached": 7, "new": {"deep": [1]}});
    let changed = json!({"eta_ms": "noon", "eta_source": 7, "changed_at_ms": 1.5, "follow_up": []});
    let items = [with(item("1", "active"), changed)];
    let page = page_at(NOW, &[with(lane("l", NOW, &items), odd)]);
    let lane = &page.lanes[0];
    assert_eq!((&lane.status, lane.changed_at), (&None, None));
    assert!(lane.running.is_empty());
    assert_eq!(lane.items[0].meta, Meta::Nothing);
    assert_eq!((lane.unreadable_items, page.unreadable_lanes), (0, 0));
}

/// It could be a wait for the person, so it must not look like one for somebody else.
#[test]
fn an_unreadable_wait_says_that_nobody_knows() {
    for wait in [
        json!(7),
        json!([]),
        json!({}),
        json!({"on": 7}),
        json!({"ref": "new:1"}),
    ] {
        let row = row(with(
            item("1", "blocked"),
            json!({"wait": wait, "changed_at_ms": 5}),
        ));
        assert_eq!(row.bead, Bead::Unknown, "{wait}");
        assert_eq!(row.meta, Meta::ChangedAt(5));
    }
    let active = with(item("1", "active"), json!({"wait": 7}));
    assert_eq!(row(active).bead, Bead::Active);
}

/// Two of the same name: nobody can say which one counts.
#[test]
fn a_member_that_is_there_twice_is_not_believed() {
    let answer = br#"{"laneBlocks":[{"id":"l","title":"T","items":[
        {"id":"1","text":"a","state":"active","state":"done"},
        {"id":"2","text":"b","state":"blocked","wait":{"on":"Bo"},"wait":{"on":"user"}}]}]}"#;
    let Ok(Reading::Board(board)) = read_board(answer) else {
        panic!("a board");
    };
    let page = board.page(NOW, nobody, not_parked);
    let beads: Vec<Bead> = page.lanes[0].items.iter().map(|item| item.bead).collect();
    assert_eq!(beads, [Bead::Unknown, Bead::Unknown]);
}

#[test]
fn half_a_character_costs_only_the_member_it_is_in() {
    let answer = br#"{"laneBlocks":[{"id":"l","title":"T","status":"\ud83d","items":[
        {"id":"1","text":"\ud83d","state":"active"},{"id":"2","text":"b","state":"active"}]}]}"#;
    let Ok(Reading::Board(board)) = read_board(answer) else {
        panic!("a board");
    };
    let page = board.page(NOW, nobody, not_parked);
    let lane = &page.lanes[0];
    assert_eq!(lane.status, None);
    assert_eq!((lane.items.len(), lane.unreadable_items), (1, 1));
}
