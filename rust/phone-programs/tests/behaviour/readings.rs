//! When a computer is read, and when it isn't.

use crate::support::*;

fn sign_in(name: &str) -> Shown {
    Shown::SignIn {
        computer: key("studio"),
        sign_in: name.into(),
    }
}

#[test]
fn a_place_that_comes_into_sight_reads_once() {
    let mut phone = Phone::new();
    assert_eq!(phone.reads, 0, "nobody looks yet");
    phone.tell(Event::InSight(vec![
        sign_in(CLAUDE),
        sign_in("apikey:opencode-zen"),
    ]));
    assert_eq!(phone.reads, 1, "one for the whole page");
    phone.hears(&[missing()]);
    phone.tell(Event::InSight(vec![sign_in(CLAUDE)]));
    phone.waits(3_600_000);
    assert_eq!((phone.reads, phone.programs.wake_at()), (1, None));
    phone.tell(Event::InSight(vec![]));
    phone.tell(Event::InSight(vec![sign_in(CLAUDE)]));
    assert_eq!(phone.reads, 2);
}

#[test]
fn while_somebody_sees_an_install_it_is_read_once_a_second() {
    let mut phone = Phone::new();
    phone.tell(Event::InSight(vec![sign_in(CLAUDE)]));
    for second in 1..=60_u64 {
        phone.hears(&[installing(second * 1_000_000)]);
        phone.waits(999);
        assert_eq!(phone.readings.len(), 0);
        phone.waits(1);
        assert_eq!(phone.readings.len(), 1);
    }
    assert_eq!(phone.reads, 61);
    // The next one waits until the last one is over, however long that takes.
    phone.waits(30_000);
    assert_eq!(phone.reads, 61);
    phone.hears(&[claude("ready")]);
    phone.waits(3_600_000);
    assert_eq!(phone.reads, 61);
    assert_eq!(
        phone.needs(CLAUDE),
        Needs {
            lines: vec![],
            is_known: true
        }
    );
}

/// Another program that is installed is none of theirs.
#[test]
fn an_install_that_nobody_sees_is_not_followed() {
    let mut phone = Phone::new();
    phone.tell(Event::InSight(vec![sign_in("antigravity:google")]));
    let google =
        json!({"harness": "antigravity", "sign_ins": ["antigravity:google"], "state": "ready"});
    phone.hears(&[installing(5), google]);
    phone.waits(3_600_000);
    assert_eq!(phone.reads, 1);
}

#[test]
fn nothing_is_read_while_the_app_is_in_the_back() {
    let mut phone = Phone::with_sheet(installing(1));
    phone.tell(Event::Front(false));
    phone.waits(3_600_000);
    assert_eq!((phone.reads, phone.programs.wake_at()), (1, None));
    phone.tell(Event::SessionDown(key("studio")));
    phone.tell(Event::SessionUp(key("studio")));
    phone.tell(Event::InSight(vec![sign_in(CLAUDE)]));
    assert_eq!(phone.reads, 1);
    phone.tell(Event::Front(true));
    assert_eq!(phone.reads, 2);
    phone.hears(&[installing(2)]);
    phone.tell(Event::InSight(vec![]));
    phone.presses(Button::Close);
    phone.waits(3_600_000);
    assert_eq!(phone.reads, 2);
}

#[test]
fn a_reading_that_brings_nothing_waits_for_the_next_session_or_the_person() {
    let mut phone = Phone::new();
    phone.opens(Program::ClaudeCode);
    assert_eq!(phone.page(), &Page::Looking);
    phone.read(Came::Nothing);
    phone.waits(3_600_000);
    assert_eq!((phone.reads, phone.page()), (1, &Page::NotReached));
    phone.presses(Button::TryAgain);
    assert_eq!((phone.reads, phone.page()), (2, &Page::Looking));
    // The session ends with the reading in it. Whichever is reported first, the next session reads once.
    phone.tell(Event::SessionDown(key("studio")));
    assert!(!phone.sheet().is_connected);
    phone.tell(Event::SessionUp(key("studio")));
    phone.read(Came::Nothing);
    assert_eq!(phone.reads, 3);
    phone.read(Came::Refused("starting".into()));
    phone.tell(Event::SessionDown(key("studio")));
    phone.tell(Event::SessionUp(key("studio")));
    assert_eq!(phone.reads, 4);
    phone.hears(&[missing()]);
    assert_eq!(phone.page(), &asks());
    assert_eq!(phone.installs, []);
}

/// Somebody can have installed or removed it there meanwhile. The old answer would stay on the page for ever.
#[test]
fn what_is_in_sight_is_read_again_in_a_new_session() {
    let mut phone = Phone::new();
    phone.is_refused("m", "claude-code", false);
    phone.sees("m");
    phone.hears(&[missing()]);
    phone.tell(Event::SessionDown(key("studio")));
    assert_eq!(phone.reads, 1);
    phone.tell(Event::SessionUp(key("studio")));
    phone.hears(&[claude("ready")]);
    assert_eq!((phone.reads, phone.card("m").line.says), (2, Says::Ready));
    // A reading of the last session says nothing about this one, not even when its answer still comes.
    phone.tell(Event::InSight(vec![]));
    phone.sees("m");
    phone.tell(Event::SessionUp(key("studio")));
    phone.hears(&[missing()]);
    phone.hears(&[claude("ready")]);
    assert_eq!((phone.reads, phone.card("m").line.says), (4, Says::Ready));
    // Nobody looks.
    phone.tell(Event::InSight(vec![]));
    phone.tell(Event::SessionUp(key("studio")));
    assert_eq!(phone.reads, 4);
}

#[test]
fn an_install_is_followed_again_when_the_computer_is_back() {
    let mut phone = Phone::with_sheet(installing(1));
    phone.tell(Event::SessionDown(key("studio")));
    phone.waits(60_000);
    assert_eq!((phone.reads, phone.page()), (1, &runs(1)));
    phone.tell(Event::SessionUp(key("studio")));
    phone.hears(&[installing(9)]);
    assert_eq!((phone.reads, phone.page()), (2, &runs(9)));
}

#[test]
fn nothing_is_asked_of_a_computer_that_does_not_offer_it() {
    let mut phone = Phone::new();
    let shut = Offers {
        status: false,
        install: false,
    };
    phone.tell(Event::Offers(key("studio"), shut));
    phone.opens(Program::ClaudeCode);
    assert_eq!(phone.page(), &Page::NoInstall(NoInstall::There));
    assert_eq!(phone.sheet().buttons, [Button::Close]);
    assert_eq!(phone.reads, 0);
    // A newer version of it does.
    phone.tell(Event::Offers(key("studio"), OPEN));
    assert_eq!((phone.reads, phone.page()), (1, &Page::Looking));
}

#[test]
fn a_computer_that_is_not_paired_any_more_takes_its_pages_with_it() {
    let mut phone = Phone::pressed();
    phone.is_refused("m", "claude-code", false);
    phone.tell(Event::Paired(vec![key("laptop")]));
    assert_eq!(phone.programs.sheet(), None);
    assert_eq!(phone.programs.card(&CardId("m".into())), None);
    assert_eq!(phone.needs(CLAUDE), Needs::default());
    phone.ended(row(installing(0)));
    assert_eq!((phone.reads, phone.notes), (1, 0));
}
