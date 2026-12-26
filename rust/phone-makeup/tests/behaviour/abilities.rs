//! The choice of what an ability may read.

use crate::support::*;

fn hears_the_list(phone: &mut Phone) {
    phone.event(Event::SessionUp);
    phone.answer_all();
}

#[test]
fn an_ability_is_only_a_change_once_its_choices_are_on_the_screen() {
    let mut phone = Phone::open(Tab::Abilities);
    phone.answers.choices = choices(None);
    phone.tap(enable("calendar", true));
    let row = phone.ability("calendar");
    assert_eq!(
        (row.checked, row.is_reading, row.is_changed),
        (Some(true), true, false)
    );
    assert_eq!(phone.bar.changes, 0);
    assert_eq!(
        phone.bar.hold,
        Some(Hold::ReadsChoices {
            ability: "CALENDAR".into()
        })
    );
    let read = phone.reads[0].clone();
    assert_eq!(
        (read.operation, read.time),
        ("ability_access.choices", 300_000)
    );
    phone.answer_all();
    assert_eq!(phone.bar.changes, 1);
    let Some(Hold::Choose { ability, missing }) = &phone.bar.hold else {
        panic!("{:?}", phone.bar);
    };
    assert_eq!(
        (&**ability, missing.least, &*missing.noun),
        ("CALENDAR", 1, "calendar")
    );
    phone.tap(pick("calendar", "work"));
    assert!(phone.bar.can_save && phone.bar.needs_check);
    // Off again, before it was ever saved.
    phone.tap(enable("calendar", false));
    assert_eq!((phone.bar.changes, phone.bar.needs_check), (0, false));
}

/// The choices of the first time are still known when it's turned on again. They aren't on the screen until they are read anew.
#[test]
fn a_choice_that_is_not_on_the_screen_cannot_be_tapped() {
    let mut phone = Phone::open(Tab::Abilities);
    phone.answers.choices = choices(None);
    phone.tap(enable("calendar", true));
    phone.answer_all();
    phone.event(Event::Discard);
    phone.tap(enable("calendar", true));
    phone.tap(pick("calendar", "work"));
    assert_eq!((phone.bar.changes, phone.bar.can_save), (0, false));
    phone.answer_all();
    assert_eq!(phone.picked("calendar"), []);
    assert_eq!(phone.bar.changes, 1);
}

#[test]
fn a_choice_that_cannot_be_read_leaves_the_ability_off() {
    let mut phone = Phone::open(Tab::Abilities);
    phone.tap(enable("calendar", true));
    let detail = br#"{"reason":"setup_needed","token":"cap/calendar.read@1"}"#;
    let came = Came::Refused {
        code: "ability_store_unavailable",
        detail: Some(detail),
    };
    phone.fails("ability_access.choices", came);
    let row = phone.ability("calendar");
    let trouble = Trouble::Refused {
        code: "ability_store_unavailable".into(),
        reason: Some("setup_needed".into()),
    };
    assert_eq!(
        (row.checked, row.note),
        (Some(false), Some(AbilityNote::NotRead(trouble)))
    );
    assert_eq!((phone.bar.changes, &phone.bar.hold), (0, &None));
}

/// What can't be read together isn't guessed, and what the computer proposes is only for the first time.
#[test]
fn what_is_chosen_at_first_is_what_was_saved_or_else_what_the_computer_proposes() {
    let begins = |picks: Option<Value>, max: usize, on: bool| {
        let mut answers = Answers {
            choices: choices(None),
            ..Answers::default()
        };
        answers.choices["sections"][0]["default"] = json!(["all"]);
        answers.choices["sections"][0]["max"] = max.into();
        if let Some(picks) = picks {
            answers.choices["picks"] = picks;
        }
        let mut phone = Phone::opens(answers, Tab::Abilities);
        let id = if on { "mail" } else { "calendar" };
        if on {
            phone.event(Event::OpensAbility {
                id: id.into(),
                is_open: true,
            });
        } else {
            phone.tap(enable(id, true));
        }
        phone.answer_all();
        phone
            .picked(id)
            .iter()
            .map(|label| label.to_string())
            .collect::<Vec<_>>()
    };
    let calendar = |ids: Value| Some(json!({ "calendar": ids }));
    assert_eq!(begins(None, 2, false), ["All"]);
    assert_eq!(
        begins(None, 2, true),
        [""; 0],
        "one that is on needs a choice"
    );
    assert_eq!(
        begins(calendar(json!([])), 2, false),
        [""; 0],
        "somebody has chosen nothing"
    );
    assert_eq!(
        begins(calendar(json!(["home", "gone", "home"])), 2, true),
        ["Home"]
    );
    assert_eq!(
        begins(calendar(json!(["all", "home"])), 2, true),
        [""; 0],
        "they exclude each other"
    );
    assert_eq!(
        begins(calendar(json!(["work", "home"])), 1, true),
        [""; 0],
        "too many"
    );
}

