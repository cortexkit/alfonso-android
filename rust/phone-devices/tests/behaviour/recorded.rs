//! What the account service has recorded: every card, and every confirmation of an answer.

use cortexkit_fed_client::approvals::{Answer, Card, Outcome};
use fed_core::rdv::approval_wire::{EnrollmentResult, MergeResult, RemovalResult};
use phone_devices::{
    About, Approvals, Check, Ended, Entry, Event, How, Key, KeyLook, Page, Replaced, Row, SignIn,
    Silence, State, System, Then, Who, Yes,
};
use serde_json::Value;

use crate::support::{P256, Phone, SECOND, key, listed_for, registration};

const FILES: [&str; 4] = [
    "device-approval-phone/reads.json",
    "device-approval-phone/routes.json",
    "device-approval-server/enroll-flow.json",
    "device-approval-pair/pair-flow.json",
];

fn sample(file: &str) -> Value {
    let path = format!("{}/fixtures/{file}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    serde_json::from_slice(&text).expect("a sample is JSON")
}

/// Collects every row of a list in it, also those in a body that was recorded as text. What a client has to refuse is in it,
/// too; that isn't a view.
fn views(value: &Value, found: &mut Vec<Value>) {
    match value {
        Value::Object(members) => {
            let is_view = members.contains_key("device_name")
                && (members.contains_key("enrollment_id") || members.contains_key("removal_id"));
            if is_view && !found.contains(value) {
                found.push(value.clone());
            }
            for (name, member) in members {
                if name != "reply_rejections" {
                    views(member, found);
                }
            }
        }
        Value::Array(members) => members.iter().for_each(|member| views(member, found)),
        Value::String(text) if text.starts_with('{') => {
            if let Ok(inner) = serde_json::from_str(text) {
                views(&inner, found);
            }
        }
        _ => {}
    }
}

fn every_view() -> Vec<Value> {
    let mut found = Vec::new();
    for file in FILES {
        views(&sample(file), &mut found);
    }
    found
}

/// The page of a recorded row, on a phone that can answer it.
fn page_of(row: &Value) -> (Phone, Card, Page) {
    let account = row["account"].as_str();
    let account = account
        .or(row["primary_account"].as_str())
        .expect("an account");
    let mut pending = listed_for(account, std::slice::from_ref(row));
    assert!(pending.unreadable.is_empty(), "{row}");
    let card = pending.cards[0].clone();
    let mut phone = Phone::signed_in(Some(registration()));
    phone.does(Event::KeyLooked(KeyLook::There(key(P256))));
    phone.reads(Ok(std::mem::take(&mut pending)));
    let rows = phone.devices.section().rows;
    let [Row::Card(shown)] = &rows[..] else {
        panic!("one row: {rows:?}");
    };
    let page = phone.opens(shown.id.clone());
    assert_eq!(
        (&shown.about, &shown.who, &shown.name, Some(&shown.silence)),
        (&page.about, &page.who, &page.name, page.silence.as_ref()),
        "the row and the page say the same"
    );
    (phone, card, page)
}

fn pending(of: impl Fn(&Value) -> bool) -> Page {
    let found: Vec<Value> = every_view()
        .into_iter()
        .filter(|view| view["state"] == "pending" && of(view))
        .collect();
    page_of(found.first().expect("it was recorded")).2
}

const READY: Approvals = Approvals {
    key: Key::Ready,
    is_setting_up: false,
    line: None,
};

/// The page whose rest is the same for all of these.
fn page(page: &Page, about: About, who: Who, name: &str, then: Then, at: i64) -> Page {
    Page {
        id: page.id.clone(),
        version: page.version,
        about,
        who,
        name: Some(name.to_owned()),
        sign_in: SignIn::Email,
        system: None,
        asked: 1_999_999_000_000,
        joins_as_whole_computer: false,
        replaces: None,
        silence: Some(Silence {
            then,
            at,
            is_earliest: false,
            is_due: false,
        }),
        code: page.code.clone(),
        state: State::Waiting,
        no: true,
        yes: Yes::Offered,
        line: None,
        check: Check::Checked,
        approvals: READY,
    }
}

#[test]
fn a_computer_that_takes_the_place_of_another_one() {
    let found = pending(|view| view["roster"] == "machine");
    let expected = Page {
        system: Some(System::Linux),
        // Nobody can know its name: a list of computers' own keys has none.
        replaces: Some(Replaced {
            name: None,
            is_computer: true,
        }),
        ..page(
            &found,
            About::Joins,
            Who::Computer,
            "Example device",
            Then::Joins,
            2_000_171_800_000,
        )
    };
    assert_eq!(found, expected);
    assert_eq!(found.code, None);
}

#[test]
fn a_phone_that_joins() {
    let found = pending(|view| view["roster"] == "rendezvous" && view["platform"] == "ios");
    let expected = page(
        &found,
        About::Joins,
        Who::Device,
        "Example device",
        Then::Joins,
        2_000_171_800_000,
    );
    // An iPhone's system isn't one that is named.
    assert_eq!(found, expected);
    assert_eq!(found.code, None);
}

#[test]
fn a_computer_that_joins_with_both_parts() {
    let found = pending(|view| view["roster"] == "pair");
    let asked = 1_900_000_000_000;
    let expected = Page {
        system: Some(System::MacOs),
        joins_as_whole_computer: true,
        asked,
        sign_in: found.sign_in,
        silence: found.silence,
        ..page(
            &found,
            About::Joins,
            Who::Computer,
            "Vector Mac",
            Then::Joins,
            0,
        )
    };
    assert_eq!(found, expected);
    assert_eq!(found.code, None);
    assert_eq!(found.silence.unwrap().at, asked + 48 * 3_600 * SECOND);
}

#[test]
fn a_token_that_is_replaced_and_a_computer_that_is_removed() {
    let token = pending(|view| view["kind"] == "rotate-token");
    let expected = page(
        &token,
        About::GetsNewToken,
        Who::Device,
        "Example device",
        Then::GetsNewToken,
        2_000_171_800_000,
    );
    assert_eq!(token, expected);
    // A removal shows its code, because a lost device has no screen to compare with.
    assert_eq!(token.code.unwrap().as_str(), "8770-3785-4794");

    let gone = pending(|view| view["kind"] == "revoke" && view["target_roster"] == "machine");
    let expected = Page {
        system: Some(System::Linux),
        ..page(
            &gone,
            About::IsRemoved,
            Who::Computer,
            "Example device",
            Then::IsRemoved,
            2_000_171_800_000,
        )
    };
    assert_eq!(gone, expected);
    assert_eq!(gone.code.unwrap().as_str(), "8133-2194-9783");
}

/// Each recorded card is opened, answered with its code, and closed. The phone of these tests looks after each step whether the
/// code of a join stands in anything that comes out.
#[test]
fn no_recorded_card_tells_the_code_of_a_join() {
    let views = every_view();
    let waiting: Vec<_> = (views.iter())
        .filter(|view| view["state"] == "pending")
        .collect();
    assert!(
        waiting.len() >= 9,
        "only {} cards were found",
        waiting.len()
    );
    for row in waiting {
        let (mut phone, card, page) = page_of(row);
        if let Card::Device(_) = &card {
            assert_eq!(page.code, None, "{row}");
        } else {
            assert_eq!(page.code.unwrap().as_str(), card.code().unwrap(), "{row}");
        }
        // This would show that the look at the texts finds something at all.
        assert!(format!("{card:?}").contains(card.code().unwrap()));
        let call = phone.says_yes(&card);
        phone.signs(call);
    }
}

/// Every confirmation of a phone's answer that was recorded, and what the page makes of it.
#[test]
fn every_recorded_confirmation_ends_its_card() {
    let routes = sample(FILES[1]);
    let mut seen = Vec::new();
    for route in routes["routes"].as_array().unwrap() {
        let name = route["route"].as_str().unwrap();
        let body = route["success_body"].as_str().unwrap();
        let (answer, how, outcome) = match name {
            "approve" | "cancel" => {
                let result: EnrollmentResult = serde_json::from_str(body).unwrap();
                let (answer, how) = if name == "approve" {
                    (Answer::Approve, How::Joined)
                } else {
                    (Answer::Cancel, How::NotJoined)
                };
                (answer, how, Outcome::DeviceDecided(result.enrollment))
            }
            "removalAuthorize" | "removalCancel" => {
                let result: RemovalResult = serde_json::from_str(body).unwrap();
                let (answer, how) = if name == "removalCancel" {
                    (Answer::Cancel, How::Kept)
                } else {
                    // The recorded one is about a token.
                    (Answer::Approve, How::TokenReplaced)
                };
                (answer, how, Outcome::RemovalDecided(result.removal))
            }
            "mergeCancel" => {
                let result: MergeResult = serde_json::from_str(body).unwrap();
                (
                    Answer::Cancel,
                    How::LinkStopped,
                    Outcome::LinkStopped(result.merge),
                )
            }
            _ => continue,
        };
        seen.push(name);
        let (mut phone, card, _) = page_of(&route["view"]);
        let call = match answer {
            Answer::Approve => phone.says_yes(&card),
            Answer::Cancel => phone.says_no(),
        };
        phone.signs(call);
        phone.ends(call, Ok(outcome));
        assert_eq!(phone.state(), State::Ended(Ended::ByThisPhone(how)));
        assert_eq!(phone.devices.section().count, 0, "{name}");
    }
    seen.sort_unstable();
    assert_eq!(
        seen,
        [
            "approve",
            "cancel",
            "mergeCancel",
            "removalAuthorize",
            "removalCancel"
        ]
    );
}

#[test]
fn a_recorded_code_opens_the_yes() {
    let views = every_view();
    let row = views
        .iter()
        .find(|view| view["roster"] == "rendezvous" && view["state"] == "pending");
    let (mut phone, card, _) = page_of(row.unwrap());
    phone.taps(phone_devices::Button::Yes);
    phone.types(card.code().unwrap());
    assert_eq!(phone.state(), State::Typing(Entry::Right));
}
