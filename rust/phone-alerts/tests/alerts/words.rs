//! What the person reads.

use phone_alerts::{Action, Group, Ticket};
use serde_json::{Value, json};

use crate::support::*;
use crate::system::runs_faster;

const ELSEWHERE: &str = "\nAnswer this on another device";
const ASK: &str = "Should the operator approve the launch?";

/// Name, title, text, public text and group of each recorded alert. The texts were written down from the iPhone's rules
/// and not from the output of this crate.
#[rustfmt::skip]
const EXPECTED: [(&str, &str, &str, &str, Group); 35] = [
    ("ask-delivery", "Ada", "A decision needs you", DECISION, Group::Asks),
    ("ask-delivery-question", "Alfonso", ASK, DECISION, Group::Asks),
    ("ask-delivery-question-cut", "Alfonso", "=question", DECISION, Group::Asks),
    ("ask-delivery-no-question", "Alfonso", "A decision needs you", DECISION, Group::Asks),
    ("ask-delivery-question-over-budget", "Alfonso", "A decision needs you", DECISION, Group::Asks),
    ("ask-delivery-unresolved", "Alfonso", ASK, DECISION, Group::Asks),
    ("ask-thread-update", "Ada", "On “Should the operator approve the launch?”: The launch is ready. Checks passed.", "An ask has an update", Group::Asks),
    ("elicitation-delivery", "Grace", "A decision needs you\nAnswer this on another device", DECISION, Group::Approvals),
    ("card-consent-delivery", "Grace", "Approval needed\nGrace in project CortexKit\nAnswer this on another device", DECISION, Group::Approvals),
    ("card-secret-use-delivery", "Grace", "Approve secret use\nGrace in project CortexKit\nAnswer this on another device", DECISION, Group::Approvals),
    ("card-quiet-delivery", "Grace", "Approve secret use\nGrace in project CortexKit\nAnswer this on another device", DECISION, Group::Approvals),
    ("card-sandbox-escape-worker-delivery", "Grace", "A worker of Grace asks to run a command outside its sandbox\nAnswer this on another device", DECISION, Group::Approvals),
    ("card-sandbox-escape-head-delivery", "Grace", "Grace asks to run a command outside its sandbox\nAnswer this on another device", DECISION, Group::Approvals),
    ("card-round-0-delivery", "Alfonso", SETTINGS, DECISION, Group::Approvals),
    ("card-round-1-delivery", "Alfonso", SETTINGS, DECISION, Group::Approvals),
    ("review-reply-one-note", "Ada", "Replied to your note on plan.md", NOTICE, Group::Notices),
    ("review-reply-multi-note", "Ada", "Replied to 3 notes on plan.md", NOTICE, Group::Notices),
    ("room-mention", "Host in Release planning", "Deploy window moved @operator, please confirm", MENTION, Group::Notices),
    ("room-mention-floor", "Host in Release planning", "You have the floor", MENTION, Group::Notices),
    ("room-mention-unregistered", "Host in Release planning", "Deploy window moved @operator, please confirm", MENTION, Group::Notices),
    ("scoped-delivery", "Alfonso", SETTINGS, DECISION, Group::Approvals),
    ("shared-a-delivery", "Alfonso", SETTINGS, DECISION, Group::Approvals),
    ("shared-b-delivery", "Alfonso", SETTINGS, DECISION, Group::Approvals),
    ("unscoped-delivery", "Alfonso", SETTINGS, DECISION, Group::Approvals),
    ("long-card-delivery", "Alfonso", SETTINGS, DECISION, Group::Approvals),
    ("notice_budget_2000_character_body", "agent-a", "=title and body", NOTICE, Group::Notices),
    ("notice_summary_budget_180_notices", "Alfonso", "180 notices from head-179, head-178 and others.", "You have new notices", Group::Notices),
    ("urgent_agent_notice", "Ada", "Release validation failed\nThe checkout smoke test failed. Please review the release before publishing.", NOTICE, Group::Notices),
    ("attention_summary_three_notices_two_senders", "Alfonso", "3 notices from Ada and Grace.", "You have new notices", Group::Notices),
    ("urgent_system_notice", "Alfonso", "Nightly backup failed\nThe backup disk is full. Free space before the next scheduled backup.", NOTICE, Group::Notices),
    ("attention_with_key", "head-a", "Release is blocked", NOTICE, Group::Notices),
    ("attention_without_key", "head-a", "Attention without a key", NOTICE, Group::Notices),
    ("urgent", "head-a", "Urgent without a key", NOTICE, Group::Notices),
    ("key_update_escalation", "head-a", "Needs approval now", NOTICE, Group::Notices),
    ("key_update_coalesced", "head-a", "Build needs input", NOTICE, Group::Notices),
];
/// Two more that aren't in the order of the others.
#[rustfmt::skip]
const MORE: [(&str, &str, &str, &str, Group); 2] = [
    ("attention_summary", "Alfonso", "2 notices from head-a.", "You have new notices", Group::Notices),
    ("confirmation send", "Alfonso", "A confirmation is waiting", "A confirmation is waiting", Group::Approvals),
];
const SETTINGS: &str = "Approve a settings change\nAnswer this on another device";
const DECISION: &str = "A decision needs you";
const NOTICE: &str = "You have a new notice";
const MENTION: &str = "You were mentioned in a room";

