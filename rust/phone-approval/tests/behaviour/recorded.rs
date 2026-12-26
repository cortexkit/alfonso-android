//! The cards and answers that the real service has recorded.

use phone_approval::{
    By, CardText, Command, End, Ending, Event, Fact, Fonso, Gone, Kind, Labeled, Offer,
    OnlyDecline, Outcome, Page, Place, Silence, State, Target, Tool, What, Who, Without,
};
use serde_json::{Value, json};

use crate::support::{
    OTHER, OWN, Phone, SECOND, answer_of, bytes, check_of, id, names, own_fonso, sample,
    sample_card, with,
};

fn text(text: &str) -> CardText {
    CardText(text.to_owned())
}

fn fact(label: &str, value: &str) -> Fact {
    Fact {
        label: text(label),
        value: text(value),
    }
}

fn offer(id: &str, label: &str, allows: bool) -> Offer {
    Offer {
        id: id.to_owned(),
        label: text(label),
        detail: None,
        allows,
        is_dangerous: false,
        takes_two_taps: false,
        is_armed: false,
        needs_check: false,
        then_a_tap_is_enough: false,
        signs: None,
        pale: None,
        is_ready: true,
        waits_for_the_end: false,
    }
}

/// The page of a card that was opened from an alert and read once.
fn page(card: &Value) -> Page {
    Phone::with(card).page()
}

/// A page with nothing but this, to compare a whole one with.
fn bare(page: &Page, who: Who, what: What, options: Vec<Offer>) -> Page {
    Page {
        id: page.id.clone(),
        version: page.version,
        choices: page.choices,
        state: State::Open { without: None },
        place: Place::On("studio".to_owned()),
        who: Some(who),
        what: Some(what.into()),
        end: End::Never,
        continue_until: None,
        silence: Silence::NotSaid,
        sections: Vec::new(),
        ticks_allow: None,
        text: None,
        programs: None,
        options,
        only_decline: None,
        signed: None,
        line: None,
    }
}

fn what(kind: Kind, title: &str, prompt: &str) -> What {
    What {
        kind,
        title: Some(text(title)),
        prompt: Some(text(prompt)),
        target: None,
        command: None,
        tool: None,
        note: None,
        facts: Vec::new(),
        explanation: None,
        changes: None,
        preview: None,
        source: None,
        dry_run: None,
        has_sign_in: false,
    }
}

#[test]
fn a_permission_that_a_fonso_has_passed_on() {
    let page = page(&sample_card(
        "tool-permission-v1.1/phone-get-escalated-reply.json",
        "",
    ));
    let who = Who::Worker {
        // The computer has only the id for a name, and that isn't one.
        of: Fonso {
            id: "agent".to_owned(),
            name: None,
            needs_id: true,
        },
        title: None,
    };
    let what = What {
        tool: Some(Tool {
            command: None,
            paths: vec![text("/tmp/file")],
            covers: Some(text("/tmp/file")),
        }),
        note: Some(text("Please decide")),
        facts: vec![
            fact("Action", "Reads files"),
            fact("Paths", "/tmp/file"),
            fact("Reason", "Inspect file"),
            fact("Fonso's note", "Please decide"),
        ],
        ..what(
            Kind::ToolPermission,
            "Worker permission",
            "A Fonso wants to read 1 path: /tmp/file",
        )
    };
    let options = vec![
        offer("allow_once", "Allow once", true),
        offer("allow_scope", "Allow for this task", true),
        offer("deny", "Don't allow", false),
    ];
    let expected = Page {
        silence: Silence::Option(text("Don't allow")),
        ..bare(&page, who, what, options)
    };
    assert_eq!(page, expected);
}

