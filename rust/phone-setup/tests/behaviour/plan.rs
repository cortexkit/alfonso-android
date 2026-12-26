//! The sheet of a waiting plan, and the taps on it.

use phone_setup::{
    Also, ApplyButton, Begins, End, Event, OnItsWay, Place, Plan, PlanNews, PlanRow, PlanSheet,
    Tap, Trouble, When,
};
use serde_json::{Value, json};

use crate::support::*;

const PENDING: &str = "runner_head.pending_changes";

fn waits(generation: u64, mode: &str) -> Value {
    json!({"agent_id": FAY, "pending": true, "generation": generation, "apply_mode": mode,
        "next_view_supported": true, "next_view_at_ms": 9, "tools_added": [format!("tool {generation}")]})
}

fn nothing(applied: u64) -> Value {
    json!({"agent_id": FAY, "pending": false, "applied_generation": applied})
}

/// The sheet is open and shows this plan.
fn open(plan: &Value) -> Phone {
    let mut phone = Phone::at(Place::Setup, &json!({}));
    phone.answers(PENDING, plan);
    phone.event(Event::OpenPlan);
    phone.answers(PENDING, plan);
    phone
}

#[track_caller]
fn plan(phone: &Phone) -> Plan {
    match phone.tab().plan_sheet {
        Some(PlanSheet::Waits(plan)) => plan,
        sheet => panic!("no plan: {sheet:?}"),
    }
}

fn now(generation: u64) -> Event {
    let when = When::Now;
    Event::Apply { generation, when }
}

#[test]
fn when_it_begins_and_which_buttons_are_there() {
    use ApplyButton::{AtReduction, Now, WithNextMessage};
    let at_reduction = |at_reduction| {
        let after = 9;
        Some(Begins::AtRebuild(Some(Also {
            after,
            at_reduction,
        })))
    };
    let next = |after_this_turn| Some(Begins::WithNextMessage { after_this_turn });
    let with = |mode: &str, more: Value| {
        let mut plan = waits(1, mode);
        for (name, value) in more.as_object().expect("an object") {
            plan[name] = value.clone();
        }
        plan
    };
    let cannot = json!({"next_view_supported": false});
    let silent = json!({"next_view_supported": null});
    let cases: [(Value, Option<Begins>, &[ApplyButton]); 9] = [
        (
            with("free_points", json!({})),
            at_reduction(true),
            &[AtReduction, Now],
        ),
        (
            with("free_points", cannot),
            at_reduction(false),
            &[WithNextMessage],
        ),
        (
            with("free_points", silent),
            Some(Begins::AtRebuild(None)),
            &[Now],
        ),
        (
            with("next_view", json!({})),
            Some(Begins::AtReduction),
            &[Now],
        ),
        (with("next_run", json!({})), Some(Begins::CannotWait), &[]),
        (with("now", json!({})), next(false), &[]),
        // An `apply_mode` that this version doesn't know says nothing, so the older member `applies` decides.
        (
            with("a new word", json!({"applies": "rebuild"})),
            Some(Begins::AtRebuild(None)),
            &[Now],
        ),
        (
            with("a new word", json!({"applies": "next_run"})),
            next(false),
            &[],
        ),
        (with("a new word", json!({})), None, &[]),
    ];
    for (answer, begins, buttons) in cases {
        let its = plan(&open(&answer));
        assert_eq!((its.begins, its.buttons), (begins, buttons), "{answer}");
        assert_eq!(its.cannot_wait, buttons == [WithNextMessage]);
    }
    // Without its number nobody could say later which plan a tap was about.
    let its = plan(&open(&with("free_points", json!({"generation": null}))));
    assert_eq!((its.buttons, its.can_tap), (&[][..], false));
}

#[test]
fn a_fonso_that_works_finishes_its_turn_first() {
    let mut phone = open(&waits(1, "now"));
    phone.list(vec![fonso(FAY, &json!({"activity": "busy"}))]);
    let after_this_turn = true;
    let begins = Begins::WithNextMessage { after_this_turn };
    assert_eq!(plan(&phone).begins, Some(begins));
    assert!(plan(&phone).is_working);
}

