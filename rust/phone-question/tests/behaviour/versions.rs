//! The question changes at every point, and a settled one opens again.

use phone_question::{
    AnsweredBy, Answering, Command, Event, Field, Notice, OwnWordsFor, Settled, State, What, Why,
};
use serde_json::json;

use crate::support::{
    MINUTE, Phone, answered, answered_form, chosen, chosen_option, form, of, own_of, plain,
    recorded, refused, row, second_round, unknown, with,
};

#[test]
fn before_the_first_touch_everything_follows_the_new_recommendation() {
    let mut phone = Phone::at(&form(1, 1));
    let mut next = form(2, 1);
    let questions = &mut next["rounds"][0]["questions"];
    questions[0]["recommended"] = "a".into();
    questions[1]["recommended"] = json!([]);
    questions[2]["recommended"] = "Pier".into();
    questions[4]["recommended"] = 1.into();
    let number = phone.number(&of("codeName"));
    phone.is_listed(&next);
    assert_eq!(phone.page().notice, Some(Notice::Updated));
    assert_eq!(chosen(phone.page(), "the_route"), ["a"]);
    assert_eq!(chosen(phone.page(), "platforms"), [""; 0]);
    assert_eq!(phone.text(&of("codeName")), "Pier");
    assert_eq!(phone.number(&of("codeName")), number + 1);
    assert_eq!(phone.text(&of("share")), "1");
    assert_eq!(phone.stored, None);
}

#[test]
fn while_somebody_types_what_fits_stays_and_no_field_is_written() {
    let mut phone = Phone::at(&form(1, 1));
    phone.picks("the_route", "a");
    phone.types(own_of("platforms"), "A watch");
    phone.types(of("codeName"), "Half a na");
    phone.types(of("notes"), "Long ones");
    phone.types(of("share"), "0.");
    let mut next = form(2, 1);
    // The service hands along what the older versions asked.
    next["revisions"] = json!([{ "revision": 1, "questions": crate::support::questions() }]);
    let questions = next["rounds"][0]["questions"]
        .as_array_mut()
        .expect("questions");
    // The chosen option is gone, one with several has lost its only tick, and a short text may be long now.
    questions[0]["options"] = json!([{ "id": "b", "label": "B" }, { "id": "c", "label": "C" }]);
    questions[1]["options"] = json!([{ "id": "y", "label": "Y" }]);
    questions[2]["kind"] = "long_text".into();
    questions.remove(3);
    let typed = [of("codeName"), of("share"), own_of("platforms")];
    let numbers = typed.each_ref().map(|field| phone.number(field));
    phone.is_listed(&next);
    assert_eq!(typed.each_ref().map(|field| phone.number(field)), numbers);
    assert_eq!(phone.text(&of("codeName")), "Half a na");
    assert_eq!(phone.text(&of("share")), "0.");
    assert_eq!(phone.text(&own_of("platforms")), "A watch");
    // Another option in its place would be a guess.
    assert_eq!(chosen(phone.page(), "the_route"), [""; 0]);
    assert!(row(phone.page(), "the_route").problem.is_some());
    // There's no field for these words any more, and they aren't lost.
    let own = &phone.page().own_words[0];
    assert_eq!(&*own.text, "Long ones");
    let title = Some("Notes".into());
    assert_eq!(
        own.what,
        OwnWordsFor::Question { title },
        "the title is only in the older version"
    );
    let mut third = next.clone();
    third["revision"] = 3.into();
    third["rounds"] = form(3, 1)["rounds"].clone();
    phone.is_listed(&third);
    assert_eq!(phone.text(&of("notes")), "Long ones");
    assert_eq!(phone.own_words(), [""; 0]);
}

#[test]
fn a_plain_question_keeps_the_words_and_an_option_that_is_still_there() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Both, but").chooses("Staging");
    phone.is_listed(&with(plain(2), &json!({ "question": "Which one now?" })));
    assert_eq!(chosen_option(phone.page()), Some("Staging"));
    assert_eq!(phone.text(&Field::Words), "Both, but");
    phone.is_listed(&with(
        plain(3),
        &json!({ "options": [{ "label": "Later" }] }),
    ));
    assert_eq!(chosen_option(phone.page()), None);
    assert_eq!(phone.text(&Field::Words), "Both, but");
    // It becomes a form, which has no field for them.
    phone.is_listed(&form(4, 1));
    assert_eq!(phone.own_words(), ["Both, but"]);
}

