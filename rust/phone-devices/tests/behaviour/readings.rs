//! When the lists are read, what a failed reading means, and what can't be read.

use cortexkit_fed_client::approvals::{ApprovalError, PendingCards};
use cortexkit_fed_client::renewal::TerminalReason;
use phone_devices::{
    Action, Check, Ended, Event, How, Kind, Private, Row, Section, State, Then, Yes,
};
use serde_json::json;

use crate::support::{
    HOUR, MINUTE, Phone, SECOND, card, decided, device_id, ended, joins, listed, named, pair_joins,
    read_in, refused, removal, removal_id, version, with, x25519,
};

fn nothing() -> Private<Result<PendingCards, ApprovalError>> {
    Private(Ok(PendingCards::default()))
}

fn count(phone: &Phone) -> u32 {
    phone.devices.section().count
}

/// A phone whose first reading has brought nothing just now.
fn quiet() -> Phone {
    let mut phone = Phone::ready(&[]);
    assert!(phone.devices.section().nothing_waits);
    phone.does(Event::Tick);
    phone
}

#[test]
fn everything_that_wants_a_reading() {
    let mut phone = quiet();
    let events: [Event; 6] = [
        Event::Front,
        Event::Connected,
        Event::AlertCame,
        Event::AlertTapped,
        Event::BellOpened,
        Event::LookAgain,
    ];
    for event in events {
        phone.passes(MINUTE);
        let name = format!("{event:?}");
        let number = read_in(&phone.does(event)).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(phone.devices.section().check, Check::Checking);
        phone.does(Event::Read(number, nothing(), Box::new(Ok(None))));
        assert!(phone.devices.section().nothing_waits, "{name}");
    }
    // At rest nothing happens.
    assert!(phone.passes(24 * HOUR).is_empty());
    assert_eq!(phone.devices.wake_at(), None);
}

#[test]
fn opening_a_page_reads_too() {
    let mut phone = Phone::ready(&[joins(1, 1)]);
    phone.passes(MINUTE);
    assert!(read_in(&phone.does(Event::Open(device_id(1)))).is_some());
}

#[test]
fn not_twice_in_ten_seconds() {
    let mut phone = quiet();
    phone.passes(MINUTE);
    let number = read_in(&phone.does(Event::Connected)).unwrap();
    phone.does(Event::Read(number, nothing(), Box::new(Ok(None))));
    // News wait until then, and are one reading.
    assert!(phone.does(Event::Connected).is_empty());
    assert!(phone.does(Event::AlertCame).is_empty());
    let section = phone.devices.section();
    assert_eq!(
        (section.check, section.nothing_waits),
        (Check::Checking, false)
    );
    assert!(phone.passes(9 * SECOND).is_empty());
    let actions = phone.passes(2 * SECOND);
    assert!(matches!(actions[..], [Action::Read(_)]));

    // Whoever only looks has a fresh list already.
    phone.does(Event::Read(
        read_in(&actions).unwrap(),
        nothing(),
        Box::new(Ok(None)),
    ));
    assert!(phone.does(Event::BellOpened).is_empty());
    assert!(phone.devices.section().nothing_waits);
    assert!(phone.passes(MINUTE).is_empty());
}

#[test]
fn an_alert_and_the_person_dont_wait() {
    for event in [Event::AlertTapped, Event::LookAgain] {
        let mut phone = quiet();
        assert!(read_in(&phone.does(event)).is_some());
    }
}

#[test]
fn one_at_a_time_and_the_newest_wish_waits() {
    let mut phone = quiet();
    let first = read_in(&phone.does(Event::LookAgain)).unwrap();
    for _ in 0..3 {
        assert!(phone.does(Event::LookAgain).is_empty());
        assert!(phone.does(Event::Connected).is_empty());
    }
    let actions = phone.does(Event::Read(first, nothing(), Box::new(Ok(None))));
    let second = read_in(&actions).expect("the last wish is still there");
    assert!(
        phone
            .does(Event::Read(second, nothing(), Box::new(Ok(None))))
            .is_empty()
            || count(&phone) == 0
    );
    assert!(phone.passes(MINUTE).is_empty());
    // An end that comes twice, or for a number that never was, changes nothing.
    phone.does(Event::Read(
        first,
        Private(Ok(listed(&[joins(1, 1)]))),
        Box::new(Ok(None)),
    ));
    assert_eq!(count(&phone), 0);
}

