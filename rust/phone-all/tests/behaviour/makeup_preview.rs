use std::sync::Arc;

use phone_all::{
    Input, MakeupPreviewPage, OnMakeupPreview, Open, OpenMakeupPreview, Page, PreviewState, all,
};
use phone_feature::{Boxed, Event, Facts, Failure, Number, Offers, Order, Parcel};
use phone_hiring::PersonaPreview;
use phone_makeup::PreviewTab;
use serde_json::{Value, json};

use crate::by_hand::{NOW, studio};

const SWE: &str = "@cortexkit/persona-swe-head";
const FEATURE: &str = "makeup-preview";
type Orders = Vec<Order<Parcel, Parcel>>;

fn find_feature() -> Boxed {
    all()
        .into_iter()
        .find(|feature| feature.name == FEATURE)
        .expect("registered preview")
}

fn open(number: u64, selector: &str) -> Event<Parcel, Parcel> {
    let (name, what) = Open::MakeupPreview(OpenMakeupPreview {
        computer: "studio".into(),
        persona: PersonaPreview {
            selector: selector.into(),
            info: None,
        },
        tab: PreviewTab::Tools,
    })
    .addressed();
    assert_eq!(name, FEATURE);
    Event::Opened(number, what)
}

fn asks(orders: &Orders, selector: &str) -> Number {
    let asks: Vec<_> = orders
        .iter()
        .filter_map(|order| match order {
            Order::Ask {
                number,
                session,
                call,
                ..
            } => Some((*number, *session, call)),
            _ => None,
        })
        .collect();
    let [(number, session, call)] = asks.as_slice() else {
        panic!("one read in studio's session: {asks:?}")
    };
    assert_eq!(*session, 1);
    assert_eq!(
        (call.service, call.operation),
        ("prefrontal", "agent.configuration")
    );
    assert_eq!(
        serde_json::from_str::<Value>(&call.params).unwrap(),
        json!({"personaId": selector})
    );
    *number
}

fn shown(orders: Orders, number: u64) -> MakeupPreviewPage {
    for order in orders {
        if let Order::Shows(id, page) = order {
            assert_eq!(id, number);
            if let Some(Page::MakeupPreview(page)) = Page::of(FEATURE, page) {
                return page;
            }
        }
    }
    panic!("no registered preview page");
}

fn samples() -> Value {
    serde_json::from_str(include_str!(
        "../../../phone-makeup/fixtures/agent-configuration-v1/samples.json"
    ))
    .unwrap()
}

fn read_only(feature: &mut Boxed, event: Event<Parcel, Parcel>, facts: &Arc<Facts>) -> Orders {
    let orders = feature.hears(event, facts, NOW);
    for order in &orders {
        assert!(
            matches!(
                order,
                Order::Ask { .. } | Order::Forget(_) | Order::Shows(..)
            ),
            "{order:?}"
        );
    }
    assert!(feature.changes.is_empty() && feature.wake_at().is_none());
    orders
}

#[test]
fn makeup_preview_takes_only_its_own_answer_and_has_only_read_orders() {
    let facts = studio(Offers::new([("prefrontal", "agent.configuration")], true));
    let mut feature = find_feature();
    let recorded = samples();
    let old = &recorded["private_persona_configuration"];
    let old_selector = old["request"]["params"]["personaId"].as_str().unwrap();
    let old_body = old["reply"].to_string().into_bytes();
    let a = asks(
        &read_only(&mut feature, open(7, old_selector), &facts),
        old_selector,
    );
    let closed = read_only(&mut feature, Event::Closed(7), &facts);
    assert_eq!(closed, vec![Order::Forget(a)]);
    let b = asks(&read_only(&mut feature, open(8, SWE), &facts), SWE);
    assert_ne!(a, b);
    assert!(
        read_only(
            &mut feature,
            Event::Answered(a, Ok(old_body.clone())),
            &facts
        )
        .is_empty()
    );
    let wrong = read_only(&mut feature, Event::Answered(b, Ok(old_body)), &facts);
    let page = shown(wrong, 8);
    assert_eq!(page.state, PreviewState::NotRead);
    assert!(page.rows.is_none());

    let retry = Input::MakeupPreview(OnMakeupPreview::TryAgain).parcel();
    let c = asks(
        &read_only(&mut feature, Event::Input(8, retry), &facts),
        SWE,
    );
    let correct = recorded["persona_defaults"]["reply"]
        .to_string()
        .into_bytes();
    let page = shown(
        read_only(&mut feature, Event::Answered(c, Ok(correct)), &facts),
        8,
    );
    assert_eq!(page.state, PreviewState::Ready);
    assert_eq!(page.persona.unwrap().title.as_deref(), Some("SWE head"));
    assert!(page.rows.is_some());

    for tab in [PreviewTab::Flows, PreviewTab::Skills, PreviewTab::Tools] {
        let show = Input::MakeupPreview(OnMakeupPreview::Shows(tab)).parcel();
        let orders = read_only(&mut feature, Event::Input(8, show), &facts);
        assert_eq!(orders.len(), 1, "changing a tab doesn't read again");
        assert_eq!(shown(orders, 8).tab, tab);
    }
    assert!(read_only(&mut feature, Event::Facts, &facts).is_empty());
}

#[test]
fn makeup_preview_reports_a_gone_persona_and_an_older_computer() {
    let facts = studio(Offers::new([("prefrontal", "agent.configuration")], true));
    let mut feature = find_feature();
    let missing = samples()["persona_not_found"].clone();
    let selector = missing["request"]["params"]["personaId"].as_str().unwrap();
    let a = asks(
        &read_only(&mut feature, open(7, selector), &facts),
        selector,
    );
    let code = missing["reply"]["code"].as_str().unwrap();
    let refusal = Failure::Refused {
        code: code.into(),
        detail: None,
        message: None,
    };
    let page = shown(
        read_only(&mut feature, Event::Answered(a, Err(refusal)), &facts),
        7,
    );
    assert_eq!(page.state, PreviewState::PersonaGone);
    assert!(page.rows.is_none());
    let retry = Input::MakeupPreview(OnMakeupPreview::TryAgain).parcel();
    let new = asks(
        &read_only(&mut feature, Event::Input(7, retry), &facts),
        selector,
    );
    let old_computer = Failure::Refused {
        code: "invalid_params".into(),
        detail: None,
        message: None,
    };
    let page = shown(
        read_only(
            &mut feature,
            Event::Answered(new, Err(old_computer)),
            &facts,
        ),
        7,
    );
    assert_eq!(page.state, PreviewState::NotOffered);
    assert!(page.rows.is_none());
}