#[test]
fn a_command_outside_the_sandbox() {
    let card = sample("sandbox-escape-v1/cases.json")["phone-get"]["reply"]["result"].clone();
    let page = page(&card);
    let who = Who::Worker {
        of: Fonso {
            id: "agent-lark".to_owned(),
            name: Some("Lark".to_owned()),
            needs_id: false,
        },
        title: None,
    };
    let what = What {
        target: Some(Target {
            kind: "sandbox_escape".to_owned(),
            label: text("Shell command"),
            id: None,
        }),
        command: Some(Command {
            text: text("  printf '%s\\n' 'Garden inventory'\n\tprintf '%s\\n' 'End of example'  "),
            folder: text("/example/orchard"),
            shell: text("/example/bin/sh"),
            level: "standard".to_owned(),
            keeps_running: true,
            reason: text("Show the inventory report in the example folder."),
        }),
        ..what(
            Kind::SandboxEscape,
            "Run one command outside the sandbox?",
            "Runs outside the standard sandbox, with full access to your logins and files.",
        )
    };
    let expected = Page {
        // Ten minutes from the moment it was read.
        end: End::At(5_000_000 + 600_000),
        silence: Silence::Option(text("Don't run")),
        ..bare(
            &page,
            who,
            what,
            vec![
                offer("run_once", "Run once", true),
                offer("decline", "Don't run", false),
            ],
        )
    };
    assert_eq!(page, expected);
}

#[test]
fn an_ordinary_request_with_a_preview() {
    let mut card = sample_card("consent-phone-v1/browser-get-pending.json", "");
    card.as_object_mut().unwrap().remove("expiresAtMs");
    let page = page(&card);
    let who = Who::Fonso(Fonso {
        id: "agent-alf".to_owned(),
        name: Some("ALF".to_owned()),
        // The phone doesn't know this one, so the name is only the computer's word.
        needs_id: true,
    });
    let what = What {
        target: Some(Target {
            kind: "browser".to_owned(),
            label: text("docs.example.org"),
            id: None,
        }),
        facts: vec![
            fact("Origin", "https://docs.example.org"),
            fact("Action", "Read page"),
        ],
        preview: Some(Labeled {
            label: text("Page preview"),
            text: text("Documentation index"),
        }),
        ..what(
            Kind::Consent,
            "Allow browser access",
            "Allow reading this documentation page?",
        )
    };
    let options = vec![
        offer("allow_once", "Allow once", true),
        offer("deny", "Not now", false),
    ];
    let expected = Page {
        silence: Silence::Option(text("Not now")),
        ..bare(&page, who, what, options)
    };
    assert_eq!(page, expected);
}

#[test]
fn a_card_that_only_informs() {
    let page = page(&sample_card(
        "tool-permission-v1.1/phone-macos-reply.json",
        "",
    ));
    let who = Who::Fonso(Fonso {
        id: "agent".to_owned(),
        name: None,
        needs_id: true,
    });
    let what = What {
        facts: vec![
            fact("Folder", "/protected"),
            fact(
                "Reason",
                "Open System Settings, Privacy & Security, Files and Folders",
            ),
        ],
        ..what(
            Kind::MacosPermission,
            "macOS permission",
            "Terminal needs macOS permission to access /protected",
        )
    };
    let expected = Page {
        state: State::Open {
            without: Some(Without::OnlyInforms),
        },
        ..bare(&page, who, what, Vec::new())
    };
    assert_eq!(page, expected);
}

/// The card on which each of the samples below is opened: long before its end.
fn opened(path: &str, pointer: &str) -> Phone {
    let mut card = sample_card(path, pointer);
    // The samples are from 1970 and from 2027. What counts here is that they are open.
    if card["expiresAtMs"].is_number() {
        card["expiresAtMs"] = json!(1_900_000_000_000_i64);
    }
    Phone::with(&card)
}

#[test]
fn who_asks() {
    let fonso = |id: &str, name: &str| Fonso {
        id: id.to_owned(),
        name: Some(name.to_owned()),
        // The phone of these tests knows only this one.
        needs_id: id != "agent-lark",
    };
    let program = |name| Who::Program(text(name));
    let rows = [
        (
            "sandbox-escape-worker-title-v1/operator-get.json",
            "/reply/result",
            Who::Worker {
                of: fonso("agent-lark", "Lark"),
                title: Some(text("Restore the index")),
            },
        ),
        (
            "tool-permission-v1.1/named-head-phone-get-reply.json",
            "",
            Who::Fonso(fonso("agent-example", "Navigator")),
        ),
        // Both ids are empty.
        (
            "session-cards-v1/access-phone-get-reply.json",
            "",
            Who::QuickSession { project: None },
        ),
        (
            "session-cards-v1/sandbox-phone-get-reply.json",
            "",
            Who::QuickSession { project: None },
        ),
        (
            "consent-requester-astrocyte-v1/alfonso-limit-paired-get-reply.json",
            "",
            program("Spending Tracker"),
        ),
        // `direct` has no name.
        (
            "answer-any-device-v1/phone-get-reply.json",
            "",
            Who::NotNamed,
        ),
    ];
    for (path, pointer, who) in rows {
        assert_eq!(opened(path, pointer).page().who, Some(who), "{path}");
    }
}