/// Until its end is known the page shows what was sent, and then the new version with the words in it.
#[test]
fn while_the_answer_is_on_its_way_the_new_version_waits() {
    let mut phone = Phone::at(&form(1, 1));
    phone.types(of("codeName"), "Pier");
    let (tap, _) = phone.sends();
    let mut next = form(2, 1);
    next["rounds"][0]["questions"][0]["title"] = "Another route".into();
    phone.is_listed(&next);
    assert_eq!(*phone.state(), State::Sending);
    assert_eq!(&*row(phone.page(), "the_route").title, "Route");
    phone.ends(tap, refused("ask_revised", None));
    assert_eq!(*phone.state(), State::Open);
    assert_eq!(phone.page().notice, Some(Notice::Updated));
    assert_eq!(&*row(phone.page(), "the_route").title, "Another route");
    assert_eq!(phone.text(&of("codeName")), "Pier");
    assert!(matches!(
        phone.sends().1,
        Command::Answer { revision: 2, .. }
    ));
}

#[test]
fn an_older_version_that_comes_late_changes_nothing() {
    let mut phone = Phone::at(&plain(2));
    phone.is_listed(&plain(1));
    assert!(!phone.has_changed);
    phone.is_listed(&answered(plain(2), "Staging"));
    phone.is_listed(&plain(2));
    assert!(matches!(phone.state(), State::Settled(_)));
}

fn answers(name: &str) -> serde_json::Value {
    json!({ "the_route": "b", "platforms": ["x"], "codeName": name, "notes": "", "share": 0.5 })
}

/// The next round asks for something else, but one of its questions has the id of an earlier one.
fn next_round(name: &str) -> serde_json::Value {
    let first = answered_form(form(1, 1), 1, &answers(name));
    let questions = json!([{ "id": "codeName", "kind": "text", "title": "The second name", "recommended": "Two" }]);
    second_round(first, 2, &questions)
}

#[test]
fn a_settled_form_opens_again_with_the_next_round() {
    let mut phone = Phone::at(&form(1, 1));
    phone.types(of("codeName"), "Pier");
    let (tap, _) = phone.sends();
    phone.ends(
        tap,
        recorded(&answered_form(form(1, 1), 1, &answers("Pier"))),
    );
    assert!(matches!(phone.state(), State::Settled(_)));
    phone.is_listed(&next_round("Pier"));
    assert_eq!(*phone.state(), State::Open);
    assert_eq!(phone.page().notice, Some(Notice::Updated));
    assert_eq!(phone.text(&of("codeName")), "Two");
    assert_eq!(phone.own_words(), [""; 0]);
    let Some(Answering::Form { earlier, .. }) = &phone.page().answering else {
        panic!("a form");
    };
    assert_eq!(earlier.len(), 1);

    // Somebody else answers the second one. That the first answer was ours doesn't make this one ours.
    let second = answered_form(next_round("Pier"), 2, &json!({ "codeName": "Quay" }));
    phone.is_listed(&second);
    let State::Settled(Settled::Answered { by, .. }) = phone.state() else {
        panic!("{:?}", phone.state());
    };
    assert_eq!(*by, Some(AnsweredBy::Elsewhere));
}

#[test]
fn a_question_that_is_asked_anew_opens_again() {
    let mut phone = Phone::at(&plain(1));
    phone.chooses("Staging");
    let (tap, _) = phone.sends();
    phone.ends(tap, recorded(&answered(plain(1), "Staging")));
    phone.is_listed(&plain(2));
    assert_eq!(*phone.state(), State::Open);
    assert_eq!(chosen_option(phone.page()), None);
    phone.is_listed(&answered(plain(2), "Staging"));
    let State::Settled(Settled::Answered { by, .. }) = phone.state() else {
        panic!("{:?}", phone.state());
    };
    assert_eq!(
        *by,
        Some(AnsweredBy::Elsewhere),
        "ours was for the first version"
    );
}

