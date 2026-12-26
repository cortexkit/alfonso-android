//! Single stories of what the person does, over the whole core and with real bodies of the computers.

use phone_core::phone_approval::{By, Checked, Line, State as CardState};
use phone_core::phone_changes::{
    AnswerQuestion, Answers, Dismiss, Keep, KeepForLater, SetDnd, Tap, Whom,
};
use phone_core::phone_question::{AnsweredBy, Notice, Settled, State};
use phone_core::{End, Kind, NeedsKey, OnQuestion, OpenPage, Refused, Signal, View};

use crate::asked::How;
use crate::changing::Manner;
use crate::computer::Service;
use crate::person::answer_on;
use crate::support::{MINUTE, SECOND};
use crate::truth::key_of;
use crate::world::{Conduct, World, at_rest};

/// A world with a question of the first Fonso. Its page is open.
fn on_a_question() -> (World, String) {
    let mut world = at_rest(3);
    let mut id = String::new();
    world.change_truth(|truth| {
        let fonso = truth.fonsos.keys().next().expect("there are some").clone();
        id = truth.ask(&fonso);
    });
    world.run(MINUTE);
    world.open_question(&id);
    world.run(MINUTE);
    assert_eq!(world.question().state, State::Open);
    (world, id)
}

#[test]
fn the_option_confirms_that_it_leaves_my_words_before_sending() {
    use phone_core::phone_question::{Answering, Leaves};

    let (mut world, id) = on_a_question();
    let words = world.type_answer();
    world.run(SECOND);
    world.on_question(OnQuestion::Chose {
        question: None,
        option: "Staging".into(),
    });
    world.run(SECOND);
    let Some(Answering::Plain { options, .. }) = &world.question().answering else {
        panic!("a plain question");
    };
    assert_eq!(
        options.iter().find(|row| row.is_chosen).unwrap().leaves,
        Some(Leaves {
            text: true,
            notes: Default::default(),
        })
    );
    assert!(
        world.truth.asked.said.is_empty(),
        "the choice alone doesn't send"
    );
    world.on_question(OnQuestion::Send {
        page: world.question().number,
    });
    world.run(10 * SECOND);
    assert!(is_answered_here(&world));
    assert!(
        world
            .truth
            .asked
            .said
            .iter()
            .any(|said| said.question == id && said.words == "Staging")
    );
    assert!(
        !world
            .truth
            .asked
            .said
            .iter()
            .any(|said| said.words == words)
    );
}

#[test]
fn the_leaving_screen_counts_a_dispatched_answer_as_uncertain() {
    let (mut world, _) = on_a_question();
    world.type_answer();
    world.run(SECOND);
    world.manners.insert(0, Manner::Slow(20 * SECOND));
    world.on_question(OnQuestion::Send {
        page: world.question().number,
    });
    world.run(600);
    world.on_question(OnQuestion::Send {
        page: world.question().number,
    });
    world.run(SECOND);
    world.command(Kind::Leave(phone_core::OnLeaving::Ask));
    world.settle();
    let app = world.screens.app.as_ref().unwrap();
    let sheet = &app.leaving.as_ref().unwrap().lost;
    assert!(
        sheet.answers.is_empty(),
        "the answer isn't only on this phone"
    );
    assert_eq!(sheet.changes.len(), 1);

    world.report(phone_core::Report::AccountEnded(
        phone_core::AccountEnd::DeviceRemoved,
    ));
    world.run(5 * SECOND);
    let signed_out = world.screens.app.as_ref().unwrap().signed_out.unwrap();
    assert_eq!((signed_out.answers, signed_out.changes), (0, 1));
}

/// The same with an approval, which can want a check of the person.
pub fn on_an_approval(needs_check: bool) -> (World, String) {
    let mut world = at_rest(3);
    let mut id = String::new();
    world.change_truth(|truth| {
        let fonso = truth.fonsos.keys().next().expect("there are some").clone();
        id = truth.file_card(0, &fonso, None);
        let key = (0, id.clone());
        truth.cards.get_mut(&key).expect("it's there").needs_check = needs_check;
    });
    world.run(MINUTE);
    world.open_approval(0, &id);
    world.run(MINUTE);
    assert_eq!(world.approval().state, CardState::Open { without: None });
    (world, id)
}

