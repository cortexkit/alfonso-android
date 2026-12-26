//! The typed code. How a text is compared, digit by digit, has its tests beside the comparison in `src/code.rs`.

use phone_devices::{Button, Entry, Event, Line, State, Tap, Yes};
use serde_json::json;

use crate::support::{
    HOUR, NO_VERSION, Phone, SECOND, START, answer_in, card, device_id, joins, listed, pair_joins,
    removal, removal_id, rotation, version, with,
};

#[test]
fn a_yes_needs_the_right_code() {
    let row = joins(1, 1);
    let mut phone = Phone::with_card(&row);
    let right = card(row);
    let first = phone.opens(device_id(1));
    assert!(
        answer_in(&phone.taps(Button::Yes)).is_none(),
        "the yes only opens the field"
    );
    assert_eq!(
        phone.state(),
        State::Typing(Entry::Incomplete { missing: 12 })
    );
    assert_ne!(phone.page().version, first.version);
    assert!(answer_in(&phone.confirms()).is_none());

    phone.types("1234 5678 9012");
    assert_eq!(phone.state(), State::Typing(Entry::Wrong));
    assert!(answer_in(&phone.confirms()).is_none());

    let digits = right.code().unwrap().replace('-', "");
    phone.types(&digits[..11]);
    assert_eq!(
        phone.state(),
        State::Typing(Entry::Incomplete { missing: 1 })
    );
    assert!(answer_in(&phone.confirms()).is_none());
    phone.types(&format!("{digits}0"));
    assert_eq!(phone.state(), State::Typing(Entry::TooMany));
    assert!(answer_in(&phone.confirms()).is_none());

    let before = phone.page().version;
    phone.types(&digits);
    assert_eq!(phone.state(), State::Typing(Entry::Right));
    assert_eq!(phone.page().version, before, "typing moves no button");
    assert!(answer_in(&phone.confirms()).is_some());
}

#[test]
fn the_right_code_of_another_card_is_wrong() {
    let rows = [joins(1, 1), joins(2, 2), pair_joins(3, 1)];
    let mut phone = Phone::ready(&rows);
    phone.opens(device_id(1));
    phone.taps(Button::Yes);
    for other in [card(rows[1].clone()), card(rows[2].clone())] {
        phone.types(other.code().unwrap());
        assert_eq!(phone.state(), State::Typing(Entry::Wrong));
        assert!(answer_in(&phone.confirms()).is_none());
    }
}

#[test]
fn a_right_code_doesnt_outlive_its_card() {
    let row = joins(1, 1);
    let mut phone = Phone::with_card(&row);
    let first = card(row.clone());
    phone.opens(device_id(1));
    phone.taps(Button::Yes);
    phone.types(first.code().unwrap());
    let field = phone.page().version;

    // Another device under the same id: other keys, and so another code.
    phone.reads(Ok(listed(&[version(joins(1, 2), 2)])));
    assert_eq!(phone.state(), State::Waiting);
    assert_eq!(phone.page().line, Some(Line::RequestChanged));
    phone.waits(SECOND);
    assert!(answer_in(&phone.does(Event::Confirm(field))).is_none());
    phone.taps(Button::Yes);
    phone.types(first.code().unwrap());
    assert_eq!(phone.state(), State::Typing(Entry::Wrong));

    // Closing the field forgets it, too, and so does closing the page.
    phone.types(card(version(joins(1, 2), 2)).code().unwrap());
    assert_eq!(phone.state(), State::Typing(Entry::Right));
    phone.does(Event::CloseField);
    assert_eq!(phone.state(), State::Waiting);
    phone.taps(Button::Yes);
    assert_eq!(
        phone.state(),
        State::Typing(Entry::Incomplete { missing: 12 })
    );
}

#[test]
fn a_moved_time_is_no_other_request() {
    let row = joins(1, 1);
    let mut phone = Phone::with_card(&row);
    phone.opens(device_id(1));
    phone.taps(Button::Yes);
    phone.types(card(row.clone()).code().unwrap());
    let before = phone.page();

    let moved = with(row, |row| {
        row["automatic_hold"] = json!("coverage_incomplete");
        row["activate_after_ms"] = json!((START + 60 * HOUR).to_string());
        row["access_ready"] = json!(true);
        row["installation_acknowledged"] = json!(true);
        row["projection_failure"] = json!("enroll_limit");
    });
    phone.reads(Ok(listed(std::slice::from_ref(&moved))));
    let after = phone.page();
    assert_eq!(after.state, State::Typing(Entry::Right));
    assert_eq!((after.version, after.line), (before.version, None));
    let silence = after.silence.unwrap();
    assert!(silence.is_earliest && silence.at == START + 60 * HOUR);

    // And the newest one is what goes out.
    let actions = phone.confirms();
    let sent = actions.iter().find_map(|action| match action {
        phone_devices::Action::Answer(answer) => Some(answer.card.0.clone()),
        _ => None,
    });
    assert_eq!(sent, Some(card(moved)));
}

