//! From a press on "Install" to what became of it.

use crate::support::*;

#[test]
fn one_press_sends_one_install() {
    let mut phone = Phone::with_sheet(missing());
    assert_eq!(phone.sheet().buttons, [Button::NotNow, Button::Install]);
    let page = phone.sheet().id;
    for _ in 0..3 {
        phone.tell(Event::Press(page, Button::Install));
    }
    phone.presses(Button::Install);
    assert_eq!(phone.installs.len(), 1);
    assert_eq!(phone.installs[0].2, r#"{"harness":"claude-code"}"#);
    assert_eq!(phone.page(), &Page::Asked);
    assert_eq!(phone.sheet().buttons, [Button::Close]);
    // The sheet is closed and opened again, and the request is still out.
    phone.presses(Button::Close);
    phone.opens(Program::ClaudeCode);
    phone.hears(&[missing()]);
    assert_eq!(phone.page(), &Page::Asked);
    assert_eq!(phone.installs.len(), 1);
}

#[test]
fn a_press_counts_only_for_the_page_that_it_was_made_on() {
    let mut phone = Phone::with_sheet(missing());
    let old = phone.sheet().id;
    // Another size, or another list of versions: that isn't what the person has read.
    phone.tell(Event::Front(false));
    phone.tell(Event::Front(true));
    phone.hears(&[with(missing(), json!({"download_bytes": 5}))]);
    phone.tell(Event::Press(old, Button::Install));
    assert_eq!(phone.installs, []);
    phone.opens(Program::Antigravity);
    phone.tell(Event::Press(old, Button::Close));
    assert_eq!(phone.sheet().program, Program::Antigravity);
}

#[test]
fn it_runs_until_the_computer_says_ready() {
    let mut phone = Phone::pressed();
    phone.ended(row(with(
        claude("installing"),
        json!({"received_bytes": 0}),
    )));
    assert_eq!(phone.page(), &Page::Runs(Bar::Starting));
    assert_eq!(phone.reads, 2, "it's read after the answer");
    phone.hears(&[with(claude("installing"), json!({"received_bytes": 3}))]);
    let total = None;
    assert_eq!(
        phone.page(),
        &Page::Runs(Bar::Loading { received: 3, total })
    );
    phone.waits(1_000);
    phone.hears(&[installing(84_000_000)]);
    assert_eq!(phone.page(), &runs(84_000_000));
    phone.waits(1_000);
    phone.hears(&[installing(231_000_000)]);
    assert_eq!(phone.page(), &Page::Runs(Bar::Checking));
    phone.waits(1_000);
    phone.hears(&[claude("ready")]);
    assert_eq!(
        (phone.page(), phone.sheet().buttons),
        (&Page::Ready, &[Button::Done][..])
    );
    phone.presses(Button::Done);
    assert_eq!((phone.programs.sheet(), phone.installs.len()), (None, 1));
}

#[test]
fn what_somebody_else_has_started_is_joined_by_looking() {
    let phone = Phone::with_sheet(installing(7));
    assert_eq!((phone.page(), phone.installs.len()), (&runs(7), 0));
    // Both have pressed: the computer answers the second one with the install of the first.
    let mut phone = Phone::pressed();
    phone.ended(row(installing(7)));
    assert_eq!((phone.page(), phone.installs.len()), (&runs(7), 1));
}

#[test]
fn after_a_lost_answer_the_state_decides() {
    let failed = with(claude("failed"), json!({"reason_code": "disk_full"}));
    let has_failed = Page::Failed {
        why: FailedWhy::DiskFull,
        reason: None,
    };
    for (state, page) in [
        (installing(5), runs(5)),
        (claude("ready"), Page::Ready),
        (failed, has_failed),
        (missing(), Page::NotConfirmed),
        (claude("a later word"), Page::NotConfirmed),
    ] {
        let mut phone = Phone::pressed();
        phone.ended(End::NotKnown);
        assert_eq!((phone.page(), phone.reads), (&Page::Asked, 2));
        phone.hears(&[state]);
        assert_eq!(phone.page(), &page);
        phone.waits(500);
        assert_eq!((phone.installs.len(), phone.reads), (1, 2));
    }
}

#[test]
fn a_lost_answer_that_cannot_be_settled_is_read_again_and_not_sent_again() {
    let mut phone = Phone::pressed();
    phone.ended(End::NotKnown);
    phone.read(Came::Nothing);
    assert_eq!(phone.page(), &Page::NotConfirmed);
    assert_eq!(phone.sheet().buttons, [Button::Close, Button::TryAgain]);
    phone.presses(Button::TryAgain);
    assert_eq!(
        (phone.page(), phone.reads, phone.installs.len()),
        (&Page::Asked, 3, 1)
    );
    phone.hears(&[missing()]);
    // Now a reading can't find out more. This is a new press, and the computer joins the two if the first one still comes.
    assert_eq!(phone.page(), &Page::NotConfirmed);
    phone.presses(Button::TryAgain);
    assert_eq!((phone.page(), phone.installs.len()), (&Page::Asked, 2));
}

/// It was asked for before the answer was lost, so it can be from before the request arrived.
#[test]
fn a_reading_from_before_the_doubt_does_not_settle_it() {
    let mut phone = Phone::pressed();
    phone.tell(Event::Front(false));
    phone.tell(Event::Front(true));
    phone.ended(End::NotKnown);
    phone.hears(&[missing()]);
    assert_eq!((phone.page(), phone.reads), (&Page::Asked, 3));
    phone.hears(&[installing(1)]);
    assert_eq!(phone.page(), &runs(1));
}

#[test]
fn an_answer_that_was_overtaken_does_not_turn_the_page_back() {
    // The computer answers the reading before the request reaches it.
    let mut phone = Phone::pressed();
    phone.tell(Event::Front(false));
    phone.tell(Event::Front(true));
    phone.ended(row(installing(0)));
    phone.hears(&[missing()]);
    assert_eq!(phone.page(), &Page::Runs(Bar::Starting));
    phone.hears(&[installing(50)]);
    assert_eq!(phone.page(), &runs(50));

    // The answer to the request comes after a reading that has seen more.
    let mut phone = Phone::pressed();
    phone.tell(Event::Front(false));
    phone.tell(Event::Front(true));
    phone.hears(&[installing(50)]);
    assert_eq!(
        phone.page(),
        &runs(50),
        "a page needn't wait for the answer"
    );
    phone.ended(row(installing(0)));
    assert_eq!(phone.page(), &runs(50));

    // It comes even after the end.
    let mut phone = Phone::pressed();
    phone.tell(Event::Front(false));
    phone.tell(Event::Front(true));
    phone.hears(&[installing(50)]);
    phone.waits(1_000);
    let failed = with(claude("failed"), json!({"reason_code": "disk_full"}));
    phone.hears(&[failed]);
    phone.ended(row(installing(0)));
    let why = FailedWhy::DiskFull;
    assert_eq!(phone.page(), &Page::Failed { why, reason: None });
}

#[test]
fn a_smaller_number_in_a_newer_answer_is_another_download() {
    let mut phone = Phone::with_sheet(installing(50));
    phone.waits(1_000);
    phone.hears(&[installing(3)]);
    assert_eq!(phone.page(), &runs(3));
}

#[test]
fn trying_again_after_a_failure_is_a_new_press() {
    let row_of = |code: &str| with(claude("failed"), json!({"reason_code": code}));
    let mut phone = Phone::with_sheet(row_of("download_failed"));
    phone.presses(Button::TryAgain);
    assert_eq!((phone.page(), phone.installs.len()), (&Page::Asked, 1));
    phone.ended(row(installing(0)));
    phone.hears(&[row_of("checksum_mismatch")]);
    let why = FailedWhy::WrongFile;
    assert_eq!(phone.page(), &Page::Failed { why, reason: None });
    // There's nothing any more that could be installed.
    let gone = with(row_of("checksum_mismatch"), json!({"can_install": false}));
    assert_eq!(Phone::with_sheet(gone).sheet().buttons, [Button::Close]);
}

#[test]
fn a_refusal_stays_until_the_person_goes_on_or_somebody_else_succeeds() {
    let mut phone = Phone::pressed();
    phone.ended(refused("busy"));
    phone.hears(&[missing()]);
    assert_eq!(phone.page(), &Page::Refused(Refusal::Busy));
    phone.presses(Button::TryAgain);
    phone.ended(refused("operator_confirmation_declined"));
    phone.hears(&[missing()]);
    assert_eq!(phone.page(), &Page::Refused(Refusal::NotVerified));
    assert_eq!((phone.installs.len(), phone.reads), (2, 3));
    phone.tell(Event::Front(false));
    phone.tell(Event::Front(true));
    phone.hears(&[installing(8)]);
    assert_eq!(phone.page(), &runs(8));

    let mut phone = Phone::pressed();
    phone.ended(refused("a later code"));
    phone.hears(&[missing()]);
    assert_eq!(phone.page(), &Page::Refused(Refusal::Other));
    phone.presses(Button::Close);
    phone.opens(Program::ClaudeCode);
    assert_eq!(phone.page(), &asks());
}

#[test]
fn what_surely_never_left_is_not_read_about() {
    let mut phone = Phone::pressed();
    phone.ended(End::NotSent);
    assert_eq!((phone.page(), phone.reads), (&Page::NotSent, 1));
    phone.presses(Button::TryAgain);
    assert_eq!(phone.installs.len(), 2);
}

#[test]
fn a_computer_can_forbid_it_at_the_last_moment() {
    for end in [refused("caller_forbidden"), End::NotOffered] {
        let mut phone = Phone::pressed();
        phone.ended(end);
        assert_eq!(phone.page(), &Page::NoInstall(NoInstall::There));
        assert_eq!(phone.sheet().buttons, [Button::Close]);
        phone.tell(Event::InSight(vec![]));
        phone.presses(Button::Close);
        phone.tell(Event::Offers(key("studio"), OPEN));
        phone.opens(Program::ClaudeCode);
        assert_eq!(phone.page(), &asks());
        assert_eq!(phone.installs.len(), 1);
    }
}

#[test]
fn nobody_reads_after_an_answer_that_nobody_waits_for() {
    let mut phone = Phone::pressed();
    phone.presses(Button::Close);
    phone.ended(row(installing(0)));
    phone.waits(3_600_000);
    assert_eq!(phone.reads, 1);
}

#[test]
fn pi_is_not_offered_without_a_personal_copy_and_unknown_programs_are_not_offered() {
    let mut phone = Phone::new();
    phone.opens(Program::named("later"));
    assert_eq!(phone.page(), &Page::NoInstall(NoInstall::There));
    phone.presses(Button::Install);
    phone.presses(Button::TryAgain);
    assert_eq!(phone.installs, []);

    phone.opens(Program::Pi);
    phone.hears(&[json!({"harness": "pi", "state": "not_installed", "can_install": true})]);
    assert_eq!(phone.page(), &Page::NoInstall(NoInstall::NoPi));
    phone.presses(Button::Install);
    phone.presses(Button::SetUp);
    phone.presses(Button::TryAgain);
    assert_eq!(phone.installs, []);
}

#[test]
fn a_found_copy_that_cannot_be_set_up_keeps_the_computers_reason() {
    let mut phone = Phone::new();
    phone.opens(Program::Pi);
    phone.hears(&[json!({
        "harness": "pi", "state": "not_installed", "can_install": false,
        "source": "person", "path": "/personal/pi", "reason": "Pi packages are unavailable",
    })]);
    let Page::NoInstall(NoInstall::Unavailable(reason)) = phone.page() else {
        panic!("expected a reason: {:?}", phone.page());
    };
    assert_eq!(reason.as_str(), "Pi packages are unavailable");
    assert_eq!(phone.sheet().buttons, [Button::Close]);
    phone.presses(Button::SetUp);
    assert!(phone.installs.is_empty());
}

#[test]
fn another_copy_or_kind_needs_another_press_even_at_the_same_size() {
    let found = |path: &str, version: Option<&str>| {
        json!({
            "harness": "opencode", "state": "not_installed", "can_install": true,
            "source": "person", "path": path, "version": version,
        })
    };
    let fresh = json!({"harness": "opencode", "state": "not_installed", "can_install": true});
    let broken = |version: &str| {
        with(
            found("/personal/opencode", Some(version)),
            json!({
                "state": "needs_update", "reason": "Does not start reliably",
            }),
        )
    };
    let mut phone = Phone::new();
    phone.opens(Program::OpenCode);
    phone.hears(&[found("/first/opencode", Some("2.6.7"))]);
    for (row, old_button, kind) in [
        (
            found("/second/opencode", Some("2.6.7")),
            Button::SetUp,
            "set up",
        ),
        (found("/second/opencode", None), Button::SetUp, "set up"),
        (fresh, Button::SetUp, "install"),
        (broken("1.19.5"), Button::Install, "beside OpenCode 1"),
        (broken("2.0.4"), Button::Install, "beside"),
    ] {
        let old_page = phone.sheet().id;
        phone.tell(Event::Front(false));
        phone.tell(Event::Front(true));
        phone.hears(&[row]);
        assert_ne!(old_page, phone.sheet().id);
        let shown = match &phone.sheet().kind {
            InstallKind::SetUp { .. } => "set up",
            InstallKind::Install => "install",
            InstallKind::Beside(_) => "beside",
            InstallKind::BesideOpenCode1(_) => "beside OpenCode 1",
        };
        assert_eq!(shown, kind);
        if kind == "beside" {
            let InstallKind::Beside(broken) = &phone.sheet().kind else {
                unreachable!()
            };
            assert_eq!(broken.version.as_deref(), Some("2.0.4"));
            assert_eq!(
                broken.reason.as_ref().map(TheirWords::as_str),
                Some("Does not start reliably")
            );
        }
        phone.tell(Event::Press(old_page, old_button));
        assert!(phone.installs.is_empty());
    }
    phone.presses(Button::Install);
    assert_eq!(phone.installs.len(), 1);
    assert_eq!(phone.installs[0].2, r#"{"harness":"opencode"}"#);
}

#[test]
fn a_retry_does_not_consent_to_a_different_operation() {
    let own = json!({
        "harness": "opencode", "state": "not_installed", "can_install": true,
        "source": "person", "path": "/personal/opencode",
    });
    let mut phone = Phone::new();
    phone.opens(Program::OpenCode);
    phone.hears(&[own]);
    assert_eq!(phone.sheet().kind, InstallKind::SetUp { version: None });
    phone.presses(Button::SetUp);
    phone.ended(refused("operator_declined"));
    let retry = phone.sheet().id;
    assert!(phone.sheet().buttons.contains(&Button::TryAgain));
    phone.hears(&[json!({"harness": "opencode", "state": "not_installed", "can_install": true})]);
    assert_eq!(phone.sheet().buttons, [Button::NotNow, Button::Install]);
    phone.tell(Event::Press(retry, Button::TryAgain));
    assert_eq!(phone.installs.len(), 1);
}

#[test]
fn older_computers_can_still_refuse_pi_as_unsupported() {
    let mut phone = Phone::new();
    phone.opens(Program::Pi);
    phone.hears(&[json!({
        "harness": "pi", "state": "not_installed", "can_install": true,
        "source": "person", "path": "/personal/pi",
    })]);
    phone.presses(Button::SetUp);
    phone.ended(refused("unsupported_harness"));
    assert_eq!(phone.page(), &Page::Refused(Refusal::NotManaged));
}
