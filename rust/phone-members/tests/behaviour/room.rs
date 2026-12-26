//! The members of a room, and every change of it.

use std::sync::Arc;

use phone_changes::{Member, Tap};
use phone_members::*;
use phone_rooms::{Fault, MakingState, OpenRoom, PendingChange, RoomPending};

use crate::support::*;

const SOON: Millis = 10_000;

fn on_its_way(waits_for: Option<HubTrouble>) -> MakingState {
    MakingState::OnItsWay { waits_for }
}

fn refused_for(reason: &str) -> MakingState {
    MakingState::Refused {
        reason: Some(reason.into()),
    }
}

fn leave(state: MakingState) -> RoomPending {
    RoomPending {
        event: Some("ev-leave".into()),
        send_id: Some("send-leave".into()),
        what: PendingChange::Leave,
        state,
    }
}

fn looked(room: OpenRoom, looked: u64) -> OpenRoom {
    OpenRoom { looked, ..room }
}

#[test]
fn the_chair_stands_first_and_the_person_last() {
    let mut room = open_room(&["Moss", "Birch", "juniper"]);
    let mut members = room.members.expect("members").to_vec();
    members[0].is_chair = true;
    // An older computer names a member only by its session.
    members[2].fonso = None;
    members[2].name = None;
    members[1].rsvp = Rsvp::Invited;
    room.members = Some(members.into());
    let phone = Phone::in_a_room(room);
    assert_eq!(phone.names(), ["Moss", "Birch", "juniper", "You"]);
    assert_eq!(phone.remove_at("Moss"), Act::No, "nobody removes the chair");
    assert_eq!(phone.remove_at("juniper"), Act::Offered);
    let rows = phone.room().members.expect("the members");
    assert_eq!(rows[1].rsvp, Rsvp::Invited);
    assert_eq!(rows[3].remove, Act::No);
}

/// Neither the tap nor its answer changes who is in the room.
#[test]
fn a_removed_fonso_stays_until_the_room_has_said_it() {
    let mut phone = Phone::in_a_room(open_room(&["Moss", "Juniper"]));
    let _ = phone.does(Did::Look(Look::Members));
    let (id, computer, tap) = phone.taps(Did::Remove("juniper".into()));
    assert_eq!(computer.as_str(), STUDIO);
    let Tap::Remove(its) = tap else {
        panic!("{tap:?}");
    };
    assert_eq!(
        (its.room.as_str(), its.member),
        (ROOM, Member::Id("juniper".into()))
    );
    assert_eq!(phone.remove_at("juniper"), Act::UnderWay);
    assert_eq!(phone.remove_at("Moss"), Act::No, "one at a time");
    assert_eq!(phone.does(Did::Remove("moss".into())), []);
    assert_eq!(phone.does(Did::Remove("juniper".into())), []);

    phone.ends(id, End::Answer(receipt("committed").as_bytes()));
    assert_eq!(phone.note(), Some((Deed::Remove, How::Done)));
    assert_eq!(phone.names(), ["juniper", "Moss", "You"]);
    phone.has(open_room(&["Moss"]));
    assert_eq!(phone.names(), ["Moss", "You"]);
    assert_eq!(phone.note(), Some((Deed::Remove, How::Done)));
    assert_eq!(phone.remove_at("Moss"), Act::Offered);
    phone.waits(SOON);
    assert_eq!(phone.note(), Some((Deed::Remove, How::Done)));

    // The room never says it. After ten seconds the page shows what is so.
    let (id, ..) = phone.taps(Did::Remove("moss".into()));
    phone.ends(id, End::Answer(receipt("committed").as_bytes()));
    phone.waits(SOON - 1);
    assert_eq!(phone.note(), Some((Deed::Remove, How::Done)));
    phone.waits(1);
    assert_eq!(phone.note(), None);
    assert_eq!(phone.remove_at("Moss"), Act::Offered);
}

