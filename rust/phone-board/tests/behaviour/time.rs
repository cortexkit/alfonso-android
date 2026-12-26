//! Time alone: a board is held, and hours pass.

use phone_board::{Board, Millis, Page};

use crate::support::*;

/// The page without the announcement of its next change, which isn't on the screen.
fn seen(board: &Board, now: Millis) -> (Page, Option<Millis>) {
    let mut page = board.page(now, nobody, not_parked);
    let at = page.changes_at.take();
    (page, at)
}

/// Lets time run from `now` until nothing changes any more, and returns the moments at which something did.
pub fn run(board: &Board, mut now: Millis, random: &mut Random) -> Vec<Millis> {
    let mut moments = Vec::new();
    let (mut page, mut next) = seen(board, now);
    while let Some(at) = next {
        assert!(at > now, "an announced moment is still to come");
        let between = now + random.below((at - now) as usize) as Millis;
        for quiet in [between, at - 1] {
            let same = (page.clone(), Some(at));
            assert_eq!(seen(board, quiet), same, "nothing changes unannounced");
        }
        let (after, later) = seen(board, at);
        assert_ne!(after, page, "what was announced happens");
        moments.push(at);
        (page, next, now) = (after, later, at);
    }
    for quiet in [now + DAY, now + 1_000 * DAY, Millis::MAX] {
        assert_eq!(seen(board, quiet), (page.clone(), None));
    }
    moments
}

#[test]
fn a_page_changes_at_the_announced_moments_and_never_between() {
    let board = held(&answer(&[
        lane(
            "rests",
            5,
            &[
                due_by_wait("1", NOW + 3 * DAY),
                due_by_wait("2", NOW + 4 * DAY),
            ],
        ),
        lane(
            "goes on",
            4,
            &[
                with(item("1", "active"), json!({"eta_ms": NOW + HOUR})),
                // Its bead stays what it is, but the lane has one more that is late.
                with(for_you("2"), json!({"eta_ms": NOW + 2 * HOUR})),
                with(item("3", "done"), json!({"eta_ms": NOW + 3 * HOUR})),
                with(item("4", "pending"), json!({"eta_ms": NOW - HOUR})),
            ],
        ),
    ]));
    let moments = run(&board, NOW, &mut Random(1));
    let expected = [
        NOW + HOUR + 1,
        NOW + 2 * HOUR + 1,
        NOW + 2 * DAY,
        NOW + 3 * DAY + 1,
        NOW + 4 * DAY + 1,
    ];
    assert_eq!(moments, expected);
}

/// An hour after the end of a wait the computer calls it rotten. The wait was over before, so the page has nothing new.
#[test]
fn the_age_of_an_ended_wait_changes_nothing() {
    let ended = json!({
        "on": "Bo", "ref": "item:ag_bo/1", "ref_state": "terminal",
        "ref_terminal_at_ms": NOW, "last_idle_transition_ms": NOW + 1,
    });
    let board = held(&answer(&[lane("l", NOW, &[waits("1", ended)])]));
    assert!(run(&board, NOW, &mut Random(1)).is_empty());
}

#[test]
fn times_at_the_end_of_all_numbers_are_harmless() {
    for eta in [
        Millis::MIN,
        Millis::MIN + 1,
        0,
        Millis::MAX - 1,
        Millis::MAX,
    ] {
        let board = held(&answer(&[lane("l", eta, &[due_by_wait("1", eta)])]));
        for now in [Millis::MIN, -1, 0, NOW, Millis::MAX] {
            let page = board.page(now, nobody, not_parked);
            assert!(page.changes_at.is_none_or(|at| at > now));
            assert_eq!(page.lanes.len() + page.later.len(), 1);
        }
    }
}

#[test]
fn a_clock_that_was_set_back_gives_the_page_of_that_time() {
    let late = with(item("1", "active"), json!({"eta_ms": NOW}));
    let board = held(&answer(&[lane("l", NOW, &[late])]));
    assert_eq!(board.page(NOW + 1, nobody, not_parked).lanes[0].overdue, 1);
    let page = board.page(NOW - HOUR, nobody, not_parked);
    assert_eq!(page.lanes[0].overdue, 0);
    assert_eq!(page.changes_at, Some(NOW + 1));
}
