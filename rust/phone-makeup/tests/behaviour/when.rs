//! When something is read.

use crate::support::*;

fn asked(phone: &mut Phone) -> Vec<&'static str> {
    let asked = phone.reads.iter().map(|read| read.operation).collect();
    phone.answer_all();
    asked
}

#[test]
fn setup_asks_once_and_only_for_the_numbers_of_its_row() {
    let mut phone = Phone::closed(Answers::default());
    phone.event(Event::SetupRests);
    assert_eq!(asked(&mut phone), ["agent.configuration"]);
    let summary = Summary {
        tools: 2,
        flows: 2,
        skills: Some(2),
    };
    assert_eq!(phone.updates, [Update::Summary(summary)]);
    phone.event(Event::SetupRests);
    assert_eq!((asked(&mut phone).len(), phone.watches.len()), (0, 0));
}

/// Otherwise the row would stay without its numbers for as long as the Fonso's Setup is open.
#[test]
fn setup_asks_again_after_a_reading_that_has_failed() {
    let mut phone = Phone::closed(Answers::default());
    phone.event(Event::SetupRests);
    phone.event(Event::SetupRests);
    assert_eq!(phone.reads.len(), 1, "one is out already");
    phone.fails("agent.configuration", Came::NoAnswer);
    assert_eq!(phone.updates, []);
    phone.event(Event::SetupRests);
    assert_eq!(asked(&mut phone), ["agent.configuration"]);
    assert!(matches!(phone.updates[..], [Update::Summary(_)]));
}

