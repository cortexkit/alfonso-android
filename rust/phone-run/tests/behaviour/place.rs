//! Where things stand, where a page opens, and what stays in place.

use phone_run::{Event, Opens, Picture, Point, Rect};

use crate::support::*;

fn picture(nodes: &[Value]) -> Picture {
    let (phone, _) = Phone::shows(&graph("v1", "running", nodes));
    phone.shown().picture.clone()
}

fn done(id: &str, parents: &[&str]) -> Value {
    step(id, "done", parents)
}

fn grouped(id: &str, group: &str, parents: &[&str]) -> Value {
    with(done(id, parents), json!({"group": group}))
}

fn place(picture: &Picture, id: &str) -> Rect {
    let at = picture.card(id).expect("a card");
    picture.cards[at as usize].place
}

fn rect(left: f32, top: f32, width: f32, height: f32) -> Rect {
    Rect {
        left,
        top,
        width,
        height,
    }
}

#[test]
fn two_cards_and_their_ground_fit_side_by_side_on_a_narrow_screen() {
    let nodes = [
        done("r", &[]),
        grouped("a", "r", &["r"]),
        grouped("b", "r", &["r"]),
    ];
    let picture = picture(&nodes);
    assert_eq!(place(&picture, "r"), rect(95.0, 0.0, 164.0, 84.0));
    assert_eq!(place(&picture, "a"), rect(6.0, 152.0, 164.0, 84.0));
    assert_eq!(place(&picture, "b"), rect(184.0, 152.0, 164.0, 84.0));
    assert_eq!(picture.grounds[0].place, rect(0.0, 124.0, 354.0, 120.0));
    assert_eq!((picture.width, picture.height), (354.0, 244.0));
    let line = picture.lines[0];
    let points = line.points.map(|point| (point.x, point.y));
    assert_eq!(
        points,
        [(177.0, 84.0), (177.0, 118.0), (88.0, 118.0), (88.0, 152.0)]
    );
    // Without a ground there's no room around the cards.
    let alone = self::picture(&nodes[..1]);
    assert_eq!((alone.width, alone.height), (164.0, 84.0));
    let nothing = self::picture(&[]);
    assert_eq!(
        (nothing.width, nothing.height, nothing.cards.len()),
        (0.0, 0.0, 0)
    );
}

/// Two slices whose workers stand in one row.
#[test]
fn two_grounds_side_by_side_dont_touch() {
    let nodes = [
        done("s1", &[]),
        done("s2", &[]),
        grouped("m1", "s1", &["s1"]),
        grouped("m2", "s2", &["s2"]),
        done("other", &["s2"]),
    ];
    let picture = picture(&nodes);
    let [one, two] = [0, 1].map(|at: usize| picture.grounds[at].place);
    let gaps = [
        two.left - one.right(),
        place(&picture, "other").left - two.right(),
    ];
    assert!(
        (gaps[0] - 2.0).abs() < 0.01 && (gaps[1] - 8.0).abs() < 0.01,
        "{gaps:?}"
    );
}

#[test]
fn cards_and_names_grow_with_the_text_up_to_a_limit() {
    let nodes = [
        done("r", &[]),
        grouped("a", "r", &["r"]),
        grouped("b", "r", &["r"]),
    ];
    let (mut phone, _) = Phone::shows(&graph("v1", "running", &nodes));
    let mut at = |text| {
        phone.does(Event::TextSize(text));
        let picture = phone.shown().picture.clone();
        (place(&picture, "a"), place(&picture, "b"))
    };
    let usual = at(100);
    assert_eq!(at(85), usual);
    let height = |scale: f32| 84.0 * scale + 40.0 + 28.0 * scale;
    let large = at(150);
    assert_eq!(large.0, rect(6.0, height(1.5), 246.0, 126.0));
    assert_eq!(large.1.left - large.0.right(), 14.0);
    let largest = at(160);
    assert!((largest.0.width - 262.4).abs() < 0.01);
    assert_eq!(at(300), largest);
}

/// "Seat 2, after Gather": row by row, each from left to right.
#[test]
fn cards_come_in_the_order_in_which_they_are_read_out() {
    let nodes = [
        done("late", &["b"]),
        done("b", &["g"]),
        done("a", &["g"]),
        done("g", &[]),
        done("end", &["late", "a", "g", "gone"]),
    ];
    let picture = picture(&nodes);
    let ids: Vec<&str> = picture.cards.iter().map(|card| &*card.id).collect();
    assert_eq!(ids, ["g", "b", "a", "late", "end"]);
    // The line from the gather is implied, and nobody knows the step that was left out.
    assert_eq!(picture.cards[4].after, [3, 2]);
}

