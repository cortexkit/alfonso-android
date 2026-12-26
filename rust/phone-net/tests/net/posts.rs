//! What is sent to a given address in the web. The address is as good as a key, so most of this is about where it doesn't go.

use std::time::Duration;

use phone_core::{Order, PostNumber, Report, Told};
use phone_devices::Private;
use phone_net::Line;
use phone_net::fakes::HostSays;

use crate::scene::*;

const LONGEST: usize = 65_536;
const PATH: &str = "/connect/7?pass=pineapple";

fn post(number: u64, address: String) -> Order {
    Order::Post {
        post: PostNumber(number),
        address: Private(address),
        body: Private(br#"{"offer_sdp":"v=0 cucumber"}"#.to_vec()),
    }
}

/// How the post with this number has ended.
#[track_caller]
fn end(scene: &Scene, number: u64) -> Option<Vec<u8>> {
    match scene.next() {
        Report::Posted(its, body) if its == PostNumber(number) => body.map(|Private(body)| body),
        other => panic!("{other:?}"),
    }
}

#[test]
fn it_arrives_once_and_says_nothing_about_who_sends_it() {
    let mut scene = Scene::still();
    let host = scene.host();
    let answer = br#"{"answer_sdp":"v=0"}"#.to_vec();
    host.next(HostSays::Answers(201, "", answer.clone()));
    scene.order(post(1, host.address(PATH)));
    assert_eq!(end(&scene, 1), Some(answer), "as it came");
    let arrived = host.arrived();
    assert_eq!(arrived.len(), 1);
    assert_eq!(arrived[0].first, format!("POST {PATH} HTTP/1.1"));
    assert_eq!(arrived[0].body, br#"{"offer_sdp":"v=0 cucumber"}"#);
    let mut headers = arrived[0].headers.clone();
    headers.sort();
    let names: Vec<_> = headers.iter().map(|(name, _)| &**name).collect();
    assert_eq!(names, ["accept", "content-length", "content-type", "host"]);
    assert_eq!(headers[2].1, "application/json");
}

#[test]
fn a_redirect_leads_nowhere_and_a_cookie_is_forgotten() {
    let mut scene = Scene::still();
    let host = scene.host();
    for (number, status) in [(1, 302), (2, 307), (3, 308)] {
        let elsewhere = "Location: /elsewhere\r\nSet-Cookie: a=b\r\n";
        host.next(HostSays::Answers(status, elsewhere, b"{}".to_vec()));
        scene.order(post(number, host.address(PATH)));
        assert_eq!(end(&scene, number), None, "{status}");
    }
    host.next(HostSays::Answers(
        200,
        "Set-Cookie: a=b\r\n",
        b"{}".to_vec(),
    ));
    scene.order(post(4, host.address(PATH)));
    assert!(end(&scene, 4).is_some());
    scene.order(post(5, host.address(PATH)));
    assert!(end(&scene, 5).is_some());
    let arrived = host.arrived();
    assert_eq!(arrived.len(), 5, "each once, and none elsewhere");
    assert!(arrived.iter().all(|it| it.first.contains(PATH)));
    let has_cookie =
        |headers: &[(String, String)]| headers.iter().any(|(name, _)| name == "cookie");
    assert!(!arrived.iter().any(|it| has_cookie(&it.headers)));
}

#[test]
fn only_a_good_answer_that_is_not_too_long_comes_back() {
    let mut scene = Scene::still();
    let host = scene.host();
    for (number, status, length, is_good) in [
        (1, 200, LONGEST, true),
        (2, 200, LONGEST + 1, false),
        (3, 404, 2, false),
        (4, 500, 2, false),
        (5, 200, 0, true),
    ] {
        host.next(HostSays::Answers(status, "", vec![b'a'; length]));
        scene.order(post(number, host.address(PATH)));
        let length = is_good.then_some(length);
        assert_eq!(
            end(&scene, number).map(|body| body.len()),
            length,
            "{number}"
        );
    }
}

/// The address is used up by the first request, whether or not an answer has come back.
#[test]
fn it_is_never_sent_a_second_time() {
    let mut scene = Scene::still();
    let host = scene.host();
    host.next(HostSays::HangsUp);
    scene.order(post(1, host.address(PATH)));
    assert_eq!(end(&scene, 1), None);

    host.next(HostSays::Nothing);
    scene.order(post(2, host.address(PATH)));
    scene.until(host.until(2));
    scene.pass(Duration::from_secs(14));
    scene.nothing();
    scene.pass(Duration::from_secs(2));
    assert_eq!(end(&scene, 2), None);
    scene.pass(Duration::from_secs(60));
    scene.nothing();
    assert_eq!(host.arrived().len(), 2);
}

#[test]
fn an_address_that_leads_elsewhere_has_an_end_too() {
    let mut scene = Scene::still();
    let host = scene.host();
    let address = host.address("/a/../connect");
    let somebody = host.address(PATH).replace("http://", "http://somebody@");
    for (number, address) in [
        address,
        somebody,
        "http://voices.example/".into(),
        String::new(),
    ]
    .into_iter()
    .enumerate()
    {
        scene.order(post(number as u64, address));
        assert_eq!(end(&scene, number as u64), None);
    }
    assert_eq!(host.arrived(), []);
}

/// Also when it fails: the text of the library's error would quote the address.
#[test]
fn nothing_of_it_is_in_the_record_or_in_a_debug_text() {
    let mut scene = Scene::real();
    let host = scene.host();
    let mut texts = String::new();
    let answers = [
        HostSays::Answers(200, "", b"pineapple".to_vec()),
        HostSays::Answers(302, "Location: /pineapple\r\n", b"pineapple".to_vec()),
        HostSays::HangsUp,
    ];
    for (number, says) in (1..).zip(answers) {
        host.next(says);
        let order = post(number, host.address(PATH));
        texts += &format!("{order:?}");
        scene.order(order);
        texts += &format!("{:?}", scene.next());
    }
    // Nobody is there.
    scene.order(post(9, "http://127.0.0.1:1/connect?pass=pineapple".into()));
    texts += &format!("{:?}", scene.next());
    scene.drop_driver();
    while scene.told() != Told::DriverGone {}
    let record = scene.record();
    let codes: Vec<_> = record
        .iter()
        .filter_map(|line| match line {
            Line::Posted(status) => Some(*status),
            _ => None,
        })
        .collect();
    assert_eq!(codes, [Some(200), Some(302), None, None]);
    texts += &format!("{record:?}");
    let host = host.address("");
    let port = host.rsplit(':').next().expect("it has a port");
    for secret in ["pineapple", "cucumber", "connect", "127.0.0.1", port] {
        assert!(!texts.contains(secret), "{secret} in {texts}");
    }
}
