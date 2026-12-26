//! What a change and a new page cost. A count says the same on every computer; a time doesn't.

use std::cell::Cell;

use phone_board::Page;

use crate::support::*;

/// As many lanes and items as a board can have.
fn full() -> Vec<Value> {
    let lanes = (0..20).map(|number| {
        let items: Vec<Value> = (0..25)
            .map(|item| due_by_wait(&item.to_string(), NOW + HOUR))
            .collect();
        lane(&number.to_string(), NOW - number, &items)
    });
    lanes.collect()
}

#[test]
fn one_changed_item_changes_one_lane() {
    let before = page_at(NOW, &full());
    let mut lanes = full();
    lanes[7]["items"][12]["state"] = "active".into();
    let after = page_at(NOW, &lanes);
    let changed: Vec<usize> = (0..20)
        .filter(|&index| before.lanes[index] != after.lanes[index])
        .collect();
    assert_eq!(changed, [7]);
}

#[test]
fn the_same_board_gives_the_same_page() {
    let reading = |version| with(answer(&full()), json!({"version": version}));
    let page = |version| held(&reading(version)).page(NOW, nobody, not_parked);
    assert_eq!(page("bv2-1"), page("bv2-1"));
    // The version isn't on the page.
    assert_eq!(page("bv2-1"), page("bv2-2"));
}

#[test]
fn making_the_page_again_copies_no_text_and_asks_once_for_each_name() {
    let board = held(&answer(&full()));
    let asked = Cell::new(0);
    let page = |now| {
        let name = |_: &_| {
            asked.set(asked.get() + 1);
            None
        };
        board.page(now, name, not_parked)
    };
    let (one, other) = (page(NOW), page(NOW + 2 * HOUR));
    assert_eq!(asked.get(), 2 * 500);
    let texts = |page: &Page| -> Vec<*const u8> {
        let of_lane = page.lanes.iter().flat_map(|lane| {
            let items = lane.items.iter();
            let texts = items.flat_map(|item| [item.id.as_ptr(), item.text.text.as_ptr()]);
            texts.chain([lane.id.as_ptr(), lane.title.as_str().as_ptr()])
        });
        of_lane.collect()
    };
    assert_eq!(texts(&one).len(), 2 * 500 + 2 * 20);
    assert_eq!(texts(&one), texts(&other));
}
