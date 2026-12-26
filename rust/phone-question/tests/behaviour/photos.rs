//! Photos beside an answer and beside a question back: what the page offers, what goes along, and what becomes of them.

use phone_question::{
    Action, Command, Count, Event, Field, HowFar, KeptPhotos, NoPhoto, NotSent, NotYet, NotesAre,
    NotesNow, Notice, Photo, PhotoProblem, Photos, PhotosOf, Progress, State, TapEnd, TapId, What,
    Why, WithAnAnswer,
};
use serde_json::{Value, json};

use crate::support::{
    Phone, SECOND, answered, form, listed, photo, plain, recorded, refused, sample, unknown, with,
};

/// A plain question that takes photos.
fn asks() -> Value {
    with(plain(1), &json!({ "answerPhotos": true }))
}

fn with_photos(record: Value, count: usize) -> Value {
    let photos = vec![json!({ "artifactId": "a", "kind": "file", "title": "x.jpg" }); count];
    with(record, &json!({ "answerAttachments": photos }))
}

fn ids(photos: Option<&Photos>) -> Vec<&str> {
    let photos = photos.map_or(&[][..], |photos| &photos.photos);
    photos.iter().map(|photo| &photo.id[..]).collect()
}

fn kept(phone: &Phone) -> [Vec<&str>; 2] {
    let KeptPhotos { answer, back } = &phone.photos;
    [answer, back].map(|photos| photos.iter().map(|photo| &photo.id[..]).collect())
}

fn adds(phone: &mut Phone, of: PhotosOf, id: &str) {
    let photo = photo(id);
    assert_eq!(phone.question.may_add(of, &photo), Ok(()), "{id}");
    phone.does(Event::AddPhoto { of, photo });
}

/// Mila's question with an answer and two photos beside it.
fn half_written() -> Phone {
    let mut phone = Phone::at(&asks());
    phone.types(Field::Words, "This wall");
    adds(&mut phone, PhotosOf::Answer, "b");
    adds(&mut phone, PhotosOf::Answer, "a");
    phone
}

fn photos_of(command: &Command) -> Vec<&str> {
    let (Command::Answer { photos, .. } | Command::AskBack { photos, .. }) = command else {
        panic!("{command:?}");
    };
    photos.iter().map(|photo| &photo.id[..]).collect()
}

fn cannot_be_brought(phone: &mut Phone, tap: TapId) {
    phone.does(Event::PhotoStopped {
        tap,
        photo: "a".into(),
        why: PhotoProblem::Damaged,
    });
    phone.ends(tap, TapEnd::NotSent(NotSent::WithoutPhotos));
}

#[test]
fn an_answer_offers_photos_when_its_question_says_so_and_a_question_back_always() {
    let with_places = |places| Photos {
        photos: Vec::new(),
        can_add: Ok(places),
        can_remove: true,
    };
    for takes in [json!(true), json!(false), json!(null), json!("yes")] {
        let phone = Phone::at(&with(plain(1), &json!({ "answerPhotos": takes })));
        let expected = (takes == json!(true)).then(|| with_places(4));
        assert_eq!(phone.page().answer_photos, expected, "{takes}");
        assert_eq!(phone.page().back_photos, Some(with_places(4)));
    }
    let closed = Phone::at(&answered(asks(), "Staging"));
    assert_eq!(closed.page().answer_photos, None);
    assert_eq!(closed.page().back_photos, None);
    // A question about hiring can't be answered here, and so it takes no photos either.
    let hiring = with(asks(), &json!({ "purpose": "hire_decision" }));
    assert_eq!(Phone::at(&hiring).page().answer_photos, None);
}

