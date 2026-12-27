//! The connection to the account's service and what follows from its lists.

use std::time::Duration;

use cortexkit_fed_client::CredentialStore as _;
use phone_core::{AccountEnd, AccountTrouble, Membership, Older, Order, PhoneAddress, Report};
use phone_net::fakes::{Device, Instead, Seen, ServiceSeen};
use phone_net::{AccountLine, Line, LinkLine};

use crate::scene::*;

const SECOND: Duration = Duration::from_secs(1);

fn names(membership: &Membership) -> Vec<&str> {
    let computers = membership.computers.iter();
    computers.map(|computer| computer.name.as_str()).collect()
}

fn connections(log: &[ServiceSeen]) -> usize {
    let connected = |line: &&ServiceSeen| matches!(line, ServiceSeen::Connected(_));
    log.iter().filter(connected).count()
}

/// How many lists the driver has taken in.
fn lists(scene: &Scene) -> usize {
    let list = |line: &&Line| **line == Line::Account(AccountLine::List);
    scene.record().iter().filter(list).count()
}

/// The next report says who belongs to the account.
fn membership(scene: &Scene) -> Membership {
    match scene.next() {
        Report::Membership(membership) => membership,
        other => panic!("{other:?} instead of the computers"),
    }
}

#[test]
fn only_what_is_new_in_a_list_is_told() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let studio = Device::new(at.computer.key(), "studio");
    let stranger = Device::new(scene.computer().key(), "not paired");
    scene.service.lists(&[studio.clone(), stranger.clone()]);
    scene.order(Order::Account(true));
    let first = membership(&scene);
    assert!(first.signed_in);
    assert_eq!(names(&first), ["studio"]);
    assert_eq!(first.computers[0].key, at.key);

    // Neither who is paired nor what it's called has changed, and nothing else is told.
    scene.service.lists(std::slice::from_ref(&studio));
    scene.service.changes(studio.clone().offline());
    scene.service.changes(studio.clone().at("192.0.2.1:9444"));
    scene.until(async {
        while lists(&scene) < 4 {
            tokio::task::yield_now().await;
        }
    });
    scene.nothing();

    scene
        .service
        .changes(Device::new(at.computer.key(), "loft"));
    assert_eq!(names(&membership(&scene)), ["loft"]);
    scene.nothing();
}

#[test]
fn a_computer_that_is_removed_while_its_link_is_open_leaves_the_list() {
    let mut scene = Scene::still();
    scene.hears_away = true;
    let at = scene.connected();
    scene
        .service
        .lists(&[Device::new(at.computer.key(), "studio")]);
    scene.order(Order::Account(true));
    membership(&scene);
    scene.service.removes(at.computer.key());
    assert_eq!(names(&membership(&scene)), [""; 0]);
    scene.service_sees(|log| log.contains(&ServiceSeen::KnowsRemoval(at.computer.key())));
    // The rest is the keeper's: it closes the link of a computer that isn't there any more.
    scene.nothing();
    scene.order(Order::Disconnect(at.link));
    scene.sees(&at.computer, |log| {
        log.iter().any(|line| matches!(line, Seen::Goodbye(..)))
    });
    let link = scene.connect(&at.key);
    assert_eq!(
        scene.next(),
        Report::LinkAway(link, Some(phone_core::Away::NotPaired))
    );
}

/// How often the account was asked whether it still has the phone. Nothing here renews the token.
fn questions(scene: &Scene) -> usize {
    let route = ServiceSeen::Asked("device/token/renew/challenge".to_owned());
    let log = scene.service.log();
    log.iter().filter(|line| **line == route).count()
}

