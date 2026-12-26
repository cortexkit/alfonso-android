//! What stands around the field in which the person writes, all the way through the core: the post that is answered, the names behind an
//! `@`, whom the words address, how much more fits, and whether the Fonso thinks.

use phone_core::phone_rooms::{Addresses, Answered};
use phone_core::{
    End, Field, FieldFacts, FieldInRoom, InField, Kind, OnMessage, Post, Refused, ToFonso, View,
    WritingField,
};

use crate::asked::STRICT_ROOM;
use crate::changing::Manner;
use crate::chats::{ends_and_opens, talking};
use crate::support::{MINUTE, SECOND};
use crate::talks::{ROOM, with_a_room};
use crate::world::World;

fn field(room: &str) -> Field {
    Field::Room(room.into())
}

impl World {
    /// The screen saves what stands in the field of a room.
    fn writes_in(&mut self, room: &str, text: &str, answers: Option<u64>, urgent: bool) {
        let typed = Kind::Draft {
            field: field(room),
            text: text.into(),
            edition: 0,
            cursor: None,
            answers,
            urgent,
        };
        let typed = self.command_at(0, typed);
        self.run(SECOND);
        assert_eq!(self.screens.ends.get(&typed), Some(&End::Done));
    }

    fn reads_the_draft(&mut self, room: &str) -> InField {
        let read = self.command(Kind::ReadDraft(field(room)));
        self.run(SECOND);
        match self.screens.ends.get(&read) {
            Some(End::Draft(there)) => (**there).clone(),
            other => panic!("{other:?}"),
        }
    }

    fn posts_in(&mut self, room: &str, text: &str, answers: Option<u64>, urgent: bool) -> u64 {
        let post = Post {
            edition: 0,
            room: room.into(),
            text: text.into(),
            urgent,
            answers,
        };
        self.command_at(0, Kind::Post(post))
    }

    /// What the screen knows of the only field that is on it.
    fn its_field(&self) -> &FieldFacts {
        match &self.screens.fields.fields[..] {
            [its] => its,
            others => panic!("{others:?}"),
        }
    }

    /// The post above the field.
    fn answered(&self) -> Option<(u64, String)> {
        let answers = self.room().facts().answers.as_ref()?;
        let Answered::Here { beginning, .. } = &answers.post else {
            panic!("it's in the room: {answers:?}");
        };
        Some((answers.seq, beginning.to_string()))
    }

    /// Every post that a computer has got, with what was chosen for it.
    fn posts_that_arrived(&self) -> Vec<(&str, Option<u64>, bool)> {
        let asked = &self.truth.asked;
        let posts = asked.posts.iter().map(|(_, _, id, words)| {
            let (answers, urgent) = asked.chosen[id];
            (&**words, answers, urgent)
        });
        posts.collect()
    }
}

fn in_a_room(room: &str) -> World {
    let mut world = with_a_room(&[8]);
    if room != ROOM {
        world.talk(0, room, 8);
    }
    world.show_room(room);
    world.run(SECOND);
    world
}

/// An answer is there from the tap on "Reply" on, also without a letter and after an end of the app. It goes once with its post,
/// although nobody has heard that the first try has arrived, and the app has ended in between.
#[test]
fn an_answer_stays_with_its_words_until_they_are_sent_and_arrives_once() {
    let mut world = in_a_room(ROOM);
    world.writes_in(ROOM, "", Some(7), false);
    let seven = Some((7, "rm_1 says 7".to_owned()));
    assert_eq!(world.answered(), seven);
    world.writes_in(ROOM, "@Ada, no", Some(7), true);
    ends_and_opens(&mut world);
    world.show_room(ROOM);
    world.run(SECOND);
    let there = world.reads_the_draft(ROOM);
    assert_eq!(
        (&*there.text, there.answers, there.urgent),
        ("@Ada, no", Some(7), true)
    );
    assert_eq!(world.answered(), seven);

    world.manners.insert(0, Manner::LosesTheAnswer);
    world.posts_in(ROOM, "@Ada, no", Some(7), true);
    world.run(3 * SECOND);
    assert_eq!(world.answered(), None, "it went with the words");
    ends_and_opens(&mut world);
    world.manners.clear();
    world.show_room(ROOM);
    world.run(MINUTE);
    assert_eq!(world.posts_that_arrived(), [("@Ada, no", Some(7), true)]);
    let there = world.reads_the_draft(ROOM);
    assert_eq!(
        (&*there.text, there.answers, there.urgent),
        ("", None, false)
    );
    world.check_room();
}