/// Removing somebody twice, leaving twice, ending a room that has ended: each ends with the sentence that is true. The computers say it
/// as a refusal or in a receipt.
#[test]
fn what_is_so_already_is_no_mistake() {
    let twice = [
        (
            Did::Remove("juniper".into()),
            "unknown_member",
            How::Already,
        ),
        (Did::Leave, "unknown_member", How::Done),
        (Did::End, "terminal", How::Already),
        (Did::Invite("moss".into()), "already_exists", How::Already),
    ];
    for (did, code, how) in twice {
        let body = rejected(code, "ev-9");
        for end in [refused(code), End::Answer(body.as_bytes())] {
            let mut phone = Phone::in_a_room(open_room(&["Juniper"]));
            let (id, ..) = phone.taps(did.clone());
            phone.ends(id, end);
            assert_eq!(
                phone.note().map(|note| note.1),
                Some(how),
                "{did:?}, {end:?}"
            );
            assert_eq!(phone.members.wake_at(), None);
        }
    }
}

#[test]
fn a_refusal_says_why() {
    let cases = [
        (Did::Invite("moss".into()), "forbidden", Refusal::NotAllowed),
        (Did::Invite("moss".into()), "terminal", Refusal::HasEnded),
        (
            Did::Invite("moss".into()),
            "name_unknown",
            Refusal::NotKnownThere,
        ),
        (
            Did::Remove("juniper".into()),
            "forbidden",
            Refusal::NotAllowed,
        ),
        (Did::Leave, "terminal", Refusal::HasEnded),
        (Did::Leave, "invalid_state", Refusal::RoomCannot),
        (Did::End, "storage_error", Refusal::Other),
    ];
    for (did, code, why) in cases {
        let mut phone = Phone::in_a_room(open_room(&["Juniper"]));
        let (id, ..) = phone.taps(did.clone());
        phone.ends(id, refused(code));
        assert_eq!(
            phone.note().map(|note| note.1),
            Some(How::Refused(why)),
            "{did:?}"
        );
    }
    // Nothing has left, so there's nothing to read either.
    let mut phone = Phone::in_a_room(open_room(&["Juniper"]));
    let (id, ..) = phone.taps(Did::Leave);
    assert_eq!(phone.hears(Event::Ended(id, End::NotSent)), []);
    let not_sent = How::Refused(Refusal::NotSent);
    assert_eq!(phone.note(), Some((Deed::Leave, not_sent)));
    assert_eq!(phone.room().leave, Act::Offered);
}

#[test]
fn an_invitation_leads_back_and_is_only_done_when_the_room_has_it() {
    let mut phone = Phone::in_a_room(open_room(&["Moss"]));
    let _ = phone.does(Did::Look(Look::Invite));
    let _ = phone.does(Did::Search("i".into()));
    let names = |page: &RoomPage| {
        let all = page.candidates.iter().map(|its| its.name.to_string());
        all.collect::<Vec<_>>()
    };
    assert_eq!(names(&phone.room()), ["Birch", "juniper"]);
    let (id, _, tap) = phone.taps(Did::Invite("juniper".into()));
    let Tap::Invite(its) = tap else {
        panic!("{tap:?}");
    };
    assert_eq!(its.member, Member::Id("juniper".into()));
    let page = phone.room();
    assert_eq!((page.look, page.inviting.len()), (Look::Members, 1));
    // Nobody can invite the same one twice.
    let _ = phone.does(Did::Look(Look::Invite));
    assert_eq!(names(&phone.room()), ["Alder", "Birch"]);
    assert_eq!(phone.does(Did::Invite("juniper".into())), []);
    let _ = phone.does(Did::Look(Look::Members));

    // The hub hasn't said yes. The room lists it, and nobody says "added".
    phone.ends(id, End::Answer(receipt("sending").as_bytes()));
    assert_eq!(phone.note(), None);
    let waits = Some(HubTrouble::Unreachable);
    phone.has(OpenRoom {
        pending: Arc::new([invite("Juniper", on_its_way(waits))]),
        ..open_room(&["Moss"])
    });
    let page = phone.room();
    let [inviting] = &page.inviting[..] else {
        panic!("{:?}", page.inviting);
    };
    assert_eq!(
        inviting.whom.name.as_deref(),
        Some("juniper"),
        "the phone's name"
    );
    assert_eq!(inviting.waits_for, waits);

    phone.has(open_room(&["Moss", "Juniper"]));
    assert_eq!(phone.note(), Some((Deed::Invite, How::Done)));
    assert_eq!(phone.room().inviting, []);
    // The next look into the sheet begins without it.
    let _ = phone.does(Did::Look(Look::Nothing));
    assert_eq!(phone.note(), None);
}

