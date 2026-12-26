//! The question for the secrets that a vault shares with this phone. Nobody but the work loop ever sees the answer.

use std::time::Duration;

use phone_core::phone_devices::Private;
use phone_core::{Order, Report, SessionId};
use phone_net::fakes::{Offer, Reply};
use serde_json::json;

use crate::scene::*;

const SECOND: Duration = Duration::from_secs(1);
const SECRETS: Offer = Offer::Reads("claustrum", "push.secrets_read");
/// A marked one, which nothing else in this test looks like.
const MARK: &str = "bWFya2VkLXNlY3JldC1vZi1hLXZhdWx0LWZvci1hLXA";

fn vault() -> (Scene, At) {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.offers(&[READ, SECRETS]);
    let is_news = |report: &Report| matches!(report, Report::OperationsChanged(_));
    assert!(is_news(&scene.next()));
    (scene, at)
}

fn asks(scene: &mut Scene, session: SessionId) {
    scene.order(Order::ReadSecrets {
        session,
        call: call(SECRETS, "{}"),
        patience: 30_000,
    });
}

fn with_the_mark() -> Vec<u8> {
    let secrets = json!([{"key_id": "00112233445566ff", "psk": MARK}]);
    json!({ "result": { "secrets": secrets } })
        .to_string()
        .into_bytes()
}

/// Everything that the driver has ever said to its record.
fn is_nowhere_in_the_record(scene: &Scene) {
    let said = format!("{:?}", scene.record());
    assert!(said.contains("push.secrets_read"), "it has a line");
    assert!(!said.contains(&MARK[4..16]), "{said}");
}

#[test]
fn the_answer_goes_to_the_work_loop_as_it_came_and_nowhere_else() {
    let (mut scene, at) = vault();
    let answer = with_the_mark();
    at.computer
        .answers("push.secrets_read", move |_| Reply::Body(answer.clone()));
    asks(&mut scene, at.session);
    let report = scene.next();
    assert!(!format!("{report:?}").contains(&MARK[4..16]), "{report:?}");
    let Report::Secrets(session, Some(Private(answer))) = report else {
        panic!("{report:?}");
    };
    assert_eq!((session, &answer[..]), (at.session, &with_the_mark()[..]));
    scene.nothing();
    is_nowhere_in_the_record(&scene);
}

#[test]
fn without_an_answer_there_is_one_report_and_no_word_of_the_reason() {
    let (mut scene, at) = vault();
    // The computer refuses it, with something in the refusal that it should never have said.
    at.computer.answers("push.secrets_read", |_| {
        Reply::Refused("fed_link_not_quantum_safe", json!({ "psk": MARK }))
    });
    asks(&mut scene, at.session);
    assert_eq!(scene.next(), Report::Secrets(at.session, None));
    at.computer.answers("push.secrets_read", |_| Reply::Later);
    asks(&mut scene, at.session);
    scene.asked(&at.computer, 2);
    scene.pass(29 * SECOND);
    scene.nothing();
    scene.pass(2 * SECOND);
    assert_eq!(scene.next(), Report::Secrets(at.session, None));
    // One that doesn't offer it never hears the question.
    at.computer.offers(&[READ]);
    assert!(matches!(scene.next(), Report::OperationsChanged(_)));
    asks(&mut scene, at.session);
    assert_eq!(scene.next(), Report::Secrets(at.session, None));
    is_nowhere_in_the_record(&scene);
}

/// It belongs to exactly one session. The next one may be one that somebody can read later.
#[test]
fn it_ends_with_its_session_and_is_never_asked_in_another_one() {
    let (mut scene, at) = vault();
    at.computer.answers("push.secrets_read", |_| Reply::Lost);
    asks(&mut scene, at.session);
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    at.computer
        .answers("push.secrets_read", |_| Reply::Body(with_the_mark()));
    // An order for the session that is over.
    asks(&mut scene, at.session);
    scene.pass(2 * SECOND);
    let next = scene.up(at.link);
    assert_ne!(next, at.session);
    scene.nothing();
    assert_eq!(calls_in(&at.computer.log()).len(), 1);
}

/// Each session is asked anew: between two of them the computer can have been updated, or have the exchange switched off. Both sides use
/// the new keys from their first frame on, so an answer that arrives shows that they have the same ones.
#[test]
fn a_session_is_called_safe_exactly_when_both_have_done_the_second_exchange() {
    let mut scene = Scene::still();
    scene.hears_offers = true;
    let computer = scene.computer();
    computer.offers(&[READ, SECRETS]);
    let key = scene.phone.pairs(&computer);
    let link = scene.connect(&key);
    for (round, offers_it) in [false, true, false, true].into_iter().enumerate() {
        if round > 0 {
            computer.breaks();
            assert_eq!(scene.next(), Report::SessionDown(link));
        }
        // The first session has begun with what a computer does by itself, which is like an older one.
        computer.offers_safe_links(offers_it);
        scene.pass(2 * SECOND);
        let session = scene.up(link);
        let Report::Offers(its, announced) = scene.next() else {
            panic!("the offers come right behind the session");
        };
        assert_eq!(its, session);
        assert_eq!(announced.is_quantum_safe, offers_it, "round {round}");
        let reading = scene.read(session, &[call(READ, "{}")], LONG);
        assert!(matches!(scene.next(), Report::Answered(its, _) if its == reading));
    }
    // It's about the session and not about what the computer offers in it.
    computer.offers(&[READ]);
    assert!(matches!(scene.next(), Report::OperationsChanged(_)));
    let Report::Offers(_, announced) = scene.next() else {
        panic!("the vault is gone now");
    };
    assert!(announced.is_quantum_safe);
}