fn is_withdrawal(text: &Value) -> bool {
    matches!(text["kind"].as_str(), Some("retraction" | "ask_resolved"))
}

/// The computer's own name inside isn't known, so it can be any.
fn phone_for_samples() -> Phone {
    let mut phone = Phone::unpaired();
    phone.pair(STUDIO, None, &[FIRST]);
    phone.now = 1_800_000_000_000;
    phone
}

#[test]
fn every_recorded_alert_reads_as_on_the_iphone() {
    if runs_faster("words::every_recorded_alert_reads_as_on_the_iphone") {
        return;
    }
    let mut seen = 0;
    for sample in samples() {
        let mut phone = phone_for_samples();
        let action = phone.hear(&sample.outer, &sample.id, &sample.text);
        if is_withdrawal(&sample.text) {
            assert_eq!(
                nothing(action),
                phone_alerts::Why::NothingThere,
                "{}",
                sample.name
            );
            continue;
        }
        let show = shown(action);
        let known = EXPECTED
            .iter()
            .chain(&MORE)
            .find(|known| known.0 == sample.name);
        let (_, title, text, public_text, group) =
            known.unwrap_or_else(|| panic!("{}", sample.name));
        let part = |name: &str| sample.text[name].as_str().unwrap();
        let text = match *text {
            "=question" => part("question").to_owned(),
            "=title and body" => format!("{}\n{}", part("title"), part("body")),
            text => text.to_owned(),
        };
        assert_eq!(show.not_opened, None, "{}", sample.name);
        assert_eq!((&*show.title, show.text), (*title, text), "{}", sample.name);
        assert_eq!(
            (show.public_text, show.group),
            (*public_text, *group),
            "{}",
            sample.name
        );
        assert_eq!(show.tag, sample.id);
        assert!(show.ticket.is_some());
        assert_eq!(
            show.quiet,
            sample.name == "card-quiet-delivery",
            "{}",
            sample.name
        );
        assert_eq!(show.ends_at.is_some(), sample.name == "confirmation send");
        seen += 1;
    }
    assert_eq!(seen, EXPECTED.len() + MORE.len());
}

/// `cargo test -p phone-alerts -- --ignored --nocapture print_the_table`
#[test]
#[ignore = "prints what a person reads"]
fn print_the_table() {
    println!("| Sample | Title | Text | Locked screen | Group |\n|---|---|---|---|---|");
    for sample in samples() {
        if let Action::Show(show) =
            phone_for_samples().hear(&sample.outer, &sample.id, &sample.text)
        {
            let mut text = show.text.replace('\n', "<br>");
            if text.chars().count() > 300 {
                let kept: String = text.chars().take(120).collect();
                text = format!(
                    "{kept} [and so on, {} characters]",
                    show.text.chars().count()
                );
            }
            println!(
                "| `{}` | {} | {text} | {} | {:?} |",
                sample.name, show.title, show.public_text, show.group
            );
        }
    }
}