fn is_answered_here(world: &World) -> bool {
    matches!(
        &world.question().state,
        State::Settled(Settled::Answered {
            by: Some(AnsweredBy::Here),
            ..
        })
    )
}

fn is_allowed_here(world: &World) -> bool {
    matches!(&world.approval().state, CardState::Settled(settled) if settled.by == By::ThisPhone)
}

fn needs(world: &World) -> Vec<NeedsKey> {
    let rows = world.screens.bell.rows.iter();
    rows.map(|row| row.key.clone()).collect()
}

#[test]
fn an_answer_costs_one_change_and_no_reading_more() {
    let (mut world, id) = on_a_question();
    let words = world.type_answer();
    world.run(10 * SECOND);
    world.forget_the_past();
    world.send_the_answer();
    world.run(MINUTE);
    assert!(is_answered_here(&world));
    assert_eq!(world.question().notice, Some(Notice::AnswerSent));
    assert_eq!(world.truth.asked.ended[&id].how, How::Answered(words));
    assert_eq!(world.tally.changes, 1);
    // The question was read when its page was opened.
    let looks: u32 = world.tally.looks.values().sum();
    assert!(looks <= 1, "{:?}", world.tally.looks);
}

/// After a start the store takes a moment, and so does a question's page. The person is quicker.
#[test]
fn a_page_that_was_left_before_the_store_was_open_stays_closed() {
    let (mut world, id) = on_a_question();
    let fonso = world.truth.fonsos.keys().next().expect("one").clone();
    world.show(View::Home);
    world.run(SECOND);
    world.end_core();
    world.open();
    world.open_question(&id);
    world.show_fonso(&fonso);
    world.run(MINUTE);
    world.check_fonso();
    assert!(world.screens.open.is_empty(), "each command has its reply");
}

#[test]
fn at_rest_an_open_page_does_nothing() {
    let (question, _) = on_a_question();
    let (approval, _) = on_an_approval(false);
    for mut world in [question, approval] {
        world.run(MINUTE);
        world.forget_the_past();
        let (turns, jobs) = (world.core_turns(), world.jobs);
        world.run(5 * 60 * MINUTE);
        assert_eq!(world.core_turns(), turns, "the loop was woken for nothing");
        assert_eq!(world.jobs, jobs, "something was written");
        assert_eq!(world.tally, crate::world::Tally::default());
    }
}

/// The list was asked for before the answer and comes after it, with the question still in it.
#[test]
fn an_old_list_brings_nothing_back_and_a_new_round_shows_at_once() {
    let (mut world, id) = on_a_question();
    world.type_answer();
    world.run(SECOND);
    world.behave(0, Service::Questions, Conduct::Slow(20 * SECOND));
    world.end_watch(0, Service::Questions, phone_core::WatchEnd::Restarted);
    world.run(5 * SECOND);
    world.send_the_answer();
    let mut was_told = false;
    for _ in 0..200 {
        world.run(SECOND / 2);
        if is_answered_here(&world) {
            assert!(needs(&world).is_empty(), "it came back");
            let waiting = |row: &phone_core::HomeRow| row.badge.waiting;
            assert_eq!(world.screens.home.rows.iter().map(waiting).max(), Some(0));
            let app = world.screens.app.as_ref().expect("it's there");
            was_told |= app.settled == [NeedsKey::Question(id.as_str().into())];
        }
    }
    assert!(is_answered_here(&world));
    assert!(was_told, "an alert in the tray goes away at once");
    // The Fonso asks it once more, while the phone still hides the version that was answered.
    let app = world.screens.app.as_ref().expect("it's there");
    assert_eq!(app.settled.len(), 1);
    world.is_good_at(0, Service::Questions);
    world.truth.reopen(&id);
    world.tell_truth();
    world.run(2 * SECOND);
    assert_eq!(needs(&world), [NeedsKey::Question(id.as_str().into())]);
    assert_eq!(world.question().state, State::Open);

    // Only a list that was asked for after the answer can say that nothing is left to be hidden.
    world.restart(0, phone_core::WatchEnd::Restarted);
    world.run(MINUTE);
    let app = world.screens.app.as_ref().expect("it's there");
    assert!(
        app.settled.is_empty(),
        "the newest list has only the new one"
    );
}

