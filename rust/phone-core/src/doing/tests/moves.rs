//! A tap whose Fonso moves: what the lists have to say about it, and when that counts.

use phone_changes::{Keep, KeepForLater, Tap};
use phone_views::Runs;

use super::*;
use crate::kotlin::Refused;

const LAPTOP: &str = "laptop";

/// Two computers, and "keep for later" of the bell that is out to the first one. It's about ada.
fn tapped() -> Bench {
    let mut bench = Bench::new();
    bench.hear(Fact::Paired(vec![(1, STUDIO.into()), (2, LAPTOP.into())]));
    bench.hear(Fact::SessionUp(2));
    let tap = Tap::KeepForLater(KeepForLater {
        question: "ask-1".into(),
        keep: Keep::Yes(None),
    });
    bench.does(|doing, now| {
        doing.tap(1, &STUDIO.into(), (tap, Some("ada".into())), false, now);
    });
    assert_eq!(bench.changes.len(), 1);
    bench.said();
    bench
}

fn refused(code: &str) -> ChangeEnd {
    ChangeEnd::Ran(Answer::Refused {
        code: code.into(),
        detail: None,
        message: None,
    })
}

fn on(computer: &str, moves: i64) -> Runs {
    Runs::On {
        computer: computer.into(),
        moves: Some(moves),
    }
}

/// The lists say this, and the places of the two computers were asked for at these moments.
fn lists(bench: &mut Bench, runs: Runs, from: [Option<Millis>; 2]) {
    bench.seen.movers = vec![("ada".into(), runs)];
    bench.seen.places_from = vec![(STUDIO.into(), from[0]), (LAPTOP.into(), from[1])];
    bench.sees();
}

#[test]
fn only_what_was_asked_for_after_the_refusal_says_where_a_fonso_runs() {
    let mut bench = tapped();
    bench.change_ends(refused("ask_not_found"));
    assert_eq!(bench.said(), ["where is everybody"]);
    let wants = bench.doing.wants().movers;
    assert_eq!(wants.into_iter().collect::<Vec<_>>(), ["ada".into()]);
    let asked = bench.now.steady;
    bench.waits(SECOND);
    // The studio still had it when it was asked.
    lists(
        &mut bench,
        on(STUDIO, 1),
        [Some(asked - 1), Some(asked - 1)],
    );
    lists(&mut bench, on(LAPTOP, 2), [Some(asked - 1), Some(asked)]);
    assert_eq!(bench.said(), [""; 0], "the studio hasn't said it anew");
    lists(&mut bench, on(LAPTOP, 2), [Some(asked), Some(asked)]);
    assert_eq!(bench.said(), ["change ask.keep_for_later"]);
    assert!(bench.doing.wants().movers.is_empty());
}

#[test]
fn a_computer_that_says_nothing_about_its_fonsos_is_waited_for_eight_seconds() {
    let mut bench = tapped();
    bench.change_ends(refused("agent_move_released"));
    let asked = bench.now.steady;
    lists(&mut bench, on(LAPTOP, 2), [None, Some(asked)]);
    bench.said();
    bench.waits(8 * SECOND - 1);
    assert_eq!(bench.said(), [""; 0]);
    bench.waits(1);
    assert_eq!(bench.said(), ["change ask.keep_for_later"]);
}

/// Another computer may only not have heard yet that it has left.
#[test]
fn that_a_fonso_is_still_there_only_its_computer_can_say() {
    let mut bench = tapped();
    bench.change_ends(refused("ask_not_found"));
    let asked = bench.now.steady;
    lists(&mut bench, on(STUDIO, 1), [None, Some(asked)]);
    bench.said();
    bench.waits(8 * SECOND);
    assert_eq!(bench.said(), [""; 0], "nobody can say it");
    // Three seconds later it's asked again, and now the studio says it itself, twice.
    bench.waits(3 * SECOND);
    assert_eq!(bench.said(), ["where is everybody"]);
    for _ in 0..2 {
        let now = bench.now.steady;
        lists(&mut bench, on(STUDIO, 1), [Some(now), Some(now)]);
        if let Some((_, operation, _)) = bench.changes.last() {
            assert_eq!(operation, "ask.keep_for_later");
            bench.change_ends(refused("ask_not_found"));
        }
    }
    let gone = End::Refused(Refused::Code("ask_not_found".into()));
    assert_eq!(bench.replies, [(1, gone)]);
}

#[test]
fn while_it_moves_a_change_of_the_lists_is_told_without_a_question() {
    let mut bench = tapped();
    bench.change_ends(refused("agent_move_frozen"));
    assert_eq!(bench.said(), [""; 0], "the computer itself has said it");
    lists(&mut bench, Runs::Moving, [None, None]);
    bench.hear(Fact::SessionDown(1));
    lists(&mut bench, on(LAPTOP, 2), [None, None]);
    bench.waits(3 * SECOND);
    assert_eq!(bench.said(), ["change ask.keep_for_later"]);
}

#[test]
fn a_fonso_that_the_lists_do_not_know_holds_nobody_up_for_long() {
    let mut bench = Bench::new();
    let tap = Tap::KeepForLater(KeepForLater {
        question: "ask-1".into(),
        keep: Keep::Yes(None),
    });
    bench.does(|doing, now| doing.tap(1, &STUDIO.into(), (tap, None), false, now));
    bench.change_ends(refused("ask_not_found"));
    bench.waits(31 * SECOND);
    assert_eq!(bench.replies, [(1, End::NotSent)]);
}
