//! The account's notices: a hint to read, and their receipts.

use cortexkit_fed_client::approvals::Card;
use fed_core::rdv::{
    AccountDeletionPending, AccountDeletionResolved, DecimalString, DeviceApprovalPending,
    DeviceApprovalResolved, DeviceMergePending, DeviceMergeResolved, DeviceRemovalPending,
    DeviceRemovalResolved, SignedPayload,
};
use phone_devices::{
    Action, CardId, DeletionView, Ended, Event, How, Kind, Mark, Member, Notice, State,
};

use crate::support::{
    MINUTE, OWN, Phone, card, device_id, ended, joins, link_id, linked, listed, read_in, removal,
    removal_id, rotation, ulid,
};

fn sequence() -> DecimalString {
    DecimalString::from(7_u64)
}

fn notice_of(payload: &SignedPayload) -> Notice {
    Notice::read(payload).expect("it's one of ours")
}

/// Says that a card waits.
fn waits(id: u64, of: &Card) -> Notice {
    notice_of(&match of {
        Card::Device(device) => SignedPayload::DeviceApprovalPending(
            DeviceApprovalPending::new(ulid(id), sequence(), device.view().clone()).unwrap(),
        ),
        Card::Removal(removal) => SignedPayload::DeviceRemovalPending(
            DeviceRemovalPending::new(ulid(id), sequence(), removal.view().clone()).unwrap(),
        ),
        Card::Link(link) => SignedPayload::DeviceMergePending(
            DeviceMergePending::new(ulid(id), sequence(), link.view().clone()).unwrap(),
        ),
    })
}

/// Says that the account is going to be deleted.
pub fn deletes(id: u64, view: &DeletionView) -> Notice {
    let notice = AccountDeletionPending::new(ulid(id), sequence(), view.clone());
    notice_of(&SignedPayload::AccountDeletionPending(notice.unwrap()))
}

/// Says that a card has ended.
pub fn over(id: u64, card: &CardId, state: &str, version: u64) -> Notice {
    let (id, of, state) = (ulid(id), card.id.clone(), state.to_owned());
    let version = version.to_string();
    notice_of(&match card.kind {
        Kind::Device => SignedPayload::DeviceApprovalResolved(
            DeviceApprovalResolved::new(id, sequence(), of, state, version).unwrap(),
        ),
        Kind::Removal => SignedPayload::DeviceRemovalResolved(
            DeviceRemovalResolved::new(id, sequence(), of, state, version).unwrap(),
        ),
        Kind::Link => SignedPayload::DeviceMergeResolved(
            DeviceMergeResolved::new(id, sequence(), of, state, version).unwrap(),
        ),
        Kind::Deletion => SignedPayload::AccountDeletionResolved(
            AccountDeletionResolved::new(id, sequence(), of, state, version).unwrap(),
        ),
    })
}

fn mark(id: u64, version: u64) -> Mark {
    Mark {
        notice_id: ulid(id),
        version,
    }
}

fn quiet() -> Phone {
    let mut phone = Phone::ready(&[]);
    phone.passes(MINUTE);
    phone
}

#[test]
fn a_notice_is_confirmed_and_then_read_for() {
    for row in [joins(1, 1), removal(1, 1), linked(1)] {
        let mut phone = quiet();
        let actions = phone.does(Event::Notice(waits(3, &card(row.clone()))));
        assert!(
            matches!(&actions[..], [Action::Confirm(of), Action::Read(_)] if *of == mark(3, 1)),
            "first the receipt, then the lists: {actions:?}"
        );
        // It makes no card. Only the lists do.
        assert_eq!(phone.devices.section().count, 0);
        assert!(!phone.devices.section().nothing_waits);
        phone.reads(Ok(listed(&[row])));
        assert_eq!(phone.devices.section().count, 1);
    }
}

#[test]
fn the_same_notice_again_is_confirmed_and_is_no_news() {
    let mut phone = quiet();
    let its = card(crate::support::version(joins(1, 1), 3));
    phone.does(Event::Notice(waits(3, &its)));
    phone.reads(Ok(listed(&[])));
    phone.passes(MINUTE);
    let again = [Action::Confirm(mark(3, 3))];
    assert_eq!(phone.does(Event::Notice(waits(3, &its))), again);
    // A lower version was only slow.
    let older = waits(3, &card(joins(1, 1)));
    assert_eq!(
        phone.does(Event::Notice(older)),
        [Action::Confirm(mark(3, 1))]
    );
    // A higher one says that something has changed.
    let actions = phone.does(Event::Notice(over(3, &device_id(1), "active", 4)));
    assert_eq!(actions[0], Action::Confirm(mark(3, 4)));
    assert!(read_in(&actions).is_some());
}

#[test]
fn what_an_earlier_run_has_seen_is_no_news_either() {
    let mut phone = Phone::new();
    phone.does(Event::SignedIn(Member {
        own_device: OWN.to_owned(),
        registration: None,
        seen: vec![mark(3, 2), mark(3, 5), mark(3, 4)],
        deletion: None,
    }));
    phone.does(Event::Front);
    phone.reads(Ok(listed(&[])));
    phone.passes(MINUTE);
    let actions = phone.does(Event::Notice(over(3, &device_id(1), "active", 5)));
    assert_eq!(actions, [Action::Confirm(mark(3, 5))]);
}

/// A notice takes no card away. It only knows how one has ended when the lists say that it has.
#[test]
fn the_end_in_a_notice_is_only_a_word() {
    let table = [
        (joins(1, 1), device_id(1), "active", How::Joined),
        (joins(1, 1), device_id(1), "cancelled", How::NotJoined),
        (removal(1, 1), removal_id(1), "retiring", How::Removed),
        (removal(1, 1), removal_id(1), "removed", How::RemovedForGood),
        (removal(1, 1), removal_id(1), "superseded", How::Superseded),
        (rotation(1, 1), removal_id(1), "rotated", How::TokenReplaced),
        (linked(1), link_id(1), "cancelled", How::LinkStopped),
        (linked(1), link_id(1), "closing", How::Linked),
        (linked(1), link_id(1), "merged", How::Linked),
    ];
    for (row, id, state, how) in table {
        let (gone, unsaid) = if matches!(how, How::Superseded | How::Linked) {
            // Nobody has answered this one.
            (Ended::Over(Some(how)), Ended::Elsewhere(None))
        } else {
            (Ended::Elsewhere(Some(how)), Ended::Elsewhere(None))
        };
        // The notice first.
        let mut phone = Phone::with_card(&row);
        phone.opens(id.clone());
        phone.does(Event::Notice(over(3, &id, state, 2)));
        assert_eq!(phone.state(), State::Waiting);
        assert_eq!(phone.devices.section().count, 1);
        phone.reads(Ok(listed(&[])));
        assert_eq!(ended(&phone.page()), gone);

        // The lists first.
        let mut phone = Phone::ready(&[row]);
        phone.opens(id.clone());
        phone.reads(Ok(listed(&[])));
        assert_eq!(ended(&phone.page()), unsaid);
        phone.does(Event::Notice(over(3, &id, state, 2)));
        assert_eq!(ended(&phone.page()), gone);
    }
}