/// The receipt is there before the room has anything new, and after ten seconds nobody waits for it any more. The room goes on listing it.
#[test]
fn an_invitation_that_waits_for_the_hub_stands_there_for_as_long_as_the_room_lists_it() {
    let mut phone = Phone::in_a_room(open_room(&["Moss"]));
    let (id, ..) = phone.taps(Did::Invite("birch".into()));
    phone.ends(id, End::Answer(receipt("sending").as_bytes()));
    phone.waits(SOON - 1);
    assert_eq!(phone.room().inviting.len(), 1);
    let waits = OpenRoom {
        pending: Arc::new([invite("Birch", on_its_way(None))]),
        ..open_room(&["Moss"])
    };
    phone.has(waits);
    phone.waits(60_000);
    assert_eq!(phone.room().inviting.len(), 1);
    phone.has(open_room(&["Moss"]));
    assert_eq!(phone.room().inviting, []);
    assert_eq!(phone.note(), None, "nobody came");
}

#[test]
fn what_was_refused_is_said_once_and_can_be_put_away() {
    let mut phone = Phone::in_a_room(open_room(&["Moss"]));
    let (id, ..) = phone.taps(Did::Invite("birch".into()));
    let body = rejected("terminal", "ev-Birch");
    phone.ends(id, End::Answer(body.as_bytes()));
    let why = How::Refused(Refusal::HasEnded);
    assert_eq!(phone.note(), Some((Deed::Invite, why)));
    let listed = OpenRoom {
        pending: Arc::new([
            invite("Birch", refused_for("terminal")),
            leave(refused_for("forbidden")),
            // They were out of it already, and that's what they wanted.
            leave(refused_for("unknown_member")),
            // And this one has come another way.
            invite("Moss", refused_for("already_exists")),
        ]),
        ..open_room(&["Moss"])
    };
    phone.has(listed.clone());
    assert_eq!(phone.note(), None, "the room says it itself now");
    let refused = phone.room().refused;
    let [birch, left] = &refused[..] else {
        panic!("{refused:?}");
    };
    assert_eq!((birch.deed, birch.why), (Deed::Invite, Refusal::HasEnded));
    assert_eq!((left.deed, left.why), (Deed::Leave, Refusal::NotAllowed));

    let send_id: Arc<str> = "send-Birch".into();
    let dismiss = || Did::Dismiss(send_id.clone());
    let order = Order::Dismiss {
        computer: STUDIO.into(),
        room: ROOM.into(),
        send_id: send_id.clone(),
    };
    assert_eq!(phone.does(dismiss()), [order]);
    assert_eq!(phone.room().refused.len(), 1);
    assert_eq!(phone.does(dismiss()), [], "once is enough");
    // The computer still lists it until it has heard it.
    phone.has(looked(listed, 7));
    assert_eq!(phone.room().refused.len(), 1);
    assert_eq!(phone.does(Did::Dismiss("send-nobody".into())), []);
}

/// The hub isn't there, so nobody says "You left the room.".
#[test]
fn leaving_and_ending_are_said_when_they_are_so() {
    let mut phone = Phone::in_a_room(open_room(&["Moss"]));
    let (id, ..) = phone.taps(Did::Leave);
    assert_eq!(phone.room().leave, Act::UnderWay);
    phone.ends(id, End::Answer(receipt("sending").as_bytes()));
    assert_eq!((phone.note(), phone.room().leave), (None, Act::UnderWay));
    phone.has(OpenRoom {
        pending: Arc::new([leave(on_its_way(None))]),
        ..open_room(&["Moss"])
    });
    phone.waits(SOON);
    assert_eq!(phone.room().leave, Act::UnderWay, "the room says so");
    let mut left = open_room(&["Moss"]);
    let mut members = left.members.expect("members").to_vec();
    members[1].is_present = false;
    (left.members, left.may_leave) = (Some(members.into()), false);
    phone.has(left);
    assert_eq!(phone.room().leave, Act::No);
    assert_eq!(phone.names(), ["Moss", "You"], "they can still read it");

    let mut phone = Phone::in_a_room(open_room(&["Moss"]));
    let (id, _, tap) = phone.taps(Did::End);
    assert!(matches!(tap, Tap::EndRoom(_)));
    phone.ends(id, End::Answer(receipt("sending").as_bytes()));
    assert_eq!(phone.note(), None);
    phone.has(OpenRoom {
        state: RoomState::Adjourned,
        may_leave: false,
        ..open_room(&["Moss"])
    });
    assert_eq!(phone.note(), Some((Deed::End, How::Done)));
    let page = phone.room();
    assert_eq!(
        (page.end, page.leave, page.may_invite),
        (Act::No, Act::No, false)
    );
    assert_eq!(phone.remove_at("Moss"), Act::No);
}

