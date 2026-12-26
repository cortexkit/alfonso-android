//! When something is read, and above all when nothing is.

use phone_setup::{Came, ComputerKey, End, Event, Known, Order, Place, PlanSheet, Standing};
use serde_json::{Value, json};

use crate::support::*;

const DETAILS: &str = "agent.details";
const PENDING: &str = "runner_head.pending_changes";
const TARGETS: &str = "agent.switch_targets";
const STATUS: &str = "agent.switch_status";

fn here() -> Standing {
    Standing::Here { lacks: vec![] }
}

fn moves() -> Value {
    json!({"switch": {"switchId": "s1", "state": "running", "to": {"harness": "pi"}}})
}

fn running() -> Value {
    let end = json!({"harness": "pi", "model": {"provider": "p", "model": "m"}});
    json!({"switch": {"switchId": "s1", "agentId": FAY, "state": "running", "cancellable": true,
        "steps": [], "from": end, "to": end}})
}

/// Answers everything that was asked for, as if nothing waited and nothing moved.
fn answer_all(phone: &mut Phone) {
    while let Some(asked) = phone.asked.first().cloned() {
        let body = match asked.operation {
            PENDING => json!({"agent_id": asked.params["agent_id"], "pending": false}),
            TARGETS => json!({"targets": []}),
            STATUS => json!({"switch": null}),
            _ => json!({}),
        };
        phone.answers(asked.operation, &body);
    }
}

fn is_watch(order: &Order) -> bool {
    matches!(order, Order::Watch { .. })
}

#[test]
fn a_page_rests_before_anything_is_read_and_each_tab_reads_its_own() {
    let all = [DETAILS, PENDING, TARGETS, STATUS];
    for (place, wants) in [
        (Place::Team, &all[..1]),
        (Place::Setup, &all[..]),
        (Place::Context, &all[..1]),
        (Place::Chat, &[]),
        (Place::Panel, &all[..2]),
    ] {
        let mut phone = Phone::with(place, &json!({}));
        assert_eq!(phone.wait(299), [], "{place:?}");
        phone.wait(1);
        assert_eq!(phone.wants(), wants, "{place:?}");
        let params = phone.asked.iter().map(|asked| asked.params.clone());
        let expected = [
            json!({"agentId": FAY, "limit": 1}),
            json!({"agent_id": FAY}),
            json!({"agentId": FAY}),
            json!({"agentId": FAY}),
        ];
        assert!(params.eq(expected.into_iter().take(wants.len())));
        answer_all(&mut phone);
        assert_eq!(
            phone.wait(MINUTE),
            [],
            "{place:?}: nothing happens, so nothing is read"
        );
        assert_eq!(phone.setup.wake_at(), None);
    }
}

#[test]
fn whoever_only_passes_by_costs_nothing() {
    let mut phone = Phone::with(Place::Setup, &json!({}));
    phone.wait(200);
    phone.event(Event::Front(None));
    assert_eq!(phone.wait(MINUTE), []);
    phone.front(FAY, Place::Setup);
    phone.wait(200);
    phone.front(FAY, Place::Team);
    phone.wait(200);
    assert_eq!(phone.wants(), [""; 0]);
}

#[test]
fn a_change_in_the_list_is_read_ten_seconds_after_the_last_time() {
    let mut phone = Phone::at(Place::Setup, &json!({}));
    answer_all(&mut phone);
    let read_at = phone.now;
    for second in 1..=9 {
        phone.wait(SECOND);
        phone.list(vec![fonso(FAY, &json!({"unreadNoticeCount": second}))]);
        assert_eq!(phone.said, []);
    }
    phone.wait(SECOND - 1);
    assert_eq!(phone.wants(), [""; 0]);
    phone.wait(1);
    assert_eq!(phone.now, read_at + 10 * SECOND);
    assert_eq!(
        phone.wants(),
        [DETAILS, PENDING, TARGETS, STATUS],
        "once for nine changes"
    );
    answer_all(&mut phone);
    // The same row again is no change, and neither is another Fonso's.
    phone.list(vec![
        fonso(FAY, &json!({"unreadNoticeCount": 9})),
        fonso("ag_uma", &json!({})),
    ]);
    assert_eq!(phone.wait(MINUTE), []);
    // After a while, a change is read at once.
    phone.list(vec![fonso(FAY, &json!({}))]);
    assert_eq!(phone.wants().len(), 4);
}

