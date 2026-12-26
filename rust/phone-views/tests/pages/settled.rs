//! What was settled from this phone, while the lists of the computers don't know it yet, and the looks into those lists.

use phone_views::{ApprovalKey, Input, Json, NeedsKey, Part, Reach, Settled};

use crate::support::*;

fn revised(row: Value, revision: i64) -> Value {
    with(row, value!({ "revision": revision }))
}

fn questions(settled: &[(&str, i64)]) -> Settled {
    Settled {
        questions: (settled.iter())
            .map(|(id, revision)| ((*id).into(), *revision))
            .collect(),
        ..Settled::default()
    }
}

/// All that waits at this Fonso, and those that it stands still for.
fn waits(phone: &mut Phone, fonso: &str) -> (u32, u32) {
    let badge = phone.fonso(fonso).badge;
    (badge.waiting, badge.stopping)
}

#[test]
fn it_is_gone_everywhere_at_once_and_an_old_list_does_not_bring_it_back() {
    let mut phone = studio(&["ada", "bo"]);
    let stops = |row| with(row, value!({"blocking": true}));
    let list = value!([stops(ask("ask-1", "bo", 1)), ask("ask-2", "ada", 2)]);
    phone.reads("studio", Part::Questions, &list);
    phone.reads("studio", Part::Approvals, &cards(&[card("el-1", "bo")]));
    assert_eq!(phone.needs(), ["el-1", "ask-1", "ask-2"]);
    assert_eq!(waits(&mut phone, "bo"), (2, 1));
    assert_eq!(phone.bell.facts.questions, 2);

    let mut settled = questions(&[("ask-1", 1)]);
    let card = ApprovalKey {
        computer: "studio".into(),
        id: "el-1".into(),
    };
    settled.approvals.insert(card.clone(), 0);
    phone.handle(Input::Settled(settled.clone()));
    assert_eq!(phone.needs(), ["ask-2"]);
    assert_eq!(waits(&mut phone, "bo"), (0, 0));
    let facts = &phone.bell.facts;
    assert_eq!((facts.questions, facts.approvals), (1, 0));

    // A list that was asked for before the answer says it once more.
    phone.reads("studio", Part::Questions, &list);
    assert_eq!(phone.needs(), ["ask-2"]);
    assert_eq!(phone.views.settled(), &settled);

    settled.questions.insert("ask-2".into(), 1);
    phone.handle(Input::Settled(settled.clone()));
    assert_eq!(phone.needs(), [""; 0]);
    assert!(phone.bell.facts.nothing_waits);
    phone.reach("studio", Reach::Silent { last_answer: None });
    phone.draws();
    assert!(!phone.bell.facts.nothing_waits, "nobody can know that now");
    // Whoever reads a list without these pages asks the same.
    assert!(settled.hides_question(&"ask-1".into(), 1));
    assert!(!settled.hides_question(&"ask-3".into(), 1));
    assert!(settled.hides_approval(&card, Some(0)));
    assert!(!settled.hides_approval(&card, None));
}

#[test]
fn a_new_version_shows_at_once() {
    let mut phone = studio(&["ada"]);
    phone.reads("studio", Part::Questions, &value!([ask("ask-1", "ada", 1)]));
    phone.handle(Input::Settled(questions(&[("ask-1", 1)])));
    assert_eq!(phone.needs(), [""; 0]);
    let again = revised(ask("ask-1", "ada", 1), 2);
    phone.reads("studio", Part::Questions, &value!([again]));
    assert_eq!(phone.needs(), ["ask-1"]);
    assert_eq!(waits(&mut phone, "ada"), (1, 0));
    // One that can't be read could be anything.
    let broken = value!({"requestID": "ask-1", "askerAgentID": "ada", "question": 7});
    phone.reads("studio", Part::Questions, &value!([broken]));
    assert_eq!(phone.needs(), ["ask-1"]);
    let again = with(card("el-1", "ada"), value!({"round": 1}));
    phone.reads("studio", Part::Approvals, &cards(&[again]));
    let mut settled = questions(&[]);
    let key = ApprovalKey {
        computer: "studio".into(),
        id: "el-1".into(),
    };
    settled.approvals.insert(key.clone(), 0);
    phone.handle(Input::Settled(settled));
    assert_eq!(phone.need("el-1").key, NeedsKey::Approval(key.clone()));
    assert!(phone.views.has_approval(&key, 1));
    assert!(!phone.views.has_approval(&key, 0));
}