/// The computer records the answer and tells everybody, while its reply travels for ten seconds.
#[test]
fn our_own_answer_never_looks_like_that_of_another_device() {
    let (mut world, _) = on_a_question();
    world.type_answer();
    world.manners.insert(0, Manner::Slow(10 * SECOND));
    world.run(SECOND);
    world.send_the_answer();
    for _ in 0..30 {
        world.run(SECOND / 2);
        let state = &world.question().state;
        assert!(
            *state == State::Sending || is_answered_here(&world),
            "{state:?}"
        );
    }
    assert!(is_answered_here(&world));

    let (mut world, _) = on_an_approval(false);
    world.manners.insert(0, Manner::Slow(10 * SECOND));
    world.tap_option("allow");
    for _ in 0..30 {
        world.run(SECOND / 2);
        let is_under_way = matches!(world.approval().state, CardState::Sending { .. });
        assert!(
            is_under_way || is_allowed_here(&world),
            "{:?}",
            world.approval().state
        );
    }
    assert!(is_allowed_here(&world));
}

/// The app ends at one point after the other between the second tap and the end of the answer, with the page open. What the
/// next core shows is what the computer has recorded.
#[test]
fn a_new_core_at_every_point_shows_what_is_so() {
    let (mut was_lost, mut was_recorded) = (0, 0);
    for steps in 0..40 {
        let (mut world, id) = on_a_question();
        let words = world.type_answer();
        // It's on the storage half a second later.
        world.run(SECOND);
        let page = world.question().number;
        world.on_question(OnQuestion::Send { page });
        world.run(600);
        let page = world.question().number;
        world.on_question(OnQuestion::Send { page });
        world.half_settle(steps);
        world.end_core();
        world.open();
        world.run(4 * MINUTE);
        match world.truth.asked.ended.get(&id) {
            Some(ended) => {
                assert_eq!(ended.how, How::Answered(words));
                assert!(
                    is_answered_here(&world),
                    "after {steps}: {:?}",
                    world.question().state
                );
                assert!(needs(&world).is_empty());
                was_recorded += 1;
            }
            None => {
                assert_eq!(world.question().state, State::Open, "after {steps}");
                assert_eq!(answer_on(world.question()), Some(words), "after {steps}");
                was_lost += 1;
            }
        }
        world.check_what_was_done();
    }
    assert!(
        was_lost > 0 && was_recorded > 0,
        "{was_lost}, {was_recorded}"
    );
}

/// The same for a yes. It's never given a second time, and the card says what became of it.
#[test]
fn a_new_core_at_every_point_of_a_yes_shows_what_the_card_says() {
    let mut was_recorded = 0;
    for steps in 0..40 {
        let (mut world, id) = on_an_approval(false);
        world.tap_option("allow");
        world.half_settle(steps);
        world.end_core();
        world.open();
        world.run(4 * MINUTE);
        let is_recorded = world.truth.asked.decided.contains_key(&(0, id));
        assert_eq!(is_allowed_here(&world), is_recorded, "after {steps}");
        if is_recorded {
            let app = world.screens.app.as_ref().expect("it's there");
            assert!(app.untold.is_empty(), "the card has said it");
            was_recorded += 1;
        }
    }
    assert!(was_recorded > 0);
}