#[test]
fn everything_else_is_another_request() {
    let changes: [(&str, serde_json::Value); 4] = [
        ("state_version", json!("2")),
        ("device_name", json!("Lark’s phone")),
        ("platform", json!("linux")),
        ("signin_method", json!("passkey")),
    ];
    for (member, value) in changes {
        let row = joins(1, 1);
        let mut phone = Phone::with_card(&row);
        phone.opens(device_id(1));
        phone.taps(Button::Yes);
        phone.types(card(row.clone()).code().unwrap());
        let changed = with(row, |row| row[member] = value);
        phone.reads(Ok(listed(&[changed])));
        assert_eq!(phone.state(), State::Waiting, "{member}");
        assert_eq!(phone.page().line, Some(Line::RequestChanged), "{member}");
    }
}

#[test]
fn a_tap_counts_only_on_what_the_person_can_have_seen() {
    let mut phone = Phone::ready(&[joins(1, 1)]);
    phone.does(Event::Open(device_id(1)));
    let version = phone.page().version;
    for button in [Button::No, Button::Yes] {
        phone.now.steady += 300;
        assert!(phone.does(Event::Tap(Tap { version, button })).is_empty());
        assert_eq!(phone.state(), State::Waiting);
    }
    phone.waits(SECOND);
    let tap = Tap {
        version: NO_VERSION,
        button: Button::No,
    };
    assert!(answer_in(&phone.does(Event::Tap(tap))).is_none());
    assert!(answer_in(&phone.taps(Button::No)).is_some());
}

/// A device that was in the account keeps its keys, so the digits of its removal are those that it shows when it joins again.
#[test]
fn a_removal_never_shows_the_code_of_a_join() {
    for gone in [removal(5, 1), rotation(5, 1)] {
        let mut phone = Phone::with_card(&gone);
        phone.opens(removal_id(5));
        assert_eq!(
            phone.page().code.unwrap().as_str(),
            card(joins(1, 1)).code().unwrap()
        );
        phone.taps(Button::Yes);

        phone.reads(Ok(listed(&[gone.clone(), joins(1, 1)])));
        let page = phone.page();
        assert_eq!((page.code, page.yes), (None, Yes::SameDeviceJoins));
        assert_eq!(page.state, State::Waiting, "the field is closed");
        assert!(page.no, "the no stays");
        assert!(answer_in(&phone.taps(Button::Yes)).is_none());
        assert_eq!(phone.state(), State::Waiting);

        // Another device doesn't matter.
        phone.reads(Ok(listed(&[gone, joins(1, 2)])));
        assert!(phone.page().code.is_some());
        assert_eq!(phone.page().yes, Yes::Offered);
    }
}

#[test]
fn a_yes_to_a_removal_is_taken_back_when_the_device_wants_to_join() {
    let row = removal(5, 1);
    let mut phone = Phone::with_card(&row);
    phone.opens(removal_id(5));
    let call = phone.says_yes(&card(row.clone()));
    phone.does(Event::AskedToSign(call));
    let actions = phone.reads(Ok(listed(&[row, joins(1, 1)])));
    let taken_back = [
        phone_devices::Action::ClosePrompt(call),
        phone_devices::Action::Abandon(call),
    ];
    assert_eq!(actions, taken_back);
    assert_eq!(phone.state(), State::Waiting);
}

/// It knows its own code, and a person who reads it here would type it from here.
#[test]
fn a_device_cannot_tell_its_code_by_its_name() {
    let code = card(joins(1, 1)).code().unwrap().to_owned();
    for name in [code.clone(), format!("Type {}", code.replace('-', " "))] {
        let row = with(joins(1, 1), |row| row["device_name"] = json!(name));
        let mut phone = Phone::ready(&[row]);
        assert_eq!(phone.opens(device_id(1)).name, None);
    }
}

#[test]
fn a_pasted_text_with_words_is_taken() {
    let row = joins(1, 1);
    let mut phone = Phone::with_card(&row);
    phone.opens(device_id(1));
    phone.taps(Button::Yes);
    phone.types(&format!(
        "Code: {}",
        card(row).code().unwrap().replace('-', " ")
    ));
    assert_eq!(phone.state(), State::Typing(Entry::Right));
    assert!(answer_in(&phone.confirms()).is_some());
}
