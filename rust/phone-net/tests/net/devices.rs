//! Answers for new devices and removals: the calls to the account's service, and the way of a signature.

use std::time::Duration;

use cortexkit_fed_client::approvals::SignerError;
use phone_core::{AccountEnd, Order, Report, Told};
use phone_devices::{Action, Button, Check, Ended, Event, How, Key, Kind, Line, Private, State};
use phone_net::fakes::{Instead, ServiceSeen, Waiting};
use phone_net::{DevicesLine, Line as Noted};

use crate::approver::*;
use crate::scene::*;

/// How often a request has come to this route.
fn asked(scene: &Scene, route: &str) -> usize {
    let is_it = |line: &&ServiceSeen| matches!(line, ServiceSeen::Asked(its) if its == route);
    scene.service.log().iter().filter(is_it).count()
}

/// The state and the version of a request at the service. It begins with version 2, as the recorded one does.
fn stands(scene: &Scene, waiting: &Waiting) -> (String, u64) {
    let all = scene.service.requests().into_iter();
    let mut its = all.filter(|(id, ..)| *id == waiting.id);
    let (_, state, version) = its.next().expect("somebody has asked");
    (state, version)
}

fn is(state: &str, version: u64) -> (String, u64) {
    (state.to_owned(), version)
}

const APPROVE: &str = "device/approvals/approve";

#[test]
fn a_yes_with_the_right_code_lets_the_device_in() {
    let mut scene = Scene::real();
    let mut approver = Approver::ready(&mut scene);
    let waiting = scene.service.somebody_joins("Mila’s phone");
    approver.opens(&mut scene, Kind::Device, &waiting);
    let call = approver.says_yes(&mut scene, &waiting);
    // What Android signs is about this very request, and has nothing in it that the device has said.
    let message = String::from_utf8(approver.message(call).to_vec()).unwrap();
    assert!(message.starts_with("ck-phone-device-approval-v1|"));
    assert!(message.contains(&waiting.id) && !message.contains("Mila"));
    assert_eq!(asked(&scene, APPROVE), 0);
    approver.signs(&mut scene);
    let joined = State::Ended(Ended::ByThisPhone(How::Joined));
    assert_eq!(approver.ends(&mut scene), joined);
    assert_eq!(stands(&scene, &waiting), is("active", 3));
    assert_eq!((asked(&scene, APPROVE), approver.prompts), (1, 1));
}

#[test]
fn each_other_answer_ends_as_it_should() {
    let mut scene = Scene::real();
    let mut approver = Approver::ready(&mut scene);
    let table = [
        (Kind::Device, Button::No, How::NotJoined, "cancelled"),
        (Kind::Removal, Button::Yes, How::RemovedForGood, "removed"),
        (Kind::Removal, Button::No, How::Kept, "cancelled"),
        (Kind::Link, Button::No, How::LinkStopped, "cancelled"),
    ];
    for (kind, button, how, state) in table {
        let waiting = match kind {
            Kind::Device => scene.service.somebody_joins("a tablet"),
            Kind::Link => scene.service.somebody_links(),
            Kind::Removal => scene.service.somebody_removes("an old laptop"),
            Kind::Deletion => unreachable!("it's no card"),
        };
        approver.opens(&mut scene, kind, &waiting);
        if button == Button::Yes {
            approver.says_yes(&mut scene, &waiting);
        } else {
            approver.taps(&mut scene, button);
            approver.is_asked(&mut scene);
        }
        approver.signs(&mut scene);
        let ended = State::Ended(Ended::ByThisPhone(how));
        assert_eq!(approver.ends(&mut scene), ended);
        // A link begins with version 1.
        let version = if kind == Kind::Link { 2 } else { 3 };
        assert_eq!(stands(&scene, &waiting), is(state, version));
        approver.does(&mut scene, Event::Close);
    }
}

/// The library sends the same bytes once more, and the service knows them again.
#[test]
fn an_answer_whose_reply_is_lost_counts_once_and_needs_one_prompt() {
    let mut scene = Scene::real();
    let mut approver = Approver::ready(&mut scene);
    let waiting = scene.service.somebody_joins("a tablet");
    approver.opens(&mut scene, Kind::Device, &waiting);
    scene.service.instead(APPROVE, Instead::IsLost);
    approver.says_yes(&mut scene, &waiting);
    approver.signs(&mut scene);
    let joined = State::Ended(Ended::ByThisPhone(How::Joined));
    assert_eq!(approver.ends(&mut scene), joined);
    assert_eq!((asked(&scene, APPROVE), approver.prompts), (2, 1));
    assert_eq!(stands(&scene, &waiting), is("active", 3));
}