/// Android's page for the screen lock takes the app out of the front for longer than its sessions live there otherwise.
#[test]
fn a_check_keeps_its_computer_connected() {
    let (mut world, _) = on_an_approval(true);
    world.tap_option("allow");
    world.run(SECOND);
    assert_eq!(world.screens.checks.len(), 1);
    world.forget_the_past();
    world.go_back();
    world.run(100 * SECOND);
    assert_eq!(world.tally.links, 0);
    assert!(world.living_session(0).is_some(), "the session was closed");
    world.answer_the_check(Checked::Verified);
    world.run(5 * SECOND);
    assert!(is_allowed_here(&world), "{:?}", world.approval());
    // The check is over and the app is still in the back, and only now it leaves.
    world.run(MINUTE);
    assert!(world.living_session(0).is_none());
}

/// Two minutes are the most. A check that ends after that needs a new session, and without one within ten seconds nothing
/// is sent.
#[test]
fn a_check_does_not_keep_the_computers_for_ever() {
    let (mut world, id) = on_an_approval(true);
    world.tap_option("allow");
    world.run(SECOND);
    world.go_back();
    world.run(4 * MINUTE);
    assert!(world.living_session(0).is_none());
    world.answer_the_check(Checked::Verified);
    world.run(MINUTE);
    assert!(!world.truth.asked.decided.contains_key(&(0, id)));
    world.go_front();
    world.run(MINUTE);
    assert_eq!(world.approval().state, CardState::Open { without: None });
}

#[test]
fn a_session_that_breaks_during_the_check_is_there_again_in_time_or_nothing_is_sent() {
    for (away, arrives) in [(0, true), (40 * SECOND, false)] {
        let (mut world, id) = on_an_approval(true);
        world.tap_option("allow");
        world.run(SECOND);
        if away == 0 {
            world.break_sessions(0);
        } else {
            world.vanish(0, 0);
        }
        world.answer_the_check(Checked::Verified);
        world.run(away);
        if away > 0 {
            assert_eq!(world.approval().line, Some(Line::NotSent));
            world.come_back(0);
        }
        world.run(MINUTE);
        assert_eq!(world.truth.asked.decided.contains_key(&(0, id)), arrives);
        assert_eq!(is_allowed_here(&world), arrives);
    }
}

/// Half a minute in the back is enough for a post whose computer answers. Then nothing stays open.
#[test]
fn a_post_goes_out_after_the_app_has_left_the_front() {
    let mut world = at_rest(3);
    world.manners.insert(0, Manner::Late(5 * SECOND));
    world.post(0, "rm_1");
    world.go_back();
    world.run(20 * SECOND);
    assert_eq!(world.truth.asked.posts.len(), 1);
    world.run(MINUTE);
    assert!(world.living_session(0).is_none());
    let app = world.screens.app.as_ref().expect("it's there");
    assert_eq!(app.waits, None);

    // One that can't go is told to the app, which makes a job of Android's for it.
    world.go_front();
    world.run(MINUTE);
    world.vanish(0, 0);
    world.post(0, "rm_1");
    world.run(SECOND);
    world.go_back();
    world.run(MINUTE);
    let app = world.screens.app.as_ref().expect("it's there");
    let waits = app.waits.as_ref().expect("something waits");
    assert_eq!(waits.computers[0].0, key_of(0).as_str().into());
    assert_eq!(world.screens.rooms.posts.len(), 2);
}

/// What ends a question or allows something needs its page with the second tap.
#[test]
fn a_yes_never_comes_from_a_command() {
    let (mut world, id) = on_a_question();
    let taps = [
        Tap::Answer(AnswerQuestion {
            question: id.clone(),
            revision: 1,
            answer: Answers::One("Yes".into()),
            photos: Vec::new(),
            notes: None,
        }),
        Tap::Dismiss(Dismiss {
            question: id,
            revision: 1,
            words: None,
        }),
        Tap::Approve(phone_core::phone_changes::Approve {
            params: serde_json::value::RawValue::from_string("{}".into())
                .expect("it's JSON")
                .into(),
        }),
    ];
    for tap in taps {
        let command = world.command_at(0, Kind::Tap(tap));
        world.run(SECOND);
        let end = world.screens.ends.get(&command);
        assert_eq!(end, Some(&End::Refused(Refused::Malformed)));
    }
    assert!(world.truth.asked.done.is_empty());
}