#[test]
fn nothing_is_read_in_the_back() {
    let mut phone = quiet();
    phone.does(Event::Back);
    phone.passes(MINUTE);
    assert!(phone.does(Event::Connected).is_empty());
    assert_eq!(phone.devices.wake_at(), None);
    assert!(read_in(&phone.does(Event::Front)).is_some());
}

/// **"Nothing is waiting" is never said because the phone couldn't ask.**
#[test]
fn a_failed_reading_leaves_the_list_and_says_so() {
    let failures = [
        ApprovalError::Transport,
        ApprovalError::InvalidReply,
        ApprovalError::WrongCredential,
        refused("rate_limited"),
        ApprovalError::Terminal(TerminalReason::AccountDeleted),
    ];
    for failure in failures {
        let mut phone = quiet();
        phone.reads(Err(failure.clone()));
        let section = phone.devices.section();
        let expected = Section {
            rows: Vec::new(),
            count: 0,
            check: Check::Failed,
            nothing_waits: false,
        };
        assert_eq!(section, expected, "{failure:?}");

        let mut phone = Phone::ready(&[joins(1, 1)]);
        phone.opens(device_id(1));
        phone.reads(Err(failure));
        assert_eq!(count(&phone), 1);
        let page = phone.page();
        assert_eq!((page.check, page.state), (Check::Failed, State::Waiting));
        assert_eq!(page.yes, Yes::Offered);
    }
}

#[test]
fn before_the_first_list_nothing_is_said() {
    let mut phone = Phone::signed_in(None);
    assert_eq!(phone.devices.section().check, Check::Checking);
    phone.does(Event::Back);
    let phone = Phone::new();
    let section = phone.devices.section();
    assert_eq!(
        (section.check, section.nothing_waits),
        (Check::NotYet, false)
    );
}

#[test]
fn the_end_of_the_account_is_passed_on() {
    let mut phone = quiet();
    let reason = TerminalReason::AccountDeleted;
    let actions = phone.reads(Err(ApprovalError::Terminal(reason.clone())));
    assert_eq!(actions, [Action::AccountEnded(reason)]);
}

#[test]
fn an_old_token_is_renewed_once() {
    let mut phone = quiet();
    assert_eq!(phone.reads(Err(ApprovalError::RenewToken)), [Action::Renew]);
    assert_eq!(phone.devices.section().check, Check::Checking);
    assert!(
        phone.does(Event::LookAgain).is_empty(),
        "it waits for the token"
    );
    let again = read_in(&phone.does(Event::Renewed(true))).expect("once more");
    let end = Private(Err(ApprovalError::RenewToken));
    assert!(
        phone
            .does(Event::Read(again, end, Box::new(Ok(None))))
            .is_empty(),
        "not a second time"
    );
    assert_eq!(phone.devices.section().check, Check::Failed);

    // Later it's a new matter.
    assert_eq!(phone.reads(Err(ApprovalError::RenewToken)), [Action::Renew]);
    // Without a new token there's no use in asking.
    assert!(phone.does(Event::Renewed(false)).is_empty());
    assert_eq!(phone.devices.section().check, Check::Failed);
}

#[test]
fn a_renewal_or_a_reading_without_an_end_is_a_failure() {
    let mut phone = quiet();
    phone.reads(Err(ApprovalError::RenewToken));
    assert!(phone.passes(3 * MINUTE).is_empty());
    assert_eq!(phone.devices.section().check, Check::Failed);

    let number = phone.begins_reading();
    phone.passes(3 * MINUTE);
    assert_eq!(phone.devices.section().check, Check::Failed);
    phone.does(Event::Read(number, nothing(), Box::new(Ok(None))));
    assert!(!phone.devices.section().nothing_waits, "it comes too late");
}