#[test]
fn the_cross_above_the_field_leaves_the_words() {
    let mut world = in_a_room(ROOM);
    world.writes_in(ROOM, "Hello", Some(7), false);
    world.writes_in(ROOM, "Hello", None, false);
    assert_eq!(world.answered(), None);
    let there = world.reads_the_draft(ROOM);
    assert_eq!((&*there.text, there.answers), ("Hello", None));
}

#[test]
fn an_edited_post_brings_back_what_was_chosen_for_it() {
    let mut world = in_a_room(STRICT_ROOM);
    world.writes_in(STRICT_ROOM, "@all, look", Some(7), true);
    let id = world.posts_in(STRICT_ROOM, "@all, look", Some(7), true);
    world.run(MINUTE);
    assert_eq!(
        world.posts_that_arrived(),
        [],
        "this room refuses everything"
    );
    let post = phone_core::chat_outbox::MessageId::new(format!("{id:016x}"));
    world.does_with_a_post(post, OnMessage::Edit);
    world.run(SECOND);
    let there = world.reads_the_draft(STRICT_ROOM);
    assert_eq!(
        (&*there.text, there.answers, there.urgent),
        ("@all, look", Some(7), true)
    );
    assert_eq!(world.answered().map(|(seq, _)| seq), Some(7));
    assert!(world.its_field().in_room.expect("a room").may_be_urgent);
}

/// The room still has an older name for the Fonso, by which nobody would find it.
#[test]
fn a_room_says_whom_an_at_can_call() {
    let world = in_a_room(ROOM);
    let facts = world.room().facts();
    let (id, fonso) = world.truth.fonsos.iter().next().expect("one is there");
    let mut expected = vec![
        ("Ada".to_owned(), None),
        ("Bo".to_owned(), None),
        (fonso.name.to_string(), Some(id.clone())),
    ];
    expected.sort_by_key(|(name, _)| name.to_lowercase());
    let names = facts.names.iter().map(|its| {
        let fonso = its.fonso.as_ref().map(ToString::to_string);
        (its.name.to_string(), fonso)
    });
    assert_eq!(names.collect::<Vec<_>>(), expected);
    assert!(facts.offers_all);
}

#[test]
fn the_field_says_whom_its_words_address_and_only_then_a_post_is_urgent() {
    let mut world = in_a_room(ROOM);
    let cases = [
        ("Hello", Addresses::Nobody),
        ("@Adamant", Addresses::Nobody),
        ("@Ada, hello", Addresses::Members),
        ("Hello @all", Addresses::Everybody),
        // Its author gets it all the same, but the words address nobody, so there's no switch.
        ("I agree", Addresses::Nobody),
    ];
    let mut expected = Vec::new();
    for (text, addresses) in cases {
        world.writes_in(ROOM, text, Some(7), true);
        let may_be_urgent = addresses != Addresses::Nobody;
        let its = world.its_field();
        assert_eq!(its.field, WritingField::Message(field(ROOM)));
        let there = FieldInRoom {
            addresses,
            may_be_urgent,
        };
        assert_eq!(its.in_room, Some(there), "{text}");
        world.posts_in(ROOM, text, Some(7), true);
        world.run(2 * SECOND);
        assert_eq!(world.its_field().in_room, Some(FieldInRoom::default()));
        expected.push((text, Some(7), may_be_urgent));
    }
    assert_eq!(world.posts_that_arrived(), expected);
}

#[test]
fn a_post_that_is_too_long_stays_in_its_field() {
    let mut world = in_a_room(ROOM);
    // Two bytes for each letter.
    let long = |bytes: usize| "\u{e9}".repeat(bytes / 2);
    for (bytes, left) in [
        (15 * 1024 - 2, None),
        (15 * 1024, Some(1024)),
        (16 * 1024, Some(0)),
        (16 * 1024 + 2, Some(-2)),
    ] {
        world.writes_in(ROOM, &long(bytes), None, false);
        assert_eq!(world.its_field().left, left, "{bytes}");
    }
    let refused = world.posts_in(ROOM, &long(16 * 1024 + 2), None, false);
    world.run(2 * SECOND);
    let end = world.screens.ends.get(&refused);
    assert_eq!(end, Some(&End::Refused(Refused::TooLong)));
    assert_eq!(world.posts_that_arrived(), []);
    assert_eq!(world.reads_the_draft(ROOM).text.len(), 16 * 1024 + 2);
    world.posts_in(ROOM, &long(16 * 1024), None, false);
    world.run(2 * SECOND);
    assert_eq!(world.posts_that_arrived().len(), 1);
    assert_eq!(world.its_field().left, None, "the field is empty");
}