/// The label beside an id comes from the computer that has sent the card, and somebody can have taken it over.
#[test]
fn a_fonso_that_asks_is_named_by_this_phone_or_with_its_id() {
    let mut card = sample_card("tool-permission-v1.1/named-head-phone-get-reply.json", "");
    let who = |card: &Value, fonsos: &[(&str, &str)]| {
        let mut phone = Phone::with(card);
        let mut names = names();
        let own = fonsos.iter().map(|(id, name)| own_fonso(id, name));
        names.computers.own_fonsos = own.collect();
        phone.does(Event::Names(names));
        match phone.page().who {
            Some(Who::Fonso(fonso) | Who::Worker { of: fonso, .. }) => fonso,
            other => panic!("{other:?}"),
        }
    };
    let of = |name: &str, needs_id: bool| Fonso {
        id: "agent-example".to_owned(),
        name: Some(name.to_owned()),
        needs_id,
    };
    let maple = ("agent-example", "Maple");
    for by_worker in [false, true] {
        // The computer says "Navigator".
        assert_eq!(who(&card, &[maple]), of("Maple", false), "{by_worker}");
        assert_eq!(who(&card, &[]), of("Navigator", true));
        // It's called like one that this phone knows, and isn't that one.
        assert_eq!(
            who(&card, &[("agent-other", "Navigator")]),
            of("Navigator", true)
        );
        // Two of the same name don't say which one it is.
        assert_eq!(
            who(&card, &[maple, ("agent-other", "Maple")]),
            of("Maple", true)
        );
        card["subject"]["agentId"] = json!("worker-1");
    }
}

/// Automations files these cards itself, so only its own part of the card can name the Fonso that has written the automation.
#[test]
fn who_has_written_an_automation_asks() {
    let mut card = sample_card("consent-phone-v1/flow-install-get-pending.json", "");
    let author = |file: &str| {
        let filing = sample(&format!("basal-flow-install-cards-v1.10/{file}.json"));
        filing["params"]["flow_install"]["author"].clone()
    };
    let wren = Fonso {
        id: "ag_vector_sample".to_owned(),
        name: Some("Wren".to_owned()),
        needs_id: false,
    };
    let program = Who::Program(text("Agent Coordination"));
    let who = |card: &Value, knows: bool| {
        let mut phone = Phone::with(card);
        let mut names = names();
        if knows {
            let known = own_fonso("ag_vector_sample", "Wren");
            names.computers.own_fonsos.push(known);
        }
        phone.does(Event::Names(names));
        phone.page().who
    };
    assert_eq!(who(&card, true), Some(program.clone()), "an older computer");

    card["flowInstall"]["author"] = author("agent");
    assert_eq!(who(&card, true), Some(Who::Fonso(wren.clone())));
    assert_eq!(who(&card, false), Some(program.clone()), "never an id");

    // The card's own subject says who asked. The author is no proof of it.
    let mut other = card.clone();
    other["subject"] =
        json!({"agentId": "agent-lark", "headAgentId": "agent-lark", "label": "Lark"});
    assert!(matches!(who(&other, true), Some(Who::Fonso(fonso)) if fonso.id == "agent-lark"));

    card["flowInstall"]["author"] = author("local");
    assert_eq!(who(&card, true), Some(program.clone()));
    card["flowInstall"]["author"] = json!({"agent_id": 7});
    assert_eq!(who(&card, true), Some(program.clone()));
    // Only an automation has an author.
    card["flowInstall"]["author"] = author("agent");
    card["kind"] = json!("consent");
    assert_eq!(who(&card, true), Some(program));
}

