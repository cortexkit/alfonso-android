//! What the driver does with the word about the phone's network: its proxy, and what a session says of the app and of the computer.
//!
//! **On a computer that word changes no connection,** because the client library finds the proxy in the variables there. That nothing goes out
//! before it, and that everything goes over the proxy after it, only a phone can show.

use phone_core::{Order, PhoneProxy, Report};
use phone_net::{AccountLine, Line, ProxyLine};

use crate::scene::*;

fn network(proxy: Option<PhoneProxy>) -> Order {
    Order::Network {
        addresses: Vec::new(),
        proxy,
    }
}

fn proxy(host: &str, port: u16) -> Option<PhoneProxy> {
    Some(PhoneProxy {
        host: host.to_owned(),
        port,
        exceptions: vec!["*.intranet.example".to_owned(), "10.*".to_owned()],
    })
}

/// How often the connection to the account's service was checked.
fn checks(scene: &Scene) -> usize {
    let is_one = |line: &&Line| matches!(line, Line::Account(AccountLine::Checked(_)));
    scene.record().iter().filter(is_one).count()
}

fn proxies(scene: &Scene) -> Vec<ProxyLine> {
    let line = |line: &Line| match line {
        Line::Proxy(proxy) => Some(*proxy),
        _ => None,
    };
    scene.record().iter().filter_map(line).collect()
}

#[test]
fn another_proxy_has_the_connection_to_the_account_checked_and_stands_nowhere() {
    let mut scene = Scene::still();
    scene.order(network(None));
    scene.order(Order::Account(true));
    scene.nothing();
    let mut said = vec![ProxyLine::None];
    let table = [
        (network(None), None),
        (
            network(proxy("proxy.firm.example", 8080)),
            Some(ProxyLine::There),
        ),
        (network(proxy("proxy.firm.example", 8080)), None),
        (
            network(proxy("proxy.firm.example", 3128)),
            Some(ProxyLine::There),
        ),
        // When a script chooses the proxy, Android runs a small proxy of its own on the phone, and names it with port 0 until it has started.
        (
            network(proxy("localhost", 0)),
            Some(ProxyLine::CannotBeUsed),
        ),
        (network(None), Some(ProxyLine::None)),
    ];
    for (order, new) in table {
        let before = checks(&scene);
        let text = format!("{order:?}");
        for name in ["firm", "intranet", "localhost"] {
            assert!(!text.contains(name), "{text}");
        }
        scene.order(order);
        scene.nothing();
        said.extend(new);
        assert_eq!(proxies(&scene), said);
        let expected = before + usize::from(new.is_some());
        scene.until(async {
            while checks(&scene) < expected {
                tokio::task::yield_now().await;
            }
        });
        scene.nothing();
        assert_eq!(checks(&scene), expected);
    }
    let record = format!("{:?}", scene.record());
    for name in ["firm", "intranet", "localhost", "8080", "3128"] {
        assert!(!record.contains(name), "{name}: {record}");
    }
}

/// The first word comes before the connection, and nothing has to be looked at for it.
#[test]
fn the_first_word_checks_nothing() {
    let mut scene = Scene::still();
    scene.order(Order::Account(true));
    scene.order(network(proxy("proxy.firm.example", 8080)));
    scene.nothing();
    assert_eq!(checks(&scene), 0);
}

#[test]
fn a_computer_hears_the_version_of_the_app_and_one_of_no_use_costs_no_session() {
    for (said, heard, line) in [
        ("1.1 (553)", Some(("1.1", "553")), None),
        ("1.1", None, Some(Line::NoVersion("it has no build"))),
        ("1.1 for Ada (553)", None, Some(Line::NoVersion("version"))),
    ] {
        let mut scene = Scene::still();
        scene.order(Order::AppVersion(said.to_owned()));
        let at = scene.connected();
        let heard = heard.map(|(version, build)| (version.to_owned(), build.to_owned()));
        assert_eq!(at.computer.app_version(), heard, "{said}");
        let record = scene.record();
        let mut noted = record
            .iter()
            .filter(|line| matches!(line, Line::NoVersion(_)));
        assert_eq!(noted.next(), line.as_ref(), "{said}");
        assert_eq!(noted.next(), None);
    }
}

/// A pairing by the code on the computer's screen brings no id of its machine. Its first hello does, and no later one says another.
#[test]
fn a_computer_without_an_id_of_its_machine_has_the_one_of_its_first_hello() {
    let mut scene = Scene::still();
    let computer = scene.computer();
    let key = scene.phone.pairs(&computer);
    scene.standing();
    let id_in = |report: Report| match report {
        Report::Membership(its) => its.computers[0].box_id.as_ref().map(ToString::to_string),
        other => panic!("{other:?} instead of the computers"),
    };
    let link = scene.connect(&key);
    // An older computer names none.
    scene.up(link);
    scene.nothing();

    let (first, second) = ("a5".repeat(16), "5a".repeat(16));
    computer.calls_its_machine(&first);
    computer.rotates();
    let mut id = None;
    let mut sessions = 0;
    while id.is_none() || sessions == 0 {
        match scene.next() {
            Report::SessionDown(_) => {}
            Report::SessionUp(..) => sessions += 1,
            report => id = id_in(report),
        }
    }
    assert_eq!(id, Some(first));

    computer.calls_its_machine(&second);
    computer.rotates();
    assert_eq!(scene.next(), Report::SessionDown(link));
    scene.up(link);
    scene.nothing();
    scene.order(Order::MembersChanged);
    scene.nothing();
}