#[test]
fn a_page_opens_at_the_topmost_step_that_runs_or_waits_for_an_answer() {
    let waits = |on: &str| json!({"runState": {"state": "waiting", "sinceMs": 1, "waitingOn": on}});
    let nodes = |second: Value| [done("a", &[]), second, step("c", "running", &["b"])];
    let opens = |second: Value| picture(&nodes(second)).opens;
    assert_eq!(opens(done("b", &["a"])), Opens::Card { card: 2 });
    assert_eq!(opens(step("b", "running", &["a"])), Opens::Card { card: 1 });
    assert_eq!(
        opens(with(step("b", "running", &["a"]), waits("answer"))),
        Opens::Card { card: 1 }
    );
    for other in ["paused", "delivered", "pending", "failed", "thinking"] {
        assert_eq!(
            opens(step("b", other, &["a"])),
            Opens::Card { card: 2 },
            "{other}"
        );
    }
    assert_eq!(
        opens(with(step("b", "running", &["a"]), waits("research"))),
        Opens::Card { card: 2 }
    );
    // Nothing runs, so it opens at the top, around the middle of the first steps.
    let still = picture(&[done("a", &[]), done("b", &[]), step("c", "paused", &["b"])]);
    assert_eq!(still.opens, Opens::Top { middle: 171.0 });
    assert!(!still.offers_whats_running(Rect::default(), 1.0));
}

#[test]
fn whats_running_is_offered_when_none_of_it_is_in_sight() {
    let nodes = [
        done("a", &[]),
        step("b", "running", &["a"]),
        done("c", &["b"]),
        step("d", "running", &["c"]),
    ];
    let picture = picture(&nodes);
    // The middles of the two are at 166 and 414.
    let offers = |top, height| picture.offers_whats_running(rect(0.0, top, 164.0, height), 1.0);
    assert!(offers(0.0, 165.0));
    assert!(!offers(0.0, 167.0));
    assert!(offers(167.0, 200.0));
    assert!(!offers(167.0, 300.0));
}

#[test]
fn whats_running_is_offered_when_the_cards_in_sight_have_no_words() {
    let runs = picture(&[done("a", &[]), step("b", "running", &["a"])]);
    let all = rect(0.0, 0.0, 164.0, 500.0);
    assert!(!runs.offers_whats_running(all, Picture::WORDS_FROM));
    assert!(runs.offers_whats_running(all, 0.33));
    // Where nothing runs there's nothing to lead to, at any size.
    let still = picture(&[done("a", &[]), done("b", &["a"])]);
    assert!(!still.offers_whats_running(all, 0.33));
}

/// The app for the iPhone has the same test, `tilesDoNotDrawEveryEdgeOnADeepGraph`.
#[test]
fn a_deep_run_costs_what_is_on_the_screen() {
    let ids: Vec<String> = (0..1_000).map(|index| format!("n{index}")).collect();
    let nodes: Vec<Value> = (0..1_000)
        .map(|index| match index {
            0 => done("n0", &[]),
            _ => done(&ids[index], &[&ids[index - 1]]),
        })
        .collect();
    let picture = picture(&nodes);
    let entries: usize = picture
        .tiles
        .iter()
        .map(|(_, _, tile)| tile.lines.len())
        .sum();
    assert!(entries < 2 * picture.lines.len());
    let most = picture
        .tiles
        .iter()
        .map(|(_, _, tile)| tile.cards.len())
        .max();
    assert!(most <= Some(10), "{most:?} cards in one tile");
    // The screen is 700 high, and a row 124.
    for top in [0.0, 50_000.0, 123_000.0] {
        let seen = picture.seen(rect(0.0, top, 360.0, 700.0));
        assert!((5..=7).contains(&seen.cards.len()), "{seen:?}");
        assert!((5..=8).contains(&seen.lines.len()), "{seen:?}");
    }
    assert_eq!(
        picture.seen(rect(5_000.0, 0.0, 360.0, 700.0)),
        phone_run::Seen::default()
    );
}

#[test]
fn the_step_in_the_middle_stays_where_it_is() {
    let before = picture(&[done("a", &[]), step("b", "running", &["a"])]);
    // Three more come beside it and one above everything, so it moves down and to the right.
    let after = picture(&[
        done("first", &[]),
        done("a", &["first"]),
        done("x", &["a"]),
        done("y", &["a"]),
        step("b", "running", &["a"]),
    ]);
    let (old, new) = (place(&before, "b"), place(&after, "b"));
    assert_eq!((new.left - old.left, new.top - old.top), (356.0, 124.0));
    let middle = Point { x: 100.0, y: 200.0 };
    let moved = after.moved_since(&before, middle);
    assert_eq!((moved.x, moved.y), (356.0, 124.0));
    // It isn't there any more, so the next nearest stays.
    let without = picture(&[done("first", &[]), done("a", &["first"])]);
    let moved = without.moved_since(&before, middle);
    assert_eq!((moved.x, moved.y), (0.0, 124.0));
    let nothing = picture(&[done("new", &[])]).moved_since(&before, middle);
    assert_eq!((nothing.x, nothing.y), (0.0, 0.0));
}
