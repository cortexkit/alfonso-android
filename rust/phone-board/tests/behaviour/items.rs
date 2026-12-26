//! The bead of an item and the line below it.

use phone_board::{Bead, Meta, Target};
use phone_words::{Style, Styled, Target as LinkTarget};

use crate::support::*;

#[test]
fn each_state_has_its_bead_and_an_unknown_one_is_never_done() {
    for (state, bead) in [
        ("done", Bead::Done),
        ("active", Bead::Active),
        ("pending", Bead::Pending),
        ("blocked", Bead::WaitsForOther),
        ("finished", Bead::Unknown),
        ("Done", Bead::Unknown),
        (" done", Bead::Unknown),
        ("", Bead::Unknown),
    ] {
        assert_eq!(row(item("1", state)).bead, bead, "{state:?}");
    }
    for state in [json!(null), json!(7), json!(true), json!(["done"])] {
        let row = row(with(item("1", "done"), json!({"state": state})));
        assert_eq!(row.bead, Bead::Unknown, "{state}");
    }
}

#[test]
fn an_item_is_overdue_only_after_its_time() {
    for state in ["active", "pending", "blocked", "new word"] {
        let due = with(item("1", state), json!({"eta_ms": NOW}));
        let on_time = row(due.clone());
        assert_ne!(on_time.bead, Bead::Overdue);
        let (at, overdue) = (NOW, false);
        assert_eq!(on_time.meta, Meta::Due { at, overdue });
        let late = row_at(NOW + 1, due);
        assert_eq!(late.bead, Bead::Overdue, "{state}");
        let (at, overdue) = (NOW, true);
        assert_eq!(late.meta, Meta::Due { at, overdue });
    }
}

/// The computer guesses a time when it can't find what an item waits for. It's still a time that can be over.
#[test]
fn a_guessed_time_can_be_over_too() {
    let guessed = json!({"eta_ms": NOW - 1, "eta_source": "wait_unresolved"});
    assert_eq!(row(with(item("1", "blocked"), guessed)).bead, Bead::Overdue);
}

#[test]
fn what_is_late_and_waits_for_the_person_says_the_latter_and_counts_as_both() {
    let both = with(for_you("1"), json!({"eta_ms": NOW - 1}));
    let lane = lane_at(NOW, lane("l", NOW, &[both]));
    assert_eq!(lane.items[0].bead, Bead::WaitsForYou);
    assert!(matches!(lane.items[0].meta, Meta::Waits { .. }));
    assert!(lane.waits_for_you);
    assert_eq!(lane.overdue, 1);
}

#[test]
fn what_is_late_and_waits_for_others_is_overdue_and_says_for_whom_it_waits() {
    let row = row(due_by_wait("1", NOW - 1));
    assert_eq!(row.bead, Bead::Overdue);
    assert!(matches!(
        row.meta,
        Meta::Waits {
            target: Target::Fonso(_),
            ..
        }
    ));
}

#[test]
fn a_finished_item_was_never_late_and_has_nothing_below_it() {
    let more = json!({
        "eta_ms": NOW - DAY, "changed_at_ms": NOW - HOUR, "follow_up": "Then rest.",
        "wait": {"on": "user", "ref": "ask:a"},
    });
    let lane = lane_at(NOW, lane("l", NOW, &[with(item("1", "done"), more)]));
    let row = &lane.items[0];
    assert_eq!((row.bead, &row.meta), (Bead::Done, &Meta::Nothing));
    assert_eq!((&row.chain_end, &row.follow_up), (&None, &None));
    assert_eq!((lane.overdue, lane.starts_open), (0, false));
}

#[test]
fn the_line_says_the_wait_else_the_time_else_the_last_change() {
    let changed = json!({"changed_at_ms": NOW - HOUR, "content_changed_at_ms": NOW - DAY});
    let only_changed = with(item("1", "active"), changed.clone());
    assert_eq!(row(only_changed.clone()).meta, Meta::ChangedAt(NOW - HOUR));
    let (at, overdue) = (NOW + 1, false);
    let due = with(only_changed, json!({"eta_ms": at}));
    assert_eq!(row(due).meta, Meta::Due { at, overdue });
    let waits = with(with(for_you("1"), changed), json!({"eta_ms": at}));
    assert!(matches!(row(waits).meta, Meta::Waits { .. }));
    assert_eq!(row(item("1", "active")).meta, Meta::Nothing);
}

/// The signs of Markdown are for whoever writes it. What a screen reader says and what is copied is the text without them.
#[test]
fn links_in_the_words_of_a_board_have_places_and_targets() {
    let words = "See [the draft](/home/ada/draft.md:12) **now**";
    let step = with(
        item("1", "active"),
        json!({"text": words, "follow_up": words}),
    );
    let lane = with(
        lane("a", NOW, &[step]),
        json!({"status": words, "title": words}),
    );
    let page = held(&answer(&[lane])).page(NOW, nobody, not_parked);
    let lane = &page.lanes[0];
    let draft = Styled {
        letters: 4..13,
        style: Style::Link {
            target: LinkTarget::File {
                path: "/home/ada/draft.md".into(),
                line: Some(12),
            },
            bare: false,
        },
    };
    let now = Styled {
        letters: 14..17,
        style: Style::Strong,
    };
    let row = &lane.items[0];
    for text in [
        lane.status.as_ref(),
        Some(&row.text),
        row.follow_up.as_ref(),
    ] {
        let text = text.expect("it has words");
        assert_eq!(text.text, "See the draft now");
        assert_eq!(text.styles, [draft.clone(), now.clone()]);
    }
    // A title is a name.
    assert_eq!(lane.title.as_str(), words);
}

#[test]
fn a_follow_up_stays_as_the_fonso_wrote_it() {
    let words = "  Keep the spaces.\nAnd the line.  ";
    let noted = row(with(item("1", "active"), json!({"follow_up": words})));
    assert_eq!(noted.follow_up.expect("a note").text, words);
    let blank = row(with(item("1", "active"), json!({"follow_up": " "})));
    assert_eq!(blank.follow_up, None);
}
