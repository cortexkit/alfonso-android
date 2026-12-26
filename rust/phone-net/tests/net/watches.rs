//! Watches and their notices.

use std::collections::HashMap;
use std::time::Duration;

use phone_core::{Order, Report, WatchEnd};
use phone_net::fakes::{Offer, Seen};
use serde_json::json;

use crate::scene::*;

const SECOND: Duration = Duration::from_secs(1);

fn watches_in(log: &[Seen]) -> usize {
    let watch = |line: &&Seen| matches!(line, Seen::Watch(..));
    log.iter().filter(watch).count()
}

#[test]
fn notices_come_as_they_are_and_in_their_order() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let watch = scene.watch(at.session, r#"{"cursor": {"seq":7}}"#);
    scene.sees(&at.computer, |log| watches_in(log) == 1);
    let asked = Seen::Watch(
        0,
        1,
        "ask.watch".to_owned(),
        br#"{"cursor": {"seq":7}}"#.to_vec(),
    );
    assert!(at.computer.log().contains(&asked));
    for number in 0..30 {
        at.computer
            .notify("ask.watch", format!("{number}").as_bytes());
    }
    for number in 0..30 {
        let body = format!("{number}").into_bytes();
        assert_eq!(scene.next(), Report::Notice(watch, body));
    }
    scene.nothing();
}

#[test]
fn what_each_end_of_a_watch_means() {
    use WatchEnd::{Moved, NotAllowed, NotNow, Restarted, TooLarge};
    let error = |code: &str| json!({"code": code, "message": "no"}).to_string();
    let table = [
        ("module_restarted", String::new(), Restarted),
        ("draining", String::new(), Moved),
        ("not_exposed", String::new(), NotAllowed),
        ("revoked", String::new(), NotAllowed),
        ("lagged", String::new(), NotNow),
        ("completed", String::new(), NotNow),
        ("never_heard_of", String::new(), NotNow),
        ("module_error", error("reply_too_large"), TooLarge),
        // Only this one code of a service means something. Another one can look like a word of the computer.
        ("module_error", error("revoked"), NotNow),
        ("module_error", error("broken"), NotNow),
    ];
    let mut scene = Scene::still();
    let at = scene.connected();
    for (index, (reason, body, end)) in table.into_iter().enumerate() {
        let watch = scene.watch(at.session, "{}");
        scene.sees(&at.computer, |log| watches_in(log) == index + 1);
        at.computer.notify("ask.watch", b"last");
        at.computer
            .ends_watches("ask.watch", reason, body.as_bytes());
        assert_eq!(scene.next(), Report::Notice(watch, b"last".to_vec()));
        assert_eq!(scene.next(), Report::WatchEnded(watch, end), "{reason}");
        // The work loop closes only what is open, but its order can cross the end.
        scene.order(Order::CloseWatch(watch));
    }
    scene.nothing();
}

#[test]
fn what_each_refusal_of_a_watch_means() {
    use WatchEnd::{NotAllowed, NotNow, TooLarge};
    let table = [
        ("fed_not_exposed", NotAllowed),
        ("fed_unknown_module", NotAllowed),
        ("fed_subscription_unsupported", NotAllowed),
        ("fed_bad_call", NotAllowed),
        ("fed_mutability_stale", NotAllowed),
        ("fed_body_too_large", TooLarge),
        ("reply_too_large", TooLarge),
        ("fed_target_unavailable", NotNow),
        ("fed_not_ready", NotNow),
        ("fed_busy", NotNow),
        ("fed_subscription_limit", NotNow),
        ("a_service_of_its_own", NotNow),
    ];
    let mut scene = Scene::still();
    let at = scene.connected();
    for (code, end) in table {
        at.computer.refuses_watches("ask.watch", code);
        let watch = scene.watch(at.session, "{}");
        assert_eq!(scene.next(), Report::WatchEnded(watch, end), "{code}");
    }
    scene.nothing();
}

#[test]
fn a_watch_that_nobody_opens_is_given_up_after_a_while() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.refuses_watches("ask.watch", "");
    let watch = scene.watch(at.session, "{}");
    scene.sees(&at.computer, |log| watches_in(log) == 1);
    scene.pass(19 * SECOND);
    scene.nothing();
    scene.pass(2 * SECOND);
    assert_eq!(scene.next(), Report::WatchEnded(watch, WatchEnd::NotNow));
    scene.sees(&at.computer, |log| log.contains(&Seen::WatchGoodbye(0, 1)));
    scene.nothing();
}