/// The envelopes that the computers have recorded, and not our own.
#[test]
fn the_recorded_envelopes_open_and_the_broken_ones_dont() {
    if runs_faster("words::the_recorded_envelopes_open_and_the_broken_ones_dont") {
        return;
    }
    let sealed = fixture("push-auth-v1/sealed-envelopes.json");
    for case in sealed["cases"].as_array().unwrap() {
        let name = case["plaintext_sample"].as_str().unwrap();
        let text = fixture(&name.replace(".jcs", ".json"));
        let id = text["notificationId"]
            .as_str()
            .or(text["askId"].as_str())
            .unwrap();
        let outer = if is_withdrawal(&text) {
            "retraction"
        } else {
            "delivery"
        };
        let envelope_of = |bytes: &[u8]| envelope(outer, id, &base64(bytes));
        let bytes = from_hex(case["envelope_hex"].as_str().unwrap());
        let mut phone = phone_for_samples();
        match phone.get(&envelope_of(&bytes)) {
            Action::Show(show) => assert_eq!(show.not_opened, None, "{name}"),
            action => assert_eq!(nothing(action), phone_alerts::Why::NothingThere, "{name}"),
        }
    }
    let cases = fixture("push-auth-v1/push-sealed-payload.json");
    let mut phone = phone_for_samples();
    for case in cases["cases"].as_array().unwrap() {
        let bytes = from_hex(case["envelope_hex"].as_str().unwrap());
        let id = case["name"].as_str().unwrap();
        // Even the good one names no thing that this app could show.
        let show = shown(phone.get(&envelope("notice", id, &base64(&bytes))));
        assert!(show.not_opened.is_some(), "{id}");
    }
}

/// An alert always shows something, whatever is wrong with one of its members. A withdrawal never shows anything.
#[test]
fn with_a_strange_member_a_missing_one_or_one_of_another_type_an_alert_still_shows() {
    let strange = [
        json!(-1),
        json!(1.5),
        json!("7"),
        json!(""),
        json!(true),
        json!([]),
        json!({}),
        json!("\u{1}"),
    ];
    let null = Value::Null;
    // Nothing is remembered here, so one phone is enough.
    let phone = phone_for_samples();
    for sample in samples() {
        let read = |text: &Value| {
            // Nobody can seal more than that.
            if text.to_string().len() > 2048 {
                return None;
            }
            let action = phone.ask(&message(&sample.outer, &sample.id, text)).action;
            match action {
                Action::Show(show) => {
                    assert!(!is_withdrawal(&sample.text));
                    assert!(!show.title.is_empty() && !show.text.is_empty());
                    assert!(!show.title.contains(char::is_control));
                    Some((show.title, show.text, show.public_text))
                }
                Action::Nothing(_) if is_withdrawal(&sample.text) => None,
                other => panic!("{}: {other:?}", sample.name),
            }
        };
        let whole = read(&sample.text);
        let more = with(
            &sample.text,
            json!({"a_new_member": {"askId": "x"}, "title2": "x"}),
        );
        assert!(
            read(&more).is_none_or(|read| Some(read) == whole),
            "{}",
            sample.name
        );
        for name in sample.text.as_object().unwrap().keys() {
            for value in strange.iter().chain([&null]) {
                let mut text = sample.text.clone();
                text[name] = value.clone();
                read(&text);
            }
            read(&with(&sample.text, json!({name: null})));
        }
    }
}

fn read(outer: &str, id: &str, text: &Value) -> (String, String) {
    let show = shown(phone_for_samples().hear(outer, id, text));
    (show.title, show.text)
}

fn card(more: Value) -> (String, String) {
    let text =
        json!({"kind": "elicitation", "elicitationId": "el_1", "eventAtMs": 5, "agentName": "Ada"});
    let (title, text) = read("delivery", "el_1", &with(&text, more));
    (title, text.strip_suffix(ELSEWHERE).unwrap().to_owned())
}

#[test]
fn a_locked_phone_never_says_what_a_card_would_do() {
    if runs_faster("words::a_locked_phone_never_says_what_a_card_would_do") {
        return;
    }
    let secret = "rm -rf / in acme/secret-repo";
    for (kind, expected) in [
        ("manifest_binding", "Approve a repository for Ada"),
        ("config_plan", "Approve a settings change"),
        (
            "sandbox_escape",
            "Ada asks to run a command outside its sandbox",
        ),
    ] {
        assert_eq!(
            card(json!({"cardKind": kind, "subject": secret})).1,
            expected
        );
    }
    for (kind, first) in [
        ("secret_use", "Approve secret use"),
        ("flow_install", "Approve a flow install"),
        ("consent", "Approval needed"),
        ("rich_ui", "Approve a view"),
        ("something_new", "Approval needed"),
    ] {
        let who = "Ada in project Garden";
        assert_eq!(
            card(json!({"cardKind": kind, "subject": who})).1,
            format!("{first}\n{who}")
        );
        assert_eq!(card(json!({"cardKind": kind, "subject": " \n "})).1, first);
    }
    // Without a kind, not even the subject shows: nobody knows what it's about.
    assert_eq!(card(json!({"subject": secret})).1, DECISION);
}

