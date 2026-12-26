//! A Fonso on its way to another computer: what the dock and its page say, and where it is for a page that must not be wrong about it.

use std::sync::Arc;

use phone_views::{
    BoxId, ComputerName, Content, Input, OnTheWay, PairedComputer, Part, Reach, Saved, Standing,
    ViewId, WhereNow,
};

use crate::support::*;

/// The two computers of the recordings, by what they call themselves.
const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const CUT: &str = "00000000000000000000000000000001";

const PROGRESS: &str = include_str!("../../../phone-journey/fixtures/agent-move-v1/progress.json");

/// What the computer that a Fonso leaves has said about its place at this point of the recording.
fn recorded(case: &str) -> Value {
    let all: Value = serde_json::from_str(PROGRESS).expect("JSON");
    let mut all = all.as_array().expect("a list").iter();
    let reply = all.find(|one| one["case"] == case).expect("it's there");
    let reply = reply["reply_bytes"].as_str().expect("a text");
    let reply: Value = serde_json::from_str(reply).expect("JSON");
    with(reply["result"].clone(), value!({"agent_id": "ada"}))
}

fn computer(key: &str, box_id: &str) -> PairedComputer {
    PairedComputer {
        key: key.into(),
        name: key.into(),
        box_id: Some(BoxId::from(box_id)),
    }
}

/// studio, which has ada, and perhaps home-pc, which knows only that she isn't there.
fn phone(is_paired_with_both: bool) -> Phone {
    let mut phone = Phone::starts(Saved::default(), &[]);
    let mut computers = vec![computer("studio", A)];
    if is_paired_with_both {
        computers.push(computer("home-pc", B));
    }
    phone.handle(Input::Computers(computers));
    phone.reach("studio", Reach::Answering);
    phone.reads("studio", Part::Names, &names(1, &[name("ada")]));
    phone.reads("studio", Part::Fleet, &fleet(&[runs("ada")]));
    phone.reads("studio", Part::Places, &places(&[recorded("where-before")]));
    if is_paired_with_both {
        phone.reach("home-pc", Reach::Answering);
        phone.reads("home-pc", Part::Names, &names(1, &[name("ada")]));
        phone.reads("home-pc", Part::Fleet, &fleet(&[]));
        phone.reads("home-pc", Part::Places, &places(&[at_b(1, value!({}))]));
    }
    phone
}

/// What home-pc says as long as studio has ada, or once it has her itself.
fn at_b(epoch: i64, more: Value) -> Value {
    let (status, holder) = match epoch {
        1 => ("held_elsewhere", A),
        _ => ("held_here", B),
    };
    let place = with(
        place("ada", status, epoch),
        value!({ "holder_box": holder }),
    );
    with(place, more)
}

fn receives() -> Value {
    value!({"moving": {
        "cut_id": CUT, "side": "receiver", "step": "importing", "peer": A, "peer_name": "Computer A",
    }})
}

fn now(phone: &Phone) -> WhereNow {
    let mut all = phone.views.where_now(|_| true);
    all.remove(&"ada".into()).unwrap_or_default()
}

/// The row of the dock and the page of the Fonso have the same word.
fn standing(phone: &mut Phone) -> Standing {
    let in_the_dock = phone.fonso("ada").standing;
    phone.handle(Input::Shown(Some("ada".into())));
    let page = phone.views.take(ViewId::Fonso("ada".into()));
    let Some(Content::Fonso(news)) = page.map(|page| page.content) else {
        panic!("the page of the Fonso");
    };
    let on_its_page = news.facts.row.expect("it's known").standing;
    phone.handle(Input::Shown(None));
    assert_eq!(in_the_dock, on_its_page);
    in_the_dock
}

fn named(name: &str) -> Option<Arc<ComputerName>> {
    Some(Arc::new(ComputerName {
        name: name.into(),
        mark: None,
    }))
}

/// With both computers paired it's the name that the person has given, else the one that the computer has for itself.
#[test]
fn the_dock_and_the_page_say_where_a_fonso_moves_to() {
    for (is_paired_with_both, name) in [(true, "home-pc"), (false, "Computer B")] {
        let mut phone = phone(is_paired_with_both);
        let moves = |waiting| Standing::MovingTo {
            computer: named(name),
            waiting,
        };
        for (case, is) in [
            ("where-preparing", moves(false)),
            ("where-held", moves(false)),
            ("where-published", moves(true)),
        ] {
            phone.reads("studio", Part::Places, &places(&[recorded(case)]));
            assert_eq!(standing(&mut phone), is, "{case}");
        }
        // home-pc has her now, and says itself that it isn't done.
        if is_paired_with_both {
            phone.reads("home-pc", Part::Places, &places(&[at_b(2, receives())]));
        }
        for case in ["where-handed", "where-releasing"] {
            phone.reads("studio", Part::Places, &places(&[recorded(case)]));
            let standing = standing(&mut phone);
            let Standing::MovingTo { computer, .. } = standing else {
                panic!("{case}: {standing:?}");
            };
            assert_eq!(computer, named(name), "{case}");
        }
        if is_paired_with_both {
            phone.reads("home-pc", Part::Fleet, &fleet(&[runs("ada")]));
            phone.reads("home-pc", Part::Places, &places(&[at_b(2, value!({}))]));
        }
        phone.reads(
            "studio",
            Part::Places,
            &places(&[recorded("where-released")]),
        );
        let is = match is_paired_with_both {
            true => Standing::Idle { since: None },
            false => Standing::Elsewhere {
                name: Some("Computer B".into()),
                not_paired: true,
            },
        };
        assert_eq!(standing(&mut phone), is);
    }
}

