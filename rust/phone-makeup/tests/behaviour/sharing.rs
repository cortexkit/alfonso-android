//! Plugins that are turned on for all computers, from "Save" to "Saved".

use crate::{computer, support::*};

fn sample(name: &str) -> Value {
    let folder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/shared-permissions-writing-v1"
    );
    let bytes = std::fs::read(format!("{folder}/{name}")).expect("a sample");
    serde_json::from_slice(&bytes).expect("JSON")
}

/// "code" is unchecked, and two plugins are turned on. Both can count on two computers.
fn two_plugins() -> Phone {
    let mut answers = Answers::default();
    let rows = answers.plugins["plugins"].as_array_mut().unwrap();
    rows.push(plugin("maps", None));
    for (name, id) in [("drive", "d"), ("maps", "e")] {
        let prepared = on_both(&id.repeat(32), name, "Read", NOW);
        answers.prepared.insert(name.into(), prepared);
    }
    let mut phone = Phone::opens(answers, Tab::Plugins);
    for tap in [
        check("code", false),
        switch("drive", true),
        switch("maps", true),
    ] {
        phone.tap(tap);
    }
    phone
}

/// The steps up to the first plugin are done.
fn published() -> Phone {
    let mut phone = two_plugins();
    phone.save();
    phone.signs();
    phone.is_done(2);
    assert_eq!(phone.steps[0].1.operation, "fleet.record_publish");
    phone.is_done(2);
    phone
}

fn is_shared(name: &str, permission: &str) -> Value {
    let mut row = plugin(name, Some(permission));
    row["shared"] = true.into();
    row
}

#[track_caller]
fn code(phone: &Phone, name: &str) -> Option<String> {
    match phone.plugin(name).note {
        Some(PluginNote::NotSaved(note)) => note.code.map(|code| code.to_string()),
        other => panic!("{name}: {other:?}"),
    }
}

fn lines(phone: &Phone) -> Vec<String> {
    let sheet = &phone.sheet.as_ref().expect("a sheet").sheet;
    let lines = sheet.parts.iter().flat_map(|part| &part.lines);
    lines.map(|line| line.text.clone()).collect()
}

#[test]
fn nothing_goes_before_the_sheet_and_everything_after_it() {
    let mut phone = two_plugins();
    phone.presses_save();
    let asked: Vec<(&str, Millis)> = (phone.reads.iter())
        .map(|read| (read.operation, read.time))
        .collect();
    assert_eq!(asked, [("plugin_access.prepare", 10_000); 2], "all at once");
    assert_eq!(
        phone.reads[0].params,
        r#"{"agent_id":"agent_1","package":"@example/drive"}"#
    );
    assert!(phone.bar.is_saving && phone.bar.can_leave);
    assert_eq!((phone.steps.len(), &phone.sheet), (0, &None));
    phone.is_prepared();
    assert_eq!(
        lines(&phone),
        ["Ada may read with drive.", "Ada may read with maps."]
    );
    let shown = phone.sheet.clone().unwrap();
    assert!(!shown.has_changed);
    let names = shown.sheet.parts.iter().map(|part| {
        let computers = part.computers.iter().flatten();
        computers.map(|its| its.name.clone().unwrap()).collect()
    });
    assert_eq!(names.collect::<Vec<Vec<_>>>(), [["Studio", "Laptop"]; 2]);
    assert_eq!(shown.sheet.holder_name.as_deref(), Some("Ada"));
    // A tap on what lies below changes nothing.
    phone.tap(check("web", true));
    assert_eq!((phone.bar.changes, phone.steps.len()), (3, 0));

    let (id, bytes) = phone.allows();
    assert_eq!(
        phone.sheet.as_ref().unwrap().sheet.state,
        SheetState::Signing
    );
    assert_eq!(phone.steps, []);
    // Another tap on "Allow" asks for no second signature.
    let sheet = shown.sheet.id;
    let now = phone_signed::Now {
        ms: NOW,
        by: phone_signed::Clock::Phone,
    };
    let its = public(&key());
    phone.event(Event::Signs {
        sheet,
        key: its,
        now,
    });
    assert_eq!(phone.signs, []);
    let signature = key().sign(&bytes);
    phone.event(Event::Signed(id, SignEnd::Signature(&signature)));
    assert_eq!(phone.sheet, None);
    assert!(!phone.bar.can_leave);

    phone.is_done(2);
    let (id, what) = phone.step();
    assert_eq!(
        (
            what.service,
            what.operation,
            &*what.lane,
            what.asks_the_person
        ),
        ("cingulate", "fleet.record_publish", "permissions", false)
    );
    let trusts = computer::Trusts(key().public());
    let taken = computer::taken(&what.params, &trusts, LAPTOP, NOW + 1_000).expect("they are good");
    assert_eq!(taken.len(), 2);
    let sent = params(&what);
    assert_eq!(
        sent["subject_names"],
        json!({"@example/drive": "drive", "@example/maps": "maps"})
    );
    phone.event(Event::Ended(id, End::Answered(&yes(&what, 2))));
    for (place, name) in ["drive", "maps"].into_iter().enumerate() {
        let (id, what) = phone.step();
        assert_eq!(
            (what.operation, what.asks_the_person),
            ("plugin_access.grant", false),
            "the signature is the yes"
        );
        assert_eq!(
            params(&what),
            json!({
                "agent_id": "agent_1", "package": format!("@example/{name}"),
                "container_b64url": sent["containers_b64url"][place],
            })
        );
        assert!(
            !format!("{:?}", phone.makeup)
                .contains(sent["containers_b64url"][place].as_str().unwrap())
        );
        phone.event(Event::Ended(id, End::Answered(&yes(&what, 2))));
        assert!(phone.plugin(name).is_shared);
    }
    phone.answers.configuration["revision"] = 2.into();
    phone.answers.configuration["capabilities"][1]["checked"] = false.into();
    phone.answers.plugins = json!({"plugins": [is_shared("drive", "plx_8"), plugin("notion", Some("plx_1")), is_shared("maps", "plx_9")]});
    phone.answer_all();
    assert_eq!(
        (&phone.bar.said[..], phone.bar.changes),
        (&[Said::Saved][..], 0)
    );
    assert!(phone.plugin("maps").is_shared && !phone.plugin("notion").is_shared);
}