#[test]
fn the_account_only_gets_a_new_name_when_it_differs_from_its_last_yes() {
    let mut scene = Scene::real();
    scene.order(Order::Named("Work phone".to_owned()));
    scene.order(Order::Account(true));
    scene.service_sees(|log| log.contains(&ServiceSeen::Renamed("Work phone".to_owned())));
    scene.until(async {
        loop {
            let (_, name, _) = scene.phone.store.for_device_rename().unwrap().unwrap();
            if name.as_deref() == Some("Work phone") {
                break;
            }
            tokio::task::yield_now().await;
        }
    });
    scene.starts_again();
    scene.order(Order::Named("Work phone".to_owned()));
    scene.order(Order::Account(true));
    scene.service_sees(|log| connections(log) == 2);
    scene.order(Order::Named("Studio phone".to_owned()));
    scene.service_sees(|log| log.contains(&ServiceSeen::Renamed("Studio phone".to_owned())));
    let log = scene.service.log();
    let names: Vec<_> = log
        .iter()
        .filter_map(|line| match line {
            ServiceSeen::Renamed(name) => Some(name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(names, ["Work phone", "Studio phone"]);
}

#[test]
fn a_refused_device_name_waits_for_a_change() {
    let mut scene = Scene::still();
    scene.service.instead(
        "device/name",
        Instead::says(400, r#"{"error":"bad_request","message":"not a name"}"#),
    );
    scene.order(Order::Named("Work phone".to_owned()));
    scene.order(Order::Account(true));
    scene.until(async {
        loop {
            let (_, known, refused) = scene.phone.store.for_device_rename().unwrap().unwrap();
            if refused.as_deref() == Some("Work phone") {
                assert_eq!(known, None);
                break;
            }
            tokio::task::yield_now().await;
        }
    });
    scene.service.breaks();
    scene.pass(30 * SECOND);
    scene.service_sees(|log| connections(log) >= 2);
    assert_eq!(rename_attempts(&scene.service.log()), 1);
    scene.order(Order::Named("Studio phone".to_owned()));
    scene.service_sees(|log| log.contains(&ServiceSeen::Renamed("Studio phone".to_owned())));
    assert_eq!(rename_attempts(&scene.service.log()), 2);
}

#[test]
fn an_unanswered_device_name_waits_for_the_next_connection() {
    let mut scene = Scene::still();
    scene.service.instead(
        "device/name",
        Instead::says(500, r#"{"error":"internal","message":"try later"}"#),
    );
    scene.order(Order::Named("Work phone".to_owned()));
    scene.order(Order::Account(true));
    scene.service_sees(|log| rename_attempts(log) == 1);
    scene.pass(30 * SECOND);
    assert_eq!(rename_attempts(&scene.service.log()), 1);
    scene.service.breaks();
    scene.pass(30 * SECOND);
    scene.service_sees(|log| log.contains(&ServiceSeen::Renamed("Work phone".to_owned())));
    assert_eq!(rename_attempts(&scene.service.log()), 2);
}

fn rename_attempts(log: &[ServiceSeen]) -> usize {
    log.iter()
        .filter(|line| matches!(line, ServiceSeen::Asked(path) if path == "device/name"))
        .count()
}

/// Whatever the computers say, and however often, only the account decides whether the phone is still in it.
#[test]
fn a_computer_that_refuses_the_phone_makes_it_ask_the_account() {
    let mut scene = Scene::still();
    scene.hears_away = true;
    let is_refused = |scene: &mut Scene| {
        let at = scene.connected();
        at.computer.unpairs(scene.phone.key());
        let reports = [scene.next(), scene.next()];
        assert!(reports.contains(&Report::SessionDown(at.link)));
        assert!(reports.contains(&Report::LinkAway(
            at.link,
            Some(phone_core::Away::RemovedByComputer)
        )));
    };
    is_refused(&mut scene);
    scene.service_sees(|log| {
        log.iter()
            .any(|line| matches!(line, ServiceSeen::Asked(its) if its.ends_with("/challenge")))
    });
    assert_eq!(questions(&scene), 1, "at once");
    // The service has no answer that says anything, and nothing ends. The next two share a question, a minute after the first one.
    is_refused(&mut scene);
    is_refused(&mut scene);
    scene.pass(50 * SECOND);
    assert_eq!(questions(&scene), 1);
    scene.pass(12 * SECOND);
    assert_eq!(questions(&scene), 2);
    scene.pass(300 * SECOND);
    assert_eq!(questions(&scene), 2);
    scene.nothing();
    let silent = Line::Account(AccountLine::StillIn(false));
    assert_eq!(
        scene
            .record()
            .iter()
            .filter(|line| **line == silent)
            .count(),
        2
    );

    // The connection to the account isn't open, so nobody else would hear it.
    scene.service.removes_the_phone();
    is_refused(&mut scene);
    assert_eq!(
        scene.next(),
        Report::AccountEnded(AccountEnd::DeviceRemoved)
    );
    scene.nothing();
}

#[test]
fn a_link_gets_the_new_address_of_its_computer_at_once() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let device = Device::new(at.computer.key(), "studio");
    scene.service.lists(std::slice::from_ref(&device));
    scene.order(Order::Account(true));
    membership(&scene);
    at.computer.is_off();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.pass(100 * SECOND);
    at.computer.is_on();
    scene.nothing();
    // No list can name an address of this machine. The driver looks there each time when it gets a list.
    scene.phone.finds(&at.computer);
    scene.service.changes(device.at("192.0.2.1:9444"));
    scene.pass(SECOND);
    scene.up(at.link);
    scene.nothing();
}

/// How many addresses each link was given, one after the other.
fn addresses(scene: &Scene) -> Vec<usize> {
    let given = |line| match line {
        Line::Link(_, LinkLine::Addresses(count)) => Some(count),
        _ => None,
    };
    scene.record().into_iter().filter_map(given).collect()
}

/// In a café nobody knocks at the addresses of the home network, and at home nobody goes over the internet. The link has a session
/// here, so nothing is really dialled, and that session stays.
#[test]
fn the_phones_own_networks_say_which_addresses_count() {
    let own = |address: &str, prefix| PhoneAddress {
        address: address.parse().unwrap(),
        prefix,
    };
    let mut scene = Scene::still();
    let at = scene.connected();
    let device = Device::new(at.computer.key(), "studio")
        .at("192.168.7.20:9444")
        .at("10.0.0.20:9444")
        .at_public("1.1.1.1:9444");
    scene.service.lists(&[device]);
    scene.order(Order::Account(true));
    membership(&scene);
    // The one on this machine is always there. Without a network of its own, the phone tries only the public one beside it.
    let mut given = vec![2];
    assert_eq!(addresses(&scene), given);
    let table = [
        // The one at home, and the other private one through a router.
        (vec![own("192.168.7.5", 24)], Some(4)),
        // In no particular order, and nothing is new.
        (vec![own("192.168.7.5", 24)], None),
        // A mobile provider's own network is neither one of Tailscale nor one at home.
        (vec![own("100.70.1.2", 10)], Some(2)),
        // A prefix of 0 would be the whole world.
        (vec![own("192.168.7.5", 0), own("100.70.1.2", 10)], None),
    ];
    for (networks, count) in table {
        scene.order(Order::Network {
            addresses: networks,
            proxy: None,
        });
        scene.nothing();
        given.extend(count);
        assert_eq!(addresses(&scene), given);
    }
    scene.order(Order::Check(at.link));
    assert_eq!(scene.next(), Report::LinkAlive(at.link));
}

/// The client library dials by itself when the account's service says that a computer is online again. The driver orders no attempt for it.
#[test]
fn a_computer_that_wakes_up_is_tried_at_once() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let device = Device::new(at.computer.key(), "studio");
    scene.service.lists(std::slice::from_ref(&device));
    scene.order(Order::Account(true));
    membership(&scene);
    at.computer.is_mute(true);
    at.computer.breaks();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.service.changes(device.clone().offline());
    // Without the news from the service, the next attempt could be a minute away.
    scene.pass(200 * SECOND);
    at.computer.is_mute(false);
    scene.nothing();
    scene.service.changes(device);
    scene.pass(3 * SECOND);
    scene.up(at.link);
    scene.nothing();
    let checked = |line: &Line| matches!(line, Line::Link(_, LinkLine::Checked(_)));
    assert!(!scene.record().iter().any(checked));
}

#[test]
fn it_opens_and_closes_by_order_and_a_check_replaces_a_dead_one() {
    let mut scene = Scene::still();
    // Nothing to close and nothing to check.
    scene.order(Order::Account(false));
    scene.order(Order::CheckAccount);
    scene.nothing();
    for round in 0..3 {
        scene.order(Order::Account(true));
        scene.service_sees(|log| connections(log) == round + 1);
        scene.order(Order::Account(false));
        scene.service_sees(|log| log.contains(&ServiceSeen::Over(round)));
    }
    // Closed right after it was opened, and opened right after it was closed.
    for _ in 0..5 {
        scene.order(Order::Account(true));
        scene.order(Order::Account(false));
    }
    scene.order(Order::Account(true));
    scene.nothing();
    scene.until(async {
        while scene.service.log().iter().fold(0, |open, line| match line {
            ServiceSeen::Connected(_) => open + 1,
            ServiceSeen::Over(_) => open - 1,
            _ => open,
        }) != 1
        {
            tokio::task::yield_now().await;
        }
    });
    let before = connections(&scene.service.log());
    scene.service.breaks();
    // It would wait for a second or so by itself. No time passes here.
    scene.order(Order::CheckAccount);
    scene.service_sees(|log| connections(log) > before);
}

#[test]
fn a_phone_that_was_removed_hears_it_once() {
    let mut scene = Scene::still();
    let at = scene.connected();
    scene.order(Order::Account(true));
    scene.service_sees(|log| connections(log) == 1);
    scene.service.removes_the_phone();
    assert_eq!(
        scene.next(),
        Report::AccountEnded(AccountEnd::DeviceRemoved)
    );
    scene.pass(300 * SECOND);
    scene.nothing();
    // Until the work loop closes it, the link stays.
    scene.order(Order::Check(at.link));
    assert_eq!(scene.next(), Report::LinkAlive(at.link));
}

#[test]
fn an_account_that_is_deleted_ends_once() {
    let mut scene = Scene::still();
    scene.order(Order::Account(true));
    scene.service_sees(|log| connections(log) == 1);
    scene.service.deletes_the_account();
    assert_eq!(
        scene.next(),
        Report::AccountEnded(AccountEnd::AccountDeleted)
    );
    scene.pass(300 * SECOND);
    scene.nothing();
    scene.order(Order::Account(false));
    scene.order(Order::Account(true));
    scene.pass(60 * SECOND);
    scene.nothing();
}

#[test]
fn a_service_with_another_key_isnt_believed() {
    let mut scene = Scene::still();
    let at = scene.connected();
    scene.order(Order::Account(true));
    scene.service_sees(|log| connections(log) == 1);
    scene.service.signs_with_another_key();
    scene
        .service
        .lists(&[Device::new(at.computer.key(), "somebody else")]);
    scene.pass(5 * SECOND);
    assert_eq!(scene.next(), Report::AccountEnded(AccountEnd::OtherKey));
    scene.pass(100 * SECOND);
    scene.nothing();
}

#[test]
fn a_phone_that_gets_no_new_token_says_so_when_the_old_one_is_used_up() {
    let table = [
        ("revoked", AccountTrouble::SignInAgain),
        ("account_not_active", AccountTrouble::NotActive),
    ];
    for (code, trouble) in table {
        let mut scene = Scene::still();
        scene.service.gives_short_tokens();
        let token = scene.service.token(scene.phone.key());
        scene.phone.signs_in(token, &scene.service);
        scene.service.renews_no_token(Some(code));
        scene.order(Order::Account(true));
        scene.service_sees(|log| connections(log) == 1);
        // It wants a new token at once, because this one is good for one more day only.
        let refused = |line: &Line| matches!(line, Line::Account(AccountLine::Refused(_)));
        scene.until(async {
            while !scene.record().iter().any(refused) {
                tokio::task::yield_now().await;
            }
        });
        // The old one still opens the connection, so nobody has to be disturbed.
        scene.nothing();
        scene.service.takes_no_token(true);
        assert_eq!(scene.next(), Report::AccountTrouble(Some(trouble)));
        scene.pass(300 * SECOND);
        scene.nothing();
        // Closed and opened again, it's the same trouble and told already.
        scene.order(Order::Account(false));
        scene.order(Order::Account(true));
        scene.pass(300 * SECOND);
        scene.nothing();
        // Somebody signs in again.
        scene.service.takes_no_token(false);
        scene.service.renews_no_token(None);
        let token = scene.service.token(scene.phone.key());
        scene.phone.signs_in(token, &scene.service);
        scene.pass(20 * SECOND);
        assert_eq!(scene.next(), Report::AccountTrouble(None));
        scene.nothing();
    }
}

/// Refused, updated, connected again. An update of the app begins with a new driver, and one of the service with this one.
#[test]
fn a_service_without_a_common_version_is_told_with_the_older_one_until_it_has_one() {
    for (speaks, older) in [(["rdv-v2"], Older::ThisApp), (["rdv-v0"], Older::TheOther)] {
        let mut scene = Scene::still();
        let at = scene.connected();
        scene.order(Order::Account(true));
        scene.service_sees(|log| connections(log) == 1);
        scene.service.speaks(&speaks);
        scene.pass(5 * SECOND);
        let trouble = AccountTrouble::NoCommonVersion(older);
        assert_eq!(scene.next(), Report::AccountTrouble(Some(trouble)));
        // It goes on trying, and that isn't told each time. Nothing on the phone is gone, and at home the computer still answers.
        scene.pass(600 * SECOND);
        scene.nothing();
        assert!(scene.phone.store.account_pin().unwrap().is_some());
        scene.order(Order::Check(at.link));
        assert_eq!(scene.next(), Report::LinkAlive(at.link));
        scene.service.speaks(&["rdv-v1", "rdv-v2"]);
        scene.pass(120 * SECOND);
        assert_eq!(scene.next(), Report::AccountTrouble(None));
        scene.nothing();
    }
}

/// The token is renewed with a call of its own, and the old one still opens the connection. The person hears it at once all the
/// same, because nobody but them can do something about it.
#[test]
fn a_renewal_that_takes_no_old_app_is_told_beside_an_open_connection() {
    let mut scene = Scene::still();
    scene.service.gives_short_tokens();
    let token = scene.service.token(scene.phone.key());
    scene.phone.signs_in(token, &scene.service);
    scene.service.takes_no_calls(true);
    scene.order(Order::Account(true));
    let trouble = AccountTrouble::NoCommonVersion(Older::ThisApp);
    assert_eq!(scene.next(), Report::AccountTrouble(Some(trouble)));
    scene.service_sees(|log| connections(log) == 1);
    scene.pass(300 * SECOND);
    scene.nothing();
    assert!(scene.phone.store.account_pin().unwrap().is_some());
}

#[test]
fn the_name_of_this_phone_in_the_account_comes_with_the_first_list_and_again_only_when_its_another_one()
 {
    let mut scene = Scene::still();
    scene.hears_own_name = true;
    scene.order(Order::Account(true));
    assert_eq!(scene.next(), Report::OwnName("a phone".to_owned()));
    scene.service.lists(&[]);
    let own = |name: &str| Device::new(scene.phone.key(), name);
    let (first, second) = (own("a phone"), own("Mila\u{2019}s phone"));
    scene.service.changes(first);
    scene.nothing();
    scene.service.changes(second.clone());
    let expected = Report::OwnName("Mila\u{2019}s phone".to_owned());
    assert_eq!(scene.next(), expected);
    scene.service.changes(second);
    scene.nothing();
}