#[test]
fn four_photos_are_the_most_and_nothing_else_goes() {
    let mut phone = half_written();
    let of = PhotosOf::Answer;
    let mut other = photo("c");
    other.mime = "application/pdf".into();
    assert_eq!(phone.question.may_add(of, &other), Err(NoPhoto::NotAPhoto));
    other = photo("c");
    other.size = 20 * 1024 * 1024 + 1;
    let limit = 20 * 1024 * 1024;
    assert_eq!(
        phone.question.may_add(of, &other),
        Err(NoPhoto::TooLarge { limit })
    );
    adds(&mut phone, of, "c");
    adds(&mut phone, of, "d");
    assert_eq!(
        phone.page().answer_photos.as_ref().expect("photos").can_add,
        Err(NoPhoto::Enough)
    );
    assert_eq!(
        phone.question.may_add(of, &photo("e")),
        Err(NoPhoto::Enough)
    );
    phone.does(Event::AddPhoto {
        of,
        photo: photo("e"),
    });
    assert_eq!(
        ids(phone.page().answer_photos.as_ref()),
        ["b", "a", "c", "d"]
    );
    // The same command can come twice.
    adds(&mut phone, of, "a");
    assert_eq!(kept(&phone), [vec!["b", "a", "c", "d"], vec![]]);
    // The other field has its own.
    adds(&mut phone, PhotosOf::Back, "e");
    phone.does(Event::RemovePhoto {
        of,
        photo: "a".into(),
    });
    assert_eq!(kept(&phone), [vec!["b", "c", "d"], vec!["e"]]);
}

#[test]
fn an_answer_takes_exactly_the_photos_that_stand_there() {
    let mut phone = half_written();
    let (tap, command) = phone.sends();
    assert_eq!(photos_of(&command), ["b", "a"]);
    // They stand still, like the words.
    let there = phone.page().answer_photos.clone().expect("photos");
    assert_eq!(
        (there.can_add, there.can_remove),
        (Err(NoPhoto::OnItsWay), false)
    );
    let of = PhotosOf::Answer;
    phone.does(Event::RemovePhoto {
        of,
        photo: "a".into(),
    });
    phone.does(Event::AddPhoto {
        of,
        photo: photo("c"),
    });
    assert_eq!(ids(phone.page().answer_photos.as_ref()), ["b", "a"]);
    // Their lines go when the answer is recorded, and not before.
    assert_eq!(kept(&phone), [vec!["b", "a"], vec![]]);
    phone.ends(
        tap,
        recorded(&with_photos(answered(asks(), "This wall"), 2)),
    );
    assert_eq!(phone.page().notice, Some(Notice::AnswerSent));
    assert_eq!(kept(&phone), [vec![""; 0], vec![]]);
    assert_eq!(phone.stored, None);
}

/// The first of the two taps was made on a page with other photos.
#[test]
fn another_photo_needs_both_taps_again() {
    for removes in [false, true] {
        let mut phone = half_written();
        phone.taps_send().passes(SECOND);
        let of = PhotosOf::Answer;
        phone.does(match removes {
            true => Event::RemovePhoto {
                of,
                photo: "a".into(),
            },
            false => Event::AddPhoto {
                of,
                photo: photo("c"),
            },
        });
        phone.taps_send();
        assert_eq!(phone.actions, []);
        assert!(phone.page().armed.is_some());
    }
}

#[test]
fn photos_go_with_a_form_and_with_a_verdict_and_its_notes() {
    let takes = json!({ "answerPhotos": true });
    let mut phone = Phone::at(&with(form(1, 1), &takes));
    adds(&mut phone, PhotosOf::Answer, "a");
    assert_eq!(photos_of(&phone.sends().1), ["a"]);

    let mut phone = Phone::at(&with(asks(), &json!({ "review": "rv_1" })));
    let notes = Count {
        notes: 1,
        answers: 0,
        marks: 0,
    };
    let with = WithAnAnswer {
        goes: notes,
        ..WithAnAnswer::default()
    };
    phone.does(Event::Notes(NotesNow {
        with,
        ..NotesNow::default()
    }));
    adds(&mut phone, PhotosOf::Answer, "a");
    phone.chooses("Staging").passes(SECOND);
    phone.taps_send();
    let taken = phone.actions.drain(..).find_map(|action| match action {
        Action::TakeNotes { tap, .. } => Some(tap),
        _ => None,
    });
    let tap = taken.expect("the notes come first");
    let round = r#"{"notes":[]}"#.to_owned();
    phone.does(Event::NotesAre(tap, NotesAre::Ready(Some(round.clone()))));
    let (_, command) = phone.sent();
    assert_eq!(photos_of(&command), ["a"]);
    assert!(matches!(command, Command::Answer { notes: Some(notes), .. } if notes == round));
}