/// What the page had said before is still true, too.
#[test]
fn a_closed_sheet_leaves_everything_as_it_was() {
    let mut phone = two_plugins();
    phone.answers.prepared.remove("maps");
    // Another save has left something behind.
    phone.save();
    phone.signs();
    phone.ends(refused("item_locked"));
    phone.ends(End::NotKnown);
    phone.answer_all();
    let before = (phone.makeup.to_keep(), phone.bar.clone());
    assert!(phone.bar.said.contains(&Said::NotKnown) && phone.bar.changes == 3);
    let rows = phone.rows(Tab::Plugins);

    phone.save();
    assert!(phone.plugin("maps").only_here && !phone.plugin("drive").only_here);
    phone.closes_the_sheet();
    assert_eq!((phone.makeup.to_keep(), phone.bar.clone()), before);
    assert_eq!(phone.rows(Tab::Plugins), rows);
    assert_eq!(
        (phone.steps.len(), phone.reads.len(), &phone.sheet),
        (0, 0, &None)
    );
    assert!(phone.frame.as_ref().unwrap().is_open);

    // A check that was cancelled leaves the sheet.
    phone.save();
    let (id, _) = phone.allows();
    phone.event(Event::Signed(id, SignEnd::NotVerified));
    let state = |phone: &Phone| phone.sheet.as_ref().unwrap().sheet.state;
    assert_eq!(state(&phone), SheetState::NotSigned(NotSigned::NotVerified));
    // So does a signature that isn't one of this phone.
    let (id, bytes) = phone.allows();
    let wrong = computer::Phone::new(8).sign(&bytes);
    phone.event(Event::Signed(id, SignEnd::Signature(&wrong)));
    assert_eq!(state(&phone), SheetState::NotSigned(NotSigned::NotPossible));
    assert_eq!(phone.steps, []);

    // And one that Android still asks for is taken back.
    let (id, bytes) = phone.allows();
    phone.closes_the_sheet();
    assert_eq!(phone.ended_signs, [id]);
    let signature = key().sign(&bytes);
    phone.event(Event::Signed(id, SignEnd::Signature(&signature)));
    assert_eq!((phone.steps.len(), phone.bar.changes), (0, 3));
}

