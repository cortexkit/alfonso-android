//! What had to be corrected most often on the iPhone's page. Each has a test of its own here.

use crate::support::*;

fn with_skills(items: &[Value]) -> Phone {
    let mut answers = Answers::default();
    answers.configuration["skillInventory"]["items"] = items.into();
    Phone::opens(answers, Tab::Skills)
}

#[test]
fn a_skill_that_is_not_installed_does_not_make_the_page_unreadable() {
    let mut gone = skill("gone", None);
    gone["effective"] = Value::Null;
    gone["allowed"] = json!([]);
    gone["reasonCode"] = "not_installed".into();
    let phone = with_skills(&[gone, skill("notes", None)]);
    let row = phone.skill("gone");
    assert!(row.is_locked && row.is_unavailable);
    assert_eq!((row.chosen, &row.offered[..]), (None, &[][..]));
    assert_eq!(phone.skill("notes").offered, Use::ALL);
}

#[test]
fn a_skill_without_a_way_to_deliver_it_costs_nothing_but_its_arrow() {
    let mut bare = skill("bare", Some("off"));
    bare.as_object_mut().unwrap().remove("default");
    let phone = with_skills(&[bare, skill("notes", None)]);
    let row = phone.skill("bare");
    assert_eq!((row.chosen, row.back_to), (Some(Use::Off), None));
    assert_eq!(phone.rows(Tab::Skills).len(), 3, "the heading and both");
}

#[test]
fn a_locked_skill_shows_its_choice() {
    let mut locked = skill("rules", None);
    locked["effective"] = "pinned".into();
    locked["default"] = "pinned".into();
    locked["allowed"] = json!(["pinned"]);
    locked["personaNeed"] = "mandatory".into();
    locked["reasonCode"] = "persona_required".into();
    let mut phone = with_skills(&[locked]);
    let row = phone.skill("rules");
    assert!(row.is_locked && !row.is_unavailable);
    assert_eq!((row.chosen, &row.offered[..]), (Some(Use::Pinned), &[][..]));
    phone.tap(choose("rules", SkillWish::To(Use::Off), "s1"));
    assert_eq!(phone.bar.changes, 0);
}

#[test]
fn a_lock_without_a_reason_still_locks_and_says_that_it_does() {
    let mut locked = skill("rules", None);
    locked["allowed"] = json!([]);
    let mut phone = with_skills(&[locked]);
    let row = phone.skill("rules");
    assert!(row.is_locked && row.needs_a_reason);
    assert_eq!(row.reason_code, None);
    phone.tap(choose("rules", SkillWish::To(Use::Off), "s1"));
    assert_eq!(phone.bar.changes, 0);

    // The same with a reason that this app doesn't know.
    let mut other = skill("rules", Some("off"));
    other["reasonCode"] = "next_years_reason".into();
    let row = with_skills(&[other]).skill("rules");
    assert!(row.is_locked && row.needs_a_reason);
    assert_eq!(row.chosen, Some(Use::Off));
}

#[test]
fn each_skill_stands_there_once() {
    let phone = with_skills(&[
        skill("notes", None),
        skill("notes", Some("off")),
        skill("more", None),
    ]);
    let rows = phone.rows(Tab::Skills);
    let notes = rows
        .iter()
        .filter(|line| line.key == Key::Skill("notes".into()));
    assert_eq!(notes.count(), 1);
    assert_eq!(phone.remarks(Tab::Skills), [Remark::Unreadable(1)]);
}

/// For the answer of the save itself, see `a_saved_ability_may_say_more_than_this_app_knows`.
#[test]
fn a_member_that_nobody_knows_changes_nothing_in_the_lists_of_the_abilities() {
    let mut answers = Answers::default();
    answers.abilities["abilities"][1]["granted_for"] = json!({"days": 5});
    answers.choices["sections"][0]["options"][1]["color"] = "red".into();
    let phone = Phone::opens(answers, Tab::Abilities);
    assert_eq!(phone.ability("mail").reads, Some(vec!["Work".into()]));
    assert_eq!(phone.remarks(Tab::Abilities), []);
}

#[test]
fn the_most_abilities_at_once_are_said_before_the_save_and_never_by_splitting() {
    let mut phone = Phone::open(Tab::Abilities);
    phone.answers.choices = choices(None);
    for id in ["calendar", "contacts"] {
        phone.tap(enable(id, true));
        phone.answer_all();
        phone.tap(pick(id, "home"));
    }
    assert_eq!(
        (phone.bar.can_save, &phone.bar.hold),
        (true, &None),
        "two are allowed"
    );
    phone.tap(pick("mail", "home"));
    assert_eq!(phone.bar.hold, Some(Hold::TooManyAbilities(2)));
    assert!(!phone.bar.can_save);
    phone.save();
    assert_eq!(phone.steps, []);
    phone.tap(enable("contacts", false));
    phone.save();
    let (_, what) = phone.step();
    let sent = params(&what);
    assert_eq!(
        sent["items"].as_array().map(Vec::len),
        Some(2),
        "both in one request"
    );
}