#[test]
fn the_goodbye_of_a_watch_goes_before_the_next_one_and_nothing_comes_after_it() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let mut last = scene.watch(at.session, "{}");
    // Nothing that the computer says is read meanwhile, so each closed one still has its place, and there are sixteen.
    for _ in 0..15 {
        scene.order(Order::CloseWatch(last));
        last = scene.watch(at.session, "{}");
    }
    scene.sees(&at.computer, |log| watches_in(log) == 16);
    let log = at.computer.log();
    let its = log.iter().filter_map(|line| match line {
        Seen::Watch(_, number, ..) => Some((*number, true)),
        Seen::WatchGoodbye(_, number) => Some((*number, false)),
        _ => None,
    });
    let expected = (1..=15).flat_map(|number| [(number, true), (number, false)]);
    let expected: Vec<_> = expected.chain([(16, true)]).collect();
    assert_eq!(its.collect::<Vec<_>>(), expected);
    at.computer.notify("ask.watch", b"news");
    assert_eq!(scene.next(), Report::Notice(last, b"news".to_vec()));
    scene.nothing();
}

/// Sixteen watches are all that a computer has for a phone.
#[test]
fn a_thousand_notices_at_once_for_all_watches_are_all_there() {
    const OPERATIONS: [&str; 4] = ["w0", "w1", "w2", "w3"];
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer
        .offers(&OPERATIONS.map(|name| Offer::Watches("prefrontal", name)));
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    let mut watches = HashMap::new();
    for _ in 0..4 {
        for name in OPERATIONS {
            let watch = scene.numbers.watch();
            watches.insert(watch, 0);
            scene.order(Order::OpenWatch {
                watch,
                session: at.session,
                call: call(Offer::Watches("prefrontal", name), "{}"),
            });
        }
    }
    scene.sees(&at.computer, |log| watches_in(log) == 16);
    for number in 0..64 {
        for name in OPERATIONS {
            assert_eq!(at.computer.notify(name, number.to_string().as_bytes()), 4);
        }
    }
    for _ in 0..1_024 {
        let Report::Notice(watch, body) = scene.next() else {
            panic!("something else than a notice");
        };
        let next = watches.get_mut(&watch).expect("it's one of them");
        assert_eq!(body, next.to_string().as_bytes(), "one is missing");
        *next += 1;
    }
    scene.nothing();
}

/// When Android has stopped the app for a while, all of them wait in the socket.
#[test]
fn a_thousand_notices_at_once_for_one_watch_are_all_there() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let watch = scene.watch(at.session, "{}");
    scene.sees(&at.computer, |log| watches_in(log) == 1);
    for number in 0..1_000 {
        at.computer
            .notify("ask.watch", number.to_string().as_bytes());
    }
    for number in 0..1_000 {
        let body = number.to_string().into_bytes();
        assert_eq!(scene.next(), Report::Notice(watch, body));
    }
    scene.nothing();
}

/// With still more of them, some are missing. Then that watch has to be opened anew, and nobody else hears of it.
#[test]
fn a_watch_that_has_lagged_ends_alone() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let other = Offer::Watches("prefrontal", "other");
    at.computer.offers(&[READ, WATCH, other]);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    let lags = scene.watch(at.session, "{}");
    let stays = scene.numbers.watch();
    scene.order(Order::OpenWatch {
        watch: stays,
        session: at.session,
        call: call(other, "{}"),
    });
    scene.sees(&at.computer, |log| watches_in(log) == 2);
    at.computer.ends_watches("ask.watch", "lagged", b"");
    assert_eq!(scene.next(), Report::WatchEnded(lags, WatchEnd::NotNow));
    at.computer.notify("other", b"news");
    assert_eq!(scene.next(), Report::Notice(stays, b"news".to_vec()));
    let reading = scene.read(at.session, &[call(READ, "{}")], LONG);
    assert!(matches!(scene.next(), Report::Answered(its, _) if its == reading));
    scene.nothing();
}

/// The next one isn't opened, and the work loop hears that it wasn't. As soon as one is closed, there's a place again.
#[test]
fn a_computer_has_places_for_sixteen_watches_and_no_more() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let open: Vec<_> = (0..16).map(|_| scene.watch(at.session, "{}")).collect();
    scene.sees(&at.computer, |log| watches_in(log) == 16);
    let one_more = scene.watch(at.session, "{}");
    assert!(matches!(scene.next(), Report::WatchEnded(watch, _) if watch == one_more));
    scene.order(Order::CloseWatch(open[0]));
    scene.pass(SECOND);
    let next = scene.watch(at.session, "{}");
    scene.sees(&at.computer, |log| watches_in(log) == 17);
    at.computer.notify("ask.watch", b"news");
    let heard: Vec<_> = (0..16).map(|_| scene.next()).collect();
    assert!(heard.contains(&Report::Notice(next, b"news".to_vec())));
}