#[test]
fn what_is_offered() {
    // Each option with what it needs: `!` a check, `!!` two taps.
    let of = |phone: &Phone| -> Vec<String> {
        (phone.page().options.iter())
            .map(|offer| {
                let check = if offer.needs_check { "!" } else { "" };
                let taps = if offer.is_dangerous { "!!" } else { "" };
                format!("{}{check}{taps}", offer.id)
            })
            .collect()
    };
    let rows: [(&str, &str, &[&str], Option<OnlyDecline>); 11] = [
        (
            "danger-option-group-v1/get-declared.json",
            "/reply",
            &[
                "app_30m",
                "app_always",
                "deny",
                "computer_30m!!",
                "computer_always!!",
            ],
            None,
        ),
        (
            "danger-option-group-v1/get-undeclared.json",
            "/reply",
            &["app_30m", "app_always", "deny"],
            None,
        ),
        (
            "answer-any-device-v1/phone-get-reply.json",
            "",
            &["allow_once!", "deny"],
            None,
        ),
        (
            "sandbox-escape-v1/always.json",
            "/get-with-feature/reply/result",
            &["run_once", "always_programs!!", "decline"],
            None,
        ),
        (
            "session-cards-v1/access-phone-get-reply.json",
            "",
            &["allow_once", "deny"],
            None,
        ),
        // Its amounts are in the prompt and the facts, and `scope` is the asker's own data.
        (
            "consent-requester-astrocyte-media-v1.3/allowance-exhausted-phone-get-reply.json",
            "",
            &["allow_once!", "deny"],
            None,
        ),
        (
            "consent-requester-astrocyte-media-v1.3/rule-ask-phone-get-reply.json",
            "",
            &["allow_once", "deny"],
            None,
        ),
        // It has a text to read first.
        (
            "option-presence-v1/phone.json",
            "/get/reply/result",
            &["approve", "always_exact!", "deny"],
            None,
        ),
        (
            "consent-phone-v1/flow-decision-get-pending.json",
            "",
            &["deny"],
            Some(OnlyDecline::UnknownKind),
        ),
        (
            "consent-card-text-v1/flow-install-phone-get.json",
            "",
            &["allow_once", "deny"],
            None,
        ),
        (
            "consent-phone-v1/package-get-pending.json",
            "",
            &["deny"],
            Some(OnlyDecline::UnknownKind),
        ),
    ];
    for (path, pointer, options, only_decline) in rows {
        let phone = opened(path, pointer);
        assert_eq!(of(&phone), options, "{path}");
        assert_eq!(phone.page().only_decline, only_decline, "{path}");
    }
}

/// The paths on a card are those of the person's computer, and that can be one with Windows. They're shown letter for letter, and
/// nobody here asks how a path has to look.
#[test]
fn a_path_of_a_windows_computer_is_shown_as_it_is() {
    for file in ["tool-read", "tool-write", "tool-exec"] {
        let path = format!("windows-paths-v1/{file}.json");
        let card = sample(&path)["phone"]["get"]["reply"]["result"].clone();
        let page = page(&card);
        let filed = card["paths"].as_array().unwrap().iter();
        let filed: Vec<_> = filed.map(|path| text(path.as_str().unwrap())).collect();
        let what = page.what.expect(file);
        assert_eq!(what.tool.as_ref().expect(file).paths, filed, "{file}");
        assert_eq!(page.only_decline, None, "{file}");
    }
    let path = "windows-paths-v1/sandbox-escape.json";
    let card = sample(path)["phone"]["get"]["reply"]["result"].clone();
    let page = page(&card);
    let what = page.what.expect("it can be read");
    let command = what.command.as_ref().expect("it says what would run");
    assert_eq!(command.folder, text(r"C:\Users\zoe\garden"));
    assert_eq!(command.shell, text(r"C:\Program Files\Git\bin\bash.exe"));
    assert_eq!(page.only_decline, None);
}

#[test]
fn where_it_counts_and_what_silence_does() {
    let path = "consent-card-applies-to-v1/operator-get-reply.json";
    let place = opened(path, "").page().place;
    let everywhere = Place::EveryComputer {
        asked_on: "studio".to_owned(),
    };
    assert_eq!(place, everywhere);

    let path = "consent-card-no-answer-v1/operator-get-reply.json";
    let words = "The flow stays disabled and keeps checking the grant in the background.";
    assert_eq!(opened(path, "").page().silence, Silence::Words(text(words)));
}

