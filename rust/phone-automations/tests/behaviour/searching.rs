//! The search and the filter, which are done on the phone with each letter.

use crate::support::*;

fn phone() -> Phone {
    let mut phone = Phone::new(2);
    let to = |audience: Value| json!({"audience": audience});
    let titled =
        |id: &str, title: &str, more: Value| with(with(flow(id), json!({"title": title})), more);
    let every = to(json!({"kind": "global"}));
    let harbor = to(json!({"kind": "workspace", "id": "w-harbor", "name": "Harbor"}));
    let failed = json!({"last_run": {"at_ms": 5, "outcome": "failed"}});
    let to_zoe = json!({"audience": {"kind": "agent", "id": "zoe"}});
    phone.is_told(
        0,
        &snapshot(
            "d1",
            &[
                titled("a", "Backup", every.clone()),
                titled("b", "Notes", harbor.clone()),
                titled(
                    "c",
                    "Zebra",
                    to(json!({"kind": "workspace", "id": "w-other", "name": "Attic"})),
                ),
                titled("d", "Tides", failed.clone()),
                with(
                    reminder(
                        "e",
                        "2027-05-01T00:30:00Z",
                        "Call the printer about Ångström",
                    ),
                    to_zoe,
                ),
                with(with(paused("f"), json!({"title": "Quiet"})), failed),
            ],
        ),
    );
    phone.is_told(1, &snapshot("d1", &[titled("a", "Backup of mbp", every)]));
    let known =
        json!({"name": "remind-at", "title": "Reminders", "purpose": "It reminds a Fonso once."});
    phone.answers(0, "flow.templates", "{}", &json!({"templates": [known]}));
    phone
}

fn finds(phone: &Phone, words: &str) -> Vec<String> {
    told(&phone.page(search(words, Filter::default())).0)
}

#[test]
fn each_word_has_to_stand_somewhere() {
    let phone = phone();
    for (words, found) in [
        ("backup", vec!["Backup", "Backup of mbp"]),
        ("BACKUP mbp", vec!["Backup of mbp"]),
        ("backup zebra", vec![]),
        ("angstrom PRINT", vec!["Reminders 1/1:", "Reminders"]),
        ("reminders", vec!["Reminders 1/1:", "Reminders"]),
        ("once printer", vec!["Reminders 1/1:", "Reminders"]),
        ("zoe", vec!["Reminders 1/1:", "Reminders"]),
        ("harbor attic", vec!["Zebra"]),
        ("backup harbor", vec!["Backup", "Backup of mbp"]),
        ("%", vec![]),
    ] {
        assert_eq!(finds(&phone, words), found, "{words}");
    }
    let nothing = phone.page(search("nothing like it", Filter::default())).1;
    assert_eq!(nothing.empty, Some(Empty::NoHits));
    // A text without words narrows nothing.
    assert_eq!(finds(&phone, "  "), told(&phone.page(home()).0));
}

#[test]
fn found_words_are_marked() {
    let phone = phone();
    let (lines, _) = phone.page(search("angstrom print it", Filter::default()));
    let Shows::Automation(card, marks) = &lines[1].shows else {
        panic!("{lines:?}");
    };
    assert_eq!(card.words[0].as_str(), "Call the printer about Ångström");
    let mark = |from, to| Mark { text: 0, from, to };
    assert_eq!(marks.words[..], [mark(9, 14), mark(23, 31)]);
    assert_eq!(marks.does[..], [mark(0, 2)]);
    assert!(marks.name.is_empty());
}

/// The filter and the card agree: whoever chooses Juniper sees what says "Reaches Juniper", what reaches every Fonso of its
/// computer, and what reaches its workspace.
#[test]
fn the_filter_for_a_fonso_goes_by_what_the_card_says() {
    let mut phone = phone();
    let only = |id: &str, which| {
        let fonso = Some(FonsoId::from(id));
        search("", Filter { which, fonso })
    };
    let (lines, facts) = phone.page(only("juniper", Which::All));
    assert_eq!(told(&lines), ["Backup", "Notes", "Quiet", "Tides"]);
    assert_eq!(facts.notes[..], []);
    let (lines, _) = phone.page(only("zoe", Which::All));
    assert_eq!(told(&lines), ["Reminders 1/1:", "Reminders", "Backup"]);
    assert_eq!(
        told(&phone.page(only("juniper", Which::Failed)).0),
        ["Tides"]
    );

    // Nobody knows where this one is, or in which workspace.
    let (lines, facts) = phone.page(only("river", Which::All));
    assert_eq!(told(&lines), ["Backup", "Backup of mbp"]);
    assert_eq!(facts.notes[..], [Note::MayReach { count: 2 }]);
    let mut river = fonso("river", "River", 1, InWorkspace::NotKnown);
    phone.all.set_fonsos(vec![river.clone()]);
    let (lines, facts) = phone.page(only("river", Which::All));
    assert_eq!(
        (told(&lines), facts.notes.len()),
        (vec!["Backup of mbp".to_owned()], 1)
    );
    river.workspace = InWorkspace::One("w-other".into());
    phone.all.set_fonsos(vec![river]);
    let (lines, facts) = phone.page(only("river", Which::All));
    assert_eq!(told(&lines), ["Backup of mbp", "Zebra"]);
    assert_eq!(facts.notes[..], []);
}

#[test]
fn the_filter_goes_by_the_word_on_the_card() {
    let mut phone = phone();
    let which =
        |phone: &Phone, which| told(&phone.page(search("", Filter { which, fonso: None })).0);
    assert_eq!(
        which(&phone, Which::Running),
        ["Backup", "Backup of mbp", "Notes", "Zebra"]
    );
    assert_eq!(which(&phone, Which::Paused), ["Quiet"]);
    assert_eq!(which(&phone, Which::Failed), ["Tides"]);
    let call = phone.taps(0, "d", Action::Pause).unwrap();
    assert_eq!(
        which(&phone, Which::Failed),
        ["Tides"],
        "it isn't paused yet"
    );
    let done = json!({"flow_id": "d", "state": "disabled", "changed": true});
    phone.ends(&call, End::Answer(&bytes(&done)));
    assert_eq!(which(&phone, Which::Paused), ["Quiet", "Tides"]);
    assert_eq!(which(&phone, Which::Failed), [""; 0]);
}

#[test]
fn what_is_behind_the_longest_search_isnt_looked_at() {
    let phone = phone();
    let longest = LONGEST_SEARCH as usize;
    let filled = format!("{:<longest$}", "backup");
    let found = ["Backup", "Backup of mbp"];
    assert_eq!(finds(&phone, &format!("{filled}zebra")), found);
    // The last character still counts.
    assert!(finds(&phone, &format!("{}z", &filled[1..])).is_empty());
}
