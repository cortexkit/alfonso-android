//! The person's notes on the question's document go with the answer, and never stay behind in silence.

use phone_question::{
    Action, Along, Command, Count, DocumentNotes, EarlierNotes, Event, Field, NotSent, NotesAre,
    NotesNow, NotesProblem, NotesWaiting, Notice, State, TapEnd, TapId, VerdictEnd, WaitingNotes,
    What, Why, WithAnAnswer,
};
use serde_json::{Value, json};

use crate::support::{
    HOME, Phone, SECOND, STUDIO, answer, answered, listed, plain, recorded, refused, sample,
    unknown, with,
};

const ROUND: &str = r#"{"notes":[{"clientNoteId":"c1"}]}"#;

/// A question that wants a verdict on a document.
fn verdict(revision: u64) -> Value {
    with(plain(revision), &json!({ "review": "rv_1" }))
}

const fn count(notes: usize, answers: usize, marks: usize) -> Count {
    Count {
        notes,
        answers,
        marks,
    }
}

fn now(goes: Count, edition: u64) -> NotesNow {
    NotesNow {
        with: WithAnAnswer {
            goes,
            edition,
            ..WithAnAnswer::default()
        },
        ..NotesNow::default()
    }
}

fn along(phone: &Phone) -> &Along {
    let document = phone.page().document.as_ref();
    &document.expect("it's about a document").along
}

/// A page whose document has these notes.
fn with_notes(goes: Count) -> Phone {
    let mut phone = Phone::at(&verdict(1));
    phone.does(Event::Notes(now(goes, 1)));
    phone
}

/// Both taps. Gives the tap for which the notes are wanted.
fn taps(phone: &mut Phone) -> TapId {
    phone.chooses("Staging");
    phone.passes(SECOND);
    phone.taps_send();
    let actions = std::mem::take(&mut phone.actions);
    let [Action::TakeNotes { tap, review }] = &actions[..] else {
        panic!("first the notes: {actions:?}");
    };
    assert_eq!(review.as_str(), "rv_1");
    assert_eq!(phone.state(), &State::Sending);
    *tap
}

fn ended(phone: &mut Phone) -> Vec<VerdictEnd> {
    let actions = std::mem::take(&mut phone.actions).into_iter();
    let ends = actions.filter_map(|action| match action {
        Action::NotesEnded { end, .. } => Some(end),
        Action::Read { .. } => None,
        other => panic!("{other:?}"),
    });
    ends.collect()
}

