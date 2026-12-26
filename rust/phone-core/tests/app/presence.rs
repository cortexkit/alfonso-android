//! Where the person is, all the way: from what Android says to what each computer has heard. The rules and their times are tested beside
//! the machine itself; here it's only told right, and it reaches whom it should.

use std::collections::BTreeSet;

use phone_core::phone_approval::Checked;
use phone_core::phone_changes::{Answer, HereHeard, PersonIs};
use phone_core::phone_feature::Offers;
use phone_core::{
    Announced, Call, Kind, Layout, Millis, Note, Report, Sequence, SessionId, Signal, View,
};
use phone_wire::PRESENCE_REPORT;
use serde_json::{Value, json};

use crate::answers::on_an_approval;
use crate::changing::Manner;
use crate::chats::talking;
use crate::joining::words_are_there;
use crate::support::{HOUR, MINUTE, SECOND};
use crate::truth::At;
use crate::world::{World, at_rest};

/// What the computers have heard of where the person is.
#[derive(Default)]
pub struct Listening {
    /// Those whose services take it, from their next session on.
    pub computers: BTreeSet<At>,
    heard: Vec<(Millis, At, String)>,
}

impl World {
    pub fn says_that_it_listens(&self, at: At, session: SessionId) {
        if self.listening.computers.contains(&at) {
            self.report(offers(session, true));
        }
    }

    pub fn hears_where_the_person_is(&mut self, at: At, call: &Call) -> Answer {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        assert_eq!(call.service, "cingulate");
        assert_eq!(
            (&params["shows_inline"], &params["ttl_ms"]),
            (&json!([]), &json!(120_000))
        );
        let state = params["state"].as_str().expect("a word").to_owned();
        let said = match params["focus"][0].as_str() {
            Some(focus) => format!("{state}: {focus}"),
            None => state,
        };
        self.listening.heard.push((self.now(), at, said));
        let reply = json!({"result": {"device_id": "phone:1", "expires_at_ms": 1}});
        Answer::Body(reply.to_string().into_bytes())
    }

    /// What was heard since the last call, without the moments.
    fn heard(&mut self) -> Vec<String> {
        let heard = std::mem::take(&mut self.listening.heard).into_iter();
        heard.map(|(.., said)| said).collect()
    }

    /// All computers take it, in sessions that have just begun.
    fn listens(&mut self) {
        self.listening.computers = (0..8).collect();
        self.break_sessions(0);
        self.run(5 * SECOND);
    }
}

fn offers(session: SessionId, does: bool) -> Report {
    let known = does.then_some(("cingulate", PRESENCE_REPORT));
    let announced = Announced {
        offers: Offers::new(known, true),
        ..Announced::default()
    };
    Report::Offers(session, announced)
}

#[test]
fn each_computer_hears_it_with_its_session_and_then_every_change_and_every_90_seconds() {
    let (mut world, ids) = talking(2, 3, 1);
    world.run(MINUTE);
    assert_eq!(world.heard(), [""; 0], "nobody offers it");
    world.listens();
    assert_eq!(world.heard(), ["active", "active"]);

    for id in &ids {
        world.opens_the_chat(id);
        world.run(200);
    }
    world.run(SECOND);
    let last = format!("active: {}", ids[2]);
    assert_eq!(world.heard(), [last.clone(), last.clone()]);
    // Ten minutes over the same chat.
    world.run(10 * MINUTE);
    assert_eq!(world.heard(), vec![last; 2 * 6]);

    // The chat stays open under another page, and nobody sees it.
    world.show(View::Bell);
    world.run(SECOND);
    assert_eq!(world.heard(), ["active", "active"]);
    world.go_back();
    world.run(SECOND);
    assert_eq!(world.heard(), ["background", "background"]);
    world.run(HOUR);
    assert_eq!(world.heard(), [""; 0], "it costs nothing in the back");
    world.go_front();
    world.run(5 * SECOND);
    assert_eq!(world.heard(), ["active", "active"]);
    let is_its = |((_, operation), order): &((&str, &str), Sequence)| {
        *operation == PRESENCE_REPORT && *order != Sequence::WHERE_THE_PERSON_IS
    };
    assert!(!world.sequences.iter().any(is_its));
}

#[test]
fn desk_presence_follows_focus_with_the_same_delay_as_changing_pages() {
    let (mut wide, ids) = talking(1, 1, 38);
    let (mut phone, _) = talking(1, 1, 38);
    let id = ids[0].as_str();
    let focus = |world: &mut World, at_chat| world.command(Kind::Layout(Layout::Desk { at_chat }));
    for world in [&mut wide, &mut phone] {
        world.listens();
        assert_eq!(world.heard(), ["active"]);
    }
    focus(&mut wide, false);
    wide.opens_the_chat(id);
    wide.run(SECOND);
    phone.run(SECOND);
    assert!(
        wide.heard().is_empty(),
        "the computer must still send alerts for this chat"
    );
    for next in [true, false, true, false, true] {
        focus(&mut wide, next);
        if next {
            phone.opens_the_chat(id);
        } else {
            phone.show_fonso(id);
        }
        wide.run(100);
        phone.run(100);
        assert!(wide.heard().is_empty());
        assert!(phone.heard().is_empty());
    }
    wide.run(SECOND);
    phone.run(SECOND);
    let focused = format!("active: {id}");
    assert_eq!(wide.heard(), [focused.as_str()]);
    assert_eq!(phone.heard(), [focused]);

    wide.show(View::Bell);
    wide.run(SECOND);
    assert_eq!(
        wide.heard(),
        ["active"],
        "the covered chat does not take alerts"
    );
    wide.go_back();
    wide.run(SECOND);
    assert_eq!(wide.heard(), ["background"]);
}