#[test]
fn when_a_photo_cannot_go_everything_stands_in_its_field_again() {
    let mut phone = half_written();
    let (tap, _) = phone.sends();
    cannot_be_brought(&mut phone, tap);
    assert_eq!(*phone.state(), State::Open);
    assert_eq!(phone.text(&Field::Words), "This wall");
    let photos = phone.page().answer_photos.clone().expect("photos");
    let problems: Vec<_> = photos
        .photos
        .iter()
        .map(|its| its.problem.clone())
        .collect();
    assert_eq!(problems, [None, Some(PhotoProblem::Damaged)]);
    assert_eq!(
        phone.page().notice,
        Some(Notice::NotDone(What::Answer, Why::WithoutPhotos))
    );
    // With the next tap it's tried again.
    let (_, command) = phone.sends();
    assert_eq!(photos_of(&command), ["b", "a"]);
    let photos = phone.page().answer_photos.clone().expect("photos");
    assert!(photos.photos.iter().all(|its| its.problem.is_none()));

    let mut phone = Phone::at(&asks());
    phone.types(Field::Back, "Which one?");
    adds(&mut phone, PhotosOf::Back, "a");
    phone.asks_back();
    let (tap, command) = phone.sent();
    assert_eq!(photos_of(&command), ["a"]);
    let on_its_way = phone
        .page()
        .thread
        .last()
        .expect("it stands in the thread")
        .clone();
    assert_eq!(on_its_way.attachments[0].title.as_deref(), Some("a.jpg"));
    assert_eq!(ids(phone.page().back_photos.as_ref()), [""; 0]);
    assert_eq!(
        kept(&phone),
        [vec![], vec!["a"]],
        "its bytes are still needed"
    );
    cannot_be_brought(&mut phone, tap);
    assert_eq!(phone.text(&Field::Back), "Which one?");
    assert_eq!(ids(phone.page().back_photos.as_ref()), ["a"]);
}

#[test]
fn the_page_says_how_far_the_photos_are_and_they_can_be_taken_back() {
    let mut phone = half_written();
    let (tap, _) = phone.sends();
    let brings = |phone: &Phone| phone.page().sending.expect("it's on its way").brings_photos;
    assert_eq!(brings(&phone), None);
    let progress = Progress {
        brings_photos: true,
        can_be_taken_back: true,
        ..Progress::default()
    };
    phone.does(Event::Progress(tap, progress));
    assert_eq!(brings(&phone), Some(HowFar::default()));
    let half = HowFar {
        number: 2,
        of: 2,
        percent: 61,
    };
    phone.does(Event::PhotosAre(tap, half));
    assert_eq!(brings(&phone), Some(half));
    assert_eq!(*phone.state(), State::Sending);
    phone.does(Event::Recall);
    assert_eq!(phone.actions.pop(), Some(Action::Recall(tap)));
    phone.ends(tap, TapEnd::NotSent(NotSent::TakenBack));
    assert_eq!((phone.state(), &phone.page().notice), (&State::Open, &None));
    assert_eq!(phone.text(&Field::Words), "This wall");
    assert_eq!(ids(phone.page().answer_photos.as_ref()), ["b", "a"]);
}

#[test]
fn after_a_start_they_stand_where_they_stood() {
    let mut phone = half_written();
    phone.types(Field::Back, "Which one?");
    adds(&mut phone, PhotosOf::Back, "c");
    phone.starts_again(Some(listed(crate::support::STUDIO, &asks())));
    assert_eq!(ids(phone.page().answer_photos.as_ref()), ["b", "a"]);
    assert_eq!(ids(phone.page().back_photos.as_ref()), ["c"]);
    // It ends while the question back is on its way. Nobody knows whether it has arrived.
    phone.reads(Some(&asks()));
    phone.asks_back();
    let (_, command) = phone.sent();
    let Command::AskBack { at, .. } = command else {
        panic!("{command:?}");
    };
    phone.starts_again(Some(listed(crate::support::STUDIO, &asks())));
    assert_eq!(phone.text(&Field::Back), "Which one?");
    assert_eq!(ids(phone.page().back_photos.as_ref()), ["c"]);
    // It has, so the words and the photos of it go.
    let said = json!({ "thread": [{ "who": "user", "text": "Which one?", "atMs": at }] });
    phone.is_listed(&with(asks(), &said));
    assert_eq!(phone.text(&Field::Back), "");
    assert_eq!(kept(&phone), [vec!["b", "a"], vec![]]);
}