#[test]
fn a_card_whose_time_has_come_is_read_once() {
    let mut phone = Phone::ready(&[joins(1, 1)]);
    phone.opens(device_id(1));
    let silence = phone.page().silence.unwrap();
    assert_eq!((silence.then, silence.is_due), (Then::Joins, false));
    let left = silence.at - phone.now.real;
    let actions = phone.passes(left);
    assert_eq!(read_in(&actions), None);
    assert!(
        phone.page().silence.unwrap().is_due,
        "the line changes by itself"
    );
    let actions = phone.passes(SECOND);
    let number = read_in(&actions).expect("a second after its time");
    // The account may take longer, or the phone's clock is wrong. Then the card stays, and nothing runs in a circle.
    phone.does(Event::Read(
        number,
        Private(Ok(listed(&[joins(1, 1)]))),
        Box::new(Ok(None)),
    ));
    assert!(phone.passes(HOUR).is_empty());
    assert_eq!(phone.state(), State::Waiting);

    // A new time is another matter.
    let later = with(joins(1, 1), |row| {
        row["activate_after_ms"] = json!((phone.now.real + HOUR).to_string());
    });
    phone.reads(Ok(listed(&[later])));
    assert!(read_in(&phone.passes(2 * HOUR)).is_some());
}

/// The phone's clock runs an hour behind, and has a time that is long over by the account's.
#[test]
fn a_wrong_clock_changes_no_answer() {
    let mut phone = Phone::ready(&[joins(1, 1)]);
    phone.now.real += 72 * HOUR;
    phone.opens(device_id(1));
    let page = phone.page();
    assert!(page.silence.unwrap().is_due);
    assert!(
        page.no && page.yes == Yes::Offered,
        "only the account knows whether it's over"
    );
}

#[test]
fn a_card_that_leaves_the_lists_ends_on_its_page() {
    let mut phone = Phone::ready(&[joins(1, 1), joins(2, 2)]);
    phone.opens(device_id(1));
    phone.reads(Ok(listed(&[joins(2, 2)])));
    assert_eq!(ended(&phone.page()), Ended::Elsewhere(None));
    assert_eq!(count(&phone), 1, "its row is gone");
    phone.does(Event::Close);
    assert!(phone.devices.page().is_none());
}

#[test]
fn what_cant_be_read_has_a_row_and_no_answer() {
    let broken = with(joins(1, 1), |row| {
        row["fingerprint"] = json!("11".repeat(32))
    });
    let nameless = with(removal(2, 2), |row| row["removal_id"] = json!(7));
    let mut phone = Phone::ready(&[broken.clone(), nameless]);
    let section = phone.devices.section();
    let rows = [
        Row::Unreadable {
            kind: Kind::Removal,
            id: None,
        },
        Row::Unreadable {
            kind: Kind::Device,
            id: Some(device_id(1).id),
        },
    ];
    assert_eq!(section.rows, rows);
    assert_eq!((section.count, section.nothing_waits), (2, false));
    phone.does(Event::Open(device_id(1)));
    assert!(phone.devices.page().is_none());

    // A card that was readable before, and whose page is open.
    let mut phone = Phone::ready(&[joins(1, 1)]);
    phone.opens(device_id(1));
    phone.reads(Ok(listed(&[broken])));
    let page = phone.page();
    assert_eq!(
        (page.state, page.no, page.yes),
        (State::Unreadable, false, Yes::Over)
    );
    phone.reads(Ok(listed(&[joins(1, 1)])));
    assert_eq!(phone.state(), State::Waiting);
    phone.reads(Ok(listed(&[])));
    assert_eq!(ended(&phone.page()), Ended::Elsewhere(None));
}

/// Two requests under one id can't be told apart by the person, so only the first can be answered, and the other is shown.
#[test]
fn two_requests_under_one_id() {
    let phone = Phone::ready(&[joins(1, 1), pair_joins(1, 2)]);
    let rows = phone.devices.section().rows;
    assert!(
        matches!(&rows[..], [Row::Card(first), Row::Unreadable { id: Some(id), .. }]
            if first.id == device_id(1) && *id == first.id.id)
    );
}

