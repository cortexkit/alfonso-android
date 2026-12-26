//! What is asked, and what a refusal leads to.

use phone_details::{First, Next, Older, Tab, WholeRequest, WorkKind};

use crate::support::*;

fn first() -> Value {
    with(
        newest(&[done("a", 2)], Some("w"), &[], &[]),
        json!({"closedAsks": [ask("q", 1)], "asksCursor": "a"}),
    )
}

fn refused(phone: &mut Phone, request: &phone_details::Request, code: &str) -> Next {
    phone.details.refused(request.id, code, &phone.habits)
}

fn asks_instead(next: Next) -> phone_details::Request {
    match next {
        Next::Ask(request) => request,
        other => panic!("nothing is asked: {other:?}"),
    }
}

#[test]
fn a_request_has_the_length_the_kind_and_one_way_on() {
    let mut phone = Phone::new();
    let request = phone.asks_newest();
    assert_eq!(request.operation, "agent.details");
    assert_eq!(
        params(&request),
        json!({"agentId": "ag_fay", "limit": 20, "omit": ["prompt"]})
    );
    // Nobody has to ask twice for the same.
    assert_eq!(phone.details.newest(&phone.habits), None);
    phone.is_answered(&request, &first());

    let kind = Some(WorkKind::Other("new_kind".into()));
    let request = phone
        .details
        .choose(kind, &phone.habits)
        .expect("a request");
    assert_eq!(
        params(&request),
        json!({"agentId": "ag_fay", "limit": 20, "omit": ["prompt"], "kinds": ["new_kind"]})
    );
    phone.is_answered(&request, &first());
    let request = phone.asks_older(Tab::Asks);
    assert_eq!(params(&request)["asksCursor"], "a");
    assert_eq!(
        (
            params(&request).get("workCursor"),
            params(&request).get("timelineCursor")
        ),
        (None, None)
    );
    assert_eq!(phone.details.older(Tab::Asks, &phone.habits), None);
    // That list has no more.
    assert_eq!(phone.details.older(Tab::Timeline, &phone.habits), None);
    assert_eq!(
        (phone.details.asks().older, phone.details.work().older),
        (Older::Reading, Older::More)
    );
}

#[test]
fn a_computer_that_doesnt_know_omit_is_asked_without_it_from_then_on() {
    let mut phone = Phone::new();
    let request = phone.asks_newest();
    let again = asks_instead(refused(&mut phone, &request, "invalid_request"));
    assert_eq!(params(&again), json!({"agentId": "ag_fay", "limit": 20}));
    phone.is_answered(&again, &first());
    assert_eq!(params(&phone.asks_older(Tab::Work)).get("omit"), None);
    // Its next session could be another version.
    phone.habits = phone_details::Habits::default();
    assert!(params(&phone.asks_older(Tab::Asks)).get("omit").is_some());
}

#[test]
fn a_refused_way_on_begins_again_at_the_first_page_once() {
    let mut phone = Phone::with(&first());
    phone.reads_older(Tab::Work, &later(&[done("0", 1)], Some("x")));
    // This computer has taken `omit`, so it can only be the way on.
    let request = phone.asks_older(Tab::Work);
    let again = asks_instead(refused(&mut phone, &request, "invalid_request"));
    assert_eq!(
        params(&again),
        json!({"agentId": "ag_fay", "limit": 20, "omit": ["prompt"]})
    );
    // Without a word: the rows are there, and nothing claims to be the first reading.
    let page = phone.details.work();
    assert_eq!(
        (page.first, page.older, page.others.len()),
        (First::Read, Older::Reading, 2)
    );
    phone.is_answered(&again, &first());
    assert_eq!(
        (phone.others(), phone.details.work().older),
        ("a".to_owned(), Older::More)
    );
    // The other lists have gone on as before.
    assert_eq!(phone.details.asks().older, Older::More);

    let request = phone.asks_older(Tab::Work);
    let again = asks_instead(refused(&mut phone, &request, "invalid_request"));
    assert_eq!(
        refused(&mut phone, &again, "invalid_request"),
        Next::NotRead
    );
    assert_eq!(phone.details.work().older, Older::Unknown);
    phone.reads(&first());
    assert_eq!(phone.details.work().older, Older::More);
}

/// Both have the same code, so nobody is blamed before it's clear.
#[test]
fn a_refused_way_on_isnt_taken_for_an_unknown_omit() {
    let mut phone = Phone::with(&first());
    phone.habits = phone_details::Habits::default();
    let request = phone.asks_older(Tab::Work);
    let without = asks_instead(refused(&mut phone, &request, "invalid_request"));
    assert_eq!(
        (
            params(&without)["workCursor"].as_str(),
            params(&without).get("omit")
        ),
        (Some("w"), None)
    );
    let newest = asks_instead(refused(&mut phone, &without, "invalid_request"));
    assert_eq!(params(&newest).get("workCursor"), None);
    assert!(params(&newest).get("omit").is_some());
}