#[test]
fn when_the_question_ends_elsewhere_the_words_stay_and_the_photos_go() {
    let mut phone = half_written();
    phone.is_listed(&answered(asks(), "Staging"));
    assert_eq!(phone.own_words(), ["This wall"]);
    assert_eq!(kept(&phone), [vec![""; 0], vec![]]);
    assert!(phone.stored.is_some());

    // The same while they are on their way. Nobody needs them any more.
    let mut phone = half_written();
    let (tap, _) = phone.sends();
    let progress = Progress {
        brings_photos: true,
        can_be_taken_back: true,
        is_moving: false,
    };
    phone.does(Event::Progress(tap, progress));
    phone.is_listed(&answered(asks(), "Staging"));
    assert_eq!(phone.actions, [Action::Recall(tap)]);
    assert_eq!(phone.page().notice, Some(Notice::AlreadyAnswered));
    assert_eq!(kept(&phone), [vec![""; 0], vec![]]);
}

/// The Fonso has asked anew while the answer was on its way. The page only shows it once the answer has its end, and the photo
/// beside the question back is still there with its words.
#[test]
fn photos_stay_when_a_newer_version_has_come_during_an_answer() {
    let mut phone = half_written();
    phone.types(Field::Back, "Or this one?");
    adds(&mut phone, PhotosOf::Back, "c");
    let (tap, _) = phone.sends();
    phone.is_listed(&with(asks(), &json!({ "revision": 2 })));
    let taken = with_photos(answered(asks(), "This wall"), 2);
    phone.ends(tap, recorded(&taken));
    assert_eq!(phone.state(), &State::Open);
    assert_eq!(phone.text(&Field::Back), "Or this one?");
    assert_eq!(kept(&phone), [vec![], vec!["c"]]);
}

/// Its Fonso can have gone to a computer that this phone isn't paired with, and it can come back.
#[test]
fn as_long_as_the_question_is_gone_its_photos_stay_with_the_words() {
    let mut phone = half_written();
    phone.does(Event::NotListed);
    phone.reads(None);
    assert!(matches!(phone.state(), State::Gone { .. }));
    assert_eq!(phone.own_words(), ["This wall"]);
    assert_eq!(kept(&phone), [vec!["b", "a"], vec![]]);
    let photos = phone.page().answer_photos.clone().expect("they're shown");
    assert_eq!(photos.can_add, Err(NoPhoto::NotOpen));
    assert!(photos.can_remove);

    phone.is_listed(&asks());
    assert_eq!(phone.text(&Field::Words), "This wall");
    let again = phone.page().answer_photos.clone().expect("they're there");
    assert_eq!(again.photos, photos.photos);
}

/// The person sees one photo and taps, and just then a second one comes, or the first one goes.
#[test]
fn a_question_back_goes_only_from_a_page_with_the_same_words_and_photos() {
    let mut phone = Phone::at(&asks());
    phone.types(Field::Back, "This one?");
    adds(&mut phone, PhotosOf::Back, "a");
    let with_one = phone.page().number;
    adds(&mut phone, PhotosOf::Back, "b");
    let with_both = phone.page().number;
    phone.does(Event::AskBack { page: with_one });
    assert_eq!(phone.actions, []);
    assert_eq!(phone.page().sending, None);
    assert_eq!(
        (phone.page().number, &phone.page().notice),
        (with_both, &None)
    );
    assert_eq!(ids(phone.page().back_photos.as_ref()), ["a", "b"]);
    phone.does(Event::RemovePhoto {
        of: PhotosOf::Back,
        photo: "a".into(),
    });
    phone.does(Event::AskBack { page: with_both });
    assert_eq!(phone.actions, []);

    // What the person types is on the page from the first letter on, and a photo of the answer has nothing to do with it.
    let page = phone.page().number;
    adds(&mut phone, PhotosOf::Answer, "c");
    phone.types(Field::Back, "And this one?");
    phone.does(Event::AskBack { page });
    let (tap, command) = phone.sent();
    assert_eq!(photos_of(&command), ["b"]);

    // It has come back into its field, and a second tap that was already under way doesn't send it again.
    let empty = phone.page().number;
    phone.ends(tap, TapEnd::NotSent(NotSent::Unreachable));
    assert_eq!(phone.text(&Field::Back), "And this one?");
    phone.does(Event::AskBack { page: empty });
    assert_eq!(phone.actions, []);
    phone.asks_back();
    assert_eq!(photos_of(&phone.sent().1), ["b"]);
}

