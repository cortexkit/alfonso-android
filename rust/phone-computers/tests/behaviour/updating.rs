//! One press updates several computers, one after the other.

use phone_computers::{At, Became, Event, Offered, OnUpdate, SignId, Signed, UpdatesAll, What};
use phone_views::Millis;
use sentences::text;
use serde_json::json;

use crate::home::{Ends, Home, ME, holds_no_secret, start_of};
use crate::phone::{MINUTE, REAL, SECOND, Sent, key};

const HOUR: Millis = 60 * MINUTE;
const MAY_CLOSE: &str = "You can close Alfonso. Open it again for the next computer.";

fn three() -> Home {
    Home::new(&["Ash", "Birch", "Cedar"])
}

/// The rows of the sheet, and its button.
fn sheet(home: &Home) -> Vec<String> {
    let sheet = home.page().sheet.expect("the sheet is open");
    let rows = sheet.computers.iter().map(|one| {
        let mark = match (one.can_be_ticked, one.is_ticked) {
            (true, true) => "x",
            (true, false) => "o",
            (false, _) => "-",
        };
        format!("{mark} {}: {}", one.computer, text(&one.words))
    });
    let button = sheet.button.as_ref().map(text);
    rows.chain([button.unwrap_or_else(|| "(no button)".to_owned())])
        .collect()
}

fn tick(home: &mut Home, name: &str, is_ticked: bool) {
    let sheet = home.page().sheet.expect("the sheet is open").id;
    home.does(OnUpdate::Ticks {
        sheet,
        computer: key(name),
        is_ticked,
    });
}

const ALLOW_ON_ASH: &str =
    "Ash: Allow this device on Ash first. The question is on its screen now.";