/// Between two computers a question can be in neither list, and then the last one that was shown stays. Not when it was
/// settled from here.
#[test]
fn a_move_does_not_bring_back_what_was_settled() {
    let mut phone = Phone::with(&["studio", "laptop"]);
    settle(&mut phone, "studio", 1, &["ada"]);
    settle(&mut phone, "laptop", 1, &["ada"]);
    phone.reads("laptop", Part::Places, &places(&[on("ada", 1, "studio")]));
    phone.reads("studio", Part::Questions, &value!([ask("ask-1", "ada", 1)]));
    assert_eq!(waits(&mut phone, "ada"), (1, 0));
    phone.reads("studio", Part::Places, &places(&[on("ada", 2, "laptop")]));
    phone.reads("laptop", Part::Places, &places(&[here("ada", 2)]));
    phone.reads("studio", Part::Questions, &value!([]));
    let id = "ask-1".into();
    let listed = phone.views.listed_question(&id).expect("it's moving");
    assert_eq!((listed.moving, listed.record), (true, None));
    assert!(!phone.views.questions_are_read(), "it may be on the laptop");
    phone.handle(Input::Settled(questions(&[("ask-1", 1)])));
    assert_eq!(phone.needs(), [""; 0]);
    assert_eq!(waits(&mut phone, "ada"), (0, 0));
}

#[test]
fn a_page_of_its_own_gets_the_rows_as_they_came() {
    let mut phone = Phone::with(&["studio", "laptop"]);
    let texts = |rows: Vec<Json>| -> Vec<Value> {
        let rows = rows.iter().map(|row| serde_json::from_str(row.get()));
        rows.map(|row| row.expect("it's JSON")).collect()
    };
    settle(&mut phone, "studio", 1, &["ada"]);
    assert!(!phone.views.questions_are_read(), "the laptop's aren't");
    assert_eq!(phone.views.listed_approvals(&"laptop".into()), None);
    settle(&mut phone, "laptop", 1, &[]);
    assert!(phone.views.questions_are_read());

    let row = with(
        ask("ask-1", "ada", 1),
        value!({"options": [{"label": "Yes"}]}),
    );
    phone.reads("studio", Part::Questions, &value!([row]));
    let listed = phone.views.listed_question(&"ask-1".into()).unwrap();
    assert_eq!(listed.computer, "studio".into());
    assert_eq!(listed.fonso, Some("ada".into()));
    assert_eq!(texts(vec![listed.record.unwrap()]), [row]);
    assert_eq!(phone.views.listed_question(&"ask-2".into()), None);
    assert!(phone.views.has_question(&"ask-1".into(), 1));
    assert!(!phone.views.has_question(&"ask-1".into(), 0));
    phone.handle(Input::Settled(questions(&[("ask-1", 1)])));
    assert_eq!(phone.views.listed_question(&"ask-1".into()), None);
    assert!(phone.views.has_question(&"ask-1".into(), 1));

    let broken = value!({"elicitationId": "el-2", "state": 5});
    let both = [card("el-1", "ada"), broken];
    phone.reads("studio", Part::Approvals, &cards(&both));
    let listed = phone.views.listed_approvals(&"studio".into()).unwrap();
    assert_eq!(texts(listed), both);
    let asker = phone.views.asker(&"ada".into()).unwrap();
    assert_eq!(asker.name.as_deref(), Some("ADA"));
    let names: Vec<_> = phone.views.fonso_names().collect();
    assert_eq!(names.len(), 1);
    let computers = phone.views.computers();
    assert_eq!(computers[1].0, "laptop".into());
    assert_eq!(&*computers[1].1.name, "laptop's name");
    assert_eq!(computers[1].2, Reach::Answering);
}

/// All computers share one log of names, and the pages have the newest. But whoever allows something for a Fonso has to read the name
/// that its own computer has for it: another one that somebody has taken over could say that it has read further, and rename it.
#[test]
fn a_fonso_has_the_name_of_the_computer_that_it_lives_on() {
    let mut phone = Phone::with(&["studio", "laptop"]);
    settle(&mut phone, "studio", 1, &["ada"]);
    settle(&mut phone, "laptop", 1, &["bo"]);
    let called = |fonso: &str, shown: &str| with(name(fonso), value!({ "displayName": shown }));
    let false_names = [called("ada", "Bo"), called("bo", "Bo"), called("cy", "Cy")];
    phone.reads("laptop", Part::Names, &names(9, &false_names));
    let mut at_home = phone.views.names_at_home();
    at_home.sort();
    let at_home: Vec<(&str, &str)> = (at_home.iter())
        .map(|(fonso, name)| (fonso.as_str(), &**name))
        .collect();
    // Nobody knows where the third one is, so the newest name counts.
    assert_eq!(at_home, [("ada", "ADA"), ("bo", "Bo"), ("cy", "Cy")]);
}