/// The app can learn the project and the chat of a Fonso only after its page was opened, and both can change under it.
#[test]
fn the_memory_is_that_of_the_project_and_the_chat_of_now() {
    let mut phone = Phone::open(Tab::Memory);
    let chat = fonso().chat;
    let belongs = |project: Option<&str>, chat: &Option<Chat>| Event::Belongs {
        project: project.map_or(InProject::None, |id| InProject::One(id.into())),
        chat: chat.clone(),
    };
    let memory = |phone: &Phone| {
        let rows = phone.rows(Tab::Memory).into_iter();
        rows.map(|line| line.row).find_map(|row| match row {
            Row::Memory(memory) => Some(memory),
            _ => None,
        })
    };
    assert_eq!(memory(&phone), Some(Memory::BuiltIn));
    phone.event(belongs(Some("project-1"), &chat));
    assert_eq!(phone.reads.len(), 0, "nothing is new");

    // The answer that is out is about the old project.
    phone.event(Event::Shows(Tab::Tools));
    phone.event(Event::SessionUp);
    phone.answer_all();
    phone.event(Event::Shows(Tab::Memory));
    let old = phone.takes_read("project.get_pack");
    phone.event(belongs(Some("project-2"), &chat));
    assert_eq!(memory(&phone), None);
    let of_another = json!({"state": "set", "pack": {"name": "@example/of-another"}});
    phone.answer(&old, &of_another);
    assert_eq!(memory(&phone), None);
    let read = phone.takes_read("project.get_pack");
    assert_eq!(read.params, r#"{"project_id":"project-2"}"#);
    phone.answer(&read, &json!({"state": "unset"}));
    phone.answer_all();
    assert_eq!(memory(&phone), Some(Memory::BuiltIn));

    // Without a chat nobody can say which pack it uses, and without a project there's none.
    phone.event(belongs(Some("project-2"), &None));
    phone.answer_all();
    assert_eq!(memory(&phone), Some(Memory::NotSaid));
    phone.event(belongs(None, &None));
    assert_eq!(memory(&phone), Some(Memory::NoProject));
    // As long as nobody has said it, the page doesn't say that there's none.
    phone.event(Event::Belongs {
        project: InProject::NotKnown,
        chat: None,
    });
    assert_eq!((memory(&phone), phone.reads.len()), (None, 0));
    // While another tab is in front, it's read when the person comes back to it.
    phone.event(Event::Shows(Tab::Tools));
    phone.event(belongs(Some("project-1"), &chat));
    assert_eq!(phone.reads.len(), 0);
    phone.event(Event::Shows(Tab::Memory));
    phone.answer_all();
    assert_eq!(memory(&phone), Some(Memory::BuiltIn));
}

#[test]
fn a_tab_is_read_when_somebody_looks_at_it() {
    let mut phone = Phone::closed(Answers::default());
    phone.event(Event::Opens(Tab::Tools));
    assert_eq!(asked(&mut phone), ["agent.configuration"]);
    for (tab, expected) in [
        (Tab::Workers, "worker.roles"),
        (Tab::Plugins, "plugin_access.list"),
        (Tab::Abilities, "ability_access.list"),
        (Tab::Memory, "project.get_pack"),
    ] {
        phone.event(Event::Shows(tab));
        assert_eq!(asked(&mut phone), [expected]);
        phone.event(Event::Shows(Tab::Tools));
        phone.event(Event::Shows(tab));
        assert_eq!(asked(&mut phone).len(), 0, "{tab:?} is there");
    }
    // Something has changed: what is on the screen is read now, and the others when they come to the front.
    let notice = br#"{"agentId":"agent_1","kind":"changed","revision":1}"#;
    phone.event(Event::Notice(notice));
    assert_eq!(
        asked(&mut phone),
        ["agent.configuration", "project.get_pack"]
    );
    phone.event(Event::Shows(Tab::Workers));
    assert_eq!(asked(&mut phone), ["worker.roles"]);
}

#[test]
fn the_choices_are_read_for_the_abilities_that_are_on() {
    let mut phone = Phone::closed(Answers::default());
    phone.event(Event::Opens(Tab::Abilities));
    let list = phone.takes_read("ability_access.list");
    phone.answer(&list, &phone.answers.abilities.clone());
    let read = phone.takes_read("ability_access.choices");
    assert_eq!(read.params, r#"{"agent_id":"agent_1","ability":"mail"}"#);
    // While they are out, the page asks for them no second time.
    phone.event(Event::OpensAbility {
        id: "mail".into(),
        is_open: true,
    });
    assert_eq!(phone.reads.len(), 1, "the configuration");
}

#[test]
fn the_watch_is_open_while_somebody_looks_at_the_page() {
    let mut phone = Phone::open(Tab::Tools);
    phone.event(Event::InFront(false));
    phone.event(Event::InFront(true));
    phone.event(Event::Closes);
    phone.event(Event::Opens(Tab::Tools));
    phone.event(Event::Runs(Place::Elsewhere));
    assert_eq!(phone.watches, [true, false, true, false, true, false]);
}

#[test]
fn the_first_notice_of_a_watch_reads_again_only_when_it_knows_something_newer() {
    let first = |revision: i64| {
        json!({"agentId": "agent_1", "kind": "resync", "revision": revision}).to_string()
    };
    let mut phone = Phone::open(Tab::Tools);
    phone.event(Event::Notice(first(1).as_bytes()));
    assert_eq!(phone.reads, []);
    phone.event(Event::Notice(first(2).as_bytes()));
    assert_eq!(asked(&mut phone), ["agent.configuration"]);
    // It comes while the first reading is out.
    for (revision, more) in [(1, 0), (2, 1)] {
        let mut phone = Phone::closed(Answers::default());
        phone.event(Event::Opens(Tab::Tools));
        phone.event(Event::Notice(first(revision).as_bytes()));
        let read = phone.takes_read("agent.configuration");
        phone.answer(&read, &phone.answers.configuration.clone());
        assert_eq!(phone.reads.len(), more);
    }
}

#[test]
fn a_change_during_a_reading_leads_to_one_more() {
    let mut phone = Phone::open(Tab::Tools);
    let notice = br#"{"agentId":"agent_1","kind":"changed","revision":1}"#;
    for _ in 0..5 {
        phone.event(Event::Notice(notice));
    }
    assert_eq!(phone.reads.len(), 1);
    let read = phone.takes_read("agent.configuration");
    phone.answer(&read, &phone.answers.configuration.clone());
    assert_eq!(asked(&mut phone).len(), 1);
    // An answer that comes twice says nothing.
    phone.event(Event::Heard(read.id, Came::NoAnswer));
    assert_eq!(phone.frame.unwrap().silent, None);
}

#[test]
fn a_silent_computer_keeps_the_page_and_rests_the_save() {
    let mut phone = Phone::open(Tab::Tools);
    phone.tap(check("code", false));
    phone.now += 60_000;
    phone.event(Event::SessionUp);
    phone.fails("agent.configuration", Came::NoAnswer);
    let frame = phone.frame.clone().unwrap();
    assert_eq!(
        (frame.silent, frame.is_open),
        (Some(Silent { said_at: Some(NOW) }), false)
    );
    assert_eq!(
        (phone.bar.changes, &phone.bar.hold),
        (1, &Some(Hold::Silent))
    );
    assert_eq!(phone.tool("web").checked, Some(false));
    phone.tap(check("web", true));
    phone.save();
    assert_eq!((phone.bar.changes, phone.steps.len()), (1, 0));
    phone.event(Event::Again);
    phone.answer_all();
    assert!(phone.bar.can_save);
}

#[test]
fn a_computer_that_does_not_say_its_revision_cannot_be_changed() {
    let mut answers = Answers::default();
    answers
        .configuration
        .as_object_mut()
        .unwrap()
        .remove("revision");
    let mut phone = Phone::opens(answers, Tab::Tools);
    phone.tap(check("code", false));
    assert_eq!(
        (phone.bar.changes, phone.tool("code").can_change),
        (0, false)
    );
}