/// The row was another one when the finger came down.
#[test]
fn a_tap_on_a_row_that_has_changed_sends_nothing() {
    let (mut world, id) = on_a_question();
    world.show(View::Bell);
    world.run(SECOND);
    let gives = |world: &mut World, revision| {
        let tap = Tap::KeepForLater(KeepForLater {
            question: id.clone(),
            keep: Keep::Yes(None),
        });
        let mut command = world.screens.new_command(Kind::Tap(tap));
        command.computer = Some(key_of(0).as_str().into());
        command.seen_revision = Some(revision);
        let number = command.id;
        world.give(command);
        world.run(5 * SECOND);
        world.screens.ends.get(&number).cloned()
    };
    let seen = world.screens.bell.revision();
    // The question gets another version, and its row changes.
    world.change_truth(|truth| {
        let mut fonsos = truth.fonsos.values_mut();
        let its = fonsos.find_map(|fonso| fonso.questions.get_mut(&id));
        *its.expect("it's open") += 1;
    });
    world.run(5 * SECOND);
    assert!(world.screens.bell.revision() > seen);
    assert_eq!(
        gives(&mut world, seen),
        Some(End::Refused(Refused::Changed))
    );
    assert!(world.truth.asked.kept.is_empty());
    let now = world.screens.bell.revision();
    assert_eq!(gives(&mut world, now), Some(End::Done));
    assert_eq!(world.truth.asked.kept.len(), 1);
}

#[test]
fn do_not_disturb_is_set_once_and_what_was_done_is_said_again_after_a_start() {
    let mut world = at_rest(1);
    let whom = Whom::All;
    let until = Some(world.real() + 60 * MINUTE);
    let id = world.command_at(0, Kind::Tap(Tap::SetDnd(SetDnd { whom, until })));
    // The computer has done it, and the app ends before the person has seen the reply.
    world.is_slow = true;
    world.run(5 * SECOND);
    assert!(world.screens.ends.is_empty() || !world.screens.ends.contains_key(&id));
    world.end_core();
    world.is_slow = false;
    world.open();
    world.run(MINUTE);
    assert_eq!(world.screens.ends.get(&id), Some(&End::Done));
    assert_eq!(world.truth.asked.done.len(), 1);
}

/// Cards hold private words. They live in memory and nowhere else.
#[test]
fn nothing_of_an_approval_is_on_the_storage_or_in_the_record() {
    let (mut world, id) = on_an_approval(false);
    world.tap_option("allow");
    world.run(MINUTE);
    world.go_back();
    world.run(MINUTE);
    let notes = world.notes.lock().expect("nobody panics with it").clone();
    for note in notes {
        let note = format!("{note:?}");
        assert!(!note.contains("May I do") && !note.contains(&id), "{note}");
    }
    world.end_core();
    let mut files = 0;
    for file in std::fs::read_dir(world.folder.path()).expect("the folder is there") {
        let bytes = std::fs::read(file.expect("a file").path()).expect("it can be read");
        for words in ["May I do", "Garden Helper", id.as_str()] {
            let mut all = bytes.windows(words.len());
            assert!(!all.any(|some| some == words.as_bytes()), "{words}");
        }
        files += 1;
    }
    assert!(files >= 2);
}

/// Without the command that opens it, a page of the config is opened by the core itself, and only if it's shown.
#[test]
fn the_shown_page_is_open_again_after_a_start() {
    let (mut world, id) = on_a_question();
    let words = world.type_answer();
    world.run(SECOND);
    world.end_core();
    world.screens.question = None;
    world.open();
    world.run(5 * SECOND);
    assert_eq!(world.question().question, id.as_str().into());
    assert_eq!(answer_on(world.question()), Some(words));
    world.signal(Signal::Back);
    world.end_core();
    world.person.open = Some(OpenPage::Question {
        question: id.as_str().into(),
        sender: None,
    });
    world.view = View::Home;
    world.screens.question = None;
    world.open();
    world.run(5 * SECOND);
    assert!(world.screens.question.is_none());
}
