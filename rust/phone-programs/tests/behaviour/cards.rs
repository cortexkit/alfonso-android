//! The card of a refused message, and the line below a sign-in.

use crate::support::*;

fn there(phone: &Phone) -> (Says, Option<OpenWith>, Option<NoInstall>, bool) {
    let Card {
        line, send_again, ..
    } = phone.card("m");
    (line.says, line.button, line.no_install, send_again)
}

const INSTALL: Option<OpenWith> = Some(OpenWith::Install);

#[test]
fn a_card_from_the_refusal_to_send_again() {
    let mut phone = Phone::new();
    phone.is_refused("m", "claude-code", false);
    assert_eq!(there(&phone), (Says::Missing, INSTALL, None, false));
    assert_eq!(phone.reads, 0, "its chat isn't on the screen");
    phone.sees("m");
    phone.hears(&[missing()]);
    phone.opens(Program::ClaudeCode);
    phone.hears(&[missing()]);
    phone.presses(Button::Install);
    assert_eq!(there(&phone), (Says::Asked, None, None, false));
    phone.ended(row(installing(0)));
    phone.presses(Button::Close);
    let bar = Bar::Starting;
    assert_eq!(there(&phone), (Says::Installing(bar), None, None, false));
    phone.hears(&[with(claude("failed"), json!({"reason_code": "disk_full"}))]);
    let failed = Says::Failed(FailedWhy::DiskFull);
    assert_eq!(
        there(&phone),
        (failed, Some(OpenWith::TryAgain), None, false)
    );
    phone.opens(Program::ClaudeCode);
    phone.hears(&[claude("ready")]);
    assert_eq!(there(&phone), (Says::Ready, None, None, true));
    // The person sends it again.
    phone.tell(Event::CardGone(CardId("m".into())));
    assert_eq!(phone.programs.card(&CardId("m".into())), None);
    assert_eq!(phone.installs.len(), 1);
}

#[test]
fn what_was_ready_before_a_refusal_is_not_ready() {
    let mut phone = Phone::with_sheet(claude("ready"));
    phone.presses(Button::Done);
    // This reading was asked for before the message was refused.
    phone.is_refused("m", "claude-code", true);
    phone.sees("m");
    phone.hears(&[claude("ready")]);
    assert_eq!(there(&phone).0, Says::Ready);
    phone.tell(Event::InSight(vec![]));
    phone.sees("m");
    phone.is_refused("m", "claude-code", true);
    let broken = Says::Broken {
        version: None,
        reason: None,
    };
    assert_eq!(there(&phone), (broken.clone(), INSTALL, None, false));
    phone.hears(&[claude("ready")]);
    assert_eq!(there(&phone).0, broken, "it's older than the refusal");
    phone.hears(&[claude("ready")]);
    assert_eq!((there(&phone).0, phone.reads), (Says::Ready, 4));
}

#[test]
fn a_computer_that_keeps_it_to_itself_has_no_button_and_lets_the_person_send_again() {
    let said = (Says::Missing, None, Some(NoInstall::There), true);
    let mut phone = Phone::new();
    let shut = Offers {
        status: false,
        install: false,
    };
    phone.tell(Event::Offers(key("studio"), shut));
    phone.is_refused("m", "claude-code", false);
    phone.sees("m");
    assert_eq!((there(&phone), phone.reads), (said.clone(), 0));

    // It has the operations in its list and refuses them to a phone.
    let mut phone = Phone::new();
    phone.is_refused("m", "claude-code", false);
    phone.sees("m");
    phone.read(Came::Refused("caller_forbidden".into()));
    phone.waits(3_600_000);
    assert_eq!((there(&phone), phone.reads), (said.clone(), 1));

    // A program that this version doesn't know.
    let mut phone = Phone::new();
    phone.is_refused("m", "later", false);
    assert_eq!(there(&phone), said);

    // It says how things stand, and only the install is closed. Then it will say "ready", too.
    let mut phone = Phone::new();
    let half = Offers {
        status: true,
        install: false,
    };
    phone.tell(Event::Offers(key("studio"), half));
    phone.is_refused("m", "claude-code", false);
    phone.sees("m");
    phone.hears(&[missing()]);
    let said = (Says::Missing, None, Some(NoInstall::There), false);
    assert_eq!(there(&phone), said);
}