/// It goes with the next word of the room, whichever way it was. The room is read once more for that, and a word from before says nothing.
#[test]
fn not_known_goes_with_the_next_word_of_the_room() {
    let mut phone = Phone::in_a_room(open_room(&["Moss"]));
    let (id, ..) = phone.taps(Did::Remove("moss".into()));
    let mark = phone.ends(id, End::NotKnown);
    let not_known = Some((Deed::Remove, How::NotKnown));
    phone.waits(600_000);
    assert_eq!(phone.note(), not_known, "studio is silent");
    let _ = phone.does(Did::Look(Look::Members));
    assert_eq!(phone.note(), not_known);
    phone.has(looked(open_room(&["Moss", "Birch"]), mark - 1));
    assert_eq!(phone.note(), not_known);
    assert_eq!(phone.remove_at("Birch"), Act::No, "one at a time");
    phone.has(looked(open_room(&["Moss"]), mark));
    assert_eq!(phone.note(), None);
    assert_eq!(phone.remove_at("Moss"), Act::Offered);

    let (id, ..) = phone.taps(Did::Remove("moss".into()));
    let mark = phone.ends(id, End::Answer(b"{\"state\":\"new_word\"}"));
    assert_eq!(phone.note(), not_known);
    phone.has(looked(open_room(&[]), mark));
    assert_eq!(phone.note(), Some((Deed::Remove, How::Done)));

    // Whoever holds the room begins anew, and counts anew. So the room is asked for once more.
    let mut phone = Phone::in_a_room(open_room(&["Moss"]));
    let (id, ..) = phone.taps(Did::End);
    let mark = phone.ends(id, End::NotKnown);
    phone.around.room = None;
    assert_eq!(phone.looks_around(), []);
    let room = ROOM.into();
    assert_eq!(
        phone.has(open_room(&["Moss"])),
        [Order::Read { room, mark }]
    );
}

/// The computer that was asked isn't paired any more, and another one that has a copy goes on with the room. It says how the tap ended.
#[test]
fn another_computer_can_say_how_a_tap_has_ended() {
    let mut phone = Phone::in_a_room(open_room(&["Moss"]));
    let (id, ..) = phone.taps(Did::End);
    let mark = phone.ends(id, End::NotKnown);
    phone.around.computers.remove(0);
    let elsewhere = OpenRoom {
        computer: LAPTOP.into(),
        ..open_room(&["Moss"])
    };
    assert_eq!(phone.has(elsewhere.clone()), []);
    assert_eq!(phone.note(), Some((Deed::End, How::NotKnown)));
    phone.has(looked(elsewhere, mark));
    assert_eq!(phone.note(), None);
    assert_eq!(phone.room().end, Act::Offered);
}

fn damaged() -> OpenRoom {
    OpenRoom {
        fault: Some(Fault::Gapped),
        ..open_room(&["Moss"])
    }
}

