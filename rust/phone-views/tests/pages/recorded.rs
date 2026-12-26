//! The recorded answers of the services, read through both crates below and shown on both pages.

use phone_views::{Input, PairedComputer, Part, Reach, Saved, Standing};

use crate::support::*;

macro_rules! sample {
    ($name:literal) => {
        serde_json::from_str::<Value>(include_str!(concat!(
            "../../../phone-wire/fixtures/",
            $name
        )))
        .expect("a sample")
    };
}

const WORKSHOP_BOX: &str = "0123456789abcdef0123456789abcdef";
const STUDIO_BOX: &str = "fedcba9876543210fedcba9876543210";
/// The Fonso that the recorded places put on the studio.
const HELD: &str = "agent_0000000000000040";
/// The one that they put on the workshop.
const ELSEWHERE: &str = "agent_0000000000000041";

/// The samples come from several recordings that don't share their Fonsos, so in these copies some get another id.
fn renamed(sample: Value, ids: &[(&str, &str)]) -> Value {
    let mut text = sample.to_string();
    for (from, to) in ids {
        text = text.replace(&format!("\"{from}\""), &format!("\"{to}\""));
    }
    serde_json::from_str(&text).expect("JSON")
}

/// Every answer of both computers.
fn answers() -> Vec<(&'static str, Part, Value)> {
    let identity = sample!("agent-identity-reads-v1/fleet-identity.json");
    let hub = sample!("agent-identity-reads-v1/fleet-identity-hub.json");
    let places = sample!("agent-sessions-v1/where-many-archived.json");
    let startup = sample!("agent-sessions-v1/where-many-hub-startup.json");
    let questions = sample!("fed-app-reads-v1/ask.list_pending_for_user.json");
    let other_questions = sample!("desktop-operator-v1/ask-list-pending-for-user.json");
    let rooms = sample!("desktop-operator-v1/rooms-list-for-user.json");
    vec![
        ("studio", Part::Names, hub[0]["reply"].clone()),
        ("studio", Part::Places, places[0]["reply"].clone()),
        (
            "studio",
            Part::Fleet,
            renamed(
                sample!("fleet-status-v1/response.degraded-head.json"),
                &[("agent-a", HELD), ("agent-b", ELSEWHERE)],
            ),
        ),
        (
            "studio",
            Part::Questions,
            renamed(questions["reply"].clone(), &[("<agent-id>", HELD)]),
        ),
        (
            "studio",
            Part::Approvals,
            renamed(
                sample!("consent-phone-v1/other-list-pending.json"),
                &[("agent-alf", HELD)],
            ),
        ),
        ("studio", Part::Rooms, rooms["reply"].clone()),
        ("workshop", Part::Names, identity[0]["reply"].clone()),
        ("workshop", Part::Places, startup[1]["reply"].clone()),
        (
            "workshop",
            Part::Fleet,
            renamed(
                sample!("fleet-two-call-v3/core-served.json")["full"].clone(),
                &[("agent_0000000000000003", ELSEWHERE)],
            ),
        ),
        (
            "workshop",
            Part::Questions,
            other_questions["reply"].clone(),
        ),
        (
            "workshop",
            Part::Approvals,
            sample!("flow-decision-phone-v1/list-pending.json"),
        ),
        (
            "workshop",
            Part::Rooms,
            sample!("rooms-operator-hub-v1/moving-list.json")["reply"].clone(),
        ),
    ]
}

/// Asks for everything at once, gets the answers in the order of `order`, and reads what has to be read anew.
fn reads_in(order: &[usize]) -> Phone {
    let saved = Saved {
        chosen: Some(HELD.into()),
        ..Saved::default()
    };
    let mut phone = Phone::starts(saved, &[]);
    phone.now.real = 12_000;
    let computer = |key: &str, box_id: &str| PairedComputer {
        box_id: Some(box_id.into()),
        ..paired(key)
    };
    phone.handle(Input::Computers(vec![
        computer("studio", STUDIO_BOX),
        computer("workshop", WORKSHOP_BOX),
    ]));
    let answers = answers();
    let asked: Vec<_> = answers
        .iter()
        .map(|(key, part, _)| phone.begin(key, *part))
        .collect();
    phone.reach("studio", Reach::Answering);
    phone.reach("workshop", Reach::Answering);
    for index in order {
        let (key, part, body) = &answers[*index];
        phone.answer(key, *part, asked[*index], body);
    }
    for _ in 0..8 {
        let Some((key, part)) = phone.output.read_anew.first().cloned() else {
            phone.draws();
            return phone;
        };
        let answer = answers
            .iter()
            .find(|(its, of, _)| *its == key.as_str() && *of == part);
        phone.reads(key.as_str(), part, &answer.expect("a recorded part").2);
    }
    panic!("it wants to read for ever: {:?}", phone.output.read_anew);
}

/// Names, places and fleets come in every order there is, and everything else at random moments between them.
#[test]
fn recorded_answers_of_two_computers_give_the_same_pages_in_every_order() {
    let answers = answers();
    let decides =
        |index: &usize| matches!(answers[*index].1, Part::Names | Part::Places | Part::Fleet);
    let (first, others): (Vec<usize>, Vec<usize>) = (0..answers.len()).partition(decides);
    let mut random = Random(1);
    let expected = reads_in(&(0..answers.len()).collect::<Vec<_>>());
    let mut count = 0;
    permutations(&mut first.clone(), 0, &mut |order| {
        let mut order = order.to_vec();
        for other in &others {
            order.insert(random.below(order.len() + 1), *other);
        }
        let phone = reads_in(&order);
        let what = format!("{order:?}");
        assert_same_rows(&phone.home.rows, &expected.home.rows, &what);
        assert_same_rows(&phone.bell.rows, &expected.bell.rows, &what);
        assert_eq!(phone.home.facts, expected.home.facts, "{what}");
        assert_eq!(phone.bell.facts, expected.bell.facts, "{what}");
        count += 1;
    });
    assert_eq!(count, 720);
}

fn permutations(items: &mut [usize], from: usize, run: &mut impl FnMut(&[usize])) {
    if from == items.len() {
        return run(items);
    }
    for index in from..items.len() {
        items.swap(from, index);
        permutations(items, from + 1, run);
        items.swap(from, index);
    }
}

#[test]
fn recorded_places_and_fleets_say_where_each_fonso_is_and_what_it_does() {
    let mut phone = reads_in(&(0..answers().len()).collect::<Vec<_>>());
    let held = phone.fonso(HELD);
    assert_eq!(held.name.as_deref(), Some("Engram held"));
    assert_eq!(held.tag.as_deref(), Some("test"));
    assert_eq!(
        held.computer.expect("two are paired").name.as_ref(),
        "studio's name"
    );
    assert_eq!(held.standing, Standing::Idle { since: None });
    assert_eq!(
        held.unreadable_parts.len(),
        2,
        "its board and its questions"
    );
    assert_eq!((held.badge.waiting, held.badge.exact), (5, true));

    let other = phone.fonso(ELSEWHERE);
    assert_eq!(
        other.computer.expect("two are paired").name.as_ref(),
        "workshop's name"
    );
    assert_eq!(other.standing, Standing::Working);
    assert_eq!(
        other.project.as_deref(),
        Some("team"),
        "never the whole path"
    );
    assert_eq!(phone.home.facts.chosen, Some(HELD.into()));
    assert_eq!(phone.dock().len(), 5);
}
