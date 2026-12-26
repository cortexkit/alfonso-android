use phone_wire::services::CINGULATE;
use phone_wire::{PERSON_HOLDS, PRESENCE_REPORT, PersonIs, operations, person_is};
use serde_json::{Value, json as value};

use super::{json, sample};

fn said(person: &PersonIs) -> Value {
    serde_json::from_str(&person_is(person)).unwrap()
}

fn in_front(chat_of: Option<&str>) -> PersonIs {
    PersonIs::InFront {
        chat_of: chat_of.map(String::from),
    }
}

#[test]
fn a_word_is_the_recorded_one() {
    let recorded = json(sample!("cingulate-presence-v1/report-phone.json"));
    let request = &recorded["request"];
    assert_eq!(request["method"], PRESENCE_REPORT);
    assert_eq!(
        operations::kind_of(CINGULATE, PRESENCE_REPORT),
        Some(operations::Kind::Change)
    );
    let mut expected = request["params"].clone();
    let members = expected.as_object_mut().unwrap();
    // The computer knows both from the way over which the phone comes, and doesn't look at what stands here.
    assert!(members.remove("app").is_some() && members.remove("device_kind").is_some());
    // The recording holds for a second.
    members.insert("ttl_ms".to_owned(), value!(PERSON_HOLDS));
    assert_eq!(said(&in_front(Some("agent-a"))), expected);
}

#[test]
fn only_somebody_in_front_looks_at_a_chat() {
    let word = |state: &str| value!({"state": state, "shows_inline": [], "ttl_ms": 120_000});
    assert_eq!(said(&in_front(None)), word("active"));
    assert_eq!(said(&PersonIs::InBack), word("background"));
    assert_eq!(said(&PersonIs::Locked), word("locked"));
}

/// The computer would refuse the word as a whole, and then it wouldn't know that the person is here at all.
#[test]
fn what_the_computer_refuses_is_never_said() {
    let refused = json(sample!("cingulate-presence-v1/refuse-focus.json"));
    let id = &refused["request"]["params"]["focus"][0];
    let long = "a".repeat(257);
    for id in [id.as_str().unwrap(), "", "gärtner", "a\nb", &long] {
        assert_eq!(said(&in_front(Some(id))), said(&in_front(None)), "{id:?}");
    }
    assert_eq!(said(&in_front(Some(&long[1..])))["focus"][0], long[1..]);

    let refused = json(sample!("cingulate-presence-v1/refuse-ttl-ms.json"));
    let too_long = refused["request"]["params"]["ttl_ms"].as_i64();
    assert_eq!(too_long, Some(PERSON_HOLDS + 1));

    let refused = json(sample!("cingulate-presence-v1/refuse-state.json"));
    let state = &refused["request"]["params"]["state"];
    let all = [in_front(None), PersonIs::InBack, PersonIs::Locked];
    assert!(all.iter().all(|person| said(person)["state"] != *state));
}
