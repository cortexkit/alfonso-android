//! What a tap opens, and that nobody else can say it.

use phone_alerts::{Action, Target};
use serde_json::json;

use crate::support::*;
use crate::system::runs_faster;

fn ticket(action: Action) -> String {
    shown(action).ticket.unwrap().to_hex()
}

#[test]
fn each_recorded_alert_opens_what_its_text_names() {
    if runs_faster("taps::each_recorded_alert_opens_what_its_text_names") {
        return;
    }
    let studio = || computer(STUDIO);
    for sample in samples() {
        let mut phone = Phone::unpaired();
        phone.pair(STUDIO, None, &[FIRST]);
        phone.now = 1_800_000_000_000;
        let Action::Show(show) = phone.hear(&sample.outer, &sample.id, &sample.text) else {
            continue;
        };
        let part = |name: &str| sample.text[name].as_str().unwrap_or_default();
        let number = |name: &str| sample.text[name].as_u64().unwrap_or_default();
        let expected = match part("kind") {
            "delivery" | "thread_update" => Target::Question {
                computer: studio(),
                id: part("askId").into(),
            },
            "elicitation" => Target::Approval {
                computer: studio(),
                id: part("elicitationId").into(),
                round: number("round"),
            },
            "review_reply" => Target::Review {
                computer: studio(),
                id: part("reviewId").into(),
            },
            "room_mention" => Target::Room {
                computer: studio(),
                id: part("roomId").into(),
                post: number("postSeq"),
            },
            "agent_message" => Target::Message {
                computer: studio(),
                fonso: part("agentId").into(),
                chat: part("sessionId").into(),
                call: part("callKey").into(),
                event_at_ms: sample.text["eventAtMs"].as_i64().unwrap(),
                runner: part("runner").into(),
                harness: part("harness").into(),
            },
            "confirmation_waiting" => Target::Confirmation {
                computer: studio(),
                reference: part("request_ref").into(),
                expires_at: number("expires_at_ms") as i64,
            },
            "notice" => Target::Notice {
                computer: studio(),
                id: number("noticeId") as i64,
            },
            "notice_summary" => Target::Notices,
            _ => Target::Bell,
        };
        assert!(show.target.as_ref() == Some(&expected), "{}", sample.name);
        phone.restart();
        let target = phone.alerts.tap(&show.ticket.unwrap().to_hex());
        assert!(target == Some(expected), "{}", sample.name);
    }
}

/// Two computers count their notices from 1.
#[test]
fn the_same_number_on_two_computers_is_two_notices() {
    let mut phone = Phone::new();
    phone.pair(LAPTOP, None, &[SECOND]);
    let notice = json!({"kind": "notice", "noticeId": 1, "title": "Done", "eventAtMs": 5});
    let mut opens = |signer: Signer, name: &str| {
        let action = phone.get(&signed(signer, "notice", "notice-1", &notice));
        let target = phone.alerts.tap(&ticket(action));
        let its = Target::Notice {
            computer: computer(name),
            id: 1,
        };
        assert!(target == Some(its), "{name}");
    };
    opens(FIRST, STUDIO);
    opens(SECOND, LAPTOP);
}

/// The alerts of the version before this one stay on the screen over an update of the app, and their tickets say "bell".
#[test]
fn a_notice_that_an_earlier_version_has_shown_opens_the_bell() {
    let mut phone = Phone::new();
    let notice = json!({"kind": "notice", "noticeId": 7, "title": "Done", "eventAtMs": 5});
    let shown = ticket(phone.hear("notice", "notice-7", &notice));
    let file = rusqlite::Connection::open(phone.folder.file("alerts.db")).unwrap();
    let changed = file.execute("UPDATE tickets SET target = '[\"bell\"]'", []);
    assert_eq!(changed.unwrap(), 1);
    drop(file);
    phone.restart();
    assert!(phone.alerts.tap(&shown) == Some(Target::Bell));
}

#[test]
fn a_ticket_gives_the_same_target_until_its_page_opens() {
    let mut phone = Phone::new();
    let ticket = ticket(phone.hear("delivery", "a", &question("a", 5, "Which?")));
    assert_eq!(ticket.len(), 32);
    let target = phone.alerts.tap(&ticket);
    assert!(target.is_some());
    phone.restart();
    assert!(phone.alerts.tap(&ticket) == target);
    assert!(phone.alerts.tap(&ticket) == target);
    phone.alerts.was_opened(&ticket).unwrap();
    phone.alerts.was_opened(&ticket).unwrap();
    assert!(phone.alerts.tap(&ticket).is_none());
    phone.restart();
    assert!(phone.alerts.tap(&ticket).is_none());
}

#[test]
fn whatever_another_app_puts_into_a_tap_opens_nothing() {
    let mut phone = Phone::new();
    let good = ticket(phone.hear("delivery", "a", &question("a", 5, "Which?")));
    for forged in [
        "",
        "a",
        "0",
        &"0".repeat(32),
        &good[..31],
        &format!("{good}0"),
        &format!("{}é", &good[..30]),
        &format!("{} ", &good[..31]),
        "[\"question\",\"x\",\"a\"]",
        "' OR 1 = 1 --",
    ] {
        assert!(phone.alerts.tap(forged).is_none(), "{forged}");
    }
    assert!(phone.alerts.tap(&good).is_some());
}

#[test]
fn a_ticket_goes_with_its_notification() {
    let mut phone = Phone::new();
    let first = ticket(phone.hear("delivery", "a", &question("a", 5, "Which?")));
    let second = ticket(phone.hear("delivery", "a", &question("a", 6, "Which one?")));
    assert!(phone.alerts.tap(&first).is_none());
    let gone = json!({"kind": "retraction", "askId": "a", "eventAtMs": 7});
    phone.hear("retraction", "a", &gone);
    assert!(phone.alerts.tap(&second).is_none());

    // The one that is still there keeps its own until the new one is really on the screen.
    let old = ticket(phone.hear("delivery", "b", &question("b", 5, "Which?")));
    let answer = phone.ask(&message("delivery", "b", &question("b", 6, "Which one?")));
    assert!(phone.alerts.tap(&old).is_some());
    drop(answer);

    let old = ticket(phone.hear("delivery", "c", &question("c", 5, "Which?")));
    phone.now += 30 * 24 * 60 * 60 * 1_000 + 1;
    phone.hear("delivery", "d", &question("d", 5, "Which?"));
    assert!(phone.alerts.tap(&old).is_none());
}