#[test]
fn a_sheet_waits_for_the_person_and_steps_never_begin_unseen() {
    // Nobody looks when the answer comes.
    let mut phone = two_plugins();
    phone.presses_save();
    phone.event(Event::InFront(false));
    phone.is_prepared();
    assert_eq!((phone.steps.len(), &phone.sheet), (0, &None));
    phone.event(Event::InFront(true));
    phone.answer_all();
    assert_eq!((phone.bar.changes, phone.bar.can_save), (3, true));

    phone.save();
    let (id, bytes) = phone.allows();
    phone.event(Event::InFront(false));
    assert_eq!(phone.ended_signs, [id]);
    assert_eq!(phone.sheet.as_ref().unwrap().sheet.state, SheetState::Ready);
    let signature = key().sign(&bytes);
    phone.event(Event::Signed(id, SignEnd::Signature(&signature)));
    assert_eq!(phone.steps, []);
    phone.event(Event::InFront(true));
    phone.signs();
    assert_eq!(phone.steps.len(), 1);

    // The page is closed, or the Fonso moves.
    for goes in [Event::Closes, Event::Runs(Place::Moving)] {
        let mut phone = two_plugins();
        phone.save();
        let kept = phone.makeup.to_keep();
        let (id, _) = phone.allows();
        phone.event(goes);
        assert_eq!((phone.steps.len(), &phone.ended_signs[..]), (0, &[id][..]));
        assert!(phone.makeup.to_keep() == kept && kept.is_some());
    }
}