#[test]
fn an_answer_without_any_reply_is_never_called_confirmed() {
    let table = [
        // Both have arrived, and the list says that it doesn't wait any more.
        (Instead::IsLost, State::Ended(Ended::Over(None)), "active"),
        // Neither has. It still waits, and the person may try again.
        (Instead::NeverArrives, State::Typing(RIGHT), "pending"),
    ];
    for (instead, page, state) in table {
        let mut scene = Scene::real();
        let mut approver = Approver::ready(&mut scene);
        let waiting = scene.service.somebody_joins("a tablet");
        approver.opens(&mut scene, Kind::Device, &waiting);
        for _ in 0..2 {
            scene.service.instead(APPROVE, instead.clone());
        }
        approver.says_yes(&mut scene, &waiting);
        approver.signs(&mut scene);
        assert_eq!(approver.ends(&mut scene), page, "{instead:?}");
        assert_eq!(stands(&scene, &waiting).0, state);
        assert_eq!(approver.prompts, 1);
    }
}

const RIGHT: phone_devices::Entry = phone_devices::Entry::Right;

/// The service's question lives for a short time, and the person has taken longer.
#[test]
fn a_question_that_ends_while_the_prompt_is_open_closes_it_and_sends_nothing() {
    let mut scene = Scene::real();
    let mut approver = Approver::ready(&mut scene);
    let waiting = scene.service.somebody_joins("a tablet");
    approver.opens(&mut scene, Kind::Device, &waiting);
    scene.service.questions_live(Duration::from_secs(1));
    let call = approver.says_yes(&mut scene, &waiting);
    let signature = approver.signature(call);
    // `Approver` fails if the prompt that is closed isn't the open one.
    approver.until(&mut scene, |its| its.prompt.is_none());
    // The finger was on the sensor in that very moment. The rules don't hand it on, and the driver wouldn't take it either.
    let signed = || Private(Ok(signature.clone()));
    approver.does(&mut scene, Event::Signed(call, signed()));
    assert_eq!(
        approver.ordered(|its| matches!(its, Action::GiveSignature(..))),
        0
    );
    scene.order(Order::Devices(Action::GiveSignature(call, signed())));
    assert_eq!(approver.ends(&mut scene), State::Typing(RIGHT));
    assert_eq!(approver.page().line, Some(Line::TookTooLong));
    assert_eq!(asked(&scene, APPROVE), 0);
    // And once more, in time.
    scene.service.questions_live(Duration::from_secs(300));
    let version = approver.page().version;
    approver.does(&mut scene, Event::Confirm(version));
    approver.is_asked(&mut scene);
    approver.signs(&mut scene);
    let joined = State::Ended(Ended::ByThisPhone(How::Joined));
    assert_eq!(approver.ends(&mut scene), joined);
}

/// Whoever leaves the page has said neither yes nor no, whatever Android still gives afterwards.
#[test]
fn leaving_the_page_takes_the_call_back_and_nothing_is_heard_of_it() {
    let mut scene = Scene::real();
    let mut approver = Approver::ready(&mut scene);
    let waiting = scene.service.somebody_joins("a tablet");
    // While the prompt is open, and before it.
    for is_asked in [true, false] {
        approver.opens(&mut scene, Kind::Device, &waiting);
        let call = if is_asked {
            approver.says_yes(&mut scene, &waiting)
        } else {
            // The service hasn't said yet what is to be signed. Otherwise a quick one could ask for the signature before the
            // person has left.
            let challenge = "device/approvals/challenge";
            scene.service.instead(challenge, Instead::IsSilent);
            approver.taps(&mut scene, Button::No);
            let Some(Action::Answer(answer)) = approver.orders.last() else {
                panic!("the no goes out");
            };
            answer.call
        };
        approver.does(&mut scene, Event::Close);
        assert_eq!(approver.prompt, None);
        assert_eq!(approver.orders.last(), Some(&Action::Abandon(call)));
        let signature = Private(Ok(b"a signature".to_vec()));
        scene.order(Order::Devices(Action::GiveSignature(call, signature)));
        let dropped = Noted::Devices(DevicesLine::Dropped);
        let count = 1 + usize::from(!is_asked);
        scene.until(async {
            while scene.record().iter().filter(|its| **its == dropped).count() < count {
                tokio::task::yield_now().await;
            }
        });
        for report in scene.all() {
            let is_about_it = match &report {
                Report::SignatureWanted { call: its, .. } => *its == call,
                Report::Devices(Event::Answered(its, _) | Event::SigningOver(its)) => *its == call,
                _ => false,
            };
            assert!(!is_about_it, "{report:?}");
            if let Report::Devices(event) = report {
                approver.does(&mut scene, event);
            }
        }
    }
    for route in [APPROVE, "device/approvals/cancel"] {
        assert_eq!(asked(&scene, route), 0);
    }
    assert_eq!(stands(&scene, &waiting), is("pending", 2));
}

