//! What a card says of its question once that doesn't wait for the person any more, and what is read for that.

use phone_chat::fakes::{Chat, Computer};
use phone_chat::{Aim, Edge, Event, Question, Says, Unknown, Waiting};
use serde_json::{Value, json};

use crate::phone::{PAGE, STUDIO, WORKSHOP, address};
use crate::world::World;

const SECOND: i64 = 1_000;

/// The record in a recorded answer of `ask.get`, and its id.
fn recorded(name: &str) -> (String, Value) {
    let path = format!(
        "{}/../phone-question/fixtures/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let sample = std::fs::read_to_string(path).expect("a sample");
    let sample: Value = serde_json::from_str(&sample).expect("JSON");
    let id = sample["request"]["params"]["requestID"].as_str();
    let record = sample["reply"]["result"].clone();
    (id.expect("an id").to_owned(), record)
}

/// A chat in which the Fonso has asked this, with the record that its computer has of it. `None` when it was deleted.
fn asked(id: &str, record: Option<Value>) -> World {
    let mut chat = Chat::new("ses", "one");
    chat.fill(2, || "word".into());
    let key = chat.asks("Which build?");
    chat.records.get_mut(&key).unwrap()["askId"] = id.into();
    if let Some(record) = &record
        && let Some(fonso) = record["recipient"]["agentId"].as_str()
    {
        chat.records.get_mut(&key).unwrap()["recipientAgent"] = fonso.into();
    }
    chat.questions.clear();
    chat.questions
        .extend(record.map(|record| (id.to_owned(), record)));
    World::new(Computer::with(chat))
}

/// The core says which questions of the rows wait for the person. The list of this computer has come.
fn waits(world: &mut World, waiting: &[&str]) {
    let named = world.phone.unknown.iter().filter_map(|its| match its {
        Unknown::Ask(ask) => Some(ask.clone()),
        _ => None,
    });
    let questions = named.map(|ask| (ask.clone(), waiting.contains(&ask.as_str())));
    let questions = questions.collect();
    world.give(Event::Waiting(Waiting {
        questions,
        lists: [STUDIO].into(),
    }));
}

fn cards(world: &World) -> Vec<&Question> {
    let rows = world.phone.screen.rows.iter();
    let cards = rows.filter_map(|row| match &row.says {
        Says::Question(card) => Some(card),
        _ => None,
    });
    cards.collect()
}

fn card(world: &World) -> &Question {
    let [card] = cards(world)[..] else {
        panic!("one question: {:?}", world.phone.text());
    };
    card
}

/// What stands over the question and under it, and whether a tap opens something.
fn says(world: &World) -> (&str, &str, bool) {
    let card = card(world);
    (&card.heading, &card.stands, card.id.is_some())
}

/// The questions that were read so far.
fn read(world: &World) -> Vec<String> {
    let asked = world.asked.iter();
    let read = asked.filter(|(operation, _)| operation == "ask.get");
    read.map(|(_, params)| params["requestID"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn each_end_is_read_once_and_says_itself() {
    for (name, heading, stands, answer) in [
        (
            "ask-closed-v1/answered-option",
            "Asked you",
            "You answered \u{b7} Staging",
            "Staging",
        ),
        (
            "ask-closed-v1/answered-free-text",
            "Asked you",
            "You answered",
            "Include the staging results and any failures.",
        ),
        (
            "ask-closed-v1/answered-undelivered",
            "Asked you",
            "You answered",
            "Send it tomorrow morning.",
        ),
        (
            "ask-closed-v1/answered-form",
            "Asked you",
            "You answered",
            "Staging",
        ),
        (
            "ask-closed-v1/dismissed-with-note",
            "Asked you",
            "Dismissed",
            "",
        ),
        (
            "ask-closed-v1/cancelled-task-ended",
            "Asked you",
            "Cancelled",
            "",
        ),
        (
            "ask-closed-v1/cancelled-withdrawn",
            "Asked you",
            "Cancelled",
            "",
        ),
        (
            "ask-closed-v1/auto-proceeded",
            "Asked you",
            "No answer \u{b7} went ahead with Publish the preview",
            "",
        ),
        (
            "ask-recipient-v1/get-answered",
            "Asked Ada",
            "Ada answered \u{b7} Continue",
            "Ada answered \u{b7} Continue",
        ),
        ("ask-recipient-v1/get-ended", "Asked Ada", "Cancelled", ""),
    ] {
        let (id, record) = recorded(name);
        let mut world = asked(&id, Some(record));
        world.open(Aim::Usual);
        world.run(SECOND);
        waits(&mut world, &[]);
        world.run(SECOND);
        assert_eq!(says(&world), (heading, stands, true), "{name}");
        assert_eq!(card(&world).id.as_ref(), Some(&id));
        assert_eq!(card(&world).waits, Some(false));
        let first = card(&world).answers.first();
        assert_eq!(first.map_or("", |(_, answer)| answer), answer, "{name}");

        // Neither time nor another opening nor another list is a reason to read it again.
        world.give(Event::Left);
        world.run(SECOND);
        world.open(Aim::Usual);
        waits(&mut world, &[]);
        world.run(100 * SECOND);
        assert_eq!(says(&world), (heading, stands, true), "{name}");
        assert_eq!(read(&world), [id], "{name}");
    }
}

#[test]
fn a_question_that_its_computer_has_deleted_is_closed_and_opens_nothing() {
    let mut world = asked("ask_old", None);
    world.open(Aim::Usual);
    world.run(SECOND);
    waits(&mut world, &[]);
    world.run(100 * SECOND);
    assert_eq!(says(&world), ("Asked you", "Closed", false));
    assert_eq!(read(&world), ["ask_old"]);
}

#[test]
fn the_list_has_the_first_word() {
    let (id, record) = recorded("ask-closed-v1/answered-option");
    let mut world = asked(&id, Some(record));
    world.open(Aim::Usual);
    world.run(60 * SECOND);
    assert_eq!(says(&world), ("Asks you", "Asked", false));
    assert_eq!(card(&world).waits, None);

    // The list of another computer says nothing of this one's questions.
    let other = Waiting {
        questions: vec![(id.clone(), false)],
        lists: [WORKSHOP].into(),
    };
    world.give(Event::Waiting(other));
    world.run(60 * SECOND);
    assert_eq!(
        read(&world),
        [""; 0],
        "every question would seem to have ended"
    );

    // Whatever its record says: as long as it's in the list it waits.
    waits(&mut world, &[&id]);
    world.run(60 * SECOND);
    assert_eq!(says(&world), ("Asks you", "Waiting for your answer", true));
    assert_eq!(read(&world), [""; 0]);
    waits(&mut world, &[]);
    world.run(SECOND);
    assert_eq!(says(&world).1, "You answered \u{b7} Staging");

    // A form with another round is in the list once more, and what was read of the last one is out of date.
    waits(&mut world, &[&id]);
    world.run(SECOND);
    assert_eq!(says(&world).1, "Waiting for your answer");
    waits(&mut world, &[]);
    world.run(SECOND);
    assert_eq!(read(&world).len(), 2);
}

#[test]
fn a_question_that_a_fonso_passes_on_is_the_persons_and_then_read_like_any_other() {
    let (id, record) = recorded("ask-recipient-v1/get-open");
    let mut world = asked(&id, Some(record));
    world.open(Aim::Usual);
    world.run(SECOND);
    // Its call says to whom it went, before anything of it was read. Nobody knows that Fonso's name.
    assert_eq!(says(&world), ("Asked another Fonso", "", false));
    waits(&mut world, &[]);
    world.run(200 * SECOND);
    assert_eq!(says(&world), ("Asked Ada", "Waits for Ada", true));
    assert_eq!(card(&world).waits, Some(false));
    assert_eq!(read(&world).len(), 1, "nothing says that it's over");
    // The name that the phone knows is newer than the one in the record.
    world.give(Event::Names(vec![(
        "agent_bbbbbbbb".into(),
        Some("Adele".into()),
    )]));
    world.run(SECOND);
    assert_eq!(says(&world), ("Asked Adele", "Waits for Adele", true));

    waits(&mut world, &[&id]);
    world.run(200 * SECOND);
    assert_eq!(says(&world), ("Asks you", "Waiting for your answer", true));
    assert_eq!(read(&world).len(), 1);

    world.write(|chat| {
        let record = chat.questions.get_mut(&id).unwrap();
        record.as_object_mut().unwrap().remove("recipient");
        record["answer"] = "Wait".into();
        record["answeredAt"] = 5.into();
    });
    waits(&mut world, &[]);
    world.run(SECOND);
    assert_eq!(
        says(&world),
        ("Asked you", "You answered \u{b7} Wait", true)
    );
    assert_eq!(read(&world).len(), 2);
}

#[test]
fn the_call_that_has_asked_says_when_another_fonso_is_done() {
    let (id, record) = recorded("ask-recipient-v1/get-open");
    let mut world = asked(&id, Some(record));
    world.open(Aim::Usual);
    world.run(SECOND);
    waits(&mut world, &[]);
    world.run(60 * SECOND);
    assert_eq!(says(&world).1, "Waits for Ada");
    // The call knows it first, and the record a moment later.
    world.write(|chat| {
        let key = chat.records.keys().next().unwrap().clone();
        chat.completions
            .insert(key, json!({"outcome": "completed"}));
    });
    world.run(SECOND);
    assert_eq!(says(&world).1, "Waits for Ada");
    assert_eq!(read(&world).len(), 2);
    let (_, record) = recorded("ask-recipient-v1/get-answered");
    world.write(|chat| chat.questions.insert(id.clone(), record));
    world.run(25 * SECOND);
    assert_eq!(read(&world).len(), 2, "it waits before it reads once more");
    world.run(10 * SECOND);
    assert_eq!(says(&world).1, "Ada answered \u{b7} Continue");
    world.run(200 * SECOND);
    assert_eq!(read(&world).len(), 3);
}

/// It left the list, and its record hasn't heard of its end yet.
#[test]
fn a_question_that_no_list_has_and_that_is_open_is_read_again() {
    let (id, record) = recorded("ask-recipient-v1/get-person");
    let mut world = asked(&id, Some(record));
    world.open(Aim::Usual);
    world.run(SECOND);
    waits(&mut world, &[]);
    world.run(20 * SECOND);
    assert_eq!(says(&world), ("Asks you", "Asked", false));
    assert_eq!(read(&world).len(), 1);
    world.write(|chat| {
        chat.questions.get_mut(&id).unwrap()["canceledAt"] = 5.into();
    });
    world.run(15 * SECOND);
    assert_eq!(says(&world).1, "Cancelled");
    assert_eq!(read(&world).len(), 2);
}

#[test]
fn what_couldnt_be_read_is_read_again_after_a_pause_or_with_the_next_link() {
    let (id, record) = recorded("ask-closed-v1/answered-option");
    let mut world = asked(&id, Some(record));
    world.studio().refuses_questions = true;
    world.open(Aim::Usual);
    world.run(SECOND);
    waits(&mut world, &[]);
    world.run(25 * SECOND);
    assert_eq!(says(&world).1, "Asked");
    assert_eq!(read(&world).len(), 1);
    world.run(10 * SECOND);
    assert_eq!(read(&world).len(), 2);

    // A computer that isn't there is asked for nothing, however long that takes.
    world.disconnect(STUDIO);
    world.studio().refuses_questions = false;
    world.run(200 * SECOND);
    assert_eq!(read(&world).len(), 2);
    assert_eq!(says(&world).1, "Asked");
    world.connect(STUDIO);
    world.run(SECOND);
    assert_eq!(read(&world).len(), 3);
    assert_eq!(says(&world).1, "You answered \u{b7} Staging");
}

/// The world makes sure that no more than four are read at the same time.
#[test]
fn only_what_is_on_the_screen_is_read() {
    let mut chat = Chat::new("ses", "one");
    for nth in 0..40 {
        let key = chat.asks(&format!("Question {nth}?"));
        chat.question_ends(&key, &json!({"canceledAt": 5}));
        chat.fill(1, || "word".into());
    }
    let mut world = World::new(Computer::with(chat));
    world.open(Aim::Usual);
    world.run(SECOND);
    while world.phone.screen.facts.above != Edge::Whole {
        world.sees(0, 3, false);
        world.run(5 * SECOND);
    }
    assert_eq!(read(&world), [""; 0], "the list hasn't come");
    let count = world.phone.screen.rows.len();
    // The place of a question among all rows.
    let place = |world: &World, nth: usize| {
        let text = format!("Question {nth}?");
        let mut rows = world.phone.screen.rows.iter();
        let is_it = |row: &phone_chat::Row| matches!(&row.says, Says::Question(card) if card.question == text);
        rows.position(is_it).expect("its row")
    };
    let last = place(&world, 30);
    world.sees(last, count - 1, true);
    waits(&mut world, &[]);
    assert_eq!(read(&world).len(), 4);
    world.run(10 * SECOND);
    assert_eq!(read(&world).len(), 10);
    let stands = |world: &World| -> Vec<bool> {
        let cards = cards(world).into_iter();
        cards.map(|card| card.stands == "Cancelled").collect()
    };
    assert_eq!(
        stands(&world),
        [[false; 30].as_slice(), &[true; 10]].concat()
    );

    // The person flies up to the first ones. What was passed on the way isn't read.
    let (first, last) = (place(&world, 20), place(&world, 29));
    world.sees(first, last, false);
    assert_eq!(read(&world).len(), 14);
    let (first, last) = (place(&world, 0), place(&world, 4));
    world.sees(first, last, false);
    world.run(10 * SECOND);
    assert_eq!(
        read(&world).len(),
        19,
        "those that were on their way, and five more"
    );
    assert_eq!(stands(&world)[..6], [true, true, true, true, true, false]);
}

#[test]
fn nothing_is_read_while_nobody_looks_at_the_page() {
    let (id, record) = recorded("ask-closed-v1/answered-option");
    for away in [
        [Event::Covered(true), Event::Covered(false)],
        [Event::Back, Event::Front],
    ] {
        let mut world = asked(&id, Some(record.clone()));
        world.open(Aim::Usual);
        world.run(SECOND);
        let [goes, comes] = away;
        world.give(goes);
        waits(&mut world, &[]);
        world.run(60 * SECOND);
        assert_eq!(read(&world), [""; 0]);
        world.give(comes);
        world.run(SECOND);
        assert_eq!(says(&world).1, "You answered \u{b7} Staging");
    }
    // What is on its way for a page that is left takes no place from the next one.
    let mut world = asked(&id, Some(record));
    world.open(Aim::Usual);
    world.run(SECOND);
    waits(&mut world, &[]);
    world.give(Event::Left);
    world.run(60 * SECOND);
    assert_eq!(read(&world).len(), 1);
    world.give(Event::Open {
        page: PAGE.into(),
        at: Some(address(STUDIO, &("ses".into(), "one".into()))),
        level: crate::phone::everything(),
        aim: Aim::Usual,
    });
    world.run(SECOND);
    assert_eq!(says(&world).1, "You answered \u{b7} Staging");
    assert_eq!(read(&world).len(), 2);
}

/// A question goes along with its Fonso. The phone can hear of that after the old computer has said that it doesn't have it.
#[test]
fn a_question_that_has_moved_with_its_fonso_isnt_taken_for_a_deleted_one() {
    let (id, record) = recorded("ask-closed-v1/answered-option");
    let mut world = asked(&id, Some(record));
    world.add(WORKSHOP, Computer::default());
    world.open(Aim::Usual);
    world.run(SECOND);
    let key = world.studio().chat().key.clone();
    let chat = world.studio().chats.remove(&key).unwrap();
    waits(&mut world, &[]);
    world.run(SECOND);
    assert_eq!(says(&world).1, "Closed");

    let workshop = &mut world.link(WORKSHOP).computer;
    workshop
        .chats
        .insert(key.clone(), chat.moved_to("ses", "one"));
    world.give(Event::Moved {
        page: PAGE.into(),
        at: Some(address(WORKSHOP, &key)),
    });
    world.give(Event::Waiting(Waiting {
        questions: vec![(id.clone(), false)],
        lists: [STUDIO, WORKSHOP].into(),
    }));
    world.run(100 * SECOND);
    assert_eq!(says(&world).1, "You answered \u{b7} Staging");
    assert_eq!(read(&world).len(), 2);
}