/// Each of them stays marked and says why, and the others go on.
#[test]
fn a_plugin_that_cannot_be_prepared_stays_marked() {
    let saves = |answer: &dyn Fn(&mut Phone, &Read)| {
        let mut phone = two_plugins();
        phone.answers.prepared.remove("drive");
        phone.presses_save();
        let drive = phone.reads.remove(0);
        answer(&mut phone, &drive);
        phone.is_prepared();
        phone
    };
    let hears = |came: Came<'static>| {
        move |phone: &mut Phone, read: &Read| {
            phone.event(Event::Heard(read.id, came));
        }
    };
    let mut phone = saves(&hears(Came::NoAnswer));
    assert_eq!(code(&phone, "drive"), None);
    assert_eq!(phone.bar.said, [Said::NotSaved]);
    assert_eq!(lines(&phone), ["Ada may read with maps."]);
    phone.signs();
    let mut went = Vec::new();
    while !phone.steps.is_empty() {
        let (id, what) = phone.step();
        went.push(what.operation);
        phone.event(Event::Ended(id, End::Answered(&yes(&what, 2))));
    }
    assert_eq!(
        went,
        [
            "agent.configure",
            "fleet.record_publish",
            "plugin_access.grant"
        ]
    );
    phone.answers.configuration["revision"] = 2.into();
    phone.answers.configuration["capabilities"][1]["checked"] = false.into();
    phone.answers.plugins["plugins"][2] = is_shared("maps", "plx_9");
    phone.answer_all();
    assert_eq!(phone.bar.changes, 1);
    assert!(!phone.bar.said.contains(&Said::Saved));

    for came in [
        Came::Refused {
            code: "unknown_agent",
            detail: None,
        },
        Came::Answer(br#"{"error":{"code":"unknown_agent"}}"#),
    ] {
        let phone = saves(&hears(came));
        assert_eq!(code(&phone, "drive").as_deref(), Some("unknown_agent"));
    }
    // An older computer turns it on as before.
    let old = Came::Refused {
        code: "unknown_method",
        detail: None,
    };
    let phone = saves(&hears(old));
    assert!(phone.plugin("drive").only_here && phone.plugin("drive").note.is_none());

    // It's for another plugin.
    let phone = saves(&|phone: &mut Phone, read: &Read| {
        let other = on_both(&"f".repeat(32), "mail", "Read", NOW);
        phone.answer(read, &other);
    });
    assert_eq!(phone.plugin("drive").note, Some(PluginNote::CantConfirm));
    for came in [Came::Answer(b"[1"), Came::Answer(br#"{"result":{}}"#)] {
        let phone = saves(&hears(came));
        assert_eq!(phone.plugin("drive").note, Some(PluginNote::CantConfirm));
    }

    // Nothing is left of the save, so nothing is read either, and the page is open at once.
    let mut phone = Phone::open(Tab::Plugins);
    phone.tap(switch("drive", true));
    phone.presses_save();
    phone.fails("plugin_access.prepare", Came::NoAnswer);
    assert_eq!((phone.steps.len(), phone.reads.len()), (0, 0));
    assert!(phone.bar.can_save && phone.bar.said == [Said::NotSaved]);
}

/// The computers that take it aren't all of them, so the page knows which ones do.
#[test]
fn plugins_that_only_count_here_go_after_the_same_sheet() {
    let mut phone = two_plugins();
    phone.answers.prepared.remove("drive");
    phone.save();
    assert!(phone.plugin("drive").only_here && !phone.plugin("maps").only_here);
    assert_eq!(phone.steps, []);
    phone.signs();
    phone.is_done(2);
    phone.is_done(2);
    let (id, what) = phone.step();
    assert!(what.asks_the_person && params(&what)["container_b64url"].is_null());
    phone.event(Event::Ended(id, End::Answered(&yes(&what, 2))));
    assert!(!phone.plugin("drive").is_shared);
    let (_, what) = phone.step();
    assert!(params(&what)["container_b64url"].is_string());
}

#[test]
fn without_a_publish_no_plugin_goes() {
    let publishes = |end: End<'_>| {
        let mut phone = two_plugins();
        phone.tap(switch("notion", false));
        phone.save();
        phone.signs();
        phone.is_done(2);
        phone.ends(end);
        phone
    };
    let phone = publishes(refused("elicitation_invalid_request"));
    for name in ["drive", "maps"] {
        let its = code(&phone, name);
        assert_eq!(its.as_deref(), Some("elicitation_invalid_request"));
    }
    assert_eq!(
        phone.steps[0].1.operation, "permissions.revoke",
        "the rest of the save goes on"
    );
    let phone = publishes(End::NotSent);
    assert_eq!((code(&phone, "drive"), phone.steps.len()), (None, 0));
    assert_eq!(phone.bar.said, [Said::NotSaved]);

    // Nobody knows it, also when it's an answer that nobody can read, or one about something else.
    for end in [
        End::NotKnown,
        End::Answered(br#"{"result":5}"#),
        End::Answered(br#"{"result":{"records":[]}}"#),
        refused("module_timeout"),
    ] {
        let mut phone = publishes(end);
        assert_eq!(phone.steps, []);
        assert_eq!(phone.plugin("maps").note, Some(PluginNote::NotKnown));
        // One of them has come in from another computer.
        phone.answers.configuration["revision"] = 2.into();
        phone.answers.configuration["capabilities"][1]["checked"] = false.into();
        phone.answers.plugins["plugins"][0] = is_shared("drive", "plx_8");
        phone.answer_all();
        assert_eq!(phone.bar.said, [Said::NotKnown]);
        let marked = |name: &str| phone.plugin(name).is_changed;
        assert!(!marked("drive") && marked("maps") && marked("notion"));
        assert_eq!(phone.plugin("maps").note, Some(PluginNote::NotKnown));
    }
}

/// The recorded refusal says that nothing has happened, so the same bytes are no second yes.
#[test]
fn a_service_that_does_not_know_the_key_yet_gets_the_same_bytes_again() {
    let refusal = sample("switch-grant-signer-unknown.json")["reply"].to_string();
    let unknown = End::Answered(refusal.as_bytes());
    let mut phone = published();
    let (id, first) = phone.step();
    phone.event(Event::Ended(id, unknown));
    assert_eq!((phone.steps.len(), &phone.pauses[..]), (0, &[1_000][..]));
    assert!(phone.bar.is_saving && phone.plugin("drive").note.is_none());
    phone.event(Event::Waited);
    let (id, second) = phone.step();
    assert_eq!(second, first);
    phone.event(Event::Ended(id, End::Answered(&yes(&second, 2))));
    assert_eq!(phone.steps.len(), 1, "the next one");

    let mut phone = published();
    for _ in 0..3 {
        phone.ends(unknown);
        phone.event(Event::Waited);
    }
    phone.ends(unknown);
    assert_eq!(phone.pauses, [1_000, 3_000, 5_000]);
    // The other one was signed with the same key.
    assert_eq!(phone.steps, []);
    for name in ["drive", "maps"] {
        assert_eq!(code(&phone, name).as_deref(), Some("signer_unknown"));
    }
    phone.answer_all();
    assert!(phone.bar.changes >= 2 && phone.sheet.is_none());

    // Nobody looks any more, so it doesn't go again.
    let mut phone = published();
    phone.ends(unknown);
    phone.event(Event::InFront(false));
    phone.event(Event::Waited);
    phone.answer_all();
    assert_eq!(phone.steps, []);
    assert!(!phone.bar.is_saving);
    assert_eq!(code(&phone, "maps").as_deref(), Some("signer_unknown"));
}

#[test]
fn a_plugin_that_was_updated_meanwhile_is_prepared_anew() {
    let refusal = sample("switch-grant-changed.json")["reply"].to_string();
    let changed = End::Answered(refusal.as_bytes());
    let mut phone = published();
    let newer = on_both(&"f".repeat(32), "drive", "Read and send", NOW);
    phone.answers.prepared.insert("drive".into(), newer);
    phone.ends(changed);
    assert_eq!(
        (code(&phone, "drive").as_deref(), &phone.sheet),
        (Some("grant_changed"), &None)
    );
    // The other steps go first.
    phone.is_done(2);
    assert_eq!(phone.steps, []);
    phone.is_prepared();
    let sheet = phone.sheet.clone().expect("another sheet");
    assert!(sheet.has_changed);
    assert_eq!(lines(&phone), ["Ada may read and send with drive."]);

    let mut closed = published();
    closed.answers.prepared = phone.answers.prepared.clone();
    closed.ends(changed);
    closed.is_done(2);
    closed.is_prepared();
    closed.closes_the_sheet();
    closed.answers.configuration["revision"] = 2.into();
    closed.answers.configuration["capabilities"][1]["checked"] = false.into();
    closed.answers.plugins["plugins"][2] = is_shared("maps", "plx_9");
    closed.answer_all();
    assert_eq!((closed.bar.changes, &closed.bar.said[..]), (1, &[][..]));
    assert_eq!(code(&closed, "drive").as_deref(), Some("grant_changed"));

    phone.signs();
    let (id, what) = phone.step();
    assert_eq!(what.operation, "fleet.record_publish");
    phone.event(Event::Ended(id, End::Answered(&yes(&what, 2))));
    phone.is_done(2);
    phone.answers.configuration["revision"] = 2.into();
    phone.answers.configuration["capabilities"][1]["checked"] = false.into();
    phone.answers.plugins["plugins"][0] = is_shared("drive", "plx_8");
    phone.answers.plugins["plugins"][2] = is_shared("maps", "plx_9");
    phone.answer_all();
    assert_eq!(
        (&phone.bar.said[..], phone.bar.changes),
        (&[Said::Saved][..], 0)
    );
    assert_eq!(phone.plugin("drive").note, None);
}

/// The person has signed for all computers. Between that and the call, the plugin was updated and the last other computer has gone.
#[test]
fn what_was_signed_for_all_is_never_turned_on_here_alone() {
    let refusal = sample("switch-grant-changed.json")["reply"].to_string();
    for is_offered in [true, false] {
        let mut phone = published();
        phone.answers.prepared.remove("drive");
        phone.ends(End::Answered(refusal.as_bytes()));
        phone.is_done(2);
        let body = only_here().to_string();
        let came = match is_offered {
            true => Came::Answer(body.as_bytes()),
            false => Came::Refused {
                code: "unknown_method",
                detail: None,
            },
        };
        phone.fails("plugin_access.prepare", came);
        assert_eq!((&phone.steps[..], &phone.sheet), (&[][..], &None));
        phone.answers.plugins["plugins"][2] = is_shared("maps", "plx_9");
        phone.answer_all();
        let row = phone.plugin("drive");
        assert_eq!(row.note, Some(PluginNote::OnlyHereNow));
        assert!(row.is_changed && !row.only_here, "{row:?}");

        // Whoever saves it once more has read that, and gets just that.
        phone.presses_save();
        phone.fails("plugin_access.prepare", came);
        let (_, what) = phone.step();
        assert_eq!(what.operation, "plugin_access.grant");
        assert!(!what.params.contains("container_b64url"));
    }
}

/// The recorded answers, for the Fonso that they were recorded with.
#[test]
fn the_recorded_switch_is_read_from_its_question_to_its_end() {
    let id = "agent_0000000000000001";
    let switch_notes = || Tap::Plugin {
        package: "@example/plugin-notes".into(),
        on: true,
    };
    let opens = || {
        let mut phone = Phone::closed(Answers::default());
        let ada = Fonso {
            id: id.into(),
            ..fonso()
        };
        phone.makeup = Makeup::new(ada, None);
        phone.event(Event::Names(names_for(id)));
        phone.answers.plugins =
            json!({"plugins": [{"package": "@example/plugin-notes", "state": "none"}]});
        phone.event(Event::Opens(Tab::Plugins));
        phone.answer_all();
        phone.tap(switch_notes());
        phone.presses_save();
        phone
    };
    let hears = |phone: &mut Phone, file: &str| {
        let case = sample(file);
        let read = phone.takes_read("plugin_access.prepare");
        let sent: Value = serde_json::from_str(&read.params).unwrap();
        assert_eq!(sent, case["request"]["params"]);
        let reply = case["reply"].to_string();
        phone.event(Event::Heard(read.id, Came::Answer(reply.as_bytes())));
    };
    let mut phone = opens();
    hears(&mut phone, "switch-prepare-only-this-computer.json");
    let (_, what) = phone.step();
    assert!(what.asks_the_person && phone.sheet.is_none());

    let mut phone = opens();
    hears(&mut phone, "switch-prepare.json");
    // Made here from the bytes. The computer has recorded the same in other words.
    let line = "Ada may read, and change things after asking you, with Notes (@example).";
    assert_eq!(lines(&phone), [line]);
    phone.signs();
    let (id, what) = phone.step();
    let recorded = sample("switch-prepare.json");
    assert_eq!(
        params(&what)["subject_names"],
        recorded["reply"]["result"]["subject_names"]
    );
    phone.event(Event::Ended(id, End::Answered(&yes(&what, 1))));
    let (id, what) = phone.step();
    let grant = sample("switch-grant.json");
    let mut sent = params(&what);
    let container = |text: &Value| -> Value {
        let mut container: Value = serde_json::from_slice(&computer::decode(text)).unwrap();
        // Another phone has signed the recorded one.
        (container["signature"], container["signer"]) = (Value::Null, Value::Null);
        container
    };
    let mut expected = grant["request"]["params"].clone();
    for its in [&mut sent, &mut expected] {
        its["container_b64url"] = container(&its["container_b64url"]);
    }
    assert_eq!(sent, expected);
    let reply = grant["reply"].to_string();
    phone.event(Event::Ended(id, End::Answered(reply.as_bytes())));
    let list = phone.takes_read("plugin_access.list");
    let reply = sample("access-list.json")["reply"].to_string();
    phone.event(Event::Heard(list.id, Came::Answer(reply.as_bytes())));
    phone.answer_all();
    assert_eq!(phone.bar.said, [Said::Saved]);
    let Row::Plugin(row) = phone.row(Tab::Plugins, &Key::Plugin("@example/plugin-notes".into()))
    else {
        panic!("a plugin");
    };
    assert!(row.is_shared && row.can_change && row.checked == Some(true));
}

/// Turning it off ends it on all computers, and the question before that has said so. After a start the page still knows it.
#[test]
fn the_draft_remembers_that_a_permission_counts_on_all_computers() {
    let mut answers = Answers::default();
    answers.plugins["plugins"][1] = is_shared("notion", "plx_1");
    let mut phone = Phone::opens(answers, Tab::Plugins);
    phone.tap(switch("notion", false));
    assert!(phone.plugin("notion").is_shared);
    let kept = phone.makeup.to_keep().expect("a draft");
    let mut again = Phone::with(phone.answers.clone(), Some(&kept));
    again.event(Event::Opens(Tab::Plugins));
    again.answer_all();
    assert_eq!((again.bar.changes, &again.bar.said[..]), (1, &[][..]));

    // It only counted on this computer when the person was asked.
    let mut phone = Phone::open(Tab::Plugins);
    phone.tap(switch("notion", false));
    phone.answers.plugins["plugins"][1] = is_shared("notion", "plx_1");
    phone.event(Event::SessionUp);
    phone.answer_all();
    assert_eq!(phone.plugin("notion").note, Some(PluginNote::HasChanged));
}

/// A plugin whose use was ended on all computers can stay on one until that end counts everywhere. The computer says so with a reason that
/// is new and with the time, and it's like every plugin that only counts here: there's nothing to sign.
#[test]
fn a_plugin_that_only_counts_here_until_a_removal_does_is_turned_on_without_a_sheet() {
    let recorded = sample("switch-prepare-stays-here-until.json");
    let reply = &recorded["reply"]["result"];
    assert_eq!(reply["reason"], "stays_here");
    assert!(reply["from_ms"].is_i64());
    let mut answers = Answers::default();
    answers.prepared.insert("drive".into(), reply.clone());
    let mut phone = Phone::opens(answers, Tab::Plugins);
    phone.tap(switch("drive", true));
    phone.save();
    assert_eq!(phone.sheet, None);
    let (_, what) = phone.step();
    assert_eq!(what.operation, "plugin_access.grant");
}