/// The app goes while the prompt is open. The library drops its question then, and that's no news for anybody.
#[test]
fn nothing_is_told_of_a_call_after_the_driver_was_dropped() {
    let mut scene = Scene::real();
    let mut approver = Approver::ready(&mut scene);
    let waiting = scene.service.somebody_joins("a tablet");
    approver.opens(&mut scene, Kind::Device, &waiting);
    approver.says_yes(&mut scene, &waiting);
    approver.is_asked(&mut scene);
    scene.drop_driver();
    // A reading that was under way can have come just before.
    while let Told::Report(report) = scene.told() {
        let is_about_it = matches!(
            report,
            Report::Devices(Event::Answered(..) | Event::SigningOver(_))
        );
        assert!(!is_about_it, "{report:?}");
    }
    assert_eq!(asked(&scene, APPROVE), 0);
}

#[test]
fn without_a_right_signature_nothing_is_sent() {
    let mut scene = Scene::real();
    let mut approver = Approver::ready(&mut scene);
    let waiting = scene.service.somebody_joins("a tablet");
    approver.opens(&mut scene, Kind::Device, &waiting);
    approver.says_yes(&mut scene, &waiting);
    approver.signs_wrongly(&mut scene);
    assert_eq!(approver.ends(&mut scene), State::Typing(RIGHT));
    assert_eq!(approver.page().line, Some(Line::CouldNotSign));
    for (why, line) in [
        (SignerError::Failed, Some(Line::CouldNotSign)),
        (SignerError::Cancelled, None),
    ] {
        let version = approver.page().version;
        approver.does(&mut scene, Event::Confirm(version));
        approver.is_asked(&mut scene);
        approver.doesnt_sign(&mut scene, why);
        assert_eq!(approver.ends(&mut scene), State::Typing(RIGHT));
        assert_eq!(approver.page().line, line, "{why:?}");
    }
    assert_eq!(asked(&scene, APPROVE), 0);
}

/// Alfonso on the computer shows the same card, and somebody was faster there.
#[test]
fn a_request_that_another_device_has_decided_meanwhile_is_told_as_it_is() {
    let mut scene = Scene::real();
    let mut approver = Approver::ready(&mut scene);
    let waiting = scene.service.somebody_joins("a tablet");
    approver.opens(&mut scene, Kind::Device, &waiting);
    approver.says_yes(&mut scene, &waiting);
    scene.service.becomes(&waiting.id, "cancelled");
    approver.signs(&mut scene);
    let ended = State::Ended(Ended::Before(None));
    assert_eq!(approver.ends(&mut scene), ended);
    assert_eq!(stands(&scene, &waiting), is("cancelled", 3));
}

/// The card that is sent is the one that was on the screen.
#[test]
fn a_request_that_has_changed_isnt_answered_with_the_old_card() {
    let mut scene = Scene::real();
    let mut approver = Approver::ready(&mut scene);
    let waiting = scene.service.somebody_joins("a tablet");
    approver.opens(&mut scene, Kind::Device, &waiting);
    scene.service.holds(&waiting.id);
    approver.taps(&mut scene, Button::No);
    approver.until(&mut scene, |its| its.page().state == State::Waiting);
    assert_eq!(approver.prompts, 0);
    assert_eq!(stands(&scene, &waiting), is("pending", 3));
}

// ---- The key ----

#[test]
fn an_approval_key_is_registered_once_and_kept() {
    for is_lost in [false, true] {
        let mut scene = Scene::real();
        let mut approver = Approver::new(&mut scene);
        approver.until(&mut scene, |its| {
            its.devices.section().check == Check::Checked
        });
        assert_eq!(approver.devices.approvals().key, Key::ToSetUp);
        if is_lost {
            let register = "device-action-keys/register";
            scene.service.instead(register, Instead::IsLost);
        }
        approver.does(&mut scene, Event::SetUp);
        approver.is_asked(&mut scene);
        approver.signs(&mut scene);
        approver.until(&mut scene, |its| !its.devices.approvals().is_setting_up);
        assert_eq!(approver.devices.approvals().key, Key::Ready);
        let kept = scene.phone.store.approval_key().unwrap();
        assert_eq!(kept, scene.service.key_of(scene.phone.key()));
        assert_eq!(kept.unwrap().p256_pubkey_hex, public().to_hex());
        assert_eq!(approver.prompts, 1);
        // It's there again after the next start.
        scene.starts_again();
        assert_eq!(
            Approver::new(&mut scene).devices.approvals().key,
            Key::Ready
        );
    }
}

