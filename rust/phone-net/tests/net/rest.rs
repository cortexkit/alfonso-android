//! When nothing happens, nothing moves.

use std::time::Duration;

use phone_core::{Order, Report};
use phone_net::fakes::Device;

use crate::scene::*;

/// Only the signs of life of the library itself go back and forth, and they reach nobody.
#[test]
fn an_hour_of_rest_costs_nothing() {
    let mut scene = Scene::still();
    let at = scene.connected();
    scene
        .service
        .lists(&[Device::new(at.computer.key(), "studio")]);
    scene.order(Order::Account(true));
    assert!(matches!(scene.next(), Report::Membership(_)));
    for _ in 0..5 {
        scene.watch(at.session, "{}");
    }
    scene.pass(Duration::from_secs(1));
    scene.nothing();
    let before = (at.computer.log(), scene.service.log(), scene.record().len());
    scene.pass(Duration::from_secs(3_600));
    let after = (at.computer.log(), scene.service.log(), scene.record().len());
    assert_eq!(before, after);
    scene.nothing();
}
