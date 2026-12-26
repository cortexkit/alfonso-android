//! An open room for whoever changes it: who is in it, what waits there, and when it's read once more.

use phone_rooms::{
    Fault, HubTrouble, MakingState, PendingChange, Room, RoomFacts, RoomState, Rsvp,
};

use crate::support::*;

fn sample(name: &str) -> Value {
    let path = format!("{}/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read(path).expect("a sample");
    let mut file: Value = serde_json::from_slice(&text).expect("JSON");
    match file.get_mut("reply") {
        Some(reply) => reply.take(),
        None => file,
    }
}

/// A room that has read this answer.
fn read(answer: &Value) -> Room {
    let head = answer["snapshot"]["headSeq"].as_u64().expect("a head");
    let mut room = Room::open(1, "rm".into(), key("mac"), None, list(head));
    let ask = room.next_read().expect("a question");
    assert_eq!(room.answer(ask.ticket, &bytes(answer)), Ok(true));
    room
}

#[test]
fn the_members_come_with_their_part_their_answer_and_whether_they_are_there() {
    let whole = read(&sample(
        "rooms-operator-v1/invite/remote-member-seated.json",
    ))
    .as_a_whole();
    let members = whole.members.expect("the members");
    let [you, scout] = &members[..] else {
        panic!("{members:?}");
    };
    assert!(you.is_you && you.is_present && !you.is_chair);
    assert_eq!(you.fonso, None);
    assert!(!scout.is_you && scout.is_present);
    assert_eq!(scout.name.as_deref(), Some("Scout"));
    assert!(scout.fonso.is_some());
    assert!(whole.may_leave);

    // The chair of a meeting that nobody has entered. The person isn't in it.
    let whole = read(&sample("rooms-operator-v1/meeting-read.json")).as_a_whole();
    let members = whole.members.expect("the members");
    assert!(members[0].is_chair && !members[0].is_present);
    assert!(!whole.may_leave);

    let mut asked = answer(1, &[post(1, "Ada", "Hi")]);
    for (at, word) in [(0, "accepted"), (1, "declined"), (2, "invited")] {
        asked["snapshot"]["members"][at]["rsvp"] = word.into();
    }
    let members = read(&asked).as_a_whole().members.expect("the members");
    let said: Vec<Rsvp> = members.iter().map(|member| member.rsvp).collect();
    let expected = [
        Rsvp::Accepted,
        Rsvp::Declined,
        Rsvp::Invited,
        Rsvp::Accepted,
    ];
    assert_eq!(said, expected);
}

/// Whoever has left is still a member, and only the second list says that they aren't there.
#[test]
fn a_person_who_has_left_cannot_leave_again() {
    let mut left = answer(1, &[post(1, "Ada", "Hi")]);
    left["snapshot"]["enteredMembers"] = json!([{"harness": "h", "sessionId": "ada"}]);
    let whole = read(&left).as_a_whole();
    let there: Vec<bool> = (whole.members.expect("the members").iter())
        .map(|member| member.is_present)
        .collect();
    assert_eq!(there, [true, false, false, false]);
    assert!(!whole.may_leave);
}

#[test]
fn what_waits_or_was_refused_is_the_last_word_of_the_computer() {
    let mut room = read(&sample(
        "rooms-operator-v1/lifecycle/read-lifecycle-rejected.json",
    ));
    let whole = room.as_a_whole();
    let [invite, leave] = &whole.pending[..] else {
        panic!("{:?}", whole.pending);
    };
    let refused = MakingState::Refused {
        reason: Some("terminal".into()),
    };
    assert_eq!((&invite.state, &leave.state), (&refused, &refused));
    assert_eq!(invite.send_id.as_deref(), Some("invite-refused"));
    assert_eq!(leave.what, PendingChange::Leave);
    let PendingChange::Invite { fonso, name } = &invite.what else {
        panic!("{invite:?}");
    };
    assert!(fonso.is_some());
    assert_eq!(name.as_deref(), Some("Scout"));
    assert_eq!(whole.state, RoomState::Adjourned);
    assert!(!whole.may_leave, "it has ended");

    // A notice names all that there is, too. A post isn't among them.
    let watch = room.watch().expect("a watch");
    let waits = json!([
        {"kind": "post", "state": "sending", "sendId": "p", "text": "Hi"},
        {"kind": "invite", "state": "sending", "sendId": "i", "waiting": "moving"},
    ]);
    let news = with(notice(&[]), json!({"pending": waits}));
    assert_eq!(room.notice(watch.ticket, &bytes(&news)), Ok(true));
    let pending = room.as_a_whole().pending;
    assert_eq!(pending.len(), 1);
    let waits_for = Some(HubTrouble::Moving);
    assert_eq!(pending[0].state, MakingState::OnItsWay { waits_for });
    assert_eq!(room.notice(watch.ticket, &bytes(&notice(&[]))), Ok(true));
    assert!(room.as_a_whole().pending.is_empty());
}

/// Before anybody has said who is in it, nobody may take the empty list for an empty room.
#[test]
fn the_members_are_unknown_until_all_of_them_were_named() {
    let room = Room::open(1, "rm".into(), key("mac"), None, list(3));
    let whole = room.as_a_whole();
    assert_eq!((whole.members, whole.may_leave), (None, false));
}

#[test]
fn only_an_answer_that_was_asked_for_afterwards_counts_as_a_new_look() {
    let log = [post(1, "Ada", "Hi")];
    let mut room = Room::open(1, "rm".into(), key("mac"), None, list(1));
    let early = room.next_read().expect("a question");
    room.look_again(1);
    let answer = bytes(&from(&log, 1, &early));
    assert_eq!(room.answer(early.ticket, &answer), Ok(true));
    assert_eq!(room.as_a_whole().looked, 0, "it was asked for before");

    let late = room.next_read().expect("one more question");
    room.failed(late.ticket);
    assert_eq!(room.as_a_whole().looked, 0);
    assert_eq!(read_all(&mut room, &log, 1), 1);
    assert_eq!(room.as_a_whole().looked, 1);
}

/// No event says that a room was repaired, and the watch goes on as if nothing had happened.
#[test]
fn another_word_of_the_list_has_the_room_read_once() {
    let row = |fault: Option<&str>| {
        let mut row = json!({"room": {"roomId": "rm", "mode": "channel", "state": "active"}});
        if let Some(fault) = fault {
            row["hubFault"] = fault.into();
        }
        RoomFacts::read(&bytes(&row)).expect("a row")
    };
    let log = [post(1, "Ada", "Hi")];
    let mut room = room_of(&log);
    room.row_says(&row(None));
    assert!(!room.needs_reading(), "it says the same");
    room.row_says(&row(Some("gapped")));
    let ask = room.next_read().expect("a question");
    let mut gapped = from(&log, 1, &ask);
    gapped["snapshot"]["room"]["hubFault"] = "gapped".into();
    assert_eq!(room.answer(ask.ticket, &bytes(&gapped)), Ok(true));
    assert_eq!(room.as_a_whole().fault, Some(Fault::Gapped));
    room.row_says(&row(None));
    assert_eq!(read_all(&mut room, &log, 1), 1);
    assert_eq!(room.as_a_whole().fault, None);

    // One that nobody has read yet is read anyway, and not once more for this.
    let mut new = Room::open(1, "rm".into(), key("mac"), None, list(1));
    new.row_says(&row(None));
    assert_eq!(read_all(&mut new, &log, 1), 1);
    new.row_says(&row(None));
    assert!(!new.needs_reading());

    // A list that never agrees with the room isn't asked about for ever.
    room.row_says(&row(Some("collided")));
    assert_eq!(read_all(&mut room, &log, 1), 1);
    room.row_says(&row(Some("collided")));
    assert!(!room.needs_reading());
}

#[test]
fn a_room_that_ends_is_read_once_more() {
    let mut room = room_of(&[post(1, "Ada", "Hi")]);
    let watch = room.watch().expect("a watch");
    let end = event(2, "adjourn", author("Ada"), json!({"reason": "manual"}));
    assert_eq!(room.notice(watch.ticket, &bytes(&notice(&[end]))), Ok(true));
    assert!(room.needs_reading());
}