/// A computer without a name doesn't take the row away.
#[test]
fn a_move_to_a_computer_without_a_name_is_still_a_move() {
    let mut phone = phone(false);
    let mut place = recorded("where-preparing");
    place["moving"]["peer_name"] = Value::Null;
    phone.reads("studio", Part::Places, &places(&[place]));
    let is = Standing::MovingTo {
        computer: None,
        waiting: false,
    };
    assert_eq!(standing(&mut phone), is);
}

#[test]
fn where_a_fonso_is_now_follows_the_recorded_move() {
    for is_paired_with_both in [true, false] {
        let mut phone = phone(is_paired_with_both);
        let name = if is_paired_with_both {
            "home-pc"
        } else {
            "Computer B"
        };
        let moves = Some(OnTheWay {
            cut: CUT.into(),
            from: Some(A.into()),
            to: Some(B.into()),
            to_name: named(name),
        });
        for (case, on, moves) in [
            ("where-before", A, None),
            ("where-preparing", A, moves.clone()),
            ("where-published", A, moves.clone()),
            ("where-handed", B, moves.clone()),
            ("where-releasing", B, moves),
            ("where-released", B, None),
        ] {
            phone.reads("studio", Part::Places, &places(&[recorded(case)]));
            let on = Some(on.into());
            assert_eq!(now(&phone), WhereNow { on, moves }, "{case}");
        }
    }
}

/// Only home-pc can be asked, and it says from whom it takes her.
#[test]
fn the_computer_that_gets_the_fonso_names_both() {
    let mut phone = phone(true);
    phone.reach("studio", Reach::Silent { last_answer: None });
    phone.reads("home-pc", Part::Places, &places(&[at_b(2, receives())]));
    let its = now(&phone);
    assert_eq!(its.on.as_deref(), Some(B));
    let moves = its.moves.expect("it moves");
    assert_eq!(
        (moves.from.as_deref(), moves.to.as_deref()),
        (Some(A), Some(B))
    );
    assert_eq!(moves.to_name, named("home-pc"));
}

/// Each of these is enough for "nobody knows where it is".
#[test]
fn nobody_knows_where_a_fonso_is_as_soon_as_something_speaks_against_it() {
    let unknown = |phone: &Phone, what: &str| {
        assert_eq!(now(phone).on, None, "{what}");
    };
    let mut one = phone(true);
    assert_eq!(now(&one).on.as_deref(), Some(A));
    let is_studio = |key: &phone_views::ComputerKey| key.as_str() == "studio";
    let earlier = one.views.where_now(|key| !is_studio(key));
    let its = earlier.get(&"ada".into()).and_then(|its| its.on.as_deref());
    assert_eq!(its, Some(A), "home-pc is as good a witness");
    assert!(one.views.where_now(|_| false).is_empty());

    let stale = with(recorded("where-before"), value!({"stale": true}));
    one.reads("studio", Part::Places, &places(&[stale]));
    one.reach("home-pc", Reach::Silent { last_answer: None });
    unknown(&one, "the only one that answers isn't sure");

    let mut one = phone(true);
    one.reads("home-pc", Part::Places, &places(&[at_b(2, value!({}))]));
    one.reach("home-pc", Reach::Silent { last_answer: None });
    unknown(&one, "a silent one has had it later");

    let mut one = phone(true);
    let mine = with(at_b(1, value!({})), value!({"holder_box": B}));
    one.reads("home-pc", Part::Places, &places(&[mine]));
    unknown(&one, "two sure ones contradict each other");

    let mut one = phone(false);
    one.reads(
        "studio",
        Part::Places,
        &places(&[place("ada", "archived", 2)]),
    );
    unknown(&one, "it rests in the archive");
    one.reads(
        "studio",
        Part::Places,
        &places(&[place("ada", "unclaimed", 0)]),
    );
    unknown(
        &one,
        "it has never moved, and nobody has written down where it is",
    );
    let nameless = with(
        place("ada", "held_elsewhere", 3),
        value!({"holder_box": null, "holder_name": "Lab"}),
    );
    one.reads("studio", Part::Places, &places(&[nameless]));
    unknown(&one, "it's on another one, and nobody says on which");
    let handed = recorded("where-handed");
    one.reads(
        "studio",
        Part::Places,
        &places(std::slice::from_ref(&handed)),
    );
    assert_eq!(now(&one).on.as_deref(), Some(B));
    one.reach("studio", Reach::Connecting { last_answer: None });
    assert_eq!(now(&one), WhereNow::default(), "nobody answers");
}

/// With the ids of all paired computers it's certain that a Fonso is on none of them.
#[test]
fn a_fonso_elsewhere_can_be_on_a_computer_that_is_not_paired() {
    let mut phone = phone(false);
    phone.reads(
        "studio",
        Part::Places,
        &places(&[recorded("where-released")]),
    );
    for (id, is_certain) in [(Some(A), true), (None, false)] {
        phone.handle(Input::Computers(vec![PairedComputer {
            box_id: id.map(BoxId::from),
            ..computer("studio", A)
        }]));
        let standing = standing(&mut phone);
        let Standing::Elsewhere { not_paired, .. } = standing else {
            panic!("{standing:?}");
        };
        assert_eq!(not_paired, is_certain, "{id:?}");
    }
}