/// Two people can give the same word. Only the one with our photos is ours.
#[test]
fn the_same_answer_without_our_photos_is_somebody_elses() {
    for (count, is_ours) in [(2, true), (0, false), (1, false)] {
        let mut phone = half_written();
        let (tap, _) = phone.sends();
        let record = with_photos(answered(asks(), "This wall"), count);
        phone.ends(tap, unknown(Some(&record)));
        let expected = match is_ours {
            true => Notice::AnswerSent,
            false => Notice::AlreadyAnswered,
        };
        assert_eq!(phone.page().notice, Some(expected), "{count}");
    }
}

/// An answer never goes without its photos in silence.
#[test]
fn a_question_that_takes_no_photos_any_more_waits_until_they_are_taken_out() {
    let mut phone = half_written();
    phone.is_listed(&with(plain(2), &json!({ "answerPhotos": false })));
    let photos = phone
        .page()
        .answer_photos
        .clone()
        .expect("they still stand there");
    assert_eq!(photos.can_add, Err(NoPhoto::NotForThisQuestion));
    assert!(photos.can_remove);
    assert_eq!(phone.page().can.send, Err(NotYet::PhotosNotTaken));
    for photo in ["a", "b"] {
        let of = PhotosOf::Answer;
        phone.does(Event::RemovePhoto {
            of,
            photo: photo.into(),
        });
    }
    assert_eq!(phone.page().can.send, Ok(()));
    assert_eq!(phone.page().answer_photos, None);
}

#[test]
fn photos_alone_are_no_answer() {
    let mut phone = Phone::at(&asks());
    adds(&mut phone, PhotosOf::Answer, "a");
    adds(&mut phone, PhotosOf::Back, "b");
    assert_eq!(phone.page().can.send, Err(NotYet::Nothing));
    assert_eq!(phone.page().can.ask_back, Err(NotYet::Nothing));
}

#[test]
fn each_recorded_refusal_leaves_everything_in_its_field() {
    for (sample_of, why) in [
        ("refused-unknown", Why::WithoutPhotos),
        ("refused-expired", Why::WithoutPhotos),
        ("refused-incomplete", Why::WithoutPhotos),
        ("refused-pdf", Why::OnlyPhotos),
        ("refused-other-mime", Why::OnlyPhotos),
        ("refused-policy", Why::TakesNoPhotos),
        ("refused-too-many", Why::Refused("invalid_request".into())),
    ] {
        let recorded = sample(&format!("ask-attachments-v1/{sample_of}.json"));
        let code = recorded["reply"]["code"]
            .as_str()
            .expect("a code")
            .to_owned();
        let mut phone = half_written();
        let (tap, _) = phone.sends();
        phone.ends(tap, refused(&code, None));
        assert_eq!(
            phone.page().notice,
            Some(Notice::NotDone(What::Answer, why.clone()))
        );
        assert_eq!(phone.text(&Field::Words), "This wall");
        assert_eq!(ids(phone.page().answer_photos.as_ref()), ["b", "a"]);
        let can = phone.page().can.send;
        let is_blocked = why == Why::TakesNoPhotos;
        assert_eq!(
            can,
            if is_blocked {
                Err(NotYet::PhotosNotTaken)
            } else {
                Ok(())
            }
        );
    }
}

/// No log has the name of a photo.
#[test]
fn a_photo_prints_without_its_name() {
    let photo = Photo {
        name: "Garden of Ada.jpg".into(),
        ..photo("a")
    };
    assert!(!format!("{photo:?}").contains("Ada"));
}