#[test]
fn a_card_names_who_asks_without_tricks() {
    if runs_faster("words::a_card_names_who_asks_without_tricks") {
        return;
    }
    let of = |kind: &str, name: Value| card(json!({"cardKind": kind, "agentName": name}));
    assert_eq!(
        of("manifest_binding", Value::Null),
        ("Alfonso".into(), "Approve a repository".into())
    );
    assert_eq!(
        of("manifest_binding", json!("Ada\n  Bo")).1,
        "Approve a repository for Ada Bo"
    );
    let hidden = json!("A\u{200B}d\u{E0041}a");
    let sandbox = "asks to run a command outside its sandbox";
    assert_eq!(
        of("sandbox_escape", hidden),
        ("Ada".into(), format!("Ada {sandbox}"))
    );
    assert_eq!(
        of("sandbox_escape", json!("\u{200B}")),
        ("Alfonso".into(), format!("A Fonso {sandbox}"))
    );
    let worker = json!({"cardKind": "sandbox_escape", "agentName": null, "viaWorker": true});
    assert_eq!(card(worker).1, format!("A worker {sandbox}"));
    let not_quite = json!({"cardKind": "sandbox_escape", "viaWorker": "true"});
    assert_eq!(card(not_quite).1, format!("Ada {sandbox}"));
    let long = "ß".repeat(201);
    let cut = card(json!({"cardKind": "consent", "subject": long})).1;
    assert_eq!(cut, format!("Approval needed\n{}…", "ß".repeat(199)));
}

#[test]
fn a_form_says_how_many_questions_it_has() {
    let form = json!({"kind": "delivery", "askId": "a", "eventAtMs": 5, "answerKind": "form",
        "title": "Plan the release", "questionCount": 6});
    let read = |more| read("delivery", "a", &with(&form, more)).1;
    assert_eq!(read(json!({})), "Plan the release · 6 questions");
    assert_eq!(
        read(json!({"questionCount": 1})),
        "Plan the release · 1 question"
    );
    let later = json!({"title": "Schedule the launch", "questionCount": 2, "round": 2});
    assert_eq!(read(later), "Schedule the launch · 2 new questions");
    assert_eq!(
        read(json!({"questionCount": 1, "round": 3})),
        "Plan the release · 1 new question"
    );
    assert_eq!(
        read(json!({"questionCount": 0, "question": "no"})),
        DECISION
    );
    assert_eq!(read(json!({"title": "\n"})), DECISION);
}

#[test]
fn a_clarification_needs_its_question_and_its_answer() {
    let text = json!({"kind": "thread_update", "askId": "a", "eventAtMs": 5, "question": "Which?", "excerpt": "This."});
    let read = |more| read("thread_update", "a", &with(&text, more)).1;
    assert_eq!(read(json!({})), "On “Which?”: This.");
    assert_eq!(read(json!({"question": null})), "An ask has an update");
    assert_eq!(read(json!({"excerpt": " "})), "An ask has an update");
    let long = "é".repeat(151);
    let cut = format!("On “{}…”: {}", "é".repeat(149), "é".repeat(150));
    assert_eq!(read(json!({"question": long, "excerpt": long})), cut);
}

#[test]
fn a_room_shows_its_excerpt_even_without_its_name() {
    let text = json!({"kind": "room_mention", "roomId": "r", "postSeq": 4, "eventAtMs": 5,
        "roomTitle": "Garden", "agentName": "Ada", "excerpt": "Look."});
    let read = |more| read("room_mention", "r:4", &with(&text, more));
    let both = |title: &str, text: &str| (title.to_owned(), text.to_owned());
    assert_eq!(read(json!({})), both("Ada in Garden", "Look."));
    assert_eq!(read(json!({"roomTitle": null})), both("Alfonso", "Look."));
    assert_eq!(
        read(json!({"excerpt": null})),
        both("Ada in Garden", MENTION)
    );
}

