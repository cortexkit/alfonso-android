//! How a Fonso looks.

use phone_views::{Mood, Part, Reach, Standing};

use crate::support::*;

fn lanes(active: u32, blocked: u32, on_user: u32) -> Value {
    value!({"board": {"lanes": [
        {"laneId": "l", "title": "Lane", "pending": 1, "active": active, "blocked": blocked, "done": 1,
         "onUser": on_user},
    ]}})
}

/// Each line has everything that would give the ones below it, so it also shows that the first one wins.
#[test]
fn the_first_mood_that_applies_counts() {
    let long_ago = START - DAY;
    let waits = [ask("q", "ada", 0)];
    let stuck = |row| with(row, lanes(0, 2, 1));
    let lines = [
        ("in a turn", busy("ada"), &waits[..], Mood::Working),
        (
            "something waits",
            stuck(idle("ada", long_ago)),
            &waits,
            Mood::Waiting,
        ),
        (
            "a day without a turn",
            stuck(idle("ada", long_ago)),
            &[],
            Mood::Sleepy,
        ),
        (
            "a moment less than a day",
            stuck(idle("ada", long_ago + 1)),
            &[],
            Mood::Blocked,
        ),
        (
            "it takes no turns, whatever goes on around it",
            with(
                with(busy("ada"), lanes(1, 0, 0)),
                held("waiting", "starting"),
            ),
            &[],
            Mood::Blocked,
        ),
        (
            "waits for somebody, and something else is in work",
            with(runs("ada"), lanes(1, 2, 0)),
            &[],
            Mood::Neutral,
        ),
        (
            "everything that waits, waits for the person",
            with(runs("ada"), lanes(0, 2, 2)),
            &[],
            Mood::Neutral,
        ),
        ("nothing at all", runs("ada"), &[], Mood::Neutral),
    ];
    for (what, row, questions, mood) in lines {
        let mut phone = studio(&["ada"]);
        phone.reads("studio", Part::Fleet, &fleet(&[row])).reads(
            "studio",
            Part::Questions,
            &value!(questions),
        );
        assert_eq!(phone.fonso("ada").mood, mood, "{what}");
    }
}

#[test]
fn a_busy_fonso_on_a_computer_that_doesnt_answer_doesnt_look_busy() {
    let mut phone = studio(&["ada"]);
    phone.reads("studio", Part::Fleet, &fleet(&[busy("ada")]));
    assert_eq!(phone.fonso("ada").mood, Mood::Working);
    let last_answer = Some(START);
    for reach in [
        Reach::Silent { last_answer },
        Reach::Connecting { last_answer },
        Reach::Updating,
        Reach::Refused { last_answer },
    ] {
        phone.reach("studio", reach);
        let ada = phone.fonso("ada");
        assert_eq!((ada.mood, ada.reach), (Mood::Neutral, Some(reach)));
        phone.reach("studio", Reach::Answering);
        assert_eq!(phone.fonso("ada").mood, Mood::Working);
    }
}

/// The word on the board can be days old. A Fonso looks at work only when its computer has seen it at work.
#[test]
fn the_word_working_on_the_board_doesnt_make_it_look_busy() {
    let mut phone = studio(&["ada"]);
    let row = with(runs("ada"), value!({"board": {"statusState": "working"}}));
    phone.reads("studio", Part::Fleet, &fleet(&[row]));
    let ada = phone.fonso("ada");
    assert_eq!((ada.standing, ada.mood), (Standing::Working, Mood::Neutral));
}

#[test]
fn a_fonso_gets_sleepy_a_day_after_its_last_turn_with_nothing_but_a_tick() {
    let mut phone = studio(&["ada", "bo"]);
    let rows = [idle("ada", START - HOUR), idle("bo", START)];
    phone.reads("studio", Part::Fleet, &fleet(&rows));
    phone.draws();
    // What is written meanwhile wakes it, too.
    while phone.now.real < START + 23 * HOUR {
        assert_eq!(phone.fonso("ada").mood, Mood::Neutral);
        phone.sleeps();
    }
    assert_eq!(phone.now.real, START + 23 * HOUR);
    assert_eq!(phone.fonso("ada").mood, Mood::Sleepy);
    assert_eq!(phone.home.drawn, 1, "the other one still looks the same");
    phone.sleeps();
    assert_eq!(phone.now.real, START + DAY);
    assert_eq!(phone.fonso("bo").mood, Mood::Sleepy);

    // The person sets the clock of the phone back.
    phone.now.real = START;
    phone.waits(0);
    assert_eq!(phone.fonso("ada").mood, Mood::Neutral);
}