#[test]
fn only_the_plan_on_the_screen_can_be_applied_and_only_as_it_is_offered() {
    let mut phone = open(&waits(7, "next_view"));
    phone.event(now(6));
    phone.taps_nothing();
    let when = When::NextReduction;
    phone.event(Event::Apply {
        generation: 7,
        when,
    });
    phone.taps_nothing();
    phone.event(now(7));
    let (id, tap) = phone.tapped();
    let expected = Tap::ApplyPlan {
        fonso: FAY.into(),
        generation: 7,
        when: When::Now,
    };
    assert_eq!(tap, expected);
    assert_eq!(plan(&phone).tap, Some(OnItsWay::Sending));
    assert!(!plan(&phone).can_tap);
    phone.event(now(7));
    phone.taps_nothing();

    // The computer has taken it. What that means is read, and not guessed.
    phone.ends(id, done());
    assert_eq!(plan(&phone).tap, Some(OnItsWay::Checking));
    phone.answers(PENDING, &waits(8, "now"));
    assert_eq!((plan(&phone).tap, plan(&phone).news), (None, None));
    assert_eq!(phone.tab().plan, None, "nothing is left to choose");

    // With the sheet closed, there's no button that could be tapped.
    let mut phone = open(&waits(7, "free_points"));
    phone.event(Event::ClosePlan);
    phone.event(now(7));
    phone.taps_nothing();
}

#[test]
fn another_plan_has_taken_its_place() {
    let mut phone = open(&waits(7, "free_points"));
    phone.event(now(7));
    let (id, _) = phone.tapped();
    phone.ends(id, refused("pending_changed"));
    let before = plan(&phone);
    assert_eq!(
        (before.generation, before.news, before.can_tap),
        (Some(7), None, false)
    );
    phone.answers(PENDING, &waits(9, "free_points"));
    let its = plan(&phone);
    assert_eq!(
        (its.generation, its.news),
        (Some(9), Some(PlanNews::Replaced))
    );
    assert_eq!(&*its.changes.tools[0].name, "tool 9");
    // Nothing goes out until the person taps again, and then it's about the new one.
    phone.wait(MINUTE);
    phone.taps_nothing();
    phone.event(now(7));
    phone.taps_nothing();
    phone.event(now(9));
    phone.tapped();
    assert_eq!(plan(&phone).news, None);
}

#[test]
fn it_waited_no_more_when_the_tap_came() {
    let mut phone = open(&waits(7, "free_points"));
    phone.event(now(7));
    let (id, _) = phone.tapped();
    phone.ends(id, refused("pending_changed"));
    phone.answers(PENDING, &nothing(7));
    assert_eq!(phone.tab().plan_sheet, Some(PlanSheet::Latest));
}

#[test]
fn a_lost_answer_is_settled_by_what_the_computer_says_then() {
    for (found, sheet) in [
        (nothing(7), Some(PlanSheet::Latest)),
        (nothing(6), Some(PlanSheet::NothingWaits)),
        (
            json!({"agent_id": FAY, "pending": false}),
            Some(PlanSheet::NothingWaits),
        ),
        (waits(7, "free_points"), None),
        (waits(8, "now"), None),
        (waits(9, "free_points"), None),
    ] {
        let mut phone = open(&waits(7, "free_points"));
        phone.event(now(7));
        let (id, _) = phone.tapped();
        phone.ends(id, End::NotKnown);
        // A reading that fails settles nothing.
        phone.brings(PENDING, phone_setup::Came::Nothing);
        assert_eq!(plan(&phone).tap, Some(OnItsWay::Checking));
        phone.wait(10 * SECOND);
        phone.answers(PENDING, &found);
        if sheet.is_some() {
            assert_eq!(phone.tab().plan_sheet, sheet, "{found}");
            // The next time it's an ordinary sheet.
            phone.event(Event::ClosePlan);
            phone.event(Event::OpenPlan);
            assert_eq!(phone.tab().plan_sheet, Some(PlanSheet::Latest));
        } else {
            let its = plan(&phone);
            assert_eq!((its.tap, its.news), (None, None), "{found}");
            assert_eq!(its.can_tap, !its.buttons.is_empty(), "the buttons are back");
        }
        phone.taps_nothing();
    }
}