#[test]
fn what_takes_something_away_comes_first() {
    let later = with(removal(9, 3), |row| {
        row["created_at_ms"] = json!("1900000000001")
    });
    let phone = Phone::ready(&[joins(1, 1), later, joins(2, 2), removal(5, 2)]);
    let ids: Vec<_> = (phone.devices.section().rows.into_iter())
        .map(|row| match row {
            Row::Card(row) => row.id,
            other => panic!("{other:?}"),
        })
        .collect();
    let expected = [removal_id(5), removal_id(9), device_id(1), device_id(2)];
    assert_eq!(ids, expected);
}

#[test]
fn a_replaced_device_has_its_name_from_the_accounts_list() {
    let (fingerprint, _) = fed_core::rdv::approval_wire::fingerprint_code(
        "rendezvous",
        &x25519(8),
        crate::support::ED,
        Some(&x25519(8)),
    )
    .unwrap();
    let row = with(joins(1, 1), |row| {
        row["predecessor"] = json!({
            "device_id": x25519(8), "approval_generation": "2", "approval_fingerprint": fingerprint,
        });
    });
    let mut phone = Phone::ready(&[row]);
    let name = |page: &phone_devices::Page| page.replaces.clone().unwrap().name;
    assert_eq!(name(&phone.opens(device_id(1))), None);
    phone.does(Event::Names(vec![
        named(7, "Another one"),
        named(8, "Old phone"),
    ]));
    assert_eq!(name(&phone.page()).as_deref(), Some("Old phone"));
    // The same id with another key is another device, and lends no name.
    let mut other = named(8, "Not it");
    other.ed25519_hex = crate::support::OTHER_ED.to_owned();
    phone.does(Event::Names(vec![other]));
    assert_eq!(name(&phone.page()), None);
}

#[test]
fn a_list_with_an_old_version_brings_no_ended_card_back() {
    let row = removal(1, 1);
    let mut phone = Phone::with_card(&row);
    phone.opens(removal_id(1));
    let call = phone.says_no();
    phone.signs(call);
    phone.ends(call, Ok(decided(&card(row.clone()), "cancelled")));
    assert_eq!(ended(&phone.page()), Ended::ByThisPhone(How::Kept));
    phone.reads(Ok(listed(&[version(row, 1)])));
    assert_eq!(count(&phone), 0);
}

/// After its own time a card can have ended by itself, so nobody is said to have answered it.
#[test]
fn a_card_that_ends_after_its_time_names_nobody() {
    let mut phone = Phone::ready(&[joins(1, 1)]);
    phone.opens(device_id(1));
    phone.passes(49 * HOUR);
    phone.reads(Ok(listed(&[])));
    assert_eq!(ended(&phone.page()), Ended::Over(None));

    // Nobody but a person cancels it, whatever the time.
    let mut phone = Phone::ready(&[joins(1, 1)]);
    phone.opens(device_id(1));
    phone.passes(49 * HOUR);
    phone.does(Event::Notice(crate::notices::over(
        3,
        &device_id(1),
        "cancelled",
        2,
    )));
    phone.reads(Ok(listed(&[])));
    let expected = Ended::Elsewhere(Some(How::NotJoined));
    assert_eq!(ended(&phone.page()), expected);
}

/// The account holds the request: its time passes, and nothing happens.
#[test]
fn a_held_card_outlives_its_time() {
    let held = with(joins(1, 1), |row| {
        row["automatic_hold"] = json!("security_email_unavailable");
    });
    let mut phone = Phone::with_card(&held);
    phone.opens(device_id(1));
    let silence = phone.page().silence.unwrap();
    assert!(silence.is_earliest && !silence.is_due);
    phone.passes(50 * HOUR);
    phone.reads(Ok(listed(&[held])));
    let later = phone.page().silence.unwrap();
    assert!(later.is_earliest && later.is_due);
    assert_eq!(
        later.at, silence.at,
        "the time stays a time and runs nowhere"
    );
    assert_eq!(phone.state(), State::Waiting);
}