#[test]
fn what_is_exclusive_stands_alone_and_nothing_goes_over_the_most() {
    let mut phone = Phone::open(Tab::Abilities);
    phone.event(Event::OpensAbility {
        id: "mail".into(),
        is_open: true,
    });
    assert_eq!(phone.picked("mail"), ["Work".into()]);
    phone.tap(pick("mail", "all"));
    assert_eq!(phone.picked("mail"), ["All".into()]);
    phone.tap(pick("mail", "home"));
    assert_eq!(phone.picked("mail"), ["Home".into()]);
    phone.tap(pick("mail", "work"));
    assert_eq!((phone.picked("mail").len(), phone.bar.changes), (2, 1));
    // As it was saved, whatever the order.
    phone.tap(pick("mail", "home"));
    assert_eq!(
        (phone.picked("mail"), phone.bar.changes),
        (vec!["Work".into()], 0)
    );
    phone.tap(pick("mail", "work"));
    assert!(matches!(phone.bar.hold, Some(Hold::Choose { .. })));
    let mut answers = Answers::default();
    answers.choices["sections"][0]["max"] = 1.into();
    let mut phone = Phone::opens(answers, Tab::Abilities);
    phone.event(Event::OpensAbility {
        id: "mail".into(),
        is_open: true,
    });
    phone.tap(pick("mail", "home"));
    assert_eq!(
        phone.picked("mail"),
        ["Home".into()],
        "one takes the place of the other"
    );
}

#[test]
fn an_ability_that_cannot_be_used_can_be_turned_off_and_not_on() {
    let mut answers = Answers::default();
    for place in 0..2 {
        answers.abilities["abilities"][place]["unavailable"] = "ability_version_revoked".into();
    }
    let mut phone = Phone::opens(answers, Tab::Abilities);
    phone.tap(enable("calendar", true));
    assert_eq!((phone.bar.changes, phone.reads.len()), (0, 0));
    phone.tap(enable("mail", false));
    assert!(phone.bar.can_save);
}

#[test]
fn a_fresh_list_is_compared_with_the_choices_of_the_draft() {
    let mut phone = Phone::open(Tab::Abilities);
    phone.answers.choices = choices(None);
    for id in ["calendar", "contacts"] {
        phone.tap(enable(id, true));
        phone.answer_all();
        phone.tap(pick(id, "work"));
    }
    phone.tap(enable("mail", false));
    assert_eq!(phone.bar.changes, 3);
    // Another device has turned the first on with the same choice, and the last off. The second is gone.
    phone.answers.abilities["abilities"] =
        json!([ability("calendar", true), ability("mail", false)]);
    phone.answers.choices = choices(Some(&["work"]));
    hears_the_list(&mut phone);
    assert_eq!(phone.bar.changes, 0);
    assert_eq!(phone.bar.said, [Said::FellOut(vec!["CONTACTS".into()])]);
    assert_eq!(phone.ability("calendar").reads, Some(vec!["Work".into()]));
}

#[test]
fn a_choice_counts_only_for_what_it_was_made_from() {
    let mut phone = Phone::open(Tab::Abilities);
    phone.event(Event::OpensAbility {
        id: "mail".into(),
        is_open: true,
    });
    phone.tap(pick("mail", "home"));
    // One of the two is gone.
    phone.answers.choices["sections"][0]["options"]
        .as_array_mut()
        .unwrap()
        .remove(2);
    phone.answers.choices["picks"] = json!({"calendar": []});
    hears_the_list(&mut phone);
    assert_eq!(
        (phone.picked("mail"), phone.bar.changes),
        (vec!["Work".into()], 1)
    );
    assert_eq!(phone.ability("mail").note, Some(AbilityNote::ChooseAgain));
    // It may reach something else now.
    phone.answers.choices["reach_digest"] = "sha256:2".into();
    hears_the_list(&mut phone);
    assert_eq!(phone.picked("mail"), []);
    assert!(!phone.bar.can_save);
    phone.tap(pick("mail", "work"));
    phone.save();
    let (_, what) = phone.step();
    assert_eq!(params(&what)["reach_digest"], "sha256:2");
}

#[test]
fn a_search_finds_what_is_written_with_other_letters() {
    let mut phone = Phone::open(Tab::Abilities);
    phone.event(Event::OpensAbility {
        id: "mail".into(),
        is_open: true,
    });
    let mut finds = |text: &str| {
        phone.event(Event::Searches {
            ability: "mail".into(),
            section: "calendar".into(),
            text: text.into(),
        });
        let rows = phone.rows(Tab::Abilities);
        rows.iter()
            .filter(|line| matches!(line.key, Key::Choice(..)))
            .count()
    };
    assert_eq!(
        (finds("zoe"), finds("WORK "), finds("x"), finds("  ")),
        (1, 1, 0, 3)
    );
}

#[test]
fn a_silent_service_keeps_its_rows_and_rests_the_save_only_for_its_own() {
    let mut phone = Phone::open(Tab::Abilities);
    phone.tap(enable("mail", false));
    phone.event(Event::SessionUp);
    phone.fails("ability_access.list", Came::NoAnswer);
    phone.answer_all();
    assert_eq!(phone.bar.hold, Some(Hold::NoAbilities));
    let row = phone.ability("mail");
    assert_eq!((row.can_change, row.is_changed), (false, true));
    // The 30 seconds have passed, and it's there again.
    phone.event(Event::Again);
    phone.answer_all();
    assert!(phone.bar.can_save);
}