#[test]
fn how_it_ended() {
    let answered = |by| (Ending::Allowed(Some(text("Allow once"))), by, None);
    let rows = [
        (
            "answer-any-device-v1/phone-answer-reply.json",
            "/result/elicitation",
            answered(By::ThisPhone),
        ),
        (
            "answer-any-device-v1/desktop-answer-reply.json",
            "/result/elicitation",
            answered(By::AnotherDevice),
        ),
        // A permission card doesn't name the device.
        (
            "tool-permission-v1.1/access-escalated-phone-get-after-answer-reply.json",
            "",
            answered(By::Somebody),
        ),
        (
            "tool-permission-v1.1/access-escalated-phone-get-after-head-deny-reply.json",
            "",
            (Ending::Declined(None), By::Fonso, None),
        ),
        (
            "tool-permission-v1.1/access-escalated-phone-get-after-worker-withdraw-reply.json",
            "",
            (Ending::Withdrawn, By::Nobody, None),
        ),
        (
            "consent-phone-v1/package-get-expired.json",
            "",
            (Ending::Expired, By::Nobody, None),
        ),
        (
            "consent-phone-v1/package-get-withdrawn.json",
            "",
            (Ending::Withdrawn, By::Nobody, None),
        ),
        (
            "consent-phone-settled-v1/answered-after-ack-executed-phone-get.json",
            "",
            (
                Ending::Allowed(Some(text("Approve"))),
                By::Somebody,
                Some(Outcome::Done),
            ),
        ),
        (
            "consent-no-expiry-v1/execution-reason-phone-get-reply.json",
            "",
            (
                Ending::Allowed(Some(text("Allow once"))),
                By::Somebody,
                Some(Outcome::NotDone(Some("session_ended".to_owned()))),
            ),
        ),
    ];
    for (path, pointer, (how, by, outcome)) in rows {
        let card = sample_card(path, pointer);
        let State::Settled(settled) = page(&card).state else {
            panic!("{path} has ended");
        };
        assert_eq!(
            (settled.how, settled.by, settled.outcome),
            (how, by, outcome),
            "{path}"
        );
        assert_eq!(settled.at, card["answeredAtMs"].as_i64(), "{path}");
    }
}

#[test]
fn a_card_that_is_no_longer_kept() {
    let mut phone = Phone::new();
    let number = phone.opens(None, "el_1");
    let refusal = sample("consent-phone-settled-v1/pruned-after-ack-phone-get.json");
    let code = refusal["code"].as_str().unwrap().to_owned();
    let end = phone_approval::Reading::Refused(code, phone.age());
    phone.does(phone_approval::Event::Read(number, end));
    assert_eq!(phone.state(), State::Gone(Gone::NotThere));
}