#[test]
fn a_message_that_is_too_long_stays_in_its_field() {
    let (mut world, ids) = talking(1, 1, 3);
    let ada = ids[0].as_str();
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    // Each comma consumes one byte, but each double quote consumes two in JSON.
    let long = "\",\u{e9}".repeat(220_000);
    let draft = Kind::Draft {
        field: Field::Fonso(ada.into()),
        text: long.clone(),
        edition: 0,
        cursor: None,
        answers: None,
        urgent: false,
    };
    world.command_at(0, draft);
    world.run(SECOND);
    let excess = world
        .its_field()
        .too_many_bytes
        .expect("the JSON body is too long");
    assert!(excess > 1_100_000 - 1_048_576, "the envelope counts too");
    let sent = world.command(Kind::Send(ToFonso {
        edition: 0,
        fonso: ada.into(),
        text: long.clone(),
        files: Vec::new(),
    }));
    world.run(SECOND);
    let end = world.screens.ends.get(&sent);
    assert_eq!(
        end,
        Some(&End::Refused(Refused::MessageTooLong(
            chat_outbox::RequestTooLong {
                bytes: 1_048_576 + excess,
                max_bytes: 1_048_576,
            }
        )))
    );
    assert!(world.core().messages_of(&ada.into()).is_empty());
    let read = world.command(Kind::ReadDraft(Field::Fonso(ada.into())));
    world.run(SECOND);
    let Some(End::Draft(there)) = world.screens.ends.get(&read) else {
        panic!("the words are gone");
    };
    assert_eq!(there.text, long);
}

#[test]
fn a_chat_learns_the_computers_message_limit_until_the_session_ends() {
    use phone_core::chat_outbox::{RequestTooLong, State, Why};

    for (max, legacy) in [(65_536, true), (99_000, false)] {
        let (mut world, ids) = talking(1, 1, 71);
        let ada = ids[0].as_str();
        world.talks.request_limits.insert(0, (max, legacy));
        world.opens_the_chat(ada);
        world.run(3 * SECOND);
        let long = "\"".repeat(55_000);
        let send = |world: &mut World, text: &str| {
            world.command(Kind::Send(ToFonso {
                edition: 0,
                fonso: ada.into(),
                text: text.to_owned(),
                files: Vec::new(),
            }))
        };
        let first = send(&mut world, &long);
        world.run(3 * SECOND);
        let messages = world.core().messages_of(&ada.into());
        let State::Stopped {
            why: Why::RequestTooLong(size),
            ..
        } = messages[0].message.state
        else {
            panic!(
                "expected a size refusal, got {:?}",
                messages[0].message.state
            );
        };
        assert_eq!(size.max_bytes, max);
        assert!(size.bytes > 110_000);
        assert!(!messages[0].message.offers.send_again);
        assert_eq!(world.screens.ends.get(&first), Some(&End::Done));
        world.says(ada);
        world.run(SECOND);
        assert_eq!(
            world.in_the_chat(ada, |chat| chat.sends.waiting.len()),
            1,
            "no head-of-line block"
        );
        let next = send(&mut world, &long);
        world.run(3 * SECOND);
        assert_eq!(
            world.screens.ends.get(&next),
            Some(&End::Refused(Refused::MessageTooLong(RequestTooLong {
                bytes: size.bytes,
                max_bytes: max
            })))
        );
        world.talks.request_limits.clear();
        world.break_session(0, 0);
        world.run(10 * SECOND);
        let after = send(&mut world, &long);
        world.run(4 * SECOND);
        assert_eq!(world.screens.ends.get(&after), Some(&End::Done));
    }
}

#[test]
fn a_fonso_thinks_until_its_answer_begins_and_not_after_a_start() {
    let (mut world, ids) = talking(1, 1, 5);
    let ada = ids[0].as_str();
    let thinks = |world: &World| world.screens.chat.as_ref().expect("the page").facts.thinks;
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    world.says(ada);
    world.run(SECOND);
    assert!(thinks(&world));
    world.in_the_chat(ada, |chat| chat.takes_the_next());
    world.run(5 * SECOND);
    assert!(thinks(&world));
    world.in_the_chat(ada, |chat| chat.words("w9 "));
    world.run(SECOND);
    assert!(!thinks(&world));
    world.in_the_chat(ada, |chat| chat.rest());
    world.run(SECOND);

    world.says(ada);
    world.run(SECOND);
    assert!(thinks(&world));
    ends_and_opens(&mut world);
    world.show(View::Home);
    world.opens_the_chat(ada);
    world.run(2 * SECOND);
    assert!(
        !thinks(&world),
        "the tap was yesterday, as far as the app knows"
    );
}