#[test]
fn a_notice_keeps_the_lines_of_its_body() {
    let text = json!({"kind": "notice", "noticeId": 5, "eventAtMs": 5, "title": "Back\nup",
        "body": "One.\r\n\u{202E}Two.\u{7}\n", "sender": {"kind": "agent", "id": "ada", "name": "Ada"}});
    let read = |more| read("notice", "notice-5", &with(&text, more));
    let both = |title: &str, text: &str| (title.to_owned(), text.to_owned());
    assert_eq!(read(json!({})), both("Ada", "Backup\nOne.\nTwo."));
    assert_eq!(read(json!({"body": null})), both("Ada", "Backup"));
    assert_eq!(read(json!({"title": null})), both("Alfonso", NOTICE));
    assert_eq!(read(json!({"sender": null})), both("Alfonso", NOTICE));
}

#[test]
fn a_summary_never_says_that_its_names_are_all() {
    let read = |count: u64, names: &[&str]| {
        let text = json!({"kind": "notice_summary", "noticeIds": [], "eventAtMs": 5, "count": count, "senderNames": names});
        read("notice_summary", "notice-summary", &text).1
    };
    assert_eq!(read(1, &["Ada"]), "1 notice from Ada.");
    assert_eq!(read(3, &[]), "3 notices.");
    assert_eq!(read(3, &["Ada", " ", "Bo"]), "3 notices from Ada and Bo.");
    assert_eq!(
        read(3, &["Ada", "Bo", "Cy"]),
        "3 notices from Ada, Bo and others."
    );
    assert_eq!(read(0, &[]), "You have new notices");
}

fn fonso_message(more: Value) -> Value {
    let text = json!({"kind": "agent_message", "eventAtMs": 5, "agentId": "ada", "callKey": "c", "sessionId": "s",
        "runner": "broca", "harness": "broca", "excerpt": "**Done**, see [the plan](https://example.com).",
        "level": "attention", "sender": {"kind": "agent", "id": "ada", "name": "Ada"}});
    with(&text, more)
}

#[test]
fn a_message_has_no_marks_and_no_other_senders_name() {
    // `printf 'broca\nc' | shasum -a 256`
    let id = "m:90b3143fc36080027afe9f269bfa5eb0";
    let get = |more| shown(phone_for_samples().hear("notice", id, &fonso_message(more)));
    let show = get(json!({}));
    assert_eq!((&*show.title, &*show.text), ("Ada", "Done, see the plan."));
    assert_eq!(show.fonso.unwrap().as_str(), "ada");
    // An automation speaks for its Fonso.
    let flow = json!({"sender": {"kind": "flow", "id": "f", "name": "Nightly", "subject": "ada"}});
    let show = get(flow);
    assert_eq!(
        (&*show.title, show.fonso.unwrap().as_str()),
        ("Nightly", "ada")
    );
    let other = get(json!({"sender": {"kind": "agent", "id": "bo", "name": "Bo"}}));
    assert_eq!((&*other.title, &*other.text), ("Alfonso", NOTICE));
    // The computer has no id of its own yet. Nothing in these samples needs one.
    assert_eq!(get(json!({"level": null})).title, "Ada");
}

#[test]
fn a_fonsos_id_that_is_too_long_is_none() {
    let text = question("a", 5, "Which?");
    let of = |id: &str| {
        shown(phone_for_samples().hear("delivery", "a", &with(&text, json!({"agentId": id})))).fonso
    };
    assert_eq!(of(&"a".repeat(64)).unwrap().as_str().len(), 64);
    assert_eq!(of(&"a".repeat(65)), None);
    assert_eq!(of(""), None);
}

#[test]
fn a_debug_text_has_no_word_of_anybody() {
    let phone = phone_for_samples();
    let text = with(
        &question("ask_secret", 5, "Which secret?"),
        json!({"agentName": "Secretary", "agentId": "secret-7"}),
    );
    let sent = message("delivery", "ask_secret", &text);
    let answer = phone.ask(&sent);
    let ticket = shown(answer.action.clone())
        .ticket
        .map(Ticket::to_hex)
        .unwrap();
    let mut said = format!("{answer:?} {sent:?} {:?}", phone.alerts);
    said += &format!("{:?}", phone.alerts.tap(&ticket).unwrap());
    assert!(
        !said.to_lowercase().contains("secret") && !said.contains(&ticket),
        "{said}"
    );
}