/// The whole way of the recorded answers: the card, the tap, what goes out, and what came back.
#[test]
fn recorded_ways() {
    let media = "consent-requester-astrocyte-media-v1.3";
    let ways = [
        (
            sample_card("answer-any-device-v1/phone-get-reply.json", ""),
            sample("answer-any-device-v1/phone-answer-request.json")["params"].clone(),
            sample("answer-any-device-v1/phone-answer-reply.json"),
        ),
        (
            sample("sandbox-escape-v1/cases.json")["phone-get"]["reply"]["result"].clone(),
            sample("sandbox-escape-v1/cases.json")["run-once"]["params"].clone(),
            sample("sandbox-escape-v1/cases.json")["run-once"]["reply"].clone(),
        ),
        (
            sample("danger-option-group-v1/get-declared.json")["reply"].clone(),
            sample("danger-option-group-v1/answer-danger-declared.json")["request"].clone(),
            json!({"result": sample("danger-option-group-v1/answer-danger-declared.json")["reply"]}),
        ),
        (
            sample_card(
                &format!("{media}/allowance-exhausted-phone-get-reply.json"),
                "",
            ),
            sample(&format!(
                "{media}/allowance-exhausted-phone-answer-request.json"
            ))["params"]
                .clone(),
            sample(&format!(
                "{media}/allowance-exhausted-phone-answer-reply.json"
            )),
        ),
        (
            sample_card(&format!("{media}/rule-ask-phone-get-reply.json"), ""),
            sample(&format!("{media}/rule-ask-phone-answer-request.json"))["params"].clone(),
            sample(&format!("{media}/rule-ask-phone-answer-reply.json")),
        ),
    ];
    for (mut card, mut request, reply) in ways {
        // Without an end, so that the phone's clock has no say here.
        if card["kind"] == "sandbox_escape" {
            card["expiresAtMs"] = json!(1_900_000_000_000_i64);
        } else {
            card.as_object_mut().unwrap().remove("expiresAtMs");
        }
        let option = request["choiceId"].as_str().unwrap().to_owned();
        let mut phone = Phone::with(&card);
        let mut actions = phone.taps(&option);
        if phone.page().options.iter().any(|offer| offer.is_armed) {
            assert_eq!(actions, []);
            phone.waits(SECOND);
            actions = phone.taps(&option);
        }
        if let Some(check) = check_of(&actions) {
            actions = phone.is_checked(check, phone_approval::Checked::Verified);
        }
        let (number, params) = answer_of(&actions).expect("it goes out");
        // The same but for the list of what this version can show, which is always whole.
        request["clientFeatures"] = json!(phone_approval::CLIENT_FEATURES);
        assert_eq!(params, request);

        phone.is_answered(number, bytes(&reply));
        let State::Settled(settled) = phone.state() else {
            panic!("{option} has settled it: {:?}", phone.state());
        };
        assert!(
            matches!(settled.how, Ending::Allowed(Some(_))),
            "{settled:?}"
        );
        // In every one of them the answer names its device or was the one that the computer recorded just then.
        let device = reply["result"]["elicitation"]["answeredDevice"].as_str();
        let by = if device.is_none_or(|device| device == OWN) {
            By::ThisPhone
        } else {
            By::AnotherDevice
        };
        assert_eq!(settled.by, by, "{option}");
    }
}

#[test]
fn choices_go_out_as_recorded() {
    let cases = sample("consent-card-picks-v2/cases.json");
    let first = &cases["phone_pending"]["reply"]["body"]["result"]["records"][0];
    let settled = &cases["phone_approved"]["reply"]["body"]["result"]["elicitation"];
    let stale = &cases["answer_refusals"]["stale-digest"]["reply"]["body"];

    let mut phone = Phone::with(first);
    assert!(
        !phone.offer("approve").is_ready,
        "nothing is chosen in advance"
    );
    phone.picks("calendars", "orchard", true);
    phone.picks("calendars", "volunteers", true);
    let check = check_of(&phone.taps("approve")).expect("this card wants a check");
    let sent = phone.is_checked(check, phone_approval::Checked::Verified);
    let (number, params) = answer_of(&sent).expect("it goes out");
    assert_eq!(params["picksDigest"], first["picksDigest"]);
    let chosen = json!({"calendars": ["orchard", "volunteers"], "chats": []});
    assert_eq!(params["selections"], chosen);

    // The things have changed meanwhile. What still exists stays chosen.
    phone.is_answered(number, bytes(stale));
    assert_eq!(phone.page().line, Some(phone_approval::Line::Changed));
    assert_eq!(phone.page().sections[0].chosen, ["volunteers"]);
    phone.waits(SECOND);
    phone.picks("calendars", "greenhouse", true);
    let check = check_of(&phone.taps("approve")).expect("this card wants a check");
    let sent = phone.is_checked(check, phone_approval::Checked::Verified);
    let (number, params) = answer_of(&sent).expect("it goes out");
    let mut recorded = cases["phone_approved"]["params"].clone();
    recorded["clientFeatures"] = json!(phone_approval::CLIENT_FEATURES);
    // The service takes them in any order, and here they have the card's.
    recorded["selections"]["calendars"] = json!(["greenhouse", "volunteers"]);
    assert_eq!(params, recorded);

    // The recorded phone has another fingerprint than this one.
    let mut settled = settled.clone();
    settled["answeredDevice"] = json!(OWN);
    settled["selections"] = params["selections"].clone();
    phone.is_answered(number, crate::support::yes(&settled));
    let State::Settled(settled) = phone.state() else {
        panic!("it has ended");
    };
    assert_eq!(settled.by, By::ThisPhone);
    assert_ne!(OWN, OTHER);
}