fn repairs(phone: &mut Phone) -> TapId {
    let orders = phone.does(Did::Repair);
    let [Order::Repair { id, params, .. }] = &orders[..] else {
        panic!("{orders:?}");
    };
    assert_eq!(params, r#"{"roomId":"rm_plan"}"#);
    assert_eq!(phone.room().repair.act, Act::UnderWay);
    *id
}

#[test]
fn a_repair_says_how_it_went() {
    let mut phone = Phone::in_a_room(open_room(&["Moss"]));
    assert_eq!(phone.room().repair, Repair::default(), "a healthy room");
    assert_eq!(phone.does(Did::Repair), []);
    phone.has(damaged());
    let id = repairs(&mut phone);
    phone.ends(
        id,
        End::Answer(br#"{"outcome":"kept_local","roomId":"rm_plan"}"#),
    );
    let page = phone.room().repair;
    assert_eq!(page.ended, Some(RepairEnd::KeptLocal));
    phone.has(open_room(&["Moss"]));
    let page = phone.room().repair;
    assert_eq!(
        (page.act, page.ended),
        (Act::No, Some(RepairEnd::KeptLocal))
    );

    for (code, end) in [
        ("room_not_damaged", RepairEnd::NotNeeded),
        ("room_repair_in_progress", RepairEnd::AlreadyRunning),
        (
            "operator_route_required",
            RepairEnd::Refused(Refusal::Other),
        ),
    ] {
        let mut phone = Phone::in_a_room(damaged());
        let id = repairs(&mut phone);
        phone.ends(id, refused(code));
        assert_eq!(phone.room().repair.ended, Some(end));
    }
}

/// While a room is copied anew it can be gone, and it comes back with its fault until that is over.
#[test]
fn a_room_is_copied_until_a_reading_has_it_without_its_fault() {
    let mut phone = Phone::in_a_room(damaged());
    let id = repairs(&mut phone);
    let mark = phone.ends(
        id,
        End::Answer(br#"{"result":{"outcome":"rebuilding_copy","roomId":"rm_plan"}}"#),
    );
    let copies = Repair {
        act: Act::No,
        is_rebuilding: true,
        ended: None,
    };
    assert_eq!(phone.room().repair, copies);
    phone.waits(100_000);
    phone.has(looked(damaged(), mark));
    assert_eq!(phone.room().repair, copies);
    // The page was closed meanwhile. What is shown at first is an old word of the room.
    let _ = phone.hears(Event::Close);
    phone.around.room = None;
    let _ = phone.looks_around();
    let _ = phone.hears(Event::Open(Open::Room(ROOM.into())));
    assert_eq!(phone.room().repair, copies);
    let room = ROOM.into();
    assert_eq!(
        phone.has(open_room(&["Moss"])),
        [Order::Read { room, mark }]
    );
    assert_eq!(phone.room().repair, copies);
    phone.has(looked(open_room(&["Moss"]), mark));
    assert_eq!(phone.room().repair, Repair::default());
}

/// Its computer says nowhere that a copy has failed, and the person mustn't wait for it for ever.
#[test]
fn a_room_that_still_has_its_fault_after_a_while_can_be_repaired_again() {
    let copying = br#"{"outcome":"rebuilding_copy","roomId":"rm_plan"}"#;
    let mut phone = Phone::in_a_room(damaged());
    let id = repairs(&mut phone);
    let mark = phone.ends(id, End::Answer(copying));
    phone.has(looked(damaged(), mark));
    phone.waits(119_999);
    assert!(phone.room().repair.is_rebuilding);

    phone.now += 1;
    assert_eq!(phone.members.wake_at(), Some(phone.now));
    let orders = phone.hears(Event::Tick);
    let [Order::Read { mark, .. }] = orders[..] else {
        panic!("only a new reading says it: {orders:?}");
    };
    assert_eq!(phone.members.wake_at(), None);
    // An answer that was asked for earlier says nothing about it.
    phone.has(looked(damaged(), mark - 1));
    assert!(phone.room().repair.is_rebuilding);
    phone.has(looked(damaged(), mark));
    let page = phone.room().repair;
    assert_eq!((page.act, page.is_rebuilding), (Act::Offered, false));

    // The computer copies it all the same.
    let id = repairs(&mut phone);
    phone.ends(id, refused("room_repair_in_progress"));
    let page = phone.room().repair;
    assert_eq!(page.ended, Some(RepairEnd::AlreadyRunning));
}

/// The time goes on while the page is closed. The room is read when it opens again.
#[test]
fn a_copy_that_has_failed_behind_a_closed_page_is_found_when_it_opens() {
    let copying = br#"{"outcome":"rebuilding_copy","roomId":"rm_plan"}"#;
    let mut phone = Phone::in_a_room(damaged());
    let id = repairs(&mut phone);
    let mark = phone.ends(id, End::Answer(copying));
    let _ = phone.hears(Event::Close);
    phone.around.room = None;
    let _ = phone.looks_around();
    phone.waits(600_000);
    let _ = phone.hears(Event::Open(Open::Room(ROOM.into())));
    let orders = phone.has(looked(damaged(), mark));
    let [Order::Read { mark, .. }] = orders[..] else {
        panic!("the room is read once more: {orders:?}");
    };
    phone.has(looked(damaged(), mark));
    assert_eq!(phone.room().repair.act, Act::Offered);
}

#[test]
fn a_repair_whose_answer_was_lost_never_goes_again_by_itself() {
    let mut phone = Phone::in_a_room(damaged());
    let id = repairs(&mut phone);
    let mark = phone.ends(id, End::NotKnown);
    let mut later = Vec::new();
    phone.waits(3_600_000);
    later.extend(phone.looks_around());
    later.extend(phone.hears(Event::Tick));
    later.extend(phone.does(Did::Repair));
    assert_eq!(later, []);
    let page = phone.room().repair;
    assert_eq!(
        (page.act, page.ended),
        (Act::UnderWay, Some(RepairEnd::NotKnown))
    );
    // The room is still damaged. Now the person can decide again.
    later.extend(phone.has(looked(damaged(), mark)));
    assert_eq!(later, []);
    let page = phone.room().repair;
    assert_eq!((page.act, page.ended), (Act::Offered, None));

    // And when its page opens again, the room is read, and nothing else goes.
    let id = repairs(&mut phone);
    phone.ends(id, End::NotKnown);
    later.extend(phone.hears(Event::Close));
    later.extend(phone.hears(Event::Open(Open::Room(ROOM.into()))));
    assert_eq!(later, []);
    assert_eq!(phone.room().repair.act, Act::Offered);
}

#[test]
fn a_button_is_there_only_when_the_computer_and_the_room_let_it() {
    let mut phone = Phone::in_a_room(OpenRoom {
        fault: Some(Fault::Collided),
        ..open_room(&["Moss"])
    });
    let acts = |phone: &Phone| {
        let page = phone.room();
        let remove = phone.remove_at("Moss");
        (
            page.may_invite,
            remove,
            page.leave,
            page.end,
            page.repair.act,
        )
    };
    let all = (true, Act::Offered, Act::Offered, Act::Offered, Act::Offered);
    let none = (false, Act::No, Act::No, Act::No, Act::No);
    assert_eq!(acts(&phone), all);
    // The connection is gone for a moment. What the computer offers is what it said last.
    phone.around.computers[0] = Computer {
        offers: Offers::default(),
        ..computer(STUDIO, false)
    };
    phone.looks_around();
    assert_eq!(acts(&phone), all);
    let nothing = Offers {
        create: Some(false),
        invite: Some(false),
        remove: Some(false),
        leave: Some(false),
        end: Some(false),
        repair: Some(false),
    };
    phone.around.computers[0].offers = nothing;
    phone.looks_around();
    assert_eq!(acts(&phone), none);
    for did in [
        Did::Invite("birch".into()),
        Did::Remove("moss".into()),
        Did::Leave,
        Did::End,
        Did::Repair,
    ] {
        assert_eq!(phone.does(did), []);
    }

    // A meeting that hasn't begun takes members, and nobody ends one from the phone.
    let meeting = OpenRoom {
        kind: RoomKind::Meeting,
        state: RoomState::Convened,
        ..open_room(&["Moss"])
    };
    let phone = Phone::in_a_room(meeting);
    let page = phone.room();
    assert_eq!((page.may_invite, page.end), (true, Act::No));
}

/// Before the members are known, an invitation could go to somebody who is in it.
#[test]
fn a_room_of_which_nobody_has_read_the_members_offers_no_invitation() {
    let mut phone = Phone::new();
    let _ = phone.hears(Event::Open(Open::Room(ROOM.into())));
    let page = phone.room();
    assert_eq!((page.members, page.computer), (None, None));
    phone.has(OpenRoom {
        members: None,
        may_leave: false,
        ..open_room(&[])
    });
    let _ = phone.does(Did::Look(Look::Invite));
    let page = phone.room();
    assert!(!page.may_invite && page.candidates.is_empty() && !page.everybody_is_in);
    phone.has(open_room(&["Moss", "Juniper", "Alder", "Birch"]));
    assert!(phone.room().everybody_is_in);
}

/// The page of another room is open when a tap ends. That one says nothing about it.
#[test]
fn an_end_belongs_to_its_room() {
    let mut phone = Phone::in_a_room(open_room(&["Moss"]));
    let (id, ..) = phone.taps(Did::Leave);
    let _ = phone.hears(Event::Open(Open::Room("rm_other".into())));
    phone.has(OpenRoom {
        room: "rm_other".into(),
        ..open_room(&["Birch"])
    });
    assert_eq!(phone.room().leave, Act::Offered);
    assert_eq!(phone.hears(Event::Ended(id, End::NotKnown)), []);
    assert_eq!(phone.note(), None);
    assert_eq!(phone.members.wake_at(), None);
}