/// A call lies over a closed lock, and the app is in front then.
#[test]
fn a_locked_phone_is_locked_until_the_lock_is_open_whatever_is_in_front() {
    let mut world = at_rest(1);
    world.listens();
    world.heard();
    world.lock();
    world.run(SECOND);
    world.go_back();
    world.run(SECOND);
    assert_eq!(world.heard(), ["locked"]);
    world.go_front();
    world.run(5 * MINUTE);
    assert_eq!(world.heard(), [""; 0]);
    world.signal(Signal::Unlocked);
    world.run(SECOND);
    assert_eq!(world.heard(), ["active"]);
    world.signal(Signal::Unlocked);
    world.run(SECOND);
    assert_eq!(world.heard(), [""; 0]);
}

#[test]
fn a_page_of_androids_over_the_app_isnt_the_back_and_a_pairing_is() {
    let (mut world, _) = on_an_approval(true);
    world.listens();
    world.heard();
    world.tap_option("allow");
    world.run(SECOND);
    world.go_back();
    world.run(60 * SECOND);
    assert_eq!(world.heard(), [""; 0]);
    world.answer_the_check(Checked::Verified);
    world.run(5 * SECOND);
    assert_eq!(world.heard(), ["background"]);

    // The person types the words on the computer. The connections stay for it, and they aren't at the phone.
    let mut world = at_rest(1);
    world.listens();
    world.heard();
    words_are_there(&mut world);
    world.run(SECOND);
    world.go_back();
    world.run(SECOND);
    assert_eq!(world.heard(), ["background"]);
    world.go_front();
    world.run(SECOND);
    assert_eq!(world.heard(), ["active"]);
}

#[test]
fn a_refusal_stands_in_the_record_once_and_ends_it_for_this_session() {
    let mut world = at_rest(1);
    world
        .manners
        .insert(0, Manner::Refuses("presence_device_not_allowed"));
    world.listens();
    world.manners.clear();
    world.go_back();
    world.run(SECOND);
    world.go_front();
    world.run(10 * MINUTE);
    assert_eq!(world.heard(), [""; 0]);
    let notes = |world: &World| {
        let notes = world.notes.lock().expect("nobody panics with it");
        let is_it = |note: &&Note| matches!(note, Note::PresenceRefused(_, code) if code == "presence_device_not_allowed");
        notes.iter().filter(is_it).count()
    };
    assert_eq!(notes(&world), 1);
    let told = world.core().told_person();
    let code = "presence_device_not_allowed".to_owned();
    assert_eq!(told[0].heard, Some(HereHeard::Refused(code)));
    world.break_sessions(0);
    world.run(5 * SECOND);
    assert_eq!(world.heard(), ["active"]);
    let told = world.core().told_person();
    let person = PersonIs::InFront { chat_of: None };
    assert_eq!((told.len(), &told[0].person), (1, &person));
    assert_eq!(told[0].heard, Some(HereHeard::Taken));
}

/// The computer takes the notices of a Fonso for read when its chat is in front.
#[test]
fn whoever_reads_the_transcript_of_a_work_is_not_in_the_chat_of_its_fonso() {
    let (mut world, ids) = talking(1, 1, 1);
    world.listens();
    world.opens_the_chat(&ids[0]);
    world.run(SECOND);
    world.heard();
    let work = world.gives_work(&ids[0]);
    world.opens_the_work(&work);
    world.run(SECOND);
    assert_eq!(world.heard(), ["active"]);
}

/// A service that has just started anew has forgotten everything, and until then nothing goes there.
#[test]
fn a_service_that_comes_back_in_the_same_session_hears_it_at_once() {
    let mut world = at_rest(1);
    world.listens();
    world.heard();
    let session = world.living_session(0).expect("it's there");
    world.report(offers(session, false));
    world.go_back();
    world.run(SECOND);
    world.go_front();
    world.run(5 * MINUTE);
    assert_eq!(world.heard(), [""; 0]);
    world.report(offers(session, true));
    world.run(400);
    assert_eq!(world.heard(), ["active"]);
}

/// The app leaves the front while the last "in front" is still on its way. That one mustn't be the last word.
#[test]
fn leaving_right_behind_another_word_is_heard_behind_it() {
    let (mut world, ids) = talking(1, 1, 2);
    world.listens();
    world.heard();
    world.manners.insert(0, Manner::Slow(8 * SECOND));
    world.opens_the_chat(&ids[0]);
    world.run(600);
    world.manners.clear();
    world.go_back();
    world.run(5 * SECOND);
    let in_front = format!("active: {}", ids[0]);
    assert_eq!(world.heard(), [in_front], "one at a time");
    world.run(5 * SECOND);
    assert_eq!(world.heard(), ["background"]);

    // The answer to "in the back" is lost, and so nobody knows whether it was heard.
    world.go_front();
    world.run(5 * SECOND);
    world.heard();
    world.manners.insert(0, Manner::Vanishes);
    world.go_back();
    world.run(SECOND);
    world.manners.clear();
    world.run(13 * SECOND);
    assert_eq!(world.heard(), [""; 0]);
    world.run(7 * SECOND);
    assert_eq!(world.heard(), ["background"]);
}