/// Every recorded refusal of an answer with choices leaves the card open, and says what is wrong.
#[test]
fn recorded_refusals_of_choices() {
    use phone_approval::Line;
    let cases = sample("consent-card-picks-v2/cases.json");
    let refusals = cases["answer_refusals"].as_object().unwrap();
    assert_eq!(refusals.len(), 9);
    let refusals = refusals
        .iter()
        .flat_map(|refusal| [(refusal, false), (refusal, true)]);
    for ((name, refusal), is_error) in refusals {
        let result = &refusal["reply"]["body"]["result"];
        let card = &result["elicitation"];
        let mut phone = Phone::with(card);
        phone.picks("calendars", "greenhouse", true);
        let check = check_of(&phone.taps("approve")).unwrap();
        let sent = phone.is_checked(check, phone_approval::Checked::Verified);
        let (number, _) = answer_of(&sent).unwrap();
        if is_error {
            // The same refusal of the call itself: a code, a message, and no card.
            let message = result.get("message").map(Value::to_string);
            let code = result["code"].as_str().unwrap().to_owned();
            let message = message.unwrap_or_default();
            let end = phone_approval::Answered::Refused { code, message };
            phone.does(phone_approval::Event::Answered(number, end));
            assert_eq!(phone.state(), State::Looking, "{name}");
            phone.reads(card);
        } else {
            phone.is_answered(number, bytes(&refusal["reply"]["body"]));
        }
        let line = match name.as_str() {
            "stale-digest" => Line::Changed,
            "duplicate-id" | "too-few-picks" | "unknown-id" => Line::WrongChoices {
                section: "calendars".to_owned(),
            },
            // It names a section that the card doesn't have.
            "extra-section" => Line::NotAnswered,
            // The check was done, so it's the phone that isn't accepted.
            "development-phone" | "missing-phone-mark" => Line::PhoneNotAccepted,
            "decline-with-picks" | "missing-selections" => Line::NotOffered,
            other => panic!("{other} has no line yet"),
        };
        assert_eq!(phone.page().line, Some(line), "{name}");
        assert_eq!(phone.state(), State::Open { without: None }, "{name}");
    }
}