#[test]
fn when_nobody_looks_everything_ends() {
    let mut phone = Phone::at(Place::Setup, &moves());
    assert!(phone.said.iter().any(is_watch));
    let open = phone.asked.len();
    phone.event(Event::Front(None));
    let forgotten = phone
        .said
        .iter()
        .filter(|order| matches!(order, Order::Forget(_)));
    assert_eq!(forgotten.count(), open);
    assert!(
        phone
            .said
            .iter()
            .any(|order| matches!(order, Order::EndWatch(_)))
    );
    assert_eq!(phone.setup.wake_at(), None);
    assert_eq!(phone.setup.page(), None);
    phone.list(vec![fonso(FAY, &json!({}))]);
    phone.event(Event::Computer(studio(), here()));
    phone.event(Event::ReadAnew);
    phone.event(Event::OpenPlan);
    assert_eq!(phone.said, []);
}

#[test]
fn a_move_is_watched_while_setup_or_its_chat_is_in_front() {
    let mut phone = Phone::at(Place::Chat, &moves());
    assert!(phone.said.iter().any(is_watch));
    phone.front(FAY, Place::Team);
    assert!(
        phone
            .said
            .iter()
            .any(|order| matches!(order, Order::EndWatch(_)))
    );
    let said = phone.wait(300);
    assert!(!said.iter().any(is_watch));
    phone.front(FAY, Place::Setup);
    let said = phone.wait(300);
    assert!(said.iter().any(is_watch));
    assert!(
        !phone.wants().contains(&TARGETS),
        "nobody can choose one while it moves"
    );
    // It ends when the list and the move say so.
    phone.answers(STATUS, &running());
    let mut over = running();
    over["switch"]["state"] = "done".into();
    phone.wait(5 * SECOND);
    phone.answers(STATUS, &over);
    phone.list(vec![fonso(FAY, &json!({}))]);
    assert!(
        phone
            .said
            .iter()
            .any(|order| matches!(order, Order::EndWatch(_)))
    );
    assert!(phone.wants().contains(&TARGETS));
}

#[test]
fn without_a_watch_a_move_is_read_every_five_seconds() {
    let mut phone = Phone::with(Place::Chat, &moves());
    let lacks = vec!["agent.switch_status_watch".to_owned()];
    phone.event(Event::Computer(studio(), Standing::Here { lacks }));
    phone.wait(300);
    for _ in 0..5 {
        assert_eq!(phone.wants(), [STATUS]);
        phone.answers(STATUS, &running());
        assert_eq!(phone.wait(5 * SECOND - 1), []);
        phone.wait(1);
    }
    // The same when a watch has ended, and the next session has one again.
    let mut phone = Phone::at(Place::Chat, &moves());
    let watch = phone.said.iter().find_map(|order| match order {
        Order::Watch { id, .. } => Some(*id),
        _ => None,
    });
    let watch = watch.expect("it's watched");
    phone.event(Event::Notice(watch, running().to_string().into_bytes()));
    assert_eq!(phone.wait(MINUTE), []);
    phone.event(Event::WatchEnded(watch));
    assert_eq!(phone.wants(), [STATUS]);
    phone.event(Event::Computer(studio(), Standing::Away));
    phone.asked.clear();
    assert_eq!(phone.wait(MINUTE), []);
    phone.event(Event::Computer(studio(), here()));
    assert!(phone.said.iter().any(is_watch));
}

#[test]
fn what_a_computer_does_not_offer_is_not_asked_for_again_until_its_next_session() {
    let mut phone = Phone::at(Place::Setup, &json!({}));
    phone.brings(PENDING, Came::NotOffered);
    answer_all(&mut phone);
    phone.event(Event::OpenPlan);
    assert_eq!(phone.tab().plan_sheet, Some(PlanSheet::NotOffered));
    phone.event(Event::ReadAnew);
    assert!(!phone.wants().contains(&PENDING));
    phone.event(Event::Computer(studio(), Standing::Away));
    phone.asked.clear();
    phone.event(Event::Computer(studio(), here()));
    assert!(phone.wants().contains(&PENDING));

    // The computer can say it before it's asked.
    let mut phone = Phone::with(Place::Setup, &json!({}));
    let lacks = vec![DETAILS.to_owned()];
    phone.event(Event::Computer(studio(), Standing::Here { lacks }));
    phone.wait(300);
    assert_eq!(phone.wants(), [PENDING, TARGETS, STATUS]);
    assert_eq!(phone.page().details, Known::NotOffered);
}