#[test]
fn what_is_said_of_a_tap_that_did_not_work() {
    let refusal = |code: &str| match refused(code) {
        End::Refused(refusal) => PlanNews::Trouble(Trouble::Refused(refusal)),
        _ => unreachable!("it was just made"),
    };
    for (end, news) in [
        (refused("operator_required"), refusal("operator_required")),
        (refused("next_view_unsupported"), PlanNews::CannotWaitNow),
    ] {
        let mut phone = open(&waits(7, "free_points"));
        phone.event(now(7));
        let (id, _) = phone.tapped();
        phone.ends(id, end);
        phone.answers(PENDING, &waits(7, "free_points"));
        assert_eq!(plan(&phone).news, Some(news));
        assert!(plan(&phone).can_tap);
        phone.event(Event::ClosePlan);
        phone.event(Event::OpenPlan);
        assert_eq!(plan(&phone).news, None);
    }
    let mut phone = open(&waits(7, "free_points"));
    phone.event(now(7));
    let (id, _) = phone.tapped();
    phone.ends(id, End::NotSent);
    assert_eq!(plan(&phone).news, Some(PlanNews::Trouble(Trouble::NotSent)));
    assert!(
        plan(&phone).can_tap,
        "nothing has happened, so nothing has to be read"
    );
    assert!(!phone.wants().contains(&PENDING));
}

#[test]
fn an_answer_from_before_the_end_of_a_tap_settles_nothing() {
    let mut phone = open(&waits(7, "free_points"));
    phone.event(now(7));
    let (id, _) = phone.tapped();
    phone.event(Event::ReadAnew);
    let old = phone.take(PENDING);
    phone.ends(id, End::NotKnown);
    let body = nothing(7).to_string().into_bytes();
    phone.event(Event::Read(old.id, phone_setup::Came::Answer(body)));
    assert_eq!(plan(&phone).tap, Some(OnItsWay::Checking));
}

#[test]
fn the_list_wins_as_soon_as_it_says_something_new() {
    let listed = |generation: u64, mode: &str| json!({"plan": {"pending": 1, "pending_generation": generation, "apply_mode": mode, "internal_only": true}});
    let mut phone = Phone::at(Place::Setup, &listed(7, "free_points"));
    assert_eq!(
        phone.tab().plan,
        Some(PlanRow::Internal),
        "before it was read"
    );
    phone.answers(PENDING, &waits(7, "free_points"));
    assert_eq!(phone.tab().plan, Some(PlanRow::Waits));
    phone.event(Event::OpenPlan);
    phone.answers(PENDING, &waits(7, "free_points"));

    // Another one waits by now, so the buttons rest until it's on the screen.
    phone.list(vec![fonso(FAY, &listed(8, "free_points"))]);
    assert!(!plan(&phone).can_tap);
    phone.event(now(7));
    phone.taps_nothing();
    phone.wait(10 * SECOND);
    phone.answers(PENDING, &waits(8, "free_points"));
    assert!(plan(&phone).can_tap);

    // The person's own tap was read before the list has it. Then the list is behind, and changes nothing.
    phone.event(now(8));
    let (id, _) = phone.tapped();
    phone.ends(id, done());
    phone.answers(PENDING, &waits(9, "now"));
    assert_eq!(phone.tab().plan, None);
    phone.list(vec![fonso(FAY, &listed(9, "now"))]);
    assert_eq!(phone.tab().plan, None);
    phone.list(vec![fonso(FAY, &json!({}))]);
    assert_eq!(phone.tab().plan, None);
}

#[test]
fn a_computer_that_applies_nothing_shows_the_plan_without_buttons() {
    let mut phone = Phone::new();
    let lacks = vec!["runner_head.flush".to_owned()];
    phone.event(Event::Computer(
        studio(),
        phone_setup::Standing::Here { lacks },
    ));
    phone.list(vec![fonso(FAY, &json!({}))]);
    phone.front(FAY, Place::Setup);
    phone.wait(300);
    phone.event(Event::OpenPlan);
    phone.answers(PENDING, &waits(7, "free_points"));
    assert_eq!(
        (plan(&phone).buttons, plan(&phone).can_tap),
        (&[][..], false)
    );
    phone.event(now(7));
    phone.taps_nothing();
}
