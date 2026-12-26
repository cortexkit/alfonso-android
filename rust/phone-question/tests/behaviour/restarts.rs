//! Android ends the app at each step, and the person opens the page again.

use phone_question::{
    AnsweredBy, Command, Event, Field, HalfWritten, NotSent, Notice, Opening, Settled, State,
    TapEnd,
};
use serde_json::{Value, json};

use crate::support::{
    Phone, SECOND, STUDIO, answered, chosen, chosen_option, form, listed, of, opening, own_of,
    plain, with,
};

#[test]
fn what_was_typed_and_chosen_is_there_again_once() {
    let steps: [fn(&mut Phone); 7] = [
        |phone| {
            phone.types(of("codeName"), "Pi");
        },
        |phone| {
            phone.types(of("codeName"), "Pier");
        },
        |phone| {
            phone.picks("the_route", "a");
        },
        |phone| {
            phone.types(own_of("platforms"), "A watch");
        },
        |phone| {
            phone.types(of("share"), "0.");
        },
        |phone| {
            phone.types(Field::Back, "Why?");
        },
        |phone| {
            phone.types(Field::Note, "Tomorrow");
        },
    ];
    let mut phone = Phone::at(&form(1, 1));
    for step in steps {
        step(&mut phone);
        phone.waits(500);
        let before = phone.page().clone();
        phone.starts_again(Some(listed(STUDIO, &form(1, 1))));
        phone.reads(Some(&form(1, 1)));
        let mut after = phone.page().clone();
        after.number = before.number;
        assert_eq!(shape(&after), shape(&before));
        assert_eq!(phone.page().notice, None);
    }
    assert_eq!(chosen(phone.page(), "the_route"), ["a"]);
    assert_eq!(phone.text(&Field::Back), "Why?");
}

/// The page without the numbers of its fields, which begin anew.
fn shape(page: &phone_question::Page) -> String {
    let text = format!("{page:#?}");
    let lines = text
        .lines()
        .filter(|line| !line.trim().starts_with("number: ") || line.contains('"'));
    lines.collect::<Vec<_>>().join("\n")
}

#[test]
fn it_is_kept_half_a_second_after_the_last_change_or_when_the_page_goes() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "B").waits(499);
    assert_eq!(phone.stored, None);
    phone.types(Field::Words, "Bo").waits(499);
    assert_eq!(phone.stored, None);
    phone.waits(1);
    assert!(phone.stored.is_some());

    // Whoever types without a pause doesn't lose more than five seconds.
    let mut phone = Phone::at(&plain(1));
    let mut text = String::new();
    for _ in 0..13 {
        text.push('a');
        phone.types(Field::Words, &text).waits(400);
    }
    assert!(phone.stored.is_some());

    for event in [Event::Close, Event::Back] {
        let mut phone = Phone::at(&plain(1));
        phone.types(Field::Words, "Both").does(event);
        assert!(phone.stored.is_some());
    }
    // And what was deleted again isn't kept.
    phone.types(Field::Words, "").waits(500);
    assert_eq!(phone.stored, None);
}

/// It's sealed, but the question's own words don't belong into it, and an option's name is one of them.
#[test]
fn none_of_the_questions_words_are_kept() {
    let mut phone = Phone::at(&plain(1));
    phone.chooses("Staging");
    phone.sends();
    let kept = phone.stored.clone().expect("it's kept");
    let text = String::from_utf8(kept.bytes().to_vec()).expect("a text");
    for word in ["Staging", "Which", "Production"] {
        assert!(!text.contains(word), "{text}");
    }
    assert_eq!(
        format!("{kept:?}"),
        format!("HalfWritten({} bytes)", text.len())
    );
}

#[test]
fn an_answer_that_was_on_its_way_is_recognized_after_the_start() {
    for (choose, recorded) in [(true, "Staging"), (false, "Both")] {
        let send = |phone: &mut Phone| {
            if choose {
                phone.chooses("Staging");
            } else {
                phone.types(Field::Words, "Both");
            }
            phone.sends();
        };
        // It had arrived. The list still has the question for a moment, or not.
        let over = answered(plain(1), recorded);
        for row in [Some(listed(STUDIO, &plain(1))), None] {
            let mut phone = Phone::at(&plain(1));
            send(&mut phone);
            let is_listed = row.is_some();
            phone.starts_again(row);
            phone.reads(Some(&over));
            let State::Settled(Settled::Answered { by, .. }) = phone.state() else {
                panic!("{:?}", phone.state());
            };
            assert_eq!(*by, Some(AnsweredBy::Here));
            assert_eq!(phone.page().notice, is_listed.then_some(Notice::AnswerSent));
            assert_eq!(phone.stored, None);
            assert_eq!(phone.own_words(), [""; 0]);
        }
        // It hadn't. The person decides again, with both taps.
        let mut phone = Phone::at(&plain(1));
        send(&mut phone);
        phone.starts_again(Some(listed(STUDIO, &plain(1))));
        phone.reads(Some(&plain(1)));
        assert_eq!(*phone.state(), State::Open);
        assert_eq!(phone.page().armed, None);
        if choose {
            assert_eq!(chosen_option(phone.page()), Some("Staging"));
        } else {
            assert_eq!(phone.text(&Field::Words), "Both");
        }
        phone.passes(SECOND);
        assert_eq!(phone.taps_send().actions, []);
    }
}

