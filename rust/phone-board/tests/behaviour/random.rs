//! Boards that no computer should send. Whatever comes, nothing breaks, nothing vanishes unsaid, and nothing looks
//! finished that isn't.

use phone_board::{Bead, Board, Lane, Millis, Page, Reading, read_board};

use crate::support::*;

fn odd(random: &mut Random) -> Value {
    random
        .one_of(&[
            json!(null),
            json!(7),
            json!(-1.5),
            json!(""),
            json!("done"),
            json!(true),
            json!([]),
            json!({}),
            json!([{"id": "1"}]),
            json!(i64::MAX),
            json!(u64::MAX),
        ])
        .clone()
}

/// Now and then breaks or removes a member.
fn spoilt(random: &mut Random, mut value: Value) -> Value {
    if random.once_in(4) {
        let members = value.as_object_mut().expect("an object");
        let names: Vec<String> = members.keys().cloned().collect();
        let name = random.one_of(&names);
        if random.once_in(3) {
            members.remove(name);
        } else {
            members.insert(name.clone(), odd(random));
        }
    }
    value
}

fn moment(random: &mut Random) -> Millis {
    // Few different ones, so that some coincide.
    NOW + (random.below(200) as Millis - 40) * HOUR
}

fn wait(random: &mut Random) -> Value {
    let root = json!({
        "kind": random.one_of(&["ask", "peer", "work"]), "agent_id": "ag_cy",
        "ref": random.one_of(&["ask:a", "peer:ag_cy"]), "ask": {"id": "a"}, "since_ms": NOW,
    });
    let wait = json!({
        "on": random.one_of(&["user", "ci", "external", "ag_bo", "Bo", "worker", "new"]),
        "ref": random.one_of(&["ask:a", "peer:ag_cy", "item:ag_bo/1", "external:words", "flow:f", "x", ":"]),
        "ref_state": random.one_of(&["pending", "pending", "terminal", "unknown", "new"]),
        "agent_id": random.one_of(&["ag_bo", "ag_cy"]),
        "ref_terminal_at_ms": moment(random),
        "rotten": random.once_in(9),
        "since_ms": moment(random),
        "root": spoilt(random, root),
    });
    spoilt(random, wait)
}

/// The text names the state that is sent in the end, so that a row can be held against it.
fn random_item(random: &mut Random, number: usize) -> Value {
    let states = [
        "done", "active", "blocked", "blocked", "blocked", "pending", "new",
    ];
    let one = json!({
        "id": if random.once_in(30) { "0".to_owned() } else { number.to_string() },
        "text": "", "state": random.one_of(&states), "wait": wait(random),
        "eta_ms": moment(random), "eta_source": random.one_of(&["wait", "wait", "manual"]),
        "changed_at_ms": moment(random), "follow_up": "And then?",
    });
    let mut one = spoilt(random, one);
    if one["text"].is_string() {
        one["text"] = format!("state {}", one["state"]).into();
    }
    one
}

fn random_answer(random: &mut Random, most: usize) -> Value {
    let lanes: Vec<Value> = (0..random.below(most + 1))
        .map(|number| {
            let items: Vec<Value> = (0..random.below(6))
                .map(|number| random_item(random, number))
                .collect();
            let works = json!([
                {"kind": random.one_of(&["work", "consult", "new"]), "id": "1", "terminal": random.once_in(2)},
                odd(random),
            ]);
            let one = with(
                lane(&number.to_string(), moment(random), &items),
                json!({"attached": works}),
            );
            spoilt(random, one)
        })
        .collect();
    answer(&lanes)
}

fn all(page: &Page) -> impl Iterator<Item = &Lane> {
    let later = page.later.iter().map(|later| &later.lane);
    page.lanes.iter().chain(later)
}

/// Holds the page against what was sent.
fn check(sent: &Value, page: &Page) {
    let lanes = sent["laneBlocks"].as_array().expect("lanes");
    let shown = page.lanes.len() + page.later.len();
    assert_eq!(shown + page.unreadable_lanes as usize, lanes.len());
    for lane in all(page) {
        let its = lanes
            .iter()
            .find(|one| one["id"] == *lane.id)
            .expect("sent");
        let items = its["items"].as_array().expect("items");
        assert_eq!(
            lane.items.len() + lane.unreadable_items as usize,
            items.len()
        );
        for (index, item) in lane.items.iter().enumerate() {
            let is_done = item.bead == Bead::Done;
            assert_eq!(is_done, item.text.text == "state \"done\"");
            assert_eq!(is_done, index < lane.finished as usize);
        }
        let yours = lane.items.iter().any(|item| item.bead == Bead::WaitsForYou);
        assert_eq!(lane.waits_for_you, yours);
    }
    assert!(
        page.lanes
            .iter()
            .all(|lane| lane.starts_open == (lane.waits_for_you || lane.overdue > 0))
    );
    assert!(
        page.later
            .iter()
            .all(|later| !later.lane.waits_for_you && later.lane.overdue == 0)
    );
}

#[test]
fn every_lane_and_item_is_shown_or_counted_and_time_keeps_its_word() {
    let mut changes = 0;
    cases(1_000, |random| {
        let sent = random_answer(random, 5);
        let board = held(&sent);
        check(&sent, &board.page(NOW, nobody, not_parked));
        let moments = crate::time::run(&board, NOW, random);
        for at in &moments {
            check(&sent, &board.page(*at, nobody, not_parked));
        }
        changes += moments.len();
    });
    assert!(changes > 1_000, "the boards are too dull: {changes}");
}

#[test]
fn a_full_board_with_broken_parts_is_shown() {
    cases(50, |random| {
        let lanes: Vec<Value> = (0..20)
            .map(|number| {
                let items: Vec<Value> = (0..25).map(|number| random_item(random, number)).collect();
                lane(&number.to_string(), moment(random), &items)
            })
            .collect();
        let sent = answer(&lanes);
        let page = held(&sent).page(NOW, nobody, not_parked);
        assert_eq!(all(&page).count(), 20);
        check(&sent, &page);
    });
}

#[test]
fn broken_bytes_never_stop_the_phone() {
    let mut read = 0;
    cases(4_000, |random| {
        let mut bytes = random_answer(random, 3).to_string().into_bytes();
        for _ in 0..=random.below(3) {
            let at = random.below(bytes.len());
            match random.below(4) {
                0 => bytes.truncate(at.max(1)),
                1 => bytes[at] = random.below(256) as u8,
                2 => bytes[at] = *random.one_of(b"{}[]\",:0\\"),
                _ => {
                    bytes.remove(at);
                    bytes.push(b' ');
                }
            }
        }
        if let Ok(Reading::Board(board)) = read_board(&bytes) {
            read += 1;
            show(&board);
        }
    });
    assert!(read > 200, "nearly nothing was read: {read}");
}

fn show(board: &Board) {
    for now in [Millis::MIN, 0, NOW, Millis::MAX] {
        let page = board.page(now, nobody, not_parked);
        assert!(page.changes_at.is_none_or(|at| at > now));
    }
}