/// The answer to the first round is recorded, but the list has the second round before the end of the tap comes.
#[test]
fn the_end_of_an_answer_to_round_one_never_touches_round_two() {
    for end in [
        recorded(&answered_form(form(1, 1), 1, &answers("Pier"))),
        refused(
            "conflict",
            Some(&answered_form(form(1, 1), 1, &answers("Quay"))),
        ),
        refused("invalid_answers", None),
        unknown(None),
        unknown(Some(&form(1, 1))),
    ] {
        let mut phone = Phone::at(&form(1, 1));
        phone.types(of("codeName"), "Pier");
        let (tap, _) = phone.sends();
        phone.is_listed(&next_round("Pier"));
        assert_eq!(*phone.state(), State::Open);
        assert_eq!(phone.text(&of("codeName")), "Two");
        phone.types(of("codeName"), "Pier");
        let page = phone.page().clone();
        phone.ends(tap, end);
        assert_eq!(*phone.page(), page);
        assert_eq!(*phone.state(), State::Open);
        assert_eq!(phone.text(&of("codeName")), "Pier");
    }
}

/// Nobody knows about the first answer, and then the second round is there, answered in the first one by somebody else.
#[test]
fn an_answer_to_round_one_in_doubt_is_never_shown_as_sent_in_round_two() {
    for (name, notice) in [("Pier", Notice::Updated), ("Quay", Notice::Updated)] {
        let mut phone = Phone::at(&form(1, 1));
        phone.types(of("codeName"), "Pier");
        let (tap, _) = phone.sends();
        phone.ends(tap, unknown(None)).waits(MINUTE / 2);
        phone.reads(Some(&next_round(name)));
        assert_eq!(*phone.state(), State::Open);
        assert_eq!(phone.page().notice, Some(notice));
        assert_eq!(phone.text(&of("codeName")), "Two");
        // What was typed for the first round and not recorded isn't lost.
        let left: &[&str] = if name == "Pier" { &[] } else { &["Pier"] };
        assert_eq!(phone.own_words(), left);
    }
}

/// The same for a question without rounds: an answer to the first version says nothing about the second.
#[test]
fn an_answer_to_the_first_version_in_doubt_ends_with_the_second() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Both");
    let (tap, _) = phone.sends();
    phone.ends(tap, unknown(None));
    phone.is_listed(&plain(2));
    assert_eq!(*phone.state(), State::Open);
    assert_eq!(phone.page().notice, Some(Notice::Updated));
    assert_eq!(phone.text(&Field::Words), "Both");
    // The person types the same again, somebody else answers it.
    phone.is_listed(&answered(plain(2), "Both"));
    let State::Settled(Settled::Answered { by, .. }) = phone.state() else {
        panic!("{:?}", phone.state());
    };
    assert_eq!(*by, Some(AnsweredBy::Elsewhere));
    assert_eq!(phone.own_words(), ["Both"]);
}

#[test]
fn a_dismissal_of_the_first_version_in_doubt_ends_with_the_second() {
    let mut phone = Phone::at(&plain(1));
    let (tap, _) = phone.dismisses();
    phone.ends(tap, unknown(None));
    assert_eq!(phone.page().notice, Some(Notice::Settling(What::Dismiss)));
    phone.is_listed(&plain(2));
    assert_eq!(phone.page().notice, Some(Notice::Updated));
    assert_eq!(phone.page().can.dismiss, Ok(()));
}

#[test]
fn a_dismissal_in_doubt_that_did_nothing_says_so() {
    let mut phone = Phone::at(&plain(1));
    let (tap, _) = phone.dismisses();
    phone.ends(tap, unknown(None)).waits(MINUTE / 2);
    phone.reads(Some(&plain(1)));
    let notice = Notice::NotDone(What::Dismiss, Why::Unknown);
    assert_eq!(phone.page().notice, Some(notice));
}

/// The field was written anew in the same moment in which somebody typed into it. What was typed counts.
#[test]
fn typing_into_the_older_field_wins_and_the_screen_is_told() {
    let mut phone = Phone::at(&form(1, 1));
    let old = phone.number(&of("codeName"));
    let mut next = form(2, 1);
    next["rounds"][0]["questions"][2]["recommended"] = "Pier".into();
    phone.is_listed(&next);
    assert_eq!(phone.number(&of("codeName")), old + 1);
    phone.does(Event::Typed {
        field: of("codeName"),
        number: old,
        text: "Harbor!".into(),
    });
    assert_eq!(phone.text(&of("codeName")), "Harbor!");
    assert_eq!(phone.number(&of("codeName")), old + 2);
    assert!(phone.has_changed);
}
