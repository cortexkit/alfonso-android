//! The network that the phone is in: what the driver hears of it, and when the links are checked.

use phone_core::{PhoneNetwork, PhoneProxy, Signal};

use crate::support::SECOND;
use crate::world::{World, address};

/// The app is open and everything is connected. Its driver has heard of the first network.
fn at_home() -> World {
    let mut world = World::new(1, 1);
    world.open();
    world.run(5 * SECOND);
    let addresses = world.phone_network.addresses.clone();
    assert_eq!(world.networks, [(addresses, None)]);
    world.networks.clear();
    world.tally.checks = 0;
    world
}

/// What follows from this news: how often the driver was told of networks, and how often a link was checked.
fn after(world: &mut World, network: Option<PhoneNetwork>) -> (usize, u32) {
    let before = (world.networks.len(), world.tally.checks);
    world.signal(Signal::Network(network));
    world.run(5 * SECOND);
    let told = world.networks.len() - before.0;
    (told, world.tally.checks - before.1)
}

/// Kotlin says it at each return to the front, too, and the order of the addresses means nothing.
#[test]
fn the_same_network_once_more_leads_to_nothing() {
    let mut world = at_home();
    let mut network = world.phone_network.clone();
    network.addresses.push(address("10.8.0.2", 32));
    assert_eq!(after(&mut world, Some(network.clone())), (1, 0));
    assert_eq!(after(&mut world, Some(network.clone())), (0, 0));
    network.addresses.reverse();
    assert_eq!(after(&mut world, Some(network)), (0, 0));
}

/// The addresses of IPv6 come up to two seconds after the first ones, and Tailscale can be switched on. No connection dies of that.
#[test]
fn more_addresses_are_told_and_nothing_is_checked() {
    let mut world = at_home();
    let mut network = world.phone_network.clone();
    network.addresses.push(address("fd12:3456:789a::5", 64));
    assert_eq!(after(&mut world, Some(network.clone())), (1, 0));
    assert_eq!(world.networks, [(network.addresses, None)]);
    world.check_pages();
}

#[test]
fn another_network_or_an_address_less_checks_the_links() {
    let mut world = at_home();
    let mut network = world.phone_network.clone();
    // The same addresses in a network that was left and joined again.
    network.connections = [7].into();
    assert_eq!(after(&mut world, Some(network.clone())), (1, 1));
    network.addresses = vec![address("10.0.0.5", 8)];
    assert_eq!(after(&mut world, Some(network.clone())), (1, 1));
    // Nobody hears of addresses while there are none, because the last ones do no harm.
    assert_eq!(after(&mut world, None).0, 0);
    assert_eq!(after(&mut world, None), (0, 0));
    assert_eq!(after(&mut world, Some(network)), (1, 1));
}

fn proxy(host: &str) -> PhoneProxy {
    PhoneProxy {
        host: host.to_owned(),
        port: 8080,
        exceptions: vec!["*.firm.example".to_owned()],
    }
}

/// A proxy for the whole phone changes without any change of the network. A connection that goes past the new one would live on until it dies.
#[test]
fn another_proxy_in_the_same_network_is_told_and_has_each_link_looked_at_once() {
    let mut world = at_home();
    let mut network = world.phone_network.clone();
    let addresses = network.addresses.clone();
    let mut told = Vec::new();
    for proxy in [Some(proxy("one")), Some(proxy("two")), None] {
        network.proxy.clone_from(&proxy);
        assert_eq!(after(&mut world, Some(network.clone())), (1, 1));
        assert_eq!(after(&mut world, Some(network.clone())), (0, 0));
        told.push((addresses.clone(), proxy));
    }
    assert_eq!(world.networks, told);
    world.check_pages();
}

/// Until the phone has a network, nobody knows whether it has a proxy, and the driver isn't told that there's none.
#[test]
fn a_driver_without_a_network_hears_of_no_proxy_and_the_first_one_brings_the_word() {
    let mut world = World::new(1, 1);
    world.lose_network();
    world.open();
    world.run(5 * SECOND);
    assert_eq!(world.networks, []);
    let mut network = world.phone_network.clone();
    network.proxy = Some(proxy("one"));
    after(&mut world, Some(network.clone()));
    assert_eq!(world.networks, [(network.addresses, network.proxy)]);
}

/// It's the text from the app, whatever it is. The driver makes of it what a computer takes.
#[test]
fn the_driver_hears_the_version_of_the_app() {
    let mut world = World::new(1, 1);
    let config = world.config();
    world.open();
    world.run(SECOND);
    assert_eq!(world.versions, [config.app_version]);
}

/// No record of the app may have an address in it, or the name of a proxy.
#[test]
fn neither_an_address_nor_a_proxy_is_in_the_text_of_a_network() {
    let mut config = World::new(1, 1).config();
    let network = config.network.as_mut().expect("it's at home");
    network.proxy = Some(proxy("one.firm.example"));
    let text = format!("{config:?}");
    assert!(!text.contains("192.168"), "{text}");
    assert!(!text.contains("firm"), "{text}");
}