#[test]
fn why_there_is_no_button_is_said() {
    let shut = |row: Value| with(row, json!({"can_install": false}));
    let google =
        |can: bool| json!({"harness": "antigravity", "can_install": can, "state": "not_installed"});
    let named = with(
        claude("needs_update"),
        json!({"source": "config", "reason": "it stalls", "version": "2.1.9"}),
    );
    for (rows, why) in [
        (vec![shut(missing()), google(false)], NoInstall::NoList),
        (vec![shut(missing()), google(true)], NoInstall::NoVersion),
    ] {
        let mut phone = Phone::new();
        phone.is_refused("m", "claude-code", false);
        phone.sees("m");
        phone.hears(&rows);
        assert_eq!(there(&phone), (Says::Missing, None, Some(why), false));
    }
    let mut phone = Phone::new();
    phone.is_refused("m", "claude-code", false);
    phone.sees("m");
    phone.hears(&[named]);
    let (says, button, why, _) = there(&phone);
    assert!(matches!(says, Says::Broken { version: Some(version), .. } if *version == *"2.1.9"));
    assert_eq!(button, None);
    assert!(matches!(
        why,
        Some(NoInstall::NamedInSettings { reason: Some(_) })
    ));
}

#[test]
fn a_sign_in_needs_what_the_computer_says() {
    let mut phone = Phone::new();
    let sign_in = Shown::SignIn {
        computer: key("studio"),
        sign_in: CLAUDE.into(),
    };
    phone.tell(Event::InSight(vec![sign_in]));
    assert_eq!(
        phone.needs(CLAUDE),
        Needs::default(),
        "nobody has said anything"
    );
    // Today it's another program than anybody here would think.
    let other = json!({"harness": "opencode", "can_install": true, "sign_ins": [CLAUDE], "state": "not_installed"});
    let ours = with(missing(), json!({"sign_ins": []}));
    phone.hears(&[ours, other]);
    let Needs { lines, is_known } = phone.needs(CLAUDE);
    assert!(is_known);
    let programs: Vec<&Program> = lines.iter().map(|line| &line.program).collect();
    assert_eq!(programs, [&Program::OpenCode]);
    assert_eq!((&lines[0].says, lines[0].button), (&Says::Missing, INSTALL));
    assert_eq!(phone.needs("oauth:anthropi").lines, []);
    // The name stands for further accounts of the same company, too, and not for another that begins alike.
    assert_eq!(phone.needs("oauth:anthropic:work").lines.len(), 1);
    assert_eq!(phone.needs("oauth:anthropics").lines, []);
}

/// The program can be on its way already, so the button of the old line mustn't be all that the card has.
#[test]
fn a_card_says_when_it_could_not_be_read() {
    let mut phone = Phone::new();
    phone.is_refused("m", "claude-code", false);
    phone.sees("m");
    assert!(!phone.card("m").could_not_be_read, "it's being read");
    phone.read(Came::Nothing);
    assert!(phone.card("m").could_not_be_read);
    // Whoever looks again reads again.
    phone.tell(Event::InSight(vec![]));
    phone.sees("m");
    assert!(!phone.card("m").could_not_be_read);
    phone.hears(&[installing(5)]);
    let card = phone.card("m");
    assert!(!card.could_not_be_read);
    assert!(matches!(card.line.says, Says::Installing(_)));

    // A computer that keeps it to itself isn't one that couldn't be reached.
    let mut phone = Phone::new();
    phone.is_refused("m", "claude-code", false);
    phone.sees("m");
    phone.read(Came::Refused("caller_forbidden".into()));
    assert!(!phone.card("m").could_not_be_read);
}