#[test]
fn a_silent_computer_leaves_the_page_with_its_moment() {
    let mut phone = Phone::at(Place::Team, &json!({}));
    phone.answers(DETAILS, &json!({"purpose": "Walks."}));
    assert_eq!(phone.page().read_at, Some(REAL + 300));
    assert!(phone.page().is_current);
    phone.event(Event::Computer(studio(), Standing::Away));
    let page = phone.page();
    assert_eq!((page.is_current, page.read_at), (false, Some(REAL + 300)));
    assert_eq!(page.team.purpose.as_deref(), Some("Walks."));
    assert_eq!(phone.wait(MINUTE), []);
    // An answer that never comes is waited for so long, and tried again.
    phone.event(Event::Computer(studio(), here()));
    assert_eq!(phone.wants(), [DETAILS]);
    let said = phone.wait(20 * SECOND);
    assert!(
        matches!(said[..], [Order::Forget(_), Order::Read { .. }]),
        "{said:?}"
    );
}

#[test]
fn the_last_three_fonsos_stay_in_memory() {
    let mut phone = Phone::new();
    phone.event(Event::Computer(studio(), here()));
    let ids = ["ag_a", "ag_b", "ag_c", "ag_d"];
    phone.list(ids.iter().map(|id| fonso(id, &json!({}))).collect());
    for id in ids {
        phone.front(id, Place::Team);
        phone.wait(300);
        phone.answers(DETAILS, &json!({ "purpose": id }));
    }
    let mut purpose = |id: &str| {
        phone.front(id, Place::Team);
        phone.page().team.purpose.as_deref().map(str::to_owned)
    };
    assert_eq!(purpose("ag_b").as_deref(), Some("ag_b"));
    assert_eq!(purpose("ag_d").as_deref(), Some("ag_d"));
    assert_eq!(purpose("ag_a"), None);
    assert_eq!(purpose("ag_c"), None, "the first one has taken its place");
}

#[test]
fn on_another_computer_everything_begins_anew() {
    let attic = ComputerKey::from("attic");
    let plan = |generation: u64| {
        json!({"agent_id": FAY, "pending": true, "generation": generation, "apply_mode": "free_points",
            "next_view_supported": true})
    };
    let mut phone = Phone::at(Place::Setup, &json!({}));
    phone.event(Event::Computer(attic.clone(), here()));
    phone.answers(DETAILS, &json!({"purpose": "Walks."}));
    phone.event(Event::OpenPlan);
    phone.answers(PENDING, &plan(7));
    let when = phone_setup::When::Now;
    phone.event(Event::Apply {
        generation: 7,
        when,
    });
    let (id, _) = phone.tapped();

    // On its way nobody can be asked, and nothing can be tapped.
    let mut fay = fonso(FAY, &json!({}));
    fay.on = None;
    phone.list(vec![fay.clone()]);
    assert_eq!(phone.wants(), [""; 0]);
    phone.event(Event::Quieten(
        phone_setup::QuietKind::Sleep,
        phone_setup::Until::OneHour,
    ));
    phone.taps_nothing();

    fay.on = Some(attic.clone());
    phone.list(vec![fay]);
    assert_eq!(
        phone.tab().plan_sheet,
        None,
        "what the old one said doesn't count here"
    );
    assert_eq!(phone.page().team.purpose.as_deref(), Some("Walks."));
    assert_eq!(phone.wants(), [DETAILS, PENDING, TARGETS, STATUS]);
    assert!(phone.asked.iter().all(|asked| asked.computer == attic));
    // The same number means another plan there.
    phone.event(Event::OpenPlan);
    phone.answers(PENDING, &plan(7));
    phone.ends(id, End::NotKnown);
    let Some(PlanSheet::Waits(its)) = phone.tab().plan_sheet else {
        panic!("a plan");
    };
    assert_eq!((its.tap, its.news, its.can_tap), (None, None, true));
}