#[test]
fn a_question_back_that_was_on_its_way_is_there_once() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Back, "Why?").asks_back();
    let (_, Command::AskBack { at, .. }) = phone.sent() else {
        panic!("a question back");
    };
    let row = with(
        plain(1),
        &json!({ "thread": [{ "who": "user", "text": "Why?", "atMs": at }] }),
    );
    let stored = phone.stored.clone();
    phone.starts_again(Some(listed(STUDIO, &row)));
    assert_eq!(phone.text(&Field::Back), "");
    assert_eq!(phone.page().thread.len(), 1);
    assert_eq!(phone.stored, None);

    // The list doesn't have it yet.
    phone.stored = stored;
    phone.starts_again(Some(listed(STUDIO, &plain(1))));
    assert_eq!(phone.text(&Field::Back), "Why?");
    phone.reads(Some(&plain(1))).is_listed(&row);
    assert_eq!(phone.text(&Field::Back), "");
    assert_eq!(phone.page().thread.len(), 1);
}

#[test]
fn words_for_an_older_version_come_back_with_a_line() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Both").does(Event::Close);
    phone.starts_again(Some(listed(STUDIO, &plain(3))));
    assert_eq!(phone.text(&Field::Words), "Both");
    assert_eq!(phone.page().notice, Some(Notice::Updated));
}

#[test]
fn words_for_a_question_that_is_over_or_away_can_be_read() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Both").does(Event::Close);
    let stored = phone.stored.clone();
    phone.starts_again(None);
    assert_eq!(*phone.state(), State::Looking);
    phone.reads(None);
    assert!(matches!(phone.state(), State::Gone { .. }));
    assert_eq!(phone.own_words(), ["Both"]);

    let away = Phone::opens(Opening {
        kept: stored,
        around: crate::support::around(&[(STUDIO, crate::support::SILENT)]),
        ..opening(None)
    });
    assert!(matches!(away.state(), State::Away { .. }));
    assert_eq!(away.own_words(), ["Both"]);
}

#[test]
fn what_cannot_be_read_counts_as_nothing() {
    let odd: [&[u8]; 4] = [b"", b"{", b"[1]", br#"{"version":99,"words":"x"}"#];
    for bytes in odd {
        let mut phone = Phone::opens(Opening {
            kept: Some(HalfWritten::new(bytes)),
            ..opening(Some(listed(STUDIO, &plain(1))))
        });
        phone
            .reads(Some(&plain(1)))
            .types(Field::Words, "Both")
            .waits(500);
        assert_eq!(phone.text(&Field::Words), "Both");
        let kept = phone.stored.expect("it's kept");
        let kept: Value = serde_json::from_slice(kept.bytes()).expect("JSON");
        assert_eq!(kept["words"], "Both");
    }
}

/// The first answer was on its way when the app ended. The person sent it once more, and that one surely didn't go. Then
/// the first one arrives after all, and it's still the person's.
#[test]
fn an_earlier_answer_in_doubt_outlives_a_later_one_that_was_not_sent() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Both");
    phone.sends();
    phone.starts_again(Some(listed(STUDIO, &plain(1))));
    phone.reads(Some(&plain(1)));
    let (tap, _) = phone.sends();
    phone.ends(tap, TapEnd::NotSent(NotSent::Unreachable));
    assert_eq!(phone.text(&Field::Words), "Both");
    phone.is_listed(&answered(plain(1), "Both"));
    let State::Settled(Settled::Answered { by, .. }) = phone.state() else {
        panic!("{:?}", phone.state());
    };
    assert_eq!(*by, Some(AnsweredBy::Here));
    assert_eq!(phone.page().notice, Some(Notice::AnswerSent));
    assert_eq!(phone.own_words(), [""; 0]);
    assert_eq!(phone.stored, None);
}
