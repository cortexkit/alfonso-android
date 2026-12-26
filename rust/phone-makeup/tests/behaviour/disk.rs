//! The draft as bytes, from the app's end to its next start.

use crate::support::*;

fn full() -> Phone {
    let mut phone = Phone::open(Tab::Abilities);
    phone.event(Event::Shows(Tab::Plugins));
    phone.answer_all();
    for tap in [
        check("web", true),
        Tap::Way {
            tag: "web".into(),
            way: Way::Search,
        },
        Tap::Single {
            tag: "code".into(),
            name: "code_a".into(),
            on: false,
        },
        turn("extra", true),
        choose("review", SkillWish::Default, "s1"),
        choose("notes", SkillWish::To(Use::Off), "s1"),
        switch("notion", false),
        switch("drive", true),
        enable("mail", false),
        enable("calendar", true),
    ] {
        phone.tap(tap);
    }
    phone.answer_all();
    phone.tap(pick("calendar", "home"));
    phone
}

fn rows(phone: &Phone) -> Vec<Vec<Line>> {
    Tab::ALL.iter().map(|tab| phone.rows(*tab)).collect()
}

#[test]
fn a_draft_comes_back_as_it_was() {
    let phone = full();
    assert_eq!(phone.bar.changes, 9);
    let kept = phone.makeup.to_keep().expect("a draft");
    assert!(kept.len() < 1_500, "{} bytes", kept.len());
    let mut again = Phone::with(phone.answers.clone(), Some(&kept));
    again.event(Event::Opens(Tab::Tools));
    // Nothing can be saved before all of it was compared.
    assert!(!again.bar.can_save);
    assert_eq!(again.bar.changes, 9);
    let asked: Vec<&str> = again.reads.iter().map(|read| read.operation).collect();
    assert_eq!(
        asked,
        [
            "agent.configuration",
            "plugin_access.list",
            "ability_access.list"
        ]
    );
    again.answer_all();
    assert_eq!(
        (again.bar.changes, again.bar.can_save, &again.bar.said[..]),
        (9, true, &[][..])
    );
    assert_eq!(again.makeup.to_keep(), Some(kept));
    let (mut before, mut after) = (rows(&phone), rows(&again));
    // Which choice was open isn't kept, and the tab in front is another one.
    before.remove(5);
    after.remove(5);
    assert_eq!(before[..3], after[..3]);
    assert_eq!(before[4], after[4]);
    assert_eq!(again.steps, [], "nothing goes by itself");
}

#[test]
fn it_is_compared_like_after_a_change_by_somebody_else() {
    let phone = full();
    let kept = phone.makeup.to_keep().expect("a draft");
    let mut answers = phone.answers.clone();
    answers.configuration["skillInventory"]["revision"] = "s2".into();
    answers.configuration["other"]["flows"][0]["checked"] = true.into();
    answers.plugins["plugins"][1]["title"] = "Notion for teams".into();
    answers.abilities["abilities"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    let mut again = Phone::with(answers, Some(&kept));
    again.event(Event::Opens(Tab::Tools));
    again.answer_all();
    assert_eq!(again.bar.changes, 4, "two tools, a plugin and an ability");
    assert_eq!(
        again.bar.said,
        [
            Said::SkillsChanged,
            Said::FellOut(vec!["notion".into(), "CALENDAR".into()])
        ]
    );
}

#[test]
fn what_cannot_be_read_is_no_draft() {
    let kept = full().makeup.to_keep().expect("a draft");
    let value: Value = serde_json::from_slice(&kept).unwrap();
    let is_none = |bytes: &[u8], fonso: Fonso| {
        assert_eq!(
            Makeup::new(fonso, Some(bytes)).to_keep(),
            None,
            "{}",
            String::from_utf8_lossy(bytes)
        );
    };
    for length in 0..kept.len() {
        is_none(&kept[..length], fonso());
    }
    is_none(
        &kept,
        Fonso {
            computer: "mini".into(),
            ..fonso()
        },
    );
    is_none(
        &kept,
        Fonso {
            id: "agent_2".into(),
            ..fonso()
        },
    );
    let with = |path: &str, new: Value| {
        let mut other = value.clone();
        *other.pointer_mut(path).unwrap_or_else(|| panic!("{path}")) = new;
        is_none(other.to_string().as_bytes(), fonso());
    };
    with("/version", 2.into());
    with("/skills_from", Value::Null);
    with("/skills/0/2", "always".into());
    with("/tools/0/way", "teleport".into());
    let twice = json!([value["flows"][0], value["flows"][0]]);
    with("/flows", twice);
    let mut more = value.clone();
    more["options"] = json!([]);
    is_none(more.to_string().as_bytes(), fonso());
    let long = " ".repeat(64 * 1024) + &value.to_string();
    is_none(long.as_bytes(), fonso());
}

/// Android keeps one megabyte for all pages together.
#[test]
fn a_draft_is_never_longer_than_its_bound() {
    let mut answers = Answers::default();
    let items: Vec<Value> = (0..700)
        .map(|number| skill(&format!("skill/v1/{number:064}"), None))
        .collect();
    answers.configuration["skillInventory"]["items"] = items.into();
    let mut phone = Phone::opens(answers, Tab::Tools);
    for number in 0..700 {
        let id = format!("skill/v1/{number:064}");
        phone.tap(choose(&id, SkillWish::To(Use::Off), "s1"));
        assert!(
            phone
                .makeup
                .to_keep()
                .is_none_or(|kept| kept.len() <= 64 * 1024)
        );
        if number % 50 != 0 {
            continue;
        }
        let kept = phone.makeup.to_keep();
        // It's all of it or nothing, because half of it would be another decision.
        let mut again = Phone::with(phone.answers.clone(), kept.as_deref());
        again.event(Event::Opens(Tab::Tools));
        again.answer_all();
        assert_eq!(
            again.bar.changes,
            if kept.is_some() { number + 1 } else { 0 }
        );
    }
    assert_eq!(phone.makeup.to_keep(), None);
}