fn ready(phone: &mut Phone, tap: TapId) -> Option<String> {
    phone.does(Event::NotesAre(tap, NotesAre::Ready(Some(ROUND.into()))));
    let (its, command) = phone.sent();
    assert_eq!(its, tap);
    match command {
        Command::Answer { notes, .. } => notes,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_page_says_before_what_goes_along() {
    let mut phone = with_notes(count(2, 0, 0));
    let document = phone.page().document.clone().expect("a document");
    assert_eq!(document.unsent, count(2, 0, 0));
    assert_eq!(document.along, Along::Go(count(2, 0, 0)));
    let tap = taps(&mut phone);
    // The notes are on their way now, and the button still says what the person has tapped.
    phone.does(Event::Notes(now(count(0, 0, 0), 1)));
    assert_eq!(along(&phone), &Along::Go(count(2, 0, 0)));
    assert_eq!(ready(&mut phone, tap).as_deref(), Some(ROUND));
    phone.ends(tap, recorded(&answered(verdict(1), "Staging")));
    assert_eq!(ended(&mut phone), [VerdictEnd::Taken]);
    assert_eq!(phone.page().notice, Some(Notice::AnswerSent));
    assert_eq!(phone.page().document, None);
}

#[test]
fn the_armed_option_names_every_kind_of_note_that_goes_along() {
    use phone_question::{Answering, Leaves};

    let mut phone = with_notes(count(1, 2, 3));
    phone
        .types(Field::Words, "My own answer")
        .chooses("Staging");
    let Some(Answering::Plain { options, .. }) = &phone.page().answering else {
        panic!("a plain question");
    };
    assert_eq!(
        options.iter().find(|row| row.is_chosen).unwrap().leaves,
        Some(Leaves {
            text: true,
            notes: count(1, 2, 3)
        })
    );
}

#[test]
fn a_question_without_a_document_waits_for_nobody() {
    let mut phone = Phone::at(&plain(1));
    assert_eq!(phone.page().document, None);
    phone.chooses("Staging");
    let (_, Command::Answer { notes, .. }) = phone.sends() else {
        panic!("an answer");
    };
    assert_eq!(notes, None);
}

#[test]
fn without_unsent_notes_the_answer_goes_at_once() {
    let mut phone = with_notes(count(0, 0, 0));
    assert_eq!(along(&phone), &Along::Nothing);
    phone.chooses("Staging");
    assert_eq!(phone.sends().1.operation(), "ask.persist_answer");
}

/// The second state: the answer stays, too, and the person can leave the notes behind on purpose.
#[test]
fn when_the_notes_cannot_be_sent_the_answer_is_not_sent_either() {
    for problem in [None, Some(NotesProblem::NoteGone)] {
        let mut phone = with_notes(count(1, 1, 0));
        let tap = taps(&mut phone);
        phone.does(Event::NotesAre(tap, NotesAre::Staying(problem.clone())));
        assert_eq!(phone.state(), &State::Open);
        assert_eq!(ended(&mut phone), [VerdictEnd::NotTaken]);
        let notice = Notice::NotDone(What::Answer, Why::Notes);
        assert_eq!(phone.page().notice, Some(notice));
        let not_sent = Along::NotSent {
            count: count(1, 1, 0),
            problem,
        };
        assert_eq!(along(&phone), &not_sent);
        // It sends nothing by itself.
        phone.does(Event::WithoutNotes);
        assert_eq!(phone.actions, []);
        assert_eq!(along(&phone), &Along::Stay(count(1, 1, 0)));
        let (tap, command) = phone.sends();
        assert!(!command.params().contains("reviewRound"));
        phone.ends(tap, recorded(&answered(verdict(1), "Staging")));
        assert_eq!(ended(&mut phone), [], "nobody has taken them");
    }
}

#[test]
fn the_link_is_only_there_when_the_notes_could_not_be_sent() {
    let mut phone = with_notes(count(1, 0, 0));
    phone.does(Event::WithoutNotes);
    assert_eq!(along(&phone), &Along::Go(count(1, 0, 0)));
}

/// "Your answer goes without these notes" was said about these notes and no others.
#[test]
fn a_changed_note_takes_the_choice_back() {
    let mut phone = with_notes(count(1, 0, 0));
    let tap = taps(&mut phone);
    phone.does(Event::NotesAre(tap, NotesAre::Staying(None)));
    // The same words come back as drafts, and that is no change of the person.
    phone.does(Event::Notes(now(count(1, 0, 0), 1)));
    phone.does(Event::WithoutNotes);
    phone.does(Event::Notes(now(count(1, 0, 0), 1)));
    assert_eq!(along(&phone), &Along::Stay(count(1, 0, 0)));
    phone.taps_send();
    phone.does(Event::Notes(now(count(1, 0, 0), 2)));
    assert_eq!(along(&phone), &Along::Go(count(1, 0, 0)));
    assert_eq!(
        phone.page().armed,
        None,
        "the first tap was for something else"
    );
}

/// The third state. New notes are recorded with the answer or not at all, so only what went before it can be there alone.
#[test]
fn what_went_before_the_answer_is_sent_although_the_answer_is_not() {
    let mut phone = with_notes(count(0, 2, 0));
    let tap = taps(&mut phone);
    phone.does(Event::Notes(now(count(0, 0, 0), 1)));
    phone.does(Event::NotesAre(tap, NotesAre::Ready(None)));
    let (tap, _) = phone.sent();
    phone.ends(tap, TapEnd::NotSent(NotSent::Unreachable));
    assert_eq!(ended(&mut phone), [VerdictEnd::NotTaken]);
    assert_eq!(along(&phone), &Along::Sent);

    // With new notes beside them, those are drafts again and go along with the next try.
    let mut phone = with_notes(count(1, 2, 0));
    let tap = taps(&mut phone);
    ready(&mut phone, tap);
    phone.ends(tap, TapEnd::NotSent(NotSent::Unreachable));
    phone.does(Event::Notes(now(count(1, 0, 0), 1)));
    assert_eq!(along(&phone), &Along::Go(count(1, 0, 0)));
}

/// When it may have arrived, nothing is claimed about the notes until the question was read.
#[test]
fn after_a_doubt_only_our_own_answer_says_what_became_of_the_notes() {
    for (record, end) in [
        (answered(verdict(1), "Staging"), VerdictEnd::Taken),
        (answered(verdict(1), "Production"), VerdictEnd::Over),
        (verdict(1), VerdictEnd::Open),
    ] {
        let mut phone = with_notes(count(1, 1, 0));
        let tap = taps(&mut phone);
        ready(&mut phone, tap);
        phone.does(Event::Notes(now(count(0, 0, 0), 1)));
        phone.ends(tap, unknown(None));
        assert_eq!(ended(&mut phone), [VerdictEnd::Unknown]);
        assert_eq!(phone.state(), &State::Unsure);
        assert_ne!(along(&phone), &Along::Sent);
        phone.waits(30 * SECOND).reads(Some(&record));
        assert_eq!(ended(&mut phone), [end]);
    }
}

#[test]
fn an_answer_waits_half_a_minute_for_its_notes() {
    let mut phone = with_notes(count(1, 0, 0));
    let tap = taps(&mut phone);
    phone.waits(30 * SECOND - 1);
    assert_eq!(phone.state(), &State::Sending);
    phone.waits(1);
    assert_eq!(phone.state(), &State::Open);
    assert_eq!(ended(&mut phone), [VerdictEnd::NotTaken]);
    assert!(matches!(along(&phone), Along::NotSent { .. }));
    // They come too late, and nothing leaves without a tap.
    phone.does(Event::NotesAre(tap, NotesAre::Ready(Some(ROUND.into()))));
    assert_eq!(phone.actions, []);
}

/// The page was closed or the app has ended meanwhile. The person finds the answer as it was, and why it's still there.
#[test]
fn a_page_that_was_closed_says_why_when_it_is_opened_again() {
    let mut phone = with_notes(count(1, 0, 0));
    phone.types(Field::Words, "Rather not").taps_send();
    phone.passes(SECOND);
    phone.taps_send();
    let [Action::TakeNotes { tap, .. }] = phone.actions[..] else {
        panic!("first the notes");
    };
    phone.actions.clear();
    phone.does(Event::Close);
    assert!(!phone.question.is_over(), "somebody has to wait for them");
    let problem = NotesProblem::AttachmentChanged;
    phone.does(Event::NotesAre(
        tap,
        NotesAre::Staying(Some(problem.clone())),
    ));
    assert!(phone.question.is_over());
    phone.starts_again(Some(listed(STUDIO, &verdict(1))));
    phone.does(Event::Notes(now(count(1, 0, 0), 7)));
    assert_eq!(phone.text(&Field::Words), "Rather not");
    let not_sent = Along::NotSent {
        count: count(1, 0, 0),
        problem: Some(problem),
    };
    assert_eq!(along(&phone), &not_sent);
    // A note was changed.
    phone.does(Event::Notes(now(count(1, 0, 0), 8)));
    assert_eq!(along(&phone), &Along::Go(count(1, 0, 0)));
    phone.starts_again(Some(listed(STUDIO, &verdict(1))));
    phone.does(Event::Notes(now(count(1, 0, 0), 1)));
    assert_eq!(along(&phone), &Along::Go(count(1, 0, 0)));
}

/// The tap came before anybody knew whether there are notes.
#[test]
fn notes_that_the_page_has_not_named_stop_the_answer() {
    let mut phone = Phone::at(&verdict(1));
    phone.chooses("Staging");
    phone.passes(SECOND);
    phone.taps_send();
    assert_eq!(phone.actions, [], "it isn't known yet");
    assert_eq!(phone.state(), &State::Sending);
    phone.does(Event::Notes(now(count(1, 0, 0), 1)));
    assert_eq!(phone.actions, []);
    let notice = Notice::NotDone(What::Answer, Why::NewNotes);
    assert_eq!(phone.page().notice, Some(notice));
    assert_eq!(along(&phone), &Along::Go(count(1, 0, 0)));

    let mut phone = Phone::at(&verdict(1));
    phone.chooses("Staging");
    phone.passes(SECOND);
    phone.taps_send();
    phone.does(Event::Notes(NotesNow::default()));
    assert_eq!(phone.sent().1.operation(), "ask.persist_answer");
}

/// While the notes were on their way, the question has changed or was answered elsewhere.
#[test]
fn an_answer_to_an_older_version_does_not_leave_behind_its_notes() {
    let mut phone = with_notes(count(1, 0, 0));
    let tap = taps(&mut phone);
    phone.is_listed(&verdict(2));
    phone.does(Event::NotesAre(tap, NotesAre::Ready(Some(ROUND.into()))));
    assert_eq!(ended(&mut phone), [VerdictEnd::NotTaken]);
    assert_eq!(phone.page().notice, Some(Notice::Updated));

    let mut phone = with_notes(count(1, 0, 0));
    let tap = taps(&mut phone);
    phone.is_listed(&answered(verdict(1), "Production"));
    assert_eq!(ended(&mut phone), [VerdictEnd::NotTaken]);
    phone.does(Event::NotesAre(tap, NotesAre::Ready(Some(ROUND.into()))));
    assert_eq!(phone.actions, []);
}

/// It has moved with its Fonso while the notes were on their way.
#[test]
fn the_answer_goes_where_the_question_is_by_then() {
    let mut phone = with_notes(count(1, 0, 0));
    let tap = taps(&mut phone);
    phone.does(Event::Listed(listed(HOME, &verdict(1))));
    phone.does(Event::NotesAre(tap, NotesAre::Ready(None)));
    let actions = std::mem::take(&mut phone.actions);
    let [Action::Send { computer, .. }] = &actions[..] else {
        panic!("{actions:?}");
    };
    assert_eq!(computer.as_str(), HOME);
}

/// Nobody can tell from the code whether it's about a note or about the answer. So the person gets the way out, too.
#[test]
fn an_answer_that_is_refused_with_its_notes_offers_to_go_without_them() {
    let mut phone = with_notes(count(1, 0, 0));
    let tap = taps(&mut phone);
    ready(&mut phone, tap);
    phone.ends(tap, refused("invalid_anchor", None));
    let not_sent = Along::NotSent {
        count: count(1, 0, 0),
        problem: Some(NotesProblem::Refused("invalid_anchor".into())),
    };
    assert_eq!(along(&phone), &not_sent);
}

/// Whoever sends has followed the Fonso before it says this. If the question is still open there, only its review is gone, and
/// the answer can go alone. If not, the question has ended.
#[test]
fn a_review_that_is_gone_does_not_keep_the_answer_back() {
    let mut phone = with_notes(count(1, 0, 0));
    let tap = taps(&mut phone);
    ready(&mut phone, tap);
    phone.ends(tap, refused("review_not_found", None));
    assert_eq!(
        phone.page().notice,
        Some(Notice::NotDone(What::Answer, Why::Ended))
    );
    let actions = std::mem::take(&mut phone.actions);
    let reading = actions.iter().find_map(|action| match action {
        Action::Read { reading, computer } if computer.as_str() == STUDIO => Some(*reading),
        _ => None,
    });
    let reading = reading.expect("it's asked whether the question is still open");
    phone.does(Event::Read(reading, answer(Some(&verdict(1)))));
    let not_sent = Along::NotSent {
        count: count(1, 0, 0),
        problem: Some(NotesProblem::ReviewGone),
    };
    assert_eq!(along(&phone), &not_sent);
    phone.does(Event::WithoutNotes);
    assert_eq!(along(&phone), &Along::Stay(count(1, 0, 0)));
    assert_eq!(phone.page().can.send, Ok(()));
}

#[test]
fn an_empty_note_is_only_said() {
    let mut phone = Phone::at(&verdict(1));
    let mut notes = now(count(0, 0, 0), 1);
    notes.with.cannot = 1;
    phone.does(Event::Notes(notes));
    let document = phone.page().document.as_ref().expect("a document");
    assert_eq!((document.cannot, &document.along), (1, &Along::Nothing));
    phone.chooses("Staging");
    assert_eq!(phone.sends().1.operation(), "ask.persist_answer");
}

// Notes on a version that was replaced

fn waits(on: &[(&str, usize)]) -> NotesWaiting {
    let on = on.iter();
    NotesWaiting {
        on: on
            .map(|(artifact, notes)| ((*artifact).to_owned(), count(*notes, 0, 0)))
            .collect(),
        ..NotesWaiting::default()
    }
}

fn document(artifact: &str, here: usize, earlier: Option<(usize, &str)>) -> DocumentNotes {
    DocumentNotes {
        artifact: artifact.to_owned(),
        here: count(here, 0, 0),
        earlier: earlier.map(|(notes, opens)| EarlierNotes {
            count: count(notes, 0, 0),
            opens: opens.to_owned(),
        }),
    }
}

fn on_removed(notes: usize) -> WaitingNotes {
    WaitingNotes {
        documents: Vec::new(),
        on_removed: count(notes, 0, 0),
    }
}

/// The attachments of a recorded question whose document was replaced twice.
fn replaced_twice() -> Value {
    let path = "phone-watch-v1/ask.watch_pending_for_user/attachment-revised-twice.json";
    sample(path)["changed"][0]["row"]["attachments"].clone()
}

#[test]
fn the_page_counts_the_notes_on_earlier_versions_and_names_the_newest_that_has_any() {
    let [first, second, third] = [1, 2, 3].map(|n| format!("art_{n:016}"));
    let (first, second, third) = (&*first, &*second, &*third);
    let mut phone = Phone::at(&with(plain(4), &json!({ "attachments": replaced_twice() })));
    assert_eq!(phone.page().waiting, WaitingNotes::default());
    for (on, expected) in [
        (
            &[(first, 1), (second, 2)][..],
            document(third, 0, Some((3, second))),
        ),
        (
            &[(first, 1), (third, 1)],
            document(third, 1, Some((1, first))),
        ),
        (&[(first, 1)], document(third, 0, Some((1, first)))),
        (&[(third, 2)], document(third, 2, None)),
    ] {
        phone.does(Event::Waiting(waits(on)));
        assert!(phone.has_changed);
        let waiting = &phone.page().waiting;
        assert_eq!(waiting.documents, [expected]);
        assert_eq!(waiting.on_removed, count(0, 0, 0));
    }
    // An answer to a note isn't lost to sight either.
    let mut answers = waits(&[]);
    answers.on.insert(first.to_owned(), count(0, 1, 0));
    phone.does(Event::Waiting(answers));
    let earlier = phone.page().waiting.documents[0].earlier.clone();
    assert_eq!(earlier.expect("one is there").count, count(0, 1, 0));

    // They stay on the phone when the question has ended, and the page goes on saying it.
    phone.does(Event::Waiting(waits(&[(first, 1)])));
    let ended = with(
        answered(plain(4), "Staging"),
        &json!({ "attachments": replaced_twice() }),
    );
    phone.is_listed(&ended);
    assert!(matches!(phone.state(), State::Settled(_)));
    let expected = document(third, 0, Some((1, first)));
    assert_eq!(phone.page().waiting.documents, [expected]);
    phone.does(Event::Waiting(NotesWaiting::default()));
    assert_eq!(phone.page().waiting, WaitingNotes::default());
}

#[test]
fn notes_on_a_document_that_was_taken_out_are_counted_for_the_whole_question() {
    let mut phone = Phone::at(&with(plain(1), &json!({ "attachments": replaced_twice() })));
    let first = "art_0000000000000001";
    phone.does(Event::Waiting(waits(&[(first, 1), ("art_of_the_talk", 1)])));
    assert_eq!(phone.page().waiting.on_removed, count(1, 0, 0));
    let talk = json!([{ "who": "agent", "text": "This one, too.", "atMs": 1, "attachments": [
        { "kind": "file", "artifactId": "art_of_the_talk", "title": "costs.md" },
    ]}]);
    phone.is_listed(&with(plain(2), &json!({ "thread": talk })));
    let waiting = &phone.page().waiting;
    assert_eq!(waiting.documents, [document("art_of_the_talk", 1, None)]);
    assert_eq!(waiting.on_removed, count(1, 0, 0));
    phone.is_listed(&plain(3));
    assert_eq!(phone.page().waiting, on_removed(2));
}

/// The question names the document of its review only by the review, so its artifact is on no row.
#[test]
fn the_document_of_the_review_is_none_that_was_taken_out() {
    let mut phone = Phone::at(&verdict(1));
    let mut waiting = waits(&[("art_reviewed", 2), ("art_removed", 1)]);
    waiting.looks_for_the_reviewed = true;
    phone.does(Event::Waiting(waiting.clone()));
    assert_eq!(phone.page().waiting, WaitingNotes::default());
    waiting.looks_for_the_reviewed = false;
    waiting.reviewed = Some("art_reviewed".to_owned());
    phone.does(Event::Waiting(waiting));
    assert_eq!(phone.page().waiting, on_removed(1));
}

#[test]
fn what_cannot_be_read_of_the_versions_before_counts_as_none() {
    for earlier in [
        json!(null),
        json!("art_before"),
        json!({ "artifactId": "art_before" }),
        json!([7, {}, { "artifactId": 7 }, { "artifactId": " " }, "art_before"]),
    ] {
        let now = json!([{ "kind": "file", "artifactId": "art_now", "earlier": earlier }]);
        let mut phone = Phone::at(&with(plain(1), &json!({ "attachments": now })));
        phone.does(Event::Waiting(waits(&[("art_before", 1), ("art_now", 1)])));
        let waiting = &phone.page().waiting;
        assert_eq!(waiting.documents, [document("art_now", 1, None)]);
        assert_eq!(waiting.on_removed, count(1, 0, 0), "{earlier}");
    }
}