fn waiting_home(names: &[&'static str]) -> Home {
    let mut home = Home::new(names);
    home.at("Ash").requires_permission();
    home.phone.hears(Event::Pulled);
    home.answers_all();
    home
}

fn press_only(home: &mut Home, name: &str) -> SignId {
    home.does(OnUpdate::Opens);
    let sheet = home.page().sheet.expect("the sheet is open");
    for row in sheet.computers {
        if row.is_ticked && row.computer != key(name) {
            tick(home, row.computer.as_str(), false);
        }
    }
    home.presses();
    let (signed, signs, ..) = &home.phone.signs[0];
    assert_eq!(signs.len(), 1);
    assert_eq!(signs[0].computer, key(name));
    let signed = *signed;
    home.signs();
    home.answers_all();
    signed
}

#[test]
fn permission_waits_but_the_other_computers_go_on() {
    let mut home = waiting_home(&["Ash", "Birch", "Cedar"]);
    home.does(OnUpdate::Opens);
    let sheet = home.page().sheet.expect("the sheet is open");
    let ash = &sheet.computers[0];
    assert_eq!(ash.computer, key("Ash"));
    assert!(ash.can_be_ticked && ash.is_ticked);
    assert_eq!(
        ash.asks_first.as_ref().map(text).as_deref(),
        Some("You have to allow this device on that computer, too.")
    );
    assert!(
        sheet.computers[1..]
            .iter()
            .all(|row| row.asks_first.is_none())
    );
    tick(&mut home, "Ash", false);
    assert!(!home.page().sheet.expect("it's open").computers[0].is_ticked);
    tick(&mut home, "Ash", true);

    let at = home.phone.now;
    home.confirms();
    let approval = home.at("Ash").accepts_at[0].1;
    assert_eq!(home.lines()[0], ALLOW_ON_ASH);
    assert_eq!(home.at_work(), ["Birch"], "Ash isn't in the way");
    home.waits(25 * SECOND);
    assert_eq!(
        home.at("Ash").accepts_at,
        [
            (at, approval),
            (at + 10 * SECOND, approval),
            (at + 20 * SECOND, approval)
        ]
    );
    assert_eq!(home.at("Ash").allowance_questions, 1);
    home.at("Ash").standing = "counts";
    home.waits(5 * SECOND);
    assert_eq!(home.at("Ash").accepts_at[3], (at + 30 * SECOND, approval));
    assert_eq!(home.at_work(), ["Birch"], "it's not Ash's turn yet");
    assert!(home.phone.signed.is_empty());
    home.updates("Birch", Ends::Well);
    assert_eq!(home.at_work(), ["Ash"]);
    home.updates("Ash", Ends::Well);
    assert_eq!(home.at_work(), ["Cedar"]);
    assert_eq!(home.at("Ash").accepts_at.len(), 4);
}

#[test]
fn permission_denied_stops_retrying() {
    let mut home = waiting_home(&["Ash", "Birch"]);
    let approval = press_only(&mut home, "Ash");
    let at = home.phone.now;
    home.at("Ash").standing = "not_listed";
    home.waits(10 * SECOND);
    assert_eq!(
        home.at("Ash").accepts_at,
        [(at, approval), (at + 10 * SECOND, approval)]
    );
    assert!(home.lines()[0].contains("Ash doesn’t count what you confirm here yet."));
    assert!(home.phone.signed.is_empty());
    home.waits(30 * SECOND);
    assert_eq!(home.at("Ash").accepts_at.len(), 2);
    assert_eq!(home.at("Ash").begun, 0);
}

#[test]
fn permission_untouched_until_expiry_needs_a_new_press() {
    let mut home = waiting_home(&["Ash", "Birch"]);
    let approval = press_only(&mut home, "Ash");
    let at = home.phone.now;
    home.waits(10 * MINUTE - 1);
    let expected: Vec<_> = (0..60).map(|n| (at + n * 10 * SECOND, approval)).collect();
    assert_eq!(home.at("Ash").accepts_at, expected);
    assert_eq!(home.at("Ash").allowance_questions, 1);
    assert_eq!(home.lines()[0], ALLOW_ON_ASH);
    home.waits(1);
    assert_eq!(home.at("Ash").accepts_at, expected);
    assert!(home.phone.signed.is_empty());
    assert!(matches!(home.page().for_all, UpdatesAll::AsksAgain { .. }));

    home.at("Ash").standing = "counts";
    let new = press_only(&mut home, "Ash");
    assert_ne!(approval, new);
    assert_eq!(
        home.at("Ash").accepts_at.last(),
        Some(&(at + 10 * MINUTE, new))
    );
    assert_eq!(home.at_work(), ["Ash"]);
}

#[test]
fn permission_retry_resumes_in_the_foreground() {
    let mut home = waiting_home(&["Ash", "Birch"]);
    let approval = press_only(&mut home, "Ash");
    let at = home.phone.now;
    home.phone.hears(Event::InFront(false));
    home.at("Ash").standing = "counts";
    home.waits(25 * SECOND);
    assert!(home.phone.changes.is_empty());
    assert_eq!(home.at("Ash").accepts_at, [(at, approval)]);
    home.phone.hears(Event::InFront(true));
    home.answers_all();
    assert_eq!(
        home.at("Ash").accepts_at,
        [(at, approval), (at + 25 * SECOND, approval)]
    );
    assert_eq!(home.at_work(), ["Ash"]);
}

#[test]
fn permission_retry_forgets_the_signature_on_lock() {
    let mut home = waiting_home(&["Ash", "Birch"]);
    press_only(&mut home, "Ash");
    home.phone.hears(Event::Locked);
    assert!(home.phone.signed.is_empty());
    home.at("Ash").standing = "counts";
    home.waits(MINUTE);
    assert_eq!(home.at("Ash").accepts_at.len(), 1);
    assert_eq!(home.lines()[0], ALLOW_ON_ASH);
    home.waits(9 * MINUTE);
    assert!(matches!(home.page().for_all, UpdatesAll::AsksAgain { .. }));
}

#[test]
fn permission_second_press_replaces_the_old_bytes_for_the_same_computer() {
    let mut home = waiting_home(&["Ash", "Birch"]);
    let first = press_only(&mut home, "Ash");
    let at = home.phone.now;
    home.waits(3 * SECOND);
    let second = press_only(&mut home, "Ash");
    assert!(!home.phone.signed.contains_key(&first));
    home.waits(10 * SECOND);
    assert_eq!(
        home.at("Ash").accepts_at,
        [
            (at, first),
            (at + 3 * SECOND, second),
            (at + 13 * SECOND, second)
        ]
    );
}

#[test]
fn permission_second_press_for_another_computer_keeps_only_the_waiting_row() {
    let mut home = waiting_home(&["Ash", "Birch", "Cedar", "Dogwood"]);
    home.does(OnUpdate::Opens);
    tick(&mut home, "Dogwood", false);
    home.confirms();
    let first = home.at("Ash").accepts_at[0].1;
    home.updates("Birch", Ends::Well);
    home.updates("Cedar", Ends::Well);
    let second = press_only(&mut home, "Dogwood");
    assert_ne!(first, second);
    home.waits(10 * SECOND);
    assert!(home.phone.signed.contains_key(&first));
    assert_eq!(home.at("Ash").accepts_at.len(), 6);
    assert!(home.at("Ash").accepts_at.iter().all(|&(_, id)| id == first));
    for name in ["Birch", "Cedar"] {
        assert_eq!(
            home.at(name)
                .accepts_at
                .iter()
                .map(|&(_, id)| id)
                .collect::<Vec<_>>(),
            [first]
        );
    }
    assert_eq!(
        home.at("Dogwood")
            .accepts_at
            .iter()
            .map(|&(_, id)| id)
            .collect::<Vec<_>>(),
        [second]
    );
}

#[test]
fn permission_a_standing_already_asked_for_can_make_the_retry_due_now() {
    let mut home = waiting_home(&["Ash", "Birch"]);
    let approval = press_only(&mut home, "Ash");
    let at = home.phone.now;
    home.waits(4 * SECOND);
    assert!(
        !home
            .phone
            .out
            .iter()
            .any(|(_, _, what)| *what == What::Standing)
    );
    home.at("Ash").standing = "counts";
    home.phone.hears(Event::Pulled);
    home.answers_all();
    assert_eq!(
        home.at("Ash").accepts_at,
        [(at, approval), (at + 4 * SECOND, approval)]
    );
    assert_eq!(home.at_work(), ["Ash"]);
}

#[test]
fn from_the_button_to_the_last_computer() {
    let mut home = three();
    assert_eq!(
        home.lines(),
        [
            "Ash: 1 update",
            "Birch: 1 update",
            "Cedar: 1 update",
            "[Update all computers…]"
        ]
    );
    home.does(OnUpdate::Opens);
    assert_eq!(
        sheet(&home),
        [
            "x Ash: 1 update",
            "x Birch: 1 update",
            "x Cedar: 1 update",
            "Update 3 computers"
        ]
    );
    let its = home.page().sheet.expect("it's open");
    assert_eq!(text(&its.title), "Update all computers?");
    assert_eq!(
        text(&its.what_happens),
        "Fonsos on each computer stop for about a minute, then go on by themselves. The computers go one after the other."
    );
    home.does(OnUpdate::Presses {
        sheet: its.id,
        stamp: its.stamp,
    });
    assert!(home.page().sheet.is_some_and(|sheet| sheet.is_checking));
    let (_, signs, issued, words) = &home.phone.signs[0];
    assert_eq!(words, "Update 3 computers | Ash, Birch and Cedar");
    assert_eq!(*issued, REAL + home.phone.now);
    let signed: Vec<_> = (signs.iter())
        .map(|one| (one.computer.as_str(), &*one.pairing_id, one.plan.clone()))
        .collect();
    let plans: Vec<_> = home.all.iter().map(|one| one.plan()).collect();
    assert_eq!(
        signed,
        [
            ("Ash", "pairing-Ash-1", plans[0].clone()),
            ("Birch", "pairing-Birch-1", plans[1].clone()),
            ("Cedar", "pairing-Cedar-1", plans[2].clone()),
        ]
    );

    home.signs();
    assert!(home.page().sheet.is_none());
    // All of them get it at once, and nothing begins yet.
    assert_eq!(home.phone.changes.len(), 3);
    assert_eq!(home.starting(), Vec::<&str>::new());
    assert_eq!(
        home.lines(),
        ["Ash: (asked)", "Birch: (asked)", "Cedar: (asked)", "-"]
    );
    home.answers_all();
    assert!(
        home.phone.signed.is_empty(),
        "nobody needs the signature any more"
    );
    holds_no_secret(&home.phone);
    assert_eq!(home.at_work(), ["Ash"]);
    assert_eq!(
        home.lines(),
        [
            "Ash: Updating…",
            "Birch: Waits for Ash",
            "Cedar: Waits for Birch",
            MAY_CLOSE
        ]
    );
    home.updates("Ash", Ends::Well);
    assert_eq!(home.at_work(), ["Birch"]);
    home.goes("Birch");
    assert_eq!(
        home.lines(),
        [
            "Ash: Updated",
            "Birch: Restarting…",
            "Cedar: Waits for Birch",
            MAY_CLOSE
        ]
    );
    home.updates("Birch", Ends::Well);
    home.updates("Cedar", Ends::Well);
    assert_eq!(
        home.lines(),
        ["Ash: Updated", "Birch: Updated", "Cedar: Updated", "-"]
    );
    assert_eq!(home.phone.run, None);
    assert!(home.all.iter().all(|one| one.begun == 1));
    // It was seen, and the next time the page says what is true of each.
    home.phone.hears(Event::Comes(At::List));
    home.opens();
    assert_eq!(home.lines()[0], "Ash: Up to date");
}

#[test]
fn a_press_signs_only_what_stood_there_when_the_finger_came_down() {
    let mut home = three();
    home.does(OnUpdate::Opens);
    let seen = home.page().sheet.expect("it's open");
    let presses = |home: &mut Home| {
        home.does(OnUpdate::Presses {
            sheet: seen.id,
            stamp: seen.stamp,
        });
    };
    // Another plan.
    home.at("Birch").finds_updates(2);
    home.waits(MINUTE);
    assert_eq!(sheet(&home)[1], "x Birch: 1 update", "it stays ticked");
    presses(&mut home);
    assert!(home.phone.signs.is_empty());
    // Another choice, and the same one again: the person has changed it twice since.
    let seen = home.page().sheet.expect("it's open");
    tick(&mut home, "Ash", false);
    assert_eq!(
        sheet(&home),
        [
            "o Ash: 1 update",
            "x Birch: 1 update",
            "x Cedar: 1 update",
            "Update 2 computers"
        ]
    );
    home.does(OnUpdate::Presses {
        sheet: seen.id,
        stamp: seen.stamp,
    });
    assert!(home.phone.signs.is_empty());
    // Another pairing, which nobody sees in the sheet.
    tick(&mut home, "Ash", true);
    let seen = home.page().sheet.expect("it's open");
    home.at("Cedar").pairing = 2;
    home.facts();
    home.answers_all();
    home.does(OnUpdate::Presses {
        sheet: seen.id,
        stamp: seen.stamp,
    });
    assert!(home.phone.signs.is_empty());
    // Another sheet.
    let old = home.page().sheet.expect("it's open");
    home.does(OnUpdate::Cancels(old.id));
    home.does(OnUpdate::Opens);
    home.does(OnUpdate::Presses {
        sheet: old.id,
        stamp: old.stamp,
    });
    assert!(home.phone.signs.is_empty());
    home.presses();
    assert_eq!(home.phone.signs.len(), 1);
}

#[test]
fn what_cant_be_ticked_says_why() {
    let mut home = Home::new(&["Ash", "Birch", "Cedar", "Dogwood"]);
    home.goes("Cedar");
    home.at("Dogwood").standing = "waits";
    home.phone.hears(Event::Pulled);
    home.answers_all();
    home.does(OnUpdate::Opens);
    assert_eq!(
        sheet(&home),
        [
            "x Ash: 1 update",
            "x Birch: 1 update",
            "- Cedar: Off now. Update it when it’s on.",
            "- Dogwood: Dogwood doesn’t count what you confirm here yet.",
            "Update 2 computers",
        ]
    );
    for name in ["Ash", "Birch"] {
        tick(&mut home, name, false);
    }
    assert_eq!(sheet(&home)[4], "(no button)");
    let its = home.page().sheet.expect("it's open");
    home.does(OnUpdate::Presses {
        sheet: its.id,
        stamp: its.stamp,
    });
    assert!(home.phone.signs.is_empty());
}

/// Each of the facts alone is enough to take the button away.
#[test]
fn no_button_where_it_wouldnt_count() {
    let with = |change: &dyn Fn(&mut Home)| {
        let mut home = Home::new(&["Ash", "Birch"]);
        assert_eq!(home.lines()[2], "[Update all computers…]");
        change(&mut home);
        home.answers_all();
        let button = home.lines().pop();
        home.does(OnUpdate::Opens);
        assert!(home.page().sheet.is_none());
        button
    };
    let nothing = Some("-".to_owned());
    for offered in [Offered::TooOld, Offered::SwitchedOff, Offered::NotKnownYet] {
        let change = |home: &mut Home| {
            home.at("Ash").offered = offered;
            home.facts();
        };
        assert_eq!(with(&change), nothing, "{offered:?}");
    }
    for standing in ["waits", "not_listed", "no_key", "something_new"] {
        let change = |home: &mut Home| {
            home.at("Ash").standing = standing;
            home.phone.hears(Event::Pulled);
        };
        assert_eq!(with(&change), nothing, "{standing}");
    }
    let without_the_pairing = |home: &mut Home| {
        let mut told = home.told();
        if let Some(link) = &mut told[0].link {
            link.signs = None;
        }
        home.phone.hears(Event::Computers(told));
    };
    assert_eq!(with(&without_the_pairing), nothing);
    // Another key than the one that the computer knows.
    let with_another_key = |home: &mut Home| {
        let mut told = home.told();
        let signs = told[0].link.as_mut().and_then(|link| link.signs.as_mut());
        signs.expect("it signs").key = "ab".repeat(32).into();
        home.phone.hears(Event::Computers(told));
    };
    assert_eq!(with(&with_another_key), nothing);
    // What was known from before the connection is no plan.
    let just_connected = |home: &mut Home| {
        home.silent.insert("Ash");
        home.goes("Ash");
        home.comes("Ash");
    };
    assert_eq!(with(&just_connected), nothing);
}

#[test]
fn a_closed_check_signs_nothing() {
    let mut home = three();
    home.presses();
    let (id, ..) = home.phone.signs[0];
    home.phone.hears(Event::Signed(id, Signed::Cancelled));
    let its = home.page().sheet.expect("it's still open");
    assert!(!its.is_checking && !its.couldnt_sign);
    home.phone.signs.clear();
    home.presses();
    let (id, ..) = home.phone.signs[0];
    home.phone.hears(Event::Signed(id, Signed::NotPossible));
    assert!(home.page().sheet.is_some_and(|its| its.couldnt_sign));
    home.phone.signs.clear();

    // The phone is locked, the page is left, the pairing is another one: each closes the check.
    home.presses();
    home.phone.hears(Event::Locked);
    assert!(home.phone.signs.is_empty());
    home.presses();
    home.phone.hears(Event::Comes(At::List));
    assert!(home.phone.signs.is_empty());
    assert!(home.phone.changes.is_empty() && home.phone.run.is_none());
}

/// Between the press and the signature one computer was paired anew, and another one isn't there any more.
#[test]
fn a_computer_that_changed_during_the_check_gets_nothing() {
    let mut home = three();
    home.presses();
    home.at("Ash").pairing = 2;
    home.facts();
    home.goes("Birch");
    home.answers_all();
    assert_eq!(home.phone.signs.len(), 1);
    home.signs();
    home.answers_all();
    assert_eq!(home.at_work(), ["Cedar"]);
    assert_eq!(home.at("Ash").kept, None);
    // The same pairing is back in time. The other one never gets what was signed for the old one.
    home.comes("Birch");
    home.answers_all();
    assert!(home.at("Birch").kept.is_some());
    home.waits(11 * MINUTE);
    assert_eq!(home.at("Ash").kept, None);
}

/// The others get something from the main computer, so it goes last.
#[test]
fn the_main_computer_is_updated_last() {
    let mut home = three();
    home.main = Some("Ash");
    home.phone.hears(Event::Comes(At::List));
    home.opens();
    home.does(OnUpdate::Opens);
    assert_eq!(
        sheet(&home)[..3],
        ["x Birch: 1 update", "x Cedar: 1 update", "x Ash: 1 update"]
    );
    home.does(OnUpdate::Cancels(home.page().sheet.expect("it's open").id));
    home.confirms();
    assert_eq!(home.at_work(), ["Birch"]);
    // Also in a run that is found again on the first page.
    home.at("Birch").ends(Ends::Well);
    home.at("Cedar").ends(Ends::Well);
    home.ends_and_begins(true);
    home.answers_all();
    assert_eq!(home.at_work(), ["Cedar"]);
}

/// Who can't say it is asked once, and then another one.
#[test]
fn one_computer_is_asked_for_the_main_one() {
    let mut home = three();
    home.silent.extend(["Ash", "Birch", "Cedar"]);
    home.phone.hears(Event::Comes(At::List));
    home.phone.hears(Event::Comes(At::Updates));
    let asked = |home: &Home| {
        let out = home.phone.out.iter();
        let out = out.filter(|(_, _, what)| *what == phone_computers::What::Main);
        out.map(|(id, computer, _)| (*id, computer.clone()))
            .collect::<Vec<_>>()
    };
    for name in ["Ash", "Birch", "Cedar"] {
        let [(id, computer)] = &asked(&home)[..] else {
            panic!("one is asked at a time");
        };
        assert_eq!(*computer, key(name));
        home.phone.out.retain(|(one, ..)| one != id);
        home.phone
            .hears(Event::Ended(*id, phone_computers::Came::Refused("no")));
    }
    assert!(asked(&home).is_empty());
}

/// The phone was locked before a computer got what was signed. Nobody knows who has opened it again.
#[test]
fn no_yes_leaves_a_phone_that_was_locked() {
    let mut home = three();
    home.silent.insert("Birch");
    home.confirms();
    home.goes("Birch");
    home.phone.hears(Event::Locked);
    assert!(home.phone.signed.is_empty());
    home.silent.clear();
    home.comes("Birch");
    home.answers_all();
    home.waits(MINUTE);
    assert_eq!(home.at("Birch").kept, None);
    assert_eq!(home.at_work(), ["Ash"]);
}

/// One check is enough for all, so they're asked about together before the first one begins.
#[test]
fn one_that_refuses_is_asked_for_again_before_the_others_begin() {
    let mut home = three();
    home.presses();
    // It has found other updates since.
    home.at("Birch").finds_updates(5);
    home.signs();
    home.answers_all();
    let asks = [
        "Ash: Waits for Birch",
        "Birch: Not started. || Birch has different updates now. Look at them and confirm once more.",
        "Cedar: Waits for Ash",
        "The updates have changed. Confirm once more for Ash, Birch and Cedar. [Update 3 computers]",
    ];
    assert_eq!(home.lines(), asks);
    assert!(home.at_work().is_empty());
    home.presses();
    home.signs();
    home.answers_all();
    assert_eq!(home.at_work(), ["Ash"]);

    // It says so only when its update begins.
    let mut home = three();
    home.at("Ash").newer = Some(5);
    home.confirms();
    home.answers_all();
    assert!(home.at_work().is_empty());
    assert_eq!(
        home.lines(),
        [
            "Ash: Not started. || Ash has different updates now. Look at them and confirm once more.",
            "Birch: Waits for Ash",
            "Cedar: Waits for Birch",
            "The updates have changed. Confirm once more for Ash, Birch and Cedar. [Update 3 computers]",
        ]
    );
}

#[test]
fn one_that_changes_later_is_asked_for_again_at_the_end() {
    let mut home = three();
    home.confirms();
    assert_eq!(home.at_work(), ["Ash"]);
    home.at("Birch").finds_updates(5);
    home.updates("Ash", Ends::Well);
    home.updates("Cedar", Ends::Well);
    assert_eq!(
        home.lines()[3],
        "The updates have changed. Confirm once more for Birch. [Update Birch]"
    );
    home.does(OnUpdate::Opens);
    assert_eq!(sheet(&home), ["x Birch: 1 update", "Update Birch"]);
    let its = home.page().sheet.expect("it's open");
    home.does(OnUpdate::Presses {
        sheet: its.id,
        stamp: its.stamp,
    });
    assert_eq!(home.phone.signs[0].3, "Update Birch | Birch");
    home.signs();
    home.answers_all();
    assert_eq!(
        home.lines(),
        [
            "Ash: Updated",
            "Birch: Updating…",
            "Cedar: Updated",
            MAY_CLOSE
        ]
    );
}

/// The answer to what was signed is lost, and the computer has taken it all the same.
#[test]
fn a_lost_answer_is_asked_for_again_with_the_same_signature() {
    let mut home = three();
    home.presses();
    home.signs();
    let sent = home.phone.changes.clone();
    home.arrives(sent[1].0, 0, true);
    home.answers_all();
    assert_eq!(home.starting(), Vec::<&str>::new());
    assert!(home.at_work().is_empty(), "one of them hasn't answered yet");
    home.waits(5 * SECOND);
    assert_eq!(home.at_work(), ["Ash"]);
    assert_eq!(home.lines()[1], "Birch: Waits for Ash");
    assert!(home.phone.signed.is_empty());
}

/// A question that was under way when the computer took the yes says nothing of it yet.
#[test]
fn only_a_question_from_after_the_yes_counts() {
    let mut home = Home::new(&["Ash", "Birch"]);
    home.silent.extend(["Ash", "Birch"]);
    home.waits(MINUTE + SECOND);
    let now = home.phone.now;
    let old: Vec<_> = home.all.iter().map(|one| one.says(now)).collect();
    let asked = home.phone.out.clone();
    assert_eq!(asked.len(), 2);
    home.presses();
    home.signs();
    for (id, ..) in home.phone.changes.clone() {
        home.arrives(id, 0, false);
    }
    for ((id, ..), body) in asked.iter().zip(&old) {
        home.phone.out.retain(|(one, ..)| one != id);
        home.phone
            .hears(Event::Ended(*id, phone_computers::Came::Answer(body)));
    }
    assert!(home.starting().is_empty());
    assert_eq!(home.lines(), ["Ash: (asked)", "Birch: (asked)", "-"]);
    home.silent.clear();
    home.answers_all();
    assert_eq!(home.at_work(), ["Ash"]);
}

/// A computer that says nothing doesn't hold up the others. When it's back in time, it gets the same signature, and its turn.
#[test]
fn one_that_is_gone_gets_its_turn_when_it_comes_back() {
    let mut home = three();
    home.presses();
    home.silent.insert("Ash");
    home.signs();
    home.goes("Ash");
    home.answers_all();
    assert_eq!(home.at_work(), ["Birch"]);
    assert_eq!(home.lines()[0], "Ash: Off now. Update it when it’s on.");
    home.silent.clear();
    home.waits(2 * MINUTE);
    home.comes("Ash");
    assert_eq!(home.lines()[0], "Ash: (asked)");
    home.answers_all();
    assert_eq!(home.at_work(), ["Birch"]);
    assert_eq!(home.lines()[0], "Ash: Waits for Birch");
    home.updates("Birch", Ends::Well);
    assert_eq!(home.at_work(), ["Ash"]);
}

/// One is off and hasn't got what was signed, and the person confirms once more for another one.
#[test]
fn a_new_press_takes_the_place_of_the_last_one() {
    let mut home = three();
    home.presses();
    home.goes("Cedar");
    home.signs();
    home.answers_all();
    home.at("Birch").finds_updates(5);
    home.updates("Ash", Ends::Well);
    assert_eq!(home.phone.signed.len(), 1);
    assert!(home.lines()[3].ends_with("[Update Birch]"));
    home.presses();
    assert!(home.phone.signed.is_empty());
    home.signs();
    home.comes("Cedar");
    home.answers_all();
    assert_eq!(home.at_work(), ["Birch"]);
    assert_eq!(home.at("Cedar").kept, None, "it was signed for Birch alone");
    assert_eq!(home.lines()[2], "Cedar: Not started.");
}

/// After ten minutes nobody takes the signature any more, and it's gone.
#[test]
fn the_signature_is_forgotten_after_ten_minutes() {
    let mut home = three();
    home.presses();
    home.silent.insert("Cedar");
    home.signs();
    home.goes("Cedar");
    home.answers_all();
    assert_eq!(home.phone.signed.len(), 1);
    home.waits(10 * MINUTE);
    assert!(home.phone.signed.is_empty());
    home.silent.clear();
    home.comes("Cedar");
    home.answers_all();
    assert_eq!(home.at("Cedar").kept, None);
    home.updates("Ash", Ends::Well);
    home.updates("Birch", Ends::Well);
    assert_eq!(
        home.lines()[3],
        "Confirm once more for Cedar. [Update Cedar]"
    );
}

/// The phone's clock is wrong, so the computer takes the signature for an old one. Nothing is sent or signed again by itself.
#[test]
fn an_expired_signature_isnt_sent_again() {
    let mut home = Home::new(&["Ash", "Birch"]);
    home.presses();
    home.signs();
    let (id, ..) = home.phone.changes[0].clone();
    home.change_ends(id, Became::Refused("approval_expired"));
    home.answers_all();
    assert_eq!(
        home.lines()[0],
        "Ash: Not started. || More time has passed than one confirmation allows. Confirm once more."
    );
    assert_eq!(home.at_work(), ["Birch"]);
    home.waits(MINUTE);
    assert!(home.phone.signs.is_empty());
    assert_eq!(home.at("Ash").kept, None);
}

/// A computer refuses what was signed by a clock that differs by five minutes from its own. So the person learns that before they confirm.
#[test]
fn a_computer_with_another_clock_cant_be_ticked() {
    let mut home = three();
    home.at("Ash").clock = 20 * MINUTE;
    home.at("Birch").clock = -3 * MINUTE;
    home.phone.hears(Event::Pulled);
    home.answers_all();
    assert_eq!(home.phone.rules.clock_ahead(&key("Ash")), Some(20 * MINUTE));
    assert_eq!(home.phone.rules.clock_ahead(&key("Cedar")), Some(0));
    home.does(OnUpdate::Opens);
    let sheet = sheet(&home);
    assert!(sheet[0].starts_with("- Ash: "), "{sheet:?}");
    assert_eq!(sheet[1], "x Birch: 1 update");
    assert_eq!(sheet[3], "Update 2 computers");
}

// Two at once

/// The connection is lost right after the start, before the computer could show anything of it.
#[test]
fn a_lost_start_stands_in_the_way_of_the_others() {
    let mut home = three();
    home.presses();
    home.signs();
    for (id, ..) in home.phone.changes.clone() {
        home.arrives(id, 0, false);
    }
    while home.starting().is_empty() {
        let (id, computer, _) = home.phone.out[0].clone();
        let now = home.phone.now;
        let its = home.all.iter().find(|one| key(one.name) == computer);
        let body = its.expect("it's paired").says(now);
        home.phone.out.remove(0);
        home.phone
            .hears(Event::Ended(id, phone_computers::Came::Answer(&body)));
    }
    assert_eq!(home.starting(), ["Ash"]);
    let (id, ..) = home.phone.changes[0].clone();
    home.arrives(id, 30 * SECOND, true);
    home.goes("Ash");
    home.waits(4 * MINUTE);
    assert_eq!(home.at_work(), ["Ash"]);
    assert_eq!(home.lines()[0], "Ash: Restarting…");
    // It should be back by now. Only the person can say that the next one begins all the same.
    home.waits(2 * MINUTE);
    assert_eq!(home.at_work(), ["Ash"]);
    assert_eq!(
        home.lines()[3],
        "Ash hasn’t come back yet. Update Birch all the same? [Update Birch]"
    );
    let UpdatesAll::AsksToGoOn { stamp, .. } = home.page().for_all else {
        panic!("it asks");
    };
    let asks = |about: &str, then: &str| OnUpdate::GoesOn {
        about: key(about),
        then: key(then),
        stamp,
    };
    // A question that doesn't stand there has no answer.
    home.does(asks("Ash", "Cedar"));
    home.answers_all();
    assert_eq!(home.at_work(), ["Ash"]);
    home.does(asks("Ash", "Birch"));
    home.answers_all();
    assert_eq!(home.at_work(), ["Ash", "Birch"]);
    // When the first one is back, nobody else begins before both are done.
    home.comes("Ash");
    home.answers_all();
    home.at("Ash").ends(Ends::Well);
    home.waits(MINUTE);
    assert_eq!(home.at_work(), ["Birch"]);
}

/// The start has never arrived. The same one is sent again, and nothing else begins meanwhile.
#[test]
fn a_start_that_never_arrived_is_sent_again() {
    let mut home = three();
    home.confirms();
    home.at("Ash").ends(Ends::Well);
    home.silent.insert("Birch");
    home.waits(11 * SECOND);
    assert_eq!(home.starting(), ["Birch"]);
    let (id, _, sent, _) = home.phone.changes[0].clone();
    home.change_ends(id, Became::NotKnown);
    assert_eq!(home.lines()[1], "Birch: Starting…");
    assert!(home.starting().is_empty());
    home.silent.clear();
    // It has been read since, and keeps its yes. The same start goes out ten seconds after the last one has ended.
    home.waits(9 * SECOND);
    assert_eq!(start_of(&home.phone, "Birch").as_deref(), Some("again"));
    assert!(home.at_work().is_empty() && home.starting().is_empty());
    home.waits(SECOND);
    assert_eq!(home.at_work(), ["Birch"]);
    assert_eq!(home.at("Birch").begun, 1);
    let Sent::Start { plan } = sent else {
        panic!("it's a start");
    };
    assert_eq!(plan, home.at("Birch").plan());
}

/// The first start has arrived and its answer is lost. The second one never leaves, and that says nothing about the first.
#[test]
fn a_second_start_that_never_left_doesnt_make_the_first_one_undone() {
    let mut home = three();
    home.confirms();
    home.at("Ash").ends(Ends::Well);
    home.silent.insert("Birch");
    home.waits(11 * SECOND);
    let (id, ..) = home.phone.changes[0].clone();
    home.arrives(id, 50 * SECOND, true);
    home.silent.clear();
    home.phone.now += 11 * SECOND;
    while home.starting().is_empty() {
        let (id, ..) = home.phone.out.remove(0);
        let now = home.phone.now;
        let body = home.at("Birch").says(now);
        let came = phone_computers::Came::Answer(&body);
        home.phone.hears(Event::Ended(id, came));
    }
    assert_eq!(home.starting(), ["Birch"]);
    let (id, ..) = home.phone.changes[0].clone();
    home.change_ends(id, Became::NotSent);
    assert_eq!(start_of(&home.phone, "Birch").as_deref(), Some("again"));
    home.waits(30 * SECOND);
    assert_eq!(home.at_work(), ["Birch"]);
    assert_eq!(home.at("Birch").begun, 1);
}

/// The app ends between the moment at which the start was written down and its answer.
#[test]
fn a_start_outlives_the_app() {
    for (is_kept, has_arrived, is_there) in [
        (true, true, true),
        (true, true, false),
        (true, false, true),
        (true, false, false),
        (false, true, true),
        (false, true, false),
        (false, false, false),
    ] {
        let case = format!("kept: {is_kept}, arrived: {has_arrived}, there: {is_there}");
        let mut home = three();
        home.confirms();
        home.at("Ash").ends(Ends::Well);
        home.silent.insert("Birch");
        home.waits(11 * SECOND);
        let (id, ..) = home.phone.changes[0].clone();
        assert_eq!(home.starting(), ["Birch"], "{case}");
        if has_arrived {
            home.arrives(id, 40 * SECOND, true);
        }
        if !is_there {
            home.at("Birch").session = None;
            home.at("Birch").gone_at = REAL + home.phone.now;
        }
        home.silent.clear();
        home.ends_and_begins(is_kept);
        home.waits(MINUTE);
        home.opens();
        home.waits(2 * MINUTE);
        assert!(!home.at_work().contains(&"Cedar"), "{case}");
        if is_there {
            assert_eq!(home.at_work(), ["Birch"], "{case}");
            assert_eq!(home.at("Birch").begun, 1, "{case}");
            home.updates("Birch", Ends::Well);
            assert_eq!(home.at_work(), ["Cedar"], "{case}");
        } else {
            home.waits(5 * MINUTE);
            assert_eq!(
                home.lines()[3],
                "Birch hasn’t come back yet. Update Cedar all the same? [Update Cedar]",
                "{case}"
            );
        }
    }
}

#[test]
fn nothing_begins_while_its_start_cant_be_written_down() {
    let mut home = three();
    home.presses();
    home.signs();
    home.answers_all();
    assert_eq!(home.at_work(), ["Ash"]);
    home.phone.is_full = true;
    home.updates("Ash", Ends::Well);
    home.waits(MINUTE);
    assert!(home.at_work().is_empty());
    assert!(home.page().not_stored.is_some());
    assert_eq!(start_of(&home.phone, "Birch").as_deref(), Some("not_sent"));
    // The person has made room, and looks again.
    home.phone.is_full = false;
    home.phone.hears(Event::Pulled);
    home.answers_all();
    home.waits(MINUTE);
    assert!(home.page().not_stored.is_none());
    assert_eq!(home.at_work(), ["Birch"]);
}

/// Not even the first yes leaves before the run is written down, and every one of them for itself: the phone's storage can take the second write
/// and not the first.
#[test]
fn no_yes_leaves_before_it_is_written_down() {
    let mut home = three();
    home.presses();
    home.phone.is_full = true;
    home.signs();
    home.answers_all();
    home.waits(MINUTE);
    assert!(home.page().not_stored.is_some());
    assert!(home.all.iter().all(|one| one.kept.is_none()));
    assert_eq!(home.phone.run, None);
    // The person has made room. As long as the page says that nothing could be stored, nothing leaves either.
    home.phone.is_full = false;
    home.waits(MINUTE);
    assert!(home.page().not_stored.is_some());
    assert!(home.all.iter().all(|one| one.kept.is_none()));
    // They come back, and nobody has to confirm anything again.
    home.phone.hears(Event::InFront(false));
    home.phone.hears(Event::InFront(true));
    home.answers_all();
    home.waits(MINUTE);
    assert!(home.page().not_stored.is_none());
    assert_eq!(home.at_work(), ["Ash"]);
    assert!(home.phone.signs.is_empty());

    // It takes longer than what was signed counts.
    let mut home = three();
    home.presses();
    home.phone.is_full = true;
    home.signs();
    home.answers_all();
    home.waits(11 * MINUTE);
    assert!(home.phone.signed.is_empty());
    home.phone.is_full = false;
    home.phone.hears(Event::Pulled);
    home.answers_all();
    home.waits(MINUTE);
    assert!(home.at_work().is_empty() && home.all.iter().all(|one| one.kept.is_none()));
    assert_eq!(
        home.lines()[3],
        "Confirm once more for Ash, Birch and Cedar. [Update 3 computers]"
    );
}

#[test]
fn nothing_begins_in_the_back() {
    let mut home = three();
    home.confirms();
    home.phone.hears(Event::InFront(false));
    home.at("Ash").ends(Ends::Well);
    home.waits(5 * MINUTE);
    assert!(home.at_work().is_empty() && home.phone.out.is_empty());
    home.phone.hears(Event::InFront(true));
    home.answers_all();
    assert_eq!(home.at_work(), ["Birch"]);
    // It went to the back between the order and the moment at which the start would leave.
    home.silent.insert("Cedar");
    home.updates("Birch", Ends::Well);
    assert_eq!(home.starting(), ["Cedar"]);
    home.phone.hears(Event::InFront(false));
    let (id, ..) = home.phone.changes[0].clone();
    home.arrives(id, 0, false);
    assert!(home.at_work().is_empty());
    assert_eq!(start_of(&home.phone, "Cedar").as_deref(), Some("not_sent"));
}

#[test]
fn one_that_refuses_to_begin_isnt_told_again() {
    let mut home = three();
    home.silent.insert("Ash");
    home.presses();
    home.silent.clear();
    home.signs();
    for (id, ..) in home.phone.changes.clone() {
        home.arrives(id, 0, false);
    }
    while home.starting().is_empty() {
        let (id, computer, _) = home.phone.out.remove(0);
        let its = home.all.iter().find(|one| key(one.name) == computer);
        let body = its.expect("it's paired").says(home.phone.now);
        home.phone
            .hears(Event::Ended(id, phone_computers::Came::Answer(&body)));
    }
    let (id, ..) = home.phone.changes[0].clone();
    home.change_ends(id, Became::Refused("not_detached"));
    // Nobody else begins before it has said how it is.
    assert!(home.starting().is_empty());
    home.answers_all();
    // The computer keeps its yes, and the rules name it once more.
    assert!(home.at("Ash").kept.is_some());
    let line = "Ash: Not started. || The update couldn’t be started from here. Start it there.";
    assert_eq!(home.lines()[0], line);
    home.goes("Ash");
    home.waits(MINUTE);
    home.comes("Ash");
    home.answers_all();
    // The next one has begun.
    assert_eq!(home.at_work(), ["Birch"]);
    home.updates("Birch", Ends::Well);
    assert_eq!(home.at_work(), ["Cedar"]);
    home.updates("Cedar", Ends::Well);
    home.waits(10 * MINUTE);
    // It would only refuse once more, so nobody is asked to confirm it again.
    assert_eq!(home.lines()[0], line);
    assert!(!matches!(home.page().for_all, UpdatesAll::AsksAgain { .. }));
    assert!(home.at_work().is_empty());
    assert_eq!(home.at("Ash").begun, 0);
    // A new yes counts for a new start.
    for name in ["Ash", "Birch", "Cedar"] {
        home.at(name).finds_updates(3);
    }
    home.waits(MINUTE);
    home.confirms();
    assert_eq!(home.at_work(), ["Ash"]);
}

#[test]
fn the_next_one_waits_when_one_isnt_well() {
    let mut home = three();
    home.confirms();
    home.updates("Ash", Ends::Worse);
    home.waits(5 * MINUTE);
    assert!(home.at_work().is_empty());
    let lines = home.lines();
    assert_eq!(lines[0], "Ash: ! Updated, but The aft doesn’t run there.");
    assert_eq!(
        lines[3],
        "Ash is updated, but The aft doesn’t run there. Update Birch all the same? [Update Birch]"
    );
    let page = home.page();
    let UpdatesAll::AsksToGoOn {
        about, then, stamp, ..
    } = page.for_all
    else {
        panic!("it asks");
    };
    home.does(OnUpdate::GoesOn { about, then, stamp });
    home.answers_all();
    assert_eq!(home.at_work(), ["Birch"]);
}

// Elsewhere in the app, and after a start of it

/// Somebody is in a chat, so none of the four pages is open.
#[test]
fn the_run_goes_on_without_a_page() {
    let mut home = three();
    home.confirms();
    home.phone.hears(Event::Leaves(At::Updates));
    home.phone.hears(Event::Closed);
    home.waits(30 * SECOND);
    home.updates("Ash", Ends::Well);
    home.waits(MINUTE);
    assert_eq!(home.at_work(), ["Birch"]);
    // It asks once a minute, and nobody who isn't a part of the run.
    home.silent.extend(["Ash", "Birch", "Cedar"]);
    home.waits(SECOND);
    assert!(home.phone.out.is_empty());
    home.waits(MINUTE);
    let mut asked = home.phone.asks();
    asked.sort_unstable();
    assert_eq!(asked, ["Ash", "Birch", "Cedar"]);
    let out = std::mem::take(&mut home.phone.out);
    home.silent.clear();
    for (id, ..) in out {
        home.phone
            .hears(Event::Ended(id, phone_computers::Came::Nothing));
    }
    home.updates("Birch", Ends::Well);
    home.waits(MINUTE);
    home.updates("Cedar", Ends::Well);
    home.waits(2 * MINUTE);
    assert_eq!(home.phone.run, None);
    // It's over, so nobody is asked any more.
    home.silent.extend(["Ash", "Birch", "Cedar"]);
    home.waits(10 * MINUTE);
    assert!(home.phone.out.is_empty());
}

/// The app is ended while somebody is in a chat, and opened again on its first page.
#[test]
fn the_next_start_goes_on_without_a_page() {
    let mut home = three();
    home.confirms();
    home.phone.hears(Event::Closed);
    home.ends_and_begins(true);
    home.answers_all();
    assert_eq!(home.at_work(), ["Ash"]);
    home.updates("Ash", Ends::Well);
    home.waits(MINUTE);
    assert_eq!(home.at_work(), ["Birch"]);

    // One of them hasn't answered yet, and it could be at work.
    home.ends_and_begins(false);
    home.at("Birch").ends(Ends::Well);
    home.silent.insert("Ash");
    home.answers_all();
    home.waits(MINUTE);
    assert!(home.at_work().is_empty());
    home.silent.clear();
    home.answers_all();
    assert_eq!(home.at_work(), ["Cedar"]);
}

#[test]
fn without_a_run_nobody_is_asked_after_a_start() {
    let mut home = three();
    home.ends_and_begins(true);
    home.waits(5 * MINUTE);
    assert!(home.phone.out.is_empty());

    // So long after the yes it's over, also when nobody answers.
    home.opens();
    home.confirms();
    assert!(home.phone.run.is_some());
    home.phone.now += 3 * HOUR;
    home.at("Ash").ends(Ends::Well);
    home.silent.extend(["Ash", "Birch", "Cedar"]);
    home.ends_and_begins(true);
    assert_eq!(home.phone.run, None);
    for (id, ..) in std::mem::take(&mut home.phone.out) {
        let came = phone_computers::Came::Nothing;
        home.phone.hears(Event::Ended(id, came));
    }
    home.waits(5 * MINUTE);
    assert!(home.phone.out.is_empty());
}

/// The computers have other updates now and keep no yes any more. Nobody has to find the run among them: it's written down.
#[test]
fn the_next_start_asks_again_for_what_has_changed() {
    let mut home = three();
    home.confirms();
    home.at("Ash").ends(Ends::Well);
    for name in ["Birch", "Cedar"] {
        home.at(name).finds_updates(9);
    }
    home.ends_and_begins(true);
    home.opens();
    assert!(home.at_work().is_empty());
    assert_eq!(
        home.lines()[3],
        "The updates have changed. Confirm once more for Birch and Cedar. [Update 2 computers]"
    );
}

#[test]
fn another_account_has_nothing_of_the_run() {
    let mut home = three();
    home.confirms();
    home.phone.hears(Event::IsCalled(Some("another".into())));
    assert_eq!(home.phone.run, None);
    home.at("Ash").ends(Ends::Well);
    home.waits(5 * MINUTE);
    assert!(home.at_work().is_empty());

    // The same after a start: the computers keep a yes of somebody else.
    let mut home = three();
    home.confirms();
    home.at("Ash").ends(Ends::Well);
    let phone = std::mem::replace(&mut home.phone, crate::phone::Phone::new(Vec::new()));
    home.phone = phone.next_start(home.told(), true, "another");
    assert_eq!(home.phone.run, None);
    home.answers_all();
    home.opens();
    home.waits(5 * MINUTE);
    assert!(home.at_work().is_empty());
    assert_eq!(home.phone.run, None);
}

/// While the run goes on, the page that shows it asks every ten seconds.
#[test]
fn the_page_asks_more_often_during_a_run() {
    let mut home = three();
    home.confirms();
    home.silent.extend(["Ash", "Birch", "Cedar"]);
    home.waits(9 * SECOND);
    assert!(home.phone.asks().is_empty());
    home.waits(2 * SECOND);
    assert_eq!(home.phone.asks(), ["Ash", "Birch", "Cedar"]);
    assert_eq!(ME.len(), 32);
}

/// Without a key to sign with, as in the app's demo with invented computers, nobody is asked about updates and there's no button.
#[test]
fn a_phone_that_cant_sign_shows_what_it_showed_before() {
    let mut phone =
        crate::phone::Phone::new(vec![crate::phone::on("Ash"), crate::phone::on("Birch")]);
    phone.opens(At::Updates);
    let body = crate::phone::answer(&[], &[crate::phone::row("aft", "1.0.0", "2.0.0")]);
    phone.answers("Ash", &body);
    phone.answers("Birch", &body);
    assert!(phone.out.is_empty());
    let page = phone.page().updates.expect("they have told");
    assert_eq!((page.for_all, page.sheet), (UpdatesAll::Nothing, None));
}

/// Nothing goes on any more when the person leaves the page, and one computer still keeps its yes. The page looks as always then, and when that
/// one is back, its turn is there, and the lines are, too.
#[test]
fn a_run_at_rest_leaves_the_page_and_comes_back() {
    let mut home = three();
    home.confirms();
    home.goes("Cedar");
    home.updates("Ash", Ends::Well);
    home.updates("Birch", Ends::Well);
    assert_eq!(home.lines()[0], "Ash: Updated");
    home.phone.hears(Event::Comes(At::List));
    home.phone.hears(Event::Comes(At::Updates));
    home.answers_all();
    assert_eq!(home.lines()[0], "Ash: Up to date");
    assert!(home.phone.run.is_some());
    home.phone.hears(Event::Closed);
    home.waits(10 * MINUTE);
    home.comes("Cedar");
    home.answers_all();
    assert_eq!(home.at_work(), ["Cedar"]);
    home.phone.hears(Event::Opened);
    home.phone.hears(Event::Comes(At::Updates));
    home.answers_all();
    assert_eq!(home.lines()[0], "Ash: Updated");
    home.updates("Cedar", Ends::Well);
    assert_eq!(home.phone.run, None);

    // Three hours after the yes nobody waits for it any more.
    let mut home = three();
    home.confirms();
    home.goes("Cedar");
    home.updates("Ash", Ends::Well);
    home.updates("Birch", Ends::Well);
    home.phone.hears(Event::Closed);
    home.waits(2 * HOUR);
    assert!(home.phone.run.is_some());
    home.waits(HOUR);
    assert_eq!(home.phone.run, None);
    home.silent.extend(["Ash", "Birch"]);
    home.waits(10 * MINUTE);
    assert!(home.phone.out.is_empty());
}

/// The person leaves the question whether they want to confirm once more without an answer.
#[test]
fn a_question_that_was_left_doesnt_come_back() {
    let mut home = three();
    home.confirms();
    home.at("Cedar").finds_updates(5);
    home.updates("Ash", Ends::Well);
    home.updates("Birch", Ends::Well);
    assert!(matches!(home.page().for_all, UpdatesAll::AsksAgain { .. }));
    home.phone.hears(Event::Leaves(At::Updates));
    home.opens();
    assert_eq!(
        home.lines(),
        [
            "Ash: Up to date",
            "Birch: Up to date",
            "Cedar: 1 update",
            "-"
        ]
    );
}

// What counts as an answer

/// The start is lost, and an answer that was on its way all the time says nothing of an update. It can be from before the start.
#[test]
fn an_answer_from_before_the_end_of_a_start_says_nothing_about_it() {
    let mut home = Home::new(&["Ash", "Birch"]);
    home.silent.insert("Ash");
    home.presses();
    home.signs();
    let accepts = home.phone.changes.clone();
    for (id, ..) in accepts {
        home.arrives(id, 0, false);
    }
    home.silent.clear();
    while home.starting().is_empty() {
        home.one_question_is_answered("Ash");
        home.one_question_is_answered("Birch");
    }
    // It's asked as on every open page while the start is on its way.
    home.phone.hears(Event::Pulled);
    let asked = home.question_to("Ash").expect("it's asked");
    let before = home.at("Ash").says(0);
    let (id, ..) = home.phone.changes[0].clone();
    home.arrives(id, 50 * SECOND, true);
    home.phone.out.retain(|(one, ..)| *one != asked);
    home.phone
        .hears(Event::Ended(asked, phone_computers::Came::Answer(&before)));
    let unclear = Some("{\"unclear\":\"may_have_begun\"}".to_owned());
    assert_eq!(start_of(&home.phone, "Ash"), unclear);
    home.silent.insert("Ash");
    home.waits(20 * SECOND);
    assert!(home.starting().is_empty());
    home.silent.clear();
    home.answers_all();
    assert_eq!(start_of(&home.phone, "Ash"), Some("again".to_owned()));
}

/// Ash was fine when the person left the app. Ten minutes later it isn't any more, and only Birch has said how it is.
#[test]
fn an_old_answer_lets_nothing_begin_after_ten_minutes() {
    let mut home = Home::new(&["Ash", "Birch"]);
    home.confirms();
    home.silent.insert("Birch");
    home.updates("Ash", Ends::Well);
    assert_eq!(home.starting(), ["Birch"]);
    home.phone.hears(Event::InFront(false));
    let (id, ..) = home.phone.changes[0].clone();
    home.arrives(id, 0, false);
    assert_eq!(start_of(&home.phone, "Birch").as_deref(), Some("not_sent"));
    home.phone.now += 10 * MINUTE;
    home.at("Ash").update.as_mut().expect("it had one").ended = Some(Ends::Worse);
    home.silent = ["Ash"].into();
    home.phone.hears(Event::InFront(true));
    home.answers_all();
    home.waits(20 * SECOND);
    assert!(home.at_work().is_empty() && home.starting().is_empty());
    home.silent.clear();
    home.waits(MINUTE);
    assert!(home.at_work().is_empty());
    assert_eq!(
        home.lines()[2],
        "Ash is updated, but The aft doesn’t run there. Update Birch all the same? [Update Birch]"
    );
}

/// The question was on its way when the person left the app, and its answer comes when they're back. It can be as old as the question.
#[test]
fn an_answer_to_a_question_from_before_lets_nothing_begin() {
    let mut home = Home::new(&["Ash", "Birch"]);
    home.confirms();
    home.silent.insert("Birch");
    home.updates("Ash", Ends::Well);
    let (id, ..) = home.phone.changes[0].clone();
    home.change_ends(id, Became::NotSent);
    home.phone.hears(Event::Pulled);
    let asked = home.question_to("Ash").expect("it's asked");
    let before = home.at("Ash").says(0);
    home.at("Ash").update.as_mut().expect("it had one").ended = Some(Ends::Worse);
    home.phone.hears(Event::InFront(false));
    home.phone.now += 10 * MINUTE;
    home.phone.hears(Event::InFront(true));
    home.phone.out.retain(|(one, ..)| *one != asked);
    let came = phone_computers::Came::Answer(&before);
    home.phone.hears(Event::Ended(asked, came));
    home.silent = ["Ash"].into();
    home.waits(MINUTE);
    assert!(home.at_work().is_empty() && home.starting().is_empty());
}

/// Birch doesn't begin either when only the connection to Ash was gone for a while, also when this phone may not update Ash any more.
#[test]
fn an_answer_from_an_earlier_session_lets_nothing_begin() {
    for offered in [Offered::Yes, Offered::SwitchedOff] {
        nothing_begins_after_a_lost_connection(offered);
    }
}

fn nothing_begins_after_a_lost_connection(offered: Offered) {
    let mut home = Home::new(&["Ash", "Birch"]);
    home.confirms();
    home.silent.insert("Birch");
    home.updates("Ash", Ends::Well);
    let (id, ..) = home.phone.changes[0].clone();
    home.change_ends(id, Became::NotSent);
    home.at("Ash").update.as_mut().expect("it had one").ended = Some(Ends::Worse);
    home.goes("Ash");
    home.silent = ["Ash"].into();
    home.at("Ash").offered = offered;
    home.comes("Ash");
    home.waits(MINUTE);
    assert!(home.at_work().is_empty() && home.starting().is_empty());
    home.silent.clear();
    home.waits(MINUTE);
    assert!(home.at_work().is_empty());
    assert!(home.lines()[2].starts_with("Ash is updated, but "));
}

/// Right after a start of the app nobody knows yet who is there. No line says for a moment that a computer is gone.
#[test]
fn a_computer_that_is_looked_for_isnt_gone_yet() {
    let mut home = three();
    home.confirms();
    home.at("Ash").gone_at = REAL + home.phone.now;
    home.phone.now += 10 * MINUTE;
    for name in ["Ash", "Birch", "Cedar"] {
        home.at(name).is_looked_for = true;
        home.at(name).session = None;
    }
    home.ends_and_begins(true);
    home.opens();
    let waits = [
        "Ash: Starting…",
        "Birch: Waits for Ash",
        "Cedar: Waits for Birch",
        MAY_CLOSE,
    ];
    assert_eq!(home.lines(), waits);
    home.waits(2 * MINUTE);
    assert_eq!(home.lines(), waits);
    home.waits(MINUTE);
    assert!(home.lines()[0].starts_with("Ash: ! Ash hasn’t come back "));
    assert!(home.at_work().len() == 1);
    // It was lost again after it had been there, so now its line may say so at once.
    home.at("Birch").is_looked_for = false;
    home.comes("Birch");
    home.answers_all();
    home.at("Birch").is_looked_for = true;
    home.goes("Birch");
    assert_eq!(home.lines()[1], "Birch: Off now. Update it when it’s on.");
}

/// The connection stands, and the computer says nothing any more.
#[test]
fn a_computer_that_is_connected_and_silent_counts_as_off_after_three_minutes() {
    let mut home = three();
    home.confirms();
    home.silent.insert("Ash");
    home.waits(2 * MINUTE + 50 * SECOND);
    assert_eq!(home.lines()[0], "Ash: Updating…");
    home.waits(20 * SECOND);
    assert_eq!(home.lines()[0], "Ash: Restarting…");
    home.waits(2 * MINUTE);
    assert_eq!(
        home.lines()[3],
        "Ash hasn’t come back yet. Update Birch all the same? [Update Birch]"
    );
    assert_eq!(home.at_work(), ["Ash"]);
}

/// Ash is updated and said that it's fine. Then its CortexKit hangs, which its connection doesn't show, and Birch is done before anybody can tell.
#[test]
fn nothing_begins_on_a_word_that_is_older_than_ninety_seconds() {
    let mut home = three();
    home.confirms();
    home.updates("Ash", Ends::Well);
    assert_eq!(home.at_work(), ["Birch"]);
    home.silent.insert("Ash");
    home.waits(100 * SECOND);
    home.at("Birch").ends(Ends::Well);
    home.waits(30 * SECOND);
    assert!(home.at_work().is_empty() && home.starting().is_empty());
    home.waits(6 * MINUTE);
    assert!(home.at_work().is_empty());
    assert_eq!(
        home.lines()[3],
        "Ash hasn’t come back yet. Update Cedar all the same? [Update Cedar]"
    );
    home.silent.clear();
    home.waits(MINUTE);
    assert_eq!(home.at_work(), ["Cedar"]);
}

/// Ash answers, keeps the yes and can't be told to begin, again and again. The others don't wait for it for hours: the person is asked.
#[test]
fn one_that_never_begins_doesnt_hold_up_the_others() {
    let mut home = three();
    home.silent.insert("Ash");
    home.presses();
    home.signs();
    let (accept, ..) = home.phone.changes[0].clone();
    home.arrives(accept, 0, false);
    home.answers_all();
    let mut told = 0;
    for _ in 0..40 * 6 {
        home.one_question_is_answered("Ash");
        home.answers_all();
        if home.starting() == ["Ash"] {
            let (id, ..) = home.phone.changes[0].clone();
            home.change_ends(id, Became::Refused("not_ready"));
            told += 1;
        }
        home.waits(5 * SECOND);
    }
    assert_eq!(told, 15);
    assert!(home.at_work().is_empty());
    let lines = home.lines();
    assert_eq!(lines[0], "Ash: ! Ash hasn’t started its update yet.");
    assert_eq!(
        lines[3],
        "Ash hasn’t started its update yet. Update Birch all the same? [Update Birch]"
    );
    let UpdatesAll::AsksToGoOn { stamp, .. } = home.page().for_all else {
        panic!("it asks");
    };
    home.does(OnUpdate::GoesOn {
        about: key("Ash"),
        then: key("Birch"),
        stamp,
    });
    home.answers_all();
    assert_eq!(home.at_work(), ["Birch"]);
}

/// Birch's start was lost and may have arrived. Then it says nothing any more, and the person can't confirm it anew: the run would forget that it
/// may be at work.
#[test]
fn a_silent_computer_of_the_run_cant_be_ticked() {
    let mut home = three();
    home.confirms();
    home.goes("Cedar");
    home.updates("Ash", Ends::Well);
    home.silent.insert("Birch");
    home.waits(2 * MINUTE);
    home.at("Ash").finds_updates(2);
    home.comes("Cedar");
    home.at("Cedar").finds_updates(2);
    home.waits(4 * MINUTE);
    home.phone.hears(Event::Comes(At::List));
    home.opens();
    home.does(OnUpdate::Opens);
    assert_eq!(
        sheet(&home),
        [
            "x Ash: 1 update",
            "- Birch: Off now. Update it when it’s on.",
            "x Cedar: 1 update",
            "Update 2 computers"
        ]
    );
}

// Who belongs to the run

/// Somebody has unpaired Birch. Nobody can find out how it is, so nothing begins after it, and the run is over when Ash is done.
#[test]
fn a_computer_that_is_unpaired_ends_the_run() {
    let mut home = three();
    home.confirms();
    home.at("Birch").is_paired = false;
    home.facts();
    home.answers_all();
    assert_eq!(home.at_work(), ["Ash"]);
    assert!(home.phone.run.is_some(), "Ash is followed to its end");
    home.updates("Ash", Ends::Well);
    home.waits(MINUTE);
    assert!(home.at_work().is_empty());
    assert_eq!(home.phone.run, None);
    assert_eq!(home.lines()[..2], ["Ash: Updated", "Cedar: Not started."]);
    // The same after a start of the app.
    let mut home = three();
    home.confirms();
    home.at("Ash").ends(Ends::Well);
    home.at("Birch").is_paired = false;
    home.ends_and_begins(true);
    home.opens();
    assert!(home.at_work().is_empty());
    assert_eq!(home.phone.run, None);
}

/// Before the phone has said which computers it has, all of them seem to be missing.
#[test]
fn a_run_waits_for_the_list_of_the_computers() {
    let mut home = three();
    home.confirms();
    let run = home.phone.run.clone();
    let phone = std::mem::replace(&mut home.phone, crate::phone::Phone::new(Vec::new()));
    home.phone = phone.next_start(Vec::new(), true, ME);
    home.waits(MINUTE);
    assert_eq!(home.phone.run, run);
    home.facts();
    home.opens();
    assert_eq!(home.lines()[0], "Ash: Updating…");
}

// Once more

/// Ash and Birch are done, and Cedar is off with its yes. The person wants to update the other two again, and while Android checks them, Cedar
/// comes back and gets its turn. What they have signed then isn't sent.
#[test]
fn what_was_signed_while_another_one_began_isnt_sent() {
    let at_rest = || {
        let mut home = three();
        home.confirms();
        home.goes("Cedar");
        home.updates("Ash", Ends::Well);
        home.updates("Birch", Ends::Well);
        for name in ["Ash", "Birch"] {
            home.at(name).finds_updates(3);
        }
        home.phone.hears(Event::Pulled);
        home.answers_all();
        assert_eq!(home.lines()[3], "[Update all computers…]");
        home
    };
    let mut home = at_rest();
    home.presses();
    home.comes("Cedar");
    home.answers_all();
    assert_eq!(home.at_work(), ["Cedar"]);
    home.signs();
    home.answers_all();
    assert!(home.phone.signed.is_empty() && home.page().sheet.is_none());
    assert!(
        home.all
            .iter()
            .all(|one| one.name == "Cedar" || one.kept.is_none())
    );
    assert_eq!(home.lines()[2], "Cedar: Updating…");

    // It comes back while the sheet is open: nothing is even signed.
    let mut home = at_rest();
    home.does(OnUpdate::Opens);
    let its = home.page().sheet.expect("it's open");
    home.comes("Cedar");
    home.answers_all();
    assert!(home.page().sheet.is_none());
    home.does(OnUpdate::Presses {
        sheet: its.id,
        stamp: its.stamp,
    });
    assert!(home.phone.signs.is_empty());

    // Nobody else comes: the same run goes on with all three.
    let mut home = at_rest();
    home.confirms();
    assert_eq!(home.at_work(), ["Ash"]);
    assert_eq!(home.lines()[2], "Cedar: Off now. Update it when it’s on.");
    let run = crate::home::stored(&home.phone).expect("it's written down");
    assert_eq!(run["computers"].as_array().map(Vec::len), Some(3));
}

/// The question was about a computer that's away. It comes back broken while the finger is on the button.
#[test]
fn a_press_goes_on_only_with_what_stood_there() {
    let mut home = three();
    home.confirms();
    home.goes("Ash");
    home.waits(6 * MINUTE);
    let question = |home: &Home| match home.page().for_all {
        UpdatesAll::AsksToGoOn {
            about, then, stamp, ..
        } => OnUpdate::GoesOn { about, then, stamp },
        other => panic!("{other:?}"),
    };
    let old = question(&home);
    home.waits(MINUTE);
    assert_eq!(question(&home), old, "it's still the same question");
    home.at("Ash").ends(Ends::Worse);
    home.comes("Ash");
    home.answers_all();
    let new = question(&home);
    assert_ne!(new, old);
    home.does(old);
    home.answers_all();
    assert!(home.at_work().is_empty());
    home.does(new);
    home.answers_all();
    assert_eq!(home.at_work(), ["Birch"]);
    // And that is known after a start of the app, too.
    home.at("Birch").ends(Ends::Well);
    home.ends_and_begins(true);
    home.opens();
    assert_eq!(home.at_work(), ["Cedar"]);
}

/// Why nothing began there stands below its line, also after a start of the app, until the person confirms it once more.
#[test]
fn a_refusal_outlives_the_app() {
    let mut home = Home::new(&["Ash", "Birch"]);
    home.presses();
    home.at("Birch").finds_updates(5);
    home.signs();
    home.answers_all();
    let line = "Birch: Not started. || Birch has different updates now. Look at them and confirm once more.";
    assert_eq!(home.lines()[1], line);
    home.ends_and_begins(true);
    home.opens();
    assert_eq!(home.lines()[1], line);
    home.updates("Ash", Ends::Well);
    home.confirms();
    assert_eq!(home.lines()[1], "Birch: Updating…");
}

/// Ash is at work with the update of another device when it gets the start.
#[test]
fn nobody_begins_while_one_is_at_work_for_somebody_else() {
    let mut home = Home::new(&["Ash", "Birch"]);
    home.silent.insert("Ash");
    home.presses();
    home.signs();
    for (id, ..) in home.phone.changes.clone() {
        home.arrives(id, 0, false);
    }
    while home.starting().is_empty() {
        home.one_question_is_answered("Ash");
        home.one_question_is_answered("Birch");
    }
    home.at("Ash").begins_by_itself();
    let (id, ..) = home.phone.changes[0].clone();
    home.arrives(id, 0, false);
    assert!(home.starting().is_empty(), "it wasn't read since");
    home.silent.clear();
    home.answers_all();
    home.waits(MINUTE);
    assert_eq!(home.at_work(), ["Ash"]);
    assert_eq!(home.lines()[1], "Birch: Waits for Ash");
}

/// Nothing is connected any more, so nobody says anything. Three hours after the yes the run is over all the same.
#[test]
fn a_run_ends_by_itself() {
    let mut home = three();
    home.confirms();
    for name in ["Ash", "Birch", "Cedar"] {
        home.goes(name);
    }
    home.waits(2 * HOUR);
    assert!(home.phone.run.is_some());
    // Nothing happens any more, so the rules have to wake up for it by themselves.
    home.phone.waits(HOUR);
    assert_eq!(home.phone.run, None);

    // One that says that it's at work is waited for.
    let mut home = three();
    home.confirms();
    home.waits(4 * HOUR);
    assert_eq!(home.at_work(), ["Ash"]);
    assert!(home.phone.run.is_some());
}

/// The last lines are still there while the button for a new round stands below them, and what is confirmed then is a new run.
#[test]
fn a_new_round_begins_a_new_run() {
    let mut home = three();
    home.confirms();
    for name in ["Ash", "Birch", "Cedar"] {
        home.updates(name, Ends::Well);
    }
    assert_eq!(home.phone.run, None);
    for name in ["Ash", "Birch"] {
        home.at(name).finds_updates(2);
    }
    home.waits(MINUTE);
    assert_eq!(home.lines()[0], "Ash: Updated");
    assert_eq!(home.lines()[3], "[Update all computers…]");
    home.confirms();
    assert_eq!(home.at_work(), ["Ash"]);
    assert_eq!(
        home.lines()[1..3],
        ["Birch: Waits for Ash", "Cedar: Up to date"]
    );
}

/// Birch is unpaired, and with that the run is over. It's paired again a moment later, and it still keeps its yes from before.
#[test]
fn a_run_that_is_over_doesnt_come_back() {
    let mut home = three();
    home.confirms();
    home.at("Birch").is_paired = false;
    home.facts();
    home.updates("Ash", Ends::Well);
    assert_eq!(home.phone.run, None);
    let lines = home.lines();
    assert_eq!(lines[..2], ["Ash: Updated", "Cedar: Not started."]);
    home.at("Birch").is_paired = true;
    home.at("Birch").pairing = 2;
    home.comes("Birch");
    home.answers_all();
    home.waits(5 * MINUTE);
    assert!(home.at("Birch").kept.is_some());
    assert!(home.at_work().is_empty() && home.phone.run.is_none());
    assert_eq!(
        home.lines(),
        [
            "Ash: Updated",
            "Birch: 1 update",
            "Cedar: Not started.",
            "[Update all computers…]"
        ]
    );
    // What is confirmed now is a new run, and only of these two.
    home.confirms();
    assert_eq!(home.at_work(), ["Birch"]);
    let run = crate::home::stored(&home.phone).expect("it's written down");
    assert_eq!(run["computers"].as_array().map(Vec::len), Some(2));
}

/// The same while another one is still at work: that one is followed to its end, and Birch doesn't get its turn after it.
#[test]
fn a_computer_that_is_paired_again_stays_out_of_its_run() {
    for is_missing_for_a_while in [true, false] {
        let mut home = three();
        home.confirms();
        home.at("Birch").is_paired = !is_missing_for_a_while;
        home.at("Birch").pairing = 2;
        home.facts();
        home.at("Birch").is_paired = true;
        home.comes("Birch");
        home.answers_all();
        assert_eq!(home.lines()[1], "Birch: 1 update");
        assert!(home.phone.run.is_some(), "Ash is still at work");
        home.updates("Ash", Ends::Well);
        home.waits(5 * MINUTE);
        assert!(home.at_work().is_empty());
        assert_eq!(home.phone.run, None);
    }
}

/// The run hears of every answer, and the storage only of what has changed something.
#[test]
fn an_answer_that_changes_nothing_isnt_written_down() {
    let mut home = three();
    home.confirms();
    home.waits(MINUTE);
    let writes = home.phone.run_writes;
    home.waits(10 * MINUTE);
    assert_eq!(home.phone.run_writes, writes);
}

/// Something is written down, and this version of the app can't read it: perhaps a run in which a computer is at work. So no new one is offered
/// before all runs from then are over.
#[test]
fn a_run_that_cant_be_read_is_waited_for() {
    let found = |text: String| {
        let mut home = three();
        home.phone.run = Some(text);
        home.ends_and_begins(true);
        home.opens();
        assert_eq!(home.lines()[3], "-");
        home.does(OnUpdate::Opens);
        assert!(home.page().sheet.is_none());
        home
    };
    let written = |at: Millis| {
        let run = json!({"version": 99, "by": ME, "something": "new"}).to_string();
        json!({"by": ME, "at_ms": at, "run": run}).to_string()
    };
    let now = REAL + 1_000_000;
    for text in ["", "{", "[1]"].map(str::to_owned) {
        let mut home = found(text);
        // The app is opened anew in the middle of it, and doesn't begin to count again.
        home.waits(2 * HOUR);
        home.ends_and_begins(true);
        home.opens();
        assert_eq!(home.lines()[3], "-");
        home.waits(HOUR + MINUTE);
        assert_eq!(home.phone.run, None);
        assert_eq!(home.lines()[3], "[Update all computers…]");
    }
    let mut home = found(written(now - 2 * HOUR));
    assert!(home.phone.run.is_some());
    home.waits(HOUR + MINUTE);
    assert_eq!(home.phone.run, None);
    home.confirms();
    assert_eq!(home.at_work(), ["Ash"]);
}
