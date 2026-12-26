//! Google's address of this app at the account's service.

use cortexkit_fed_client::enrollment::PushSealProvider as _;
use fed_core::identity::PublicKey;
use phone_core::{NotTaken, Order, PushAddress, Report, RouteEnd};
use phone_net::Line;
use phone_net::fakes::{Instead, ServiceSeen};
use reqwest::Client;
use serde_json::Value;

use crate::scene::*;

const ADDRESS: &str = "cSyntheticInstallation-ID_01";

/// Sends a request as it was recorded, and compares the answer.
fn replays(scene: &Scene, step: &Value) {
    let (request, name) = (&step["request"], &step["name"]);
    let method = request["method"].as_str().unwrap().parse().unwrap();
    let address = format!(
        "{}{}",
        scene.service.url(),
        request["path"].as_str().unwrap()
    );
    let token = scene.service.token(scene.phone.key());
    let sent = Client::new().request(method, address).bearer_auth(token);
    let sent = sent.body(request["body"].to_string()).send();
    let (status, reply) = scene.until(async {
        let response = sent.await.unwrap();
        (response.status().as_u16(), response.text().await.unwrap())
    });
    assert_eq!(status, step["status"], "{name}");
    let reply: Value = serde_json::from_str(&reply).unwrap();
    assert_eq!(reply, step["reply"], "{name}");
}

/// All other tests here believe the fake service. This one compares it with the real one.
#[test]
fn the_fake_service_answers_as_the_real_one_was_recorded() {
    // This test asks the service itself, before there is a driver that chooses what does the encryption for requests like these.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let scene = Scene::still();
    let phone = scene.phone.key();
    let routes = include_str!("../../fixtures/push-fcm-v1/routes.json");
    let routes: Value = serde_json::from_str(routes).unwrap();
    let register = routes["register"].as_array().unwrap();
    for step in register {
        let key = &step["request"]["body"]["seal_key_fingerprint"];
        (scene.service).has_joined_with(phone, key.as_str().unwrap());
        let has = step["service_has_google_credential"].as_bool().unwrap();
        scene.service.has_a_way_to_google(has);
        replays(&scene, step);
        if let Some(address) = step["stored_token"].as_str() {
            assert_eq!(scene.service.route(phone).as_deref(), Some(address));
        }
    }
    scene.service.has_a_way_to_google(true);
    replays(&scene, &register[0]);
    // The first takes the address off, and the second finds none.
    for step in routes["delete"].as_array().unwrap() {
        replays(&scene, step);
        assert_eq!(scene.service.route(phone), None);
    }

    let steps = include_str!("../../fixtures/push-route-key-mismatch-v1/steps.json");
    let steps: Value = serde_json::from_str(steps).unwrap();
    let key = steps["enrolled_push_seal_pubkey_hex"].as_str().unwrap();
    let key = PublicKey::from_hex(key).unwrap().fingerprint();
    scene.service.has_joined_with(phone, &key);
    for step in steps["steps"].as_array().unwrap() {
        replays(&scene, step);
    }
    assert_eq!(scene.service.route(phone).as_deref(), Some(ADDRESS));
}

/// A phone that belongs to the account and has its key for alerts.
fn scene() -> Scene {
    let scene = Scene::still();
    let store = &scene.phone.store;
    let key = store.stage().unwrap().to_hex();
    store.activate(&key).unwrap();
    let fingerprint = store.active().unwrap().unwrap().fingerprint();
    let phone = scene.phone.key();
    scene.service.has_joined_with(phone, &fingerprint);
    scene
}

fn routes(scene: &mut Scene, address: Option<&str>) -> RouteEnd {
    let address = address.map(|address| PushAddress(address.to_owned()));
    scene.order(Order::Route(address));
    match scene.next() {
        Report::Routed(end) => end,
        other => panic!("{other:?} instead of the end"),
    }
}

/// How often the service was asked.
fn calls(scene: &Scene) -> usize {
    let asked = |seen: &&ServiceSeen| **seen == ServiceSeen::Asked("push/route".to_owned());
    scene.service.log().iter().filter(asked).count()
}

#[test]
fn an_address_is_given_and_taken_off_again() {
    let mut scene = scene();
    let phone = scene.phone.key();
    for _ in 0..2 {
        assert_eq!(routes(&mut scene, Some(ADDRESS)), RouteEnd::Done);
        assert_eq!(scene.service.route(phone).as_deref(), Some(ADDRESS));
    }
    for _ in 0..2 {
        assert_eq!(routes(&mut scene, None), RouteEnd::Done);
        assert_eq!(scene.service.route(phone), None);
    }
    assert_eq!(calls(&scene), 4);
    scene.nothing();
}