#[test]
fn an_account_that_knows_another_key_of_this_phone_is_believed_without_a_prompt() {
    let mut scene = Scene::real();
    scene
        .service
        .knows_key(scene.phone.key(), &another_public());
    let mut approver = Approver::new(&mut scene);
    approver.does(&mut scene, Event::SetUp);
    approver.until(&mut scene, |its| {
        its.devices.approvals().key != Key::ToSetUp
    });
    assert_eq!(approver.devices.approvals().key, Key::Elsewhere);
    assert_eq!(approver.prompts, 0);
}

// ---- The token ----

/// A phone whose token runs out later, and is refused from now on.
pub fn with_an_old_token(scene: &Scene) {
    scene.service.gives_older_tokens();
    let token = scene.service.token(scene.phone.key());
    scene.phone.signs_in(token, &scene.service);
}

#[test]
fn a_token_that_is_refused_is_renewed_once_and_then_the_lists_are_read() {
    let mut scene = Scene::real();
    with_an_old_token(&scene);
    scene.service.old_tokens_run_out();
    let mut approver = Approver::ready(&mut scene);
    approver.until(&mut scene, |its| {
        its.devices.section().check == Check::Checked
    });
    assert_eq!(asked(&scene, "device/token/renew"), 1);
    assert_eq!(approver.ordered(|its| *its == Action::Renew), 1);
    // The new one is good for everything that follows.
    let waiting = scene.service.somebody_removes("an old laptop");
    approver.opens(&mut scene, Kind::Removal, &waiting);
    approver.says_yes(&mut scene, &waiting);
    approver.signs(&mut scene);
    let ended = State::Ended(Ended::ByThisPhone(How::RemovedForGood));
    assert_eq!(approver.ends(&mut scene), ended);
    assert_eq!(asked(&scene, "device/token/renew"), 1);
}

/// The service takes only the newest token. Two renewals beside each other would make one of them worthless.
#[test]
fn the_connection_and_the_lists_share_one_renewal() {
    let mut scene = Scene::real();
    with_an_old_token(&scene);
    let mut approver = Approver::connected(&mut scene);
    let connections = |scene: &Scene| {
        let is_one = |line: &&ServiceSeen| matches!(line, ServiceSeen::Connected(_));
        scene.service.log().iter().filter(is_one).count()
    };
    assert_eq!(connections(&scene), 1);
    scene.service.old_tokens_run_out();
    approver.does(&mut scene, Event::LookAgain);
    approver.until(&mut scene, |its| {
        its.devices.section().check == Check::Checked
    });
    scene.until(async {
        while connections(&scene) < 2 {
            tokio::task::yield_now().await;
        }
    });
    assert_eq!(asked(&scene, "device/token/renew"), 1);
}

/// The lists only say that the token isn't taken. That the phone was removed is known only to the renewal, also when there's no
/// connection that could hear it.
#[test]
fn a_removed_phone_learns_it_from_the_renewal() {
    let mut scene = Scene::real();
    scene.service.removes_the_phone();
    let mut approver = Approver::ready(&mut scene);
    approver.until(&mut scene, |its| {
        its.devices.section().check == Check::Failed
    });
    assert_eq!(
        approver.others,
        [Report::AccountEnded(AccountEnd::DeviceRemoved)]
    );
}

#[test]
fn a_reading_without_a_token_ends_and_says_why() {
    use cortexkit_fed_client::approvals::ApprovalError;
    // Orders of a real machine, because nobody else can make their numbers.
    let mut others = Scene::real();
    let approver = Approver::new(&mut others);
    let read = approver.orders.first().expect("it reads first");
    let end = |mut scene: Scene| {
        scene.order(Order::Devices(read.clone()));
        match scene.next() {
            Report::Devices(Event::Read(_, Private(Err(error)), _)) => {
                let no_token = Noted::Devices(DevicesLine::NoToken);
                (error, scene.record().contains(&no_token))
            }
            other => panic!("{other:?} instead of a failure"),
        }
    };
    // Nobody is signed in.
    let empty = Scene::real_and_empty();
    assert_eq!(end(empty), (ApprovalError::WrongCredential, false));
    // Somebody is, and the storage doesn't give the token.
    let closed = Scene::real();
    closed.phone.is_closed(true);
    assert_eq!(end(closed), (ApprovalError::Transport, true));
}

