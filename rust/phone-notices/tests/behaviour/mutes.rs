//! The mutes: which notices can be muted, what they are called, and taking one back.

use phone_notices::{Full, Who};

use crate::support::*;

fn mute(id: i64, more: Value) -> Value {
    let its = json!({"muteId": id, "senderKind": "agent", "senderId": "moss", "senderName": "Moss", "until": null});
    with(its, more)
}

fn with_mutes(rows: &[Value], mutes: &[Value]) -> Value {
    with(page(rows, None), json!({ "mutes": mutes }))
}

fn full(phone: &mut Phone, id: i64) -> Full {
    phone.does(Does::Open(one(0, id)));
    match phone.page().open {
        Some(Opened::Here(full)) => Full::clone(&full),
        other => panic!("it's open: {other:?}"),
    }
}

/// Of what can be muted: the kind with its name, and the sender.
type Can = Option<(Option<Option<&'static str>>, bool)>;

#[test]
fn a_notice_can_be_muted_by_its_kind_and_by_its_sender_if_it_has_one() {
    let table: [(Value, Can); 6] = [
        (json!({}), Some((None, true))),
        (
            json!({"key": "exec:task:1", "prefixLabel": "stuck work"}),
            Some((Some(Some("stuck work")), true)),
        ),
        (json!({"key": "daily"}), Some((Some(None), true))),
        (
            json!({"senderKind": "system", "key": "exec:1"}),
            Some((Some(None), false)),
        ),
        (json!({"senderKind": "flow"}), None),
        (
            json!({"senderKind": "module", "key": ""}),
            Some((None, true)),
        ),
    ];
    for (more, can) in table {
        let mut phone = Phone::with_pages(&[page(&[with(notice(1), more.clone())], None)]);
        let its = full(&mut phone, 1).mute.map(|mute| {
            let kind = mute
                .kind
                .map(|kind| kind.label.map(|label| label.to_string()));
            (kind, mute.sender)
        });
        let can = can.map(|(kind, sender)| (kind.map(|label| label.map(str::to_owned)), sender));
        assert_eq!(its, can, "{more}");
    }
}

#[test]
fn a_mute_is_owed_and_a_refusal_says_why() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None)]);
    phone.does(Does::Mute {
        notice: one(0, 1),
        scope: MuteScope::Sender,
        time: MuteTime::Week,
    });
    let what = Owed::NoticeMuted {
        notice: 1,
        scope: MuteScope::Sender,
        time: MuteTime::Week,
    };
    assert_eq!(phone.owed, [(key(0), what.clone())]);
    phone.is_refused(1, 0, what, "notice.mute_invalid");
    assert_eq!(phone.page().told, Some(Told::NotMuted));
    assert_eq!(phone.rows(), [(0, 1)]);
}

#[test]
fn a_mute_without_a_name_takes_that_of_a_notice_like_it() {
    let labelled = json!({"key": "exec:1", "prefixLabel": "stuck work"});
    let rows = [with(notice(1), labelled)];
    let mutes = [
        mute(1, json!({"prefix": "exec"})),
        mute(2, json!({"prefix": "exec", "senderId": "ivy"})),
        mute(3, json!({"prefix": "daily"})),
        mute(4, json!({"prefix": "exec", "prefixLabel": "work"})),
        mute(5, json!({})),
        // A kind that can't be read is never taken for all of the sender.
        mute(6, json!({"prefix": 7})),
    ];
    let mut phone = Phone::with_pages(&[with_mutes(&rows, &mutes)]);
    let labels = |phone: &Phone| -> Vec<Option<Option<String>>> {
        let page = phone.page();
        let labels = page.muted.iter().map(|its| {
            let kind = its.kind.as_ref();
            kind.map(|kind| kind.label.as_deref().map(str::to_owned))
        });
        labels.collect()
    };
    let named = |name: &str| Some(Some(name.to_owned()));
    let unnamed = Some(None);
    let expected = [
        named("stuck work"),
        unnamed.clone(),
        unnamed.clone(),
        named("work"),
        None,
        unnamed.clone(),
    ];
    assert_eq!(labels(&phone), expected);
    // The person's own name of the Fonso counts.
    phone
        .notices
        .set_names([("moss".into(), "Mossy".into())].into());
    let page = phone.page();
    for who in [&page.muted[0].who, &page.rows[0].who] {
        assert!(matches!(who, Who::Fonso { name, .. } if &**name == "Mossy"));
    }
}

/// The key is the same at both computers.
fn unmutes(phone: &mut Phone) -> UnmuteId {
    let key = MuteKey {
        computer: key(0),
        id: 1,
    };
    phone.does(Does::Unmute(key.clone()));
    phone.does(Does::Unmute(key));
    assert_eq!(phone.unmutes.len(), 1, "it goes once");
    let (id, computer, mute) = phone.unmutes.remove(0);
    assert_eq!((computer, mute), (crate::support::key(0), 1));
    let page = phone.page();
    let ending: Vec<bool> = page.muted.iter().map(|its| its.is_ending).collect();
    assert_eq!(ending, [true, false]);
    id
}

fn with_two() -> Phone {
    let its = with_mutes(&[], &[mute(1, json!({}))]);
    Phone::with_pages(&[its.clone(), its])
}

#[test]
fn a_mute_is_gone_when_its_computer_says_so() {
    for end in [End::Done, End::NotKnown] {
        let mut phone = with_two();
        let id = unmutes(&mut phone);
        phone.notices.unmuted(id, end, phone.now);
        phone.goes_on();
        // A frame can have left before the end.
        phone.is_told(0, &with_mutes(&[], &[mute(1, json!({}))]));
        assert!(phone.page().muted[0].is_ending);
        // The question that has left before that frame says nothing either, so there's another one.
        phone.reads(0, &with_mutes(&[], &[mute(1, json!({}))]));
        assert!(phone.page().muted[0].is_ending);
        phone.reads(0, &with_mutes(&[], &[]));
        let page = phone.page();
        assert_eq!((page.muted.len(), page.told), (1, None), "{end:?}");
    }
}

#[test]
fn an_unmute_that_was_not_done_can_be_tapped_again() {
    let studio = || {
        Some(Told::NotSent {
            computer: computer(0, None).name,
        })
    };
    let table = [
        (End::NotSent, studio()),
        (End::Refused, Some(Told::NotChanged)),
        // The list that is read then still has it.
        (End::NotKnown, Some(Told::NotChanged)),
    ];
    for (end, told) in table {
        let mut phone = with_two();
        let id = unmutes(&mut phone);
        phone.notices.unmuted(id, end, phone.now);
        phone.goes_on();
        phone.reads(0, &with_mutes(&[], &[mute(1, json!({}))]));
        assert_eq!(phone.page().told, told, "{end:?}");
        assert!(!phone.page().muted[0].is_ending);
        unmutes(&mut phone);
    }
}