#[test]
fn recorded_refusals_of_other_answers() {
    use phone_approval::{Answered, Event, Line};
    let sandbox = sample("sandbox-escape-v1/cases.json");
    let error = |case: &str| {
        sandbox[case]["reply"]["error"]["code"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let open = State::Open { without: None };
    for (code, state, line) in [
        (error("answer-at-expiry"), State::Over, None),
        (
            error("desktop-answer-refused"),
            open.clone(),
            Some(Line::PhoneNotAccepted),
        ),
        (
            error("head-answer-refused"),
            open.clone(),
            Some(Line::PhoneNotAccepted),
        ),
        (
            error("unverified-run-once-refused"),
            open,
            Some(Line::PhoneNotAccepted),
        ),
    ] {
        let mut phone = Phone::with(&sandbox["phone-get"]["reply"]["result"]);
        let (number, _) = answer_of(&phone.taps("run_once")).unwrap();
        phone.does(Event::Answered(
            number,
            Answered::Refused {
                code: code.clone(),
                message: String::new(),
            },
        ));
        assert_eq!((phone.state(), phone.page().line), (state, line), "{code}");
    }

    // A reply that is a refusal, with the card beside it or without.
    let quick = sample_card("session-cards-v1/access-phone-get-reply.json", "");
    for (path, state, line) in [
        (
            "session-cards-v1/access-answer-lasting-reply.json",
            State::Open { without: None },
            Some(Line::NotOffered),
        ),
        (
            "tool-permission-v1.1/phone-head-leg-reply.json",
            State::Gone(Gone::FonsoDecides),
            None,
        ),
        (
            "consent-phone-v1/answer-not-found.json",
            State::Gone(Gone::NotThere),
            None,
        ),
    ] {
        let mut phone = Phone::with(&quick);
        let (number, _) = answer_of(&phone.taps("allow_once")).unwrap();
        phone.is_answered(number, bytes(&sample(path)));
        assert_eq!((phone.state(), phone.page().line), (state, line), "{path}");
    }
}

/// A quick session that works in a project says so. Every other label without a Fonso can be the raw id of a program.
#[test]
fn a_quick_session_has_its_project() {
    let recorded = sample_card("session-cards-v1/sandbox-phone-get-reply.json", "");
    let asks = |label: &str| {
        let card = with(recorded.clone(), |card| {
            card["subject"]["label"] = json!(label)
        });
        page(&card).who.unwrap()
    };
    let project = Some(text("Garden"));
    assert_eq!(
        asks("Quick session in project Garden"),
        Who::QuickSession { project }
    );
    let program = Who::Program(text("Agent Foundational Toolkit"));
    for raw in ["reserved:aft", "Quick sessions", "in project Garden", ""] {
        assert_eq!(asks(raw), program, "{raw}");
    }
}

/// The name of a plugin's package comes along, for its picture. A broken one takes nothing else away.
#[test]
fn a_target_has_the_name_of_its_package() {
    let recorded = sample("phone-ordinary-cards-v1/target-id.json");
    let mut cards = recorded["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|step| step["route"] == "phone" && step["request"]["method"] == "consent.get");
    let mut target = |id: Option<Value>| {
        let mut card = cards.next().unwrap()["reply"]["result"].clone();
        if let Some(id) = id {
            card["target"]["id"] = id;
        }
        page(&card).what.unwrap().target.clone().unwrap()
    };
    let mail = |id: Option<&str>| Target {
        kind: "app".to_owned(),
        label: text("Mail"),
        id: id.map(str::to_owned),
    };
    assert_eq!(target(Some(json!(7))), mail(None));
    assert_eq!(target(None), mail(Some("@example/plugin-mail")));
}

/// Every card in every sample, whatever it's about: each text that says something is on the page, letter for letter.
#[test]
fn nothing_is_lost() {
    fn cards<'a>(value: &'a Value, found: &mut Vec<&'a Value>) {
        match value {
            Value::Object(members)
                if members.contains_key("elicitationId") && members.contains_key("state") =>
            {
                found.push(value);
            }
            Value::Object(members) => members.values().for_each(|value| cards(value, found)),
            Value::Array(values) => values.iter().for_each(|value| cards(value, found)),
            _ => {}
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let mut seen = 0;
    for folder in std::fs::read_dir(root).unwrap().map(Result::unwrap) {
        if !folder.path().is_dir() {
            continue;
        }
        for file in std::fs::read_dir(folder.path())
            .unwrap()
            .map(Result::unwrap)
        {
            let name = format!(
                "{}/{}",
                folder.file_name().to_string_lossy(),
                file.file_name().to_string_lossy()
            );
            if !name.ends_with(".json") {
                continue;
            }
            let sample = sample(&name);
            let mut found = Vec::new();
            cards(&sample, &mut found);
            // None of the words beside what is signed gets to the page of changed settings.
            for card in found
                .into_iter()
                .filter(|card| card["kind"] != "config_plan")
            {
                seen += 1;
                let mut phone = Phone::new();
                let number = phone.opens(None, id(card));
                assert_eq!(Some(number), phone.reading);
                phone.reads(card);
                let page = phone.page();
                assert_ne!(page.state, State::Unreadable, "{name}");
                assert!(
                    phone.approval.unknown().is_empty() || card["kind"] != "consent",
                    "{name}: {:?}",
                    phone.approval.unknown()
                );
                let shown = format!("{:?}", page.what);
                let mut texts = vec![
                    &card["title"],
                    &card["prompt"],
                    &card["target"]["label"],
                    &card["escalationNote"],
                ];
                for fact in card["facts"].as_array().unwrap() {
                    texts.extend([&fact["label"], &fact["value"]]);
                }
                for part in ["preview", "explanation", "changes"] {
                    texts.extend([&card[part]["label"], &card[part]["text"]]);
                }
                for member in ["command", "cwd", "shell", "reason"] {
                    texts.push(&card["sandboxEscape"][member]);
                }
                for text in texts.into_iter().filter_map(Value::as_str) {
                    assert!(shown.contains(&format!("{text:?}")), "{name}: {text}");
                }
            }
        }
    }
    assert!(seen > 80, "{seen} cards");
}
