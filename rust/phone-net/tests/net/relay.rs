//! The way over the account's relay.

use std::time::Duration;

use phone_core::{AccountEnd, Order, Report};
use phone_net::fakes::{Device, ServiceSeen};
use phone_net::{Line, LinkLine};

use crate::scene::*;

fn wants(log: &[ServiceSeen]) -> usize {
    let wants = |line: &&ServiceSeen| matches!(line, ServiceSeen::WantsRelay(_));
    log.iter().filter(wants).count()
}

#[test]
fn a_computer_without_an_address_is_reached_over_the_relay() {
    let mut scene = Scene::still();
    let computer = scene.computer();
    let key = scene.phone.pairs_without_address(&computer);
    scene
        .service
        .lists(&[Device::new(computer.key(), "studio")]);
    scene.service.relays_to(&computer);
    scene.order(Order::Account(true));
    assert!(matches!(scene.next(), Report::Membership(_)));
    let link = scene.connect(&key);
    scene.pass(Duration::from_secs(2));
    let session = scene.up(link);
    let reading = scene.read(session, &[call(READ, "{}")], LONG);
    let answer = vec![br#"{"result":{}}"#.to_vec()];
    assert_eq!(scene.next(), Report::Answered(reading, answer));
    let key = computer.key();
    assert_eq!(wants(&scene.service.log()), 1);
    assert!(scene.service.log().contains(&ServiceSeen::OnRelay(key)));
    scene.nothing();
}

/// Each attempt over the relay takes a grant from the service, and it works once. So neither a new network nor a computer
/// that comes and goes may lead to a storm.
#[test]
fn an_hour_with_a_computer_that_cant_be_reached_takes_few_grants() {
    let mut scene = Scene::still();
    let computer = scene.computer();
    computer.is_mute(true);
    let key = scene.phone.pairs_without_address(&computer);
    let device = Device::new(computer.key(), "studio");
    scene.service.lists(std::slice::from_ref(&device));
    scene.service.relays_to(&computer);
    scene.order(Order::Account(true));
    assert!(matches!(scene.next(), Report::Membership(_)));
    let link = scene.connect(&key);
    for _ in 0..60 {
        // What the keeper does with a new network.
        scene.order(Order::CheckAccount);
        scene.order(Order::Check(link));
        scene.pass(Duration::from_secs(30));
        scene.service.changes(device.clone().offline());
        scene.service.changes(device.clone());
        scene.pass(Duration::from_secs(30));
    }
    scene.nothing();
    let grants = wants(&scene.service.log());
    // Two reasons to try at once in each minute. After each of them the library tries again after 1, 2, 4, 8 and 16 seconds,
    // and every attempt here takes a few seconds itself.
    assert!((60..=60 * 6).contains(&grants), "{grants} grants");
}

/// The pause between two rounds grows to a minute. The link ends it by itself, and neither the connection nor its first list is a
/// reason for another attempt.
#[test]
fn a_link_that_waits_goes_over_the_relay_as_soon_as_the_account_is_there() {
    let mut scene = Scene::still();
    let computer = scene.computer();
    let key = scene.phone.pairs_without_address(&computer);
    scene
        .service
        .lists(&[Device::new(computer.key(), "studio")]);
    scene.service.relays_to(&computer);
    let link = scene.connect(&key);
    scene.pass(Duration::from_secs(200));
    scene.nothing();
    scene.order(Order::Account(true));
    assert!(matches!(scene.next(), Report::Membership(_)));
    scene.pass(Duration::from_secs(1));
    scene.up(link);
    assert_eq!(wants(&scene.service.log()), 1);
    let checked = |line: &Line| matches!(line, Line::Link(_, LinkLine::Checked(_)));
    assert!(!scene.record().iter().any(checked));
}

/// The relay hears of the end of the account, too, and it may be the first one.
#[test]
fn the_end_of_the_account_is_told_before_the_end_of_its_links() {
    let mut scene = Scene::still();
    let computer = scene.computer();
    let key = scene.phone.pairs_without_address(&computer);
    scene
        .service
        .lists(&[Device::new(computer.key(), "studio")]);
    scene.service.relays_to(&computer);
    scene.order(Order::Account(true));
    assert!(matches!(scene.next(), Report::Membership(_)));
    let link = scene.connect(&key);
    scene.pass(Duration::from_secs(2));
    scene.up(link);
    scene.service.deletes_the_account();
    let told: Vec<Report> = (0..3).map(|_| scene.next()).collect();
    // The session may be the first thing that is gone. But nobody hears that the computer refuses the phone before it's
    // clear that the computer has nothing to do with it.
    let at = |report| told.iter().position(|its| *its == report);
    let ended = at(Report::AccountEnded(AccountEnd::AccountDeleted));
    let refused = at(Report::LinkRefused(link));
    assert!(at(Report::SessionDown(link)).is_some(), "{told:?}");
    assert!(ended.is_some() && ended < refused, "{told:?}");
    scene.nothing();
}