#[test]
fn a_wrong_key_that_was_named_once_is_repaired_without_anybody() {
    let mut scene = scene();
    let phone = scene.phone.key();
    scene.service.route_is_shut(phone);
    assert_eq!(routes(&mut scene, Some(ADDRESS)), RouteEnd::Done);
    assert_eq!(scene.service.route(phone).as_deref(), Some(ADDRESS));
    assert_eq!(calls(&scene), 3);
}

#[test]
fn a_service_that_really_has_another_key_is_asked_three_times_and_no_more() {
    let mut scene = scene();
    let phone = scene.phone.key();
    let other = "5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e";
    scene.service.has_joined_with(phone, other);
    assert_eq!(routes(&mut scene, Some(ADDRESS)), RouteEnd::OtherKey);
    assert_eq!(calls(&scene), 3);
    scene.nothing();
}

#[test]
fn each_recorded_refusal_has_its_end() {
    let mut scene = scene();
    let not_taken = RouteEnd::NotTaken;
    let long = "a".repeat(257);
    for address in ["abc:def", &long] {
        assert_eq!(
            routes(&mut scene, Some(address)),
            not_taken(NotTaken::NotAnAddress)
        );
    }
    assert_eq!(routes(&mut scene, Some(&long[1..])), RouteEnd::Done);
    assert_eq!(routes(&mut scene, Some("a")), RouteEnd::Done);
    scene.service.has_a_way_to_google(false);
    assert_eq!(
        routes(&mut scene, Some(ADDRESS)),
        not_taken(NotTaken::NoWayToGoogle)
    );
}

#[test]
fn without_an_answer_the_next_occasion_tries_again() {
    let mut scene = scene();
    for instead in [
        Instead::NeverArrives,
        Instead::IsLost,
        Instead::refuses(401, "auth_failed"),
        Instead::says(503, "<html>"),
    ] {
        scene.service.instead("push/route", instead);
        assert_eq!(routes(&mut scene, Some(ADDRESS)), RouteEnd::NoAnswer);
    }
    // The repair can be lost in its middle, too.
    let phone = scene.phone.key();
    scene.service.route_is_shut(phone);
    scene
        .service
        .instead("push/route", Instead::refuses(409, "key_mismatch"));
    scene.service.instead("push/route", Instead::NeverArrives);
    assert_eq!(routes(&mut scene, Some(ADDRESS)), RouteEnd::NoAnswer);
    assert_eq!(routes(&mut scene, Some(ADDRESS)), RouteEnd::Done);
    assert_eq!(scene.service.route(phone).as_deref(), Some(ADDRESS));
}

#[test]
fn without_a_key_for_alerts_nobody_is_asked() {
    let mut scene = Scene::still();
    let end = routes(&mut scene, Some(ADDRESS));
    assert_eq!(end, RouteEnd::NotTaken(NotTaken::NoKey));
    assert_eq!(calls(&scene), 0);
}

#[test]
fn the_address_is_neither_in_the_record_nor_in_what_is_written_of_an_order() {
    let mut scene = scene();
    assert_eq!(routes(&mut scene, Some(ADDRESS)), RouteEnd::Done);
    let record = scene.record();
    assert!(record.contains(&Line::Route("on", Some(200))));
    let order = Order::Route(Some(PushAddress(ADDRESS.to_owned())));
    for text in [format!("{record:?}"), format!("{order:?}")] {
        assert!(!text.contains(ADDRESS), "{text}");
    }
}

/// The updated app tells the address anew, so for the alerts it's the same as no answer.
#[test]
fn a_service_that_takes_no_old_app_says_so_and_the_next_occasion_tries_again() {
    use phone_core::{AccountTrouble, Older};
    let mut scene = scene();
    scene.service.takes_no_calls(true);
    scene.order(Order::Route(Some(PushAddress(ADDRESS.to_owned()))));
    let trouble = AccountTrouble::NoCommonVersion(Older::ThisApp);
    assert_eq!(scene.next(), Report::AccountTrouble(Some(trouble)));
    assert_eq!(scene.next(), Report::Routed(RouteEnd::NoAnswer));
    scene.service.takes_no_calls(false);
    scene.order(Order::Route(Some(PushAddress(ADDRESS.to_owned()))));
    assert_eq!(scene.next(), Report::AccountTrouble(None));
    assert_eq!(scene.next(), Report::Routed(RouteEnd::Done));
}