#[test]
fn a_refusal_that_nobody_needs_any_more_leads_to_nothing() {
    let mut phone = Phone::with(&first());
    let request = phone.asks_older(Tab::Work);
    let choice = phone
        .details
        .choose(Some(WorkKind::Mason), &phone.habits)
        .expect("a request");
    assert_eq!(
        refused(&mut phone, &request, "invalid_request"),
        Next::Nothing
    );
    assert_eq!(
        refused(&mut phone, &request, "invalid_request"),
        Next::Nothing
    );
    phone.is_answered(&choice, &first());
    // When a newest page is on its way already, it will do.
    let (older, _newest) = (phone.asks_older(Tab::Work), phone.asks_newest());
    assert_eq!(
        refused(&mut phone, &older, "invalid_request"),
        Next::Nothing
    );
}

#[test]
fn other_refusals_change_nothing_and_are_told() {
    let mut phone = Phone::with(&first());
    let before = phone.details.work();
    for code in ["operator_carrier_required", "agent_not_found", "anything"] {
        let request = phone.asks_older(Tab::Work);
        assert_eq!(refused(&mut phone, &request, code), Next::NotRead);
    }
    assert_eq!(phone.details.work(), before);
}

#[test]
fn before_anything_was_read_nothing_claims_to_be_empty() {
    let mut phone = Phone::new();
    let stands = |phone: &Phone| {
        let (work, asks, timeline) = (
            phone.details.work(),
            phone.details.asks(),
            phone.details.timeline(),
        );
        assert_eq!((work.runs, work.running_count), (None, None));
        assert!(work.first == asks.first && asks.first == timeline.first);
        (work.first, work.older)
    };
    assert_eq!(stands(&phone), (First::NotRead, Older::Unknown));
    let request = phone.asks_newest();
    assert_eq!(stands(&phone), (First::Reading, Older::Reading));
    phone.details.gave_up(request.id);
    assert_eq!(stands(&phone), (First::NotRead, Older::Unknown));
}

#[test]
fn a_whole_request_is_asked_for_when_a_card_needs_it_and_then_kept() {
    let bare = with(
        first(),
        json!({"work": [with(done("a", 2), json!({"prompt": null}))]}),
    );
    let mut phone = Phone::with(&bare);
    let key = mason("a");
    let request_of = |phone: &Phone| phone.details.card(&key).expect("a card").request;
    let words = || WholeRequest::Words("Do a.".to_owned().into());
    assert_eq!(request_of(&phone), WholeRequest::NotRead);
    let request = phone.details.whole_request(&key).expect("a request");
    assert_eq!(
        (request.operation, params(&request)),
        ("work.row", json!({"id": "a"}))
    );
    assert_eq!(request_of(&phone), WholeRequest::Reading);
    assert_eq!(phone.details.whole_request(&key), None);
    phone.is_answered(&request, &json!({"result": done("a", 2)}));
    assert_eq!(request_of(&phone), words());
    phone.reads(&bare);
    assert_eq!(request_of(&phone), words());
    assert_eq!(phone.details.whole_request(&key), None);
}

#[test]
fn a_work_without_a_request_is_asked_for_only_once() {
    let bare = with(done("a", 2), json!({"prompt": null}));
    let mut phone = Phone::with(&with(first(), json!({"work": [bare]})));
    let key = mason("a");
    let request = phone.details.whole_request(&key).expect("a request");
    // The computer has other work with this id. It isn't the one of this card.
    let other = with(bare.clone(), json!({"kind": "consult"})).to_string();
    assert!(
        phone
            .details
            .answered(request.id, other.as_bytes(), &mut phone.habits)
            .is_err()
    );
    let request = phone.details.whole_request(&key).expect("a request");
    assert_eq!(refused(&mut phone, &request, "not_found"), Next::NotRead);
    let request = phone.details.whole_request(&key).expect("a request");
    phone.is_answered(&request, &bare);
    assert_eq!(
        phone.details.card(&key).expect("a card").request,
        WholeRequest::Nothing
    );
    assert_eq!(phone.details.whole_request(&key), None);
}

/// An older computer sends them all, and says by silence that there is none.
#[test]
fn a_computer_that_sends_the_requests_isnt_asked_for_them_again() {
    let mut phone = Phone::new();
    let request = phone.asks_newest();
    let again = asks_instead(refused(&mut phone, &request, "invalid_request"));
    let bare = with(done("b", 1), json!({"prompt": null}));
    phone.is_answered(&again, &newest(&[done("a", 2), bare], None, &[], &[]));
    let request = |id| phone.details.card(&mason(id)).expect("a card").request;
    assert_eq!(request("a"), WholeRequest::Words("Do a.".to_owned().into()));
    assert_eq!(request("b"), WholeRequest::Nothing);
    assert_eq!(phone.details.whole_request(&mason("b")), None);
}