// ---- The record ----

/// The library's own cards and outcomes show the 12 digits in their `Debug` text. `Approver` looks through every order and every
/// report for them, and this looks through the record.
#[test]
fn no_code_gets_into_the_record() {
    let mut scene = Scene::real();
    let mut approver = Approver::connected(&mut scene);
    let mut last = None;
    for ends in ["confirmed", "changed", "lost", "over"] {
        let waiting = scene.service.somebody_joins("Mila’s phone");
        approver.opens(&mut scene, Kind::Device, &waiting);
        match ends {
            "changed" => scene.service.holds(&waiting.id),
            "lost" => {
                scene.service.instead(APPROVE, Instead::NeverArrives);
                scene.service.instead(APPROVE, Instead::NeverArrives);
            }
            _ => {}
        }
        if ends == "changed" {
            approver.taps(&mut scene, Button::No);
            approver.until(&mut scene, |its| its.page().state == State::Waiting);
        }
        approver.says_yes(&mut scene, &waiting);
        if ends == "over" {
            scene.service.becomes(&waiting.id, "active");
        }
        approver.signs(&mut scene);
        approver.ends(&mut scene);
        approver.does(&mut scene, Event::Close);
        last = Some(waiting);
    }
    let waiting = last.expect("there were some");
    let record = format!("{:?}", scene.record());
    approver.shows(&record);
    for secret in ["Mila", &*waiting.id, &*waiting.notice, &*public().to_hex()] {
        assert!(!record.contains(secret), "{secret}: {record}");
    }
    // It does say what has happened.
    for word in ["Listed", "confirmed", "nothing changed", "not confirmed"] {
        assert!(record.contains(word), "{word}: {record}");
    }
}

/// The service refuses to stop a link with the same word, whether somebody has stopped it or it has happened. The page says what
/// has really become of it, and that is only in the link's own state.
#[test]
fn a_link_that_cant_be_stopped_any_more_is_told_as_it_is() {
    for (state, how) in [
        ("cancelled", How::LinkStopped),
        ("closing", How::Linked),
        ("merged", How::Linked),
    ] {
        let mut scene = Scene::real();
        let mut approver = Approver::ready(&mut scene);
        let link = scene.service.somebody_links();
        approver.opens(&mut scene, Kind::Link, &link);
        approver.taps(&mut scene, Button::No);
        approver.is_asked(&mut scene);
        // On the other account's phone, or because its time has come.
        scene.service.becomes(&link.id, state);
        approver.signs(&mut scene);
        let ended = State::Ended(Ended::Before(Some(how)));
        assert_eq!(approver.ends(&mut scene), ended, "{state}");
        assert_eq!(stands(&scene, &link), is(state, 2));
    }
}

#[test]
fn a_service_that_takes_no_old_app_is_told_once_and_forgotten_with_the_next_answer() {
    use phone_core::{AccountTrouble, Older};
    let mut scene = Scene::real();
    let mut approver = Approver::ready(&mut scene);
    approver.until(&mut scene, |its| {
        its.devices.section().check == Check::Checked
    });
    let troubles = |approver: &Approver| -> Vec<Option<AccountTrouble>> {
        let all = approver.others.iter().filter_map(|report| match report {
            Report::AccountTrouble(trouble) => Some(*trouble),
            _ => None,
        });
        all.collect()
    };
    let too_old = Some(AccountTrouble::NoCommonVersion(Older::ThisApp));
    scene.service.takes_no_calls(true);
    for _ in 0..2 {
        approver.does(&mut scene, Event::LookAgain);
        approver.until(&mut scene, |its| {
            its.devices.section().check == Check::Failed
        });
        assert_eq!(troubles(&approver), [too_old]);
    }
    // Nothing is thrown away, least of all the key and the sign-in.
    assert!(scene.phone.store.approval_key().unwrap().is_some());
    scene.service.takes_no_calls(false);
    approver.does(&mut scene, Event::LookAgain);
    approver.until(&mut scene, |its| {
        its.devices.section().check == Check::Checked
    });
    assert_eq!(troubles(&approver), [too_old, None]);
}
