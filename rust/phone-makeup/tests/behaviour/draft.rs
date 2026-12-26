//! What a tap changes, and what becomes of the changes when the computer says something new.

use crate::support::*;

fn hears(phone: &mut Phone, change: impl FnOnce(&mut Answers)) {
    change(&mut phone.answers);
    let notice = json!({"agentId": "agent_1", "kind": "changed", "revision": 2}).to_string();
    phone.event(Event::Notice(notice.as_bytes()));
    phone.answer_all();
}

#[test]
fn a_change_taken_back_is_no_change() {
    let mut phone = Phone::open(Tab::Tools);
    phone.tap(check("code", false));
    phone.tap(turn("sort", true));
    assert_eq!(phone.bar.changes, 2);
    assert!(phone.tool("code").is_changed && phone.tool("code").checked == Some(false));
    phone.tap(check("code", true));
    assert_eq!(phone.bar.changes, 1);
    assert!(!phone.tool("code").is_changed);
    phone.tap(turn("sort", false));
    assert_eq!((phone.bar.changes, phone.bar.can_save), (0, false));
}

#[test]
fn everything_about_one_tool_is_one_change() {
    let mut phone = Phone::open(Tab::Tools);
    phone.event(Event::OpensTool(Some("code".into())));
    phone.tap(Tap::Way {
        tag: "code".into(),
        way: Way::Pinned,
    });
    phone.tap(Tap::Single {
        tag: "code".into(),
        name: "code_a".into(),
        on: false,
    });
    phone.tap(Tap::ServedBy {
        tag: "code".into(),
        service: "two".into(),
    });
    assert_eq!(phone.bar.changes, 1);
    let Some(Update::Tool(Some(page))) = phone
        .updates
        .iter()
        .find(|it| matches!(it, Update::Tool(_)))
    else {
        panic!("{:?}", phone.updates);
    };
    // The new service begins with its own tools, all of them checked.
    assert_eq!(page.tools, [("grep".into(), true)]);
    assert_eq!(page.way, Some(Way::Pinned));
    // One whose tools the computer couldn't read can be chosen, and none of them can be unchecked.
    phone.tap(Tap::ServedBy {
        tag: "code".into(),
        service: "three".into(),
    });
    let before = phone.bar.changes;
    phone.tap(Tap::Single {
        tag: "code".into(),
        name: "grep".into(),
        on: false,
    });
    assert_eq!((phone.updates.len(), before), (0, 1));
    phone.save();
    let (_, what) = phone.step();
    assert_eq!(
        params(&what)["changes"],
        json!([{"kind": "capability", "id": "code", "delivery": "pinned", "served_by": "three"}])
    );
}

#[test]
fn what_cannot_be_changed_takes_no_tap() {
    let mut answers = Answers::default();
    let tools = answers.configuration["capabilities"]
        .as_array_mut()
        .unwrap();
    for (tag, member, value) in [
        ("locked", "locked", json!(true)),
        ("need", "need", json!("vital")),
        ("way", "delivery", json!("teleport")),
        ("down", "state", json!("provider_down")),
        ("state", "state", json!("asleep")),
    ] {
        let mut row = tool(tag, true);
        row[member] = value;
        tools.push(row);
    }
    let mut phone = Phone::opens(answers, Tab::Tools);
    for tag in ["board", "locked", "need", "way", "down", "state", "nothing"] {
        phone.tap(check(tag, false));
        assert_eq!(phone.bar.changes, 0, "{tag}");
    }
    for (tag, checked) in [
        ("need", None),
        ("way", None),
        ("state", None),
        ("down", Some(true)),
    ] {
        assert_eq!(phone.tool(tag).checked, checked, "{tag}");
        assert!(!phone.tool(tag).can_change, "{tag}");
    }
    phone.tap(Tap::Way {
        tag: "code".into(),
        way: Way::Direct,
    });
    phone.tap(Tap::ServedBy {
        tag: "code".into(),
        service: "nobody".into(),
    });
    assert_eq!(phone.bar.changes, 0);
}

/// A computer that can't list the tools of a group still lets the person turn the group off. Details from before stay and wait.
#[test]
fn while_the_tools_of_a_group_cannot_be_listed_only_its_check_box_changes() {
    let mut phone = Phone::open(Tab::Tools);
    phone.tap(Tap::Way {
        tag: "code".into(),
        way: Way::Search,
    });
    hears(&mut phone, |answers| {
        answers.configuration["capabilities"][1]["state"] = "catalog_unavailable".into();
    });
    assert_eq!(
        phone.bar.hold,
        Some(Hold::WaitsForTools {
            tool: "CODE".into()
        })
    );
    phone.tap(Tap::Way {
        tag: "code".into(),
        way: Way::Pinned,
    });
    assert_eq!(phone.updates, []);
    phone.tap(check("code", false));
    assert_eq!(phone.bar.changes, 1);
    hears(&mut phone, |answers| {
        answers.configuration["capabilities"][1]["state"] = "served".into();
    });
    phone.save();
    let sent = params(&phone.step().1);
    assert_eq!(
        sent["changes"],
        json!([{"kind": "capability", "id": "code", "checked": false, "delivery": "search"}])
    );

    let mut answers = Answers::default();
    answers.configuration["capabilities"][1]["state"] = "catalog_unavailable".into();
    let mut phone = Phone::opens(answers, Tab::Tools);
    phone.tap(check("code", false));
    assert!(phone.bar.can_save);
}

#[test]
fn two_tools_with_one_name_hold_the_save_until_one_is_unchecked() {
    let mut phone = Phone::open(Tab::Tools);
    phone.tap(Tap::ServedBy {
        tag: "code".into(),
        service: "two".into(),
    });
    assert_eq!(phone.bar.hold, None);
    // "Web" is served by the same service, so it's the same tool.
    phone.answers.configuration["other"]["capabilities"][0]["served_by"] = "four".into();
    phone.answers.configuration["other"]["capabilities"][0]["tools"] =
        json!([{"name": "grep", "unticked": false}]);
    hears(&mut phone, |_| {});
    phone.tap(check("web", true));
    let Some(Hold::Clash(clash)) = &phone.bar.hold else {
        panic!("{:?}", phone.bar);
    };
    assert_eq!(
        (&*clash.name, &clash.tags),
        ("grep", &["code".into(), "web".into()])
    );
    assert_eq!(clash.services, ["two".into(), "four".into()]);
    assert!(!phone.bar.can_save);
    // What the Fonso looks up isn't in the list of its tools.
    phone.tap(Tap::Way {
        tag: "web".into(),
        way: Way::Search,
    });
    assert!(phone.bar.can_save);
    phone.tap(Tap::Way {
        tag: "web".into(),
        way: Way::Direct,
    });
    phone.tap(Tap::Single {
        tag: "web".into(),
        name: "grep".into(),
        on: false,
    });
    assert!(phone.bar.can_save);
}

#[test]
fn a_flow_is_switched_by_the_two_words_of_the_computer() {
    let mut answers = Answers::default();
    let mut add = |package: &str, checked: bool, change: Value| {
        let mut row = flow(package, checked);
        for (name, value) in change.as_object().unwrap() {
            match value.is_null() {
                true => row.as_object_mut().unwrap().remove(name),
                false => row
                    .as_object_mut()
                    .unwrap()
                    .insert(name.clone(), value.clone()),
            };
        }
        answers.configuration["flows"]
            .as_array_mut()
            .unwrap()
            .push(row);
    };
    let old = json!({"can_turn_on": null, "can_turn_off": null});
    add("setup", false, json!({"state": "needs_setup"}));
    add("never", false, json!({"can_turn_on": false}));
    add("old", true, old.clone());
    add(
        "old_down",
        true,
        json!({"can_turn_on": null, "can_turn_off": null, "state": "provider_down"}),
    );
    add("must", true, json!({"need": "mandatory"}));
    add("must_again", false, json!({"need": "mandatory"}));
    add(
        "comes",
        true,
        json!({"from_ability": "calendar", "can_turn_off": true}),
    );
    let mut phone = Phone::opens(answers, Tab::Flows);
    for (package, on, changes, is_locked) in [
        ("setup", true, true, false),
        ("never", true, false, false),
        ("old", false, true, false),
        ("old_down", false, false, false),
        ("must", false, false, true),
        ("must_again", true, true, false),
        ("comes", false, false, true),
    ] {
        let before = phone.bar.changes;
        phone.tap(turn(package, on));
        assert_eq!(
            phone.bar.changes - before,
            usize::from(changes),
            "{package}"
        );
        assert_eq!(phone.flow(package).is_locked, is_locked, "{package}");
        assert_eq!(phone.flow(package).can_change, changes, "{package}");
    }
    assert_eq!(phone.flow("must_again").need, Some(Need::Mandatory));
    assert_eq!(phone.flow("comes").comes_with, Some("calendar".into()));
    // A mandatory one that was turned on can be turned off again before it's saved.
    phone.tap(turn("must_again", false));
    assert!(!phone.flow("must_again").is_changed);
}

#[test]
fn a_fresh_reading_takes_out_what_is_so_already_and_names_what_is_not_possible_any_more() {
    let mut phone = Phone::open(Tab::Tools);
    phone.tap(check("code", false));
    phone.tap(check("web", true));
    phone.tap(turn("tidy", false));
    phone.tap(turn("sort", true));
    hears(&mut phone, |answers| {
        let now = &mut answers.configuration;
        now["revision"] = 2.into();
        // Another device has done the same.
        now["capabilities"][1]["checked"] = false.into();
        now["flows"][0]["can_turn_off"] = false.into();
        now["other"]["capabilities"][0]["locked"] = true.into();
    });
    assert_eq!(
        phone.bar.said,
        [Said::RowLocked, Said::FellOut(vec!["TIDY".into()])]
    );
    assert_eq!(phone.bar.changes, 1);
    assert!(phone.flow("sort").is_changed);
    // The next change is about something else.
    phone.tap(turn("sort", false));
    assert_eq!(phone.bar.said, []);
}

#[test]
fn a_change_waits_when_its_choice_or_provider_has_gone() {
    let mut phone = Phone::open(Tab::Tools);
    phone.tap(Tap::Way {
        tag: "code".into(),
        way: Way::Pinned,
    });
    hears(&mut phone, |answers| {
        answers.configuration["capabilities"][1]["deliveries"] = json!(["direct", "search"]);
    });
    assert_eq!(phone.bar.changes, 1);
    assert_eq!(phone.bar.cant_save[0].why, WhyNotSaved::NotOffered);
    hears(&mut phone, |answers| {
        answers.configuration["capabilities"][1]["state"] = "provider_down".into();
    });
    assert_eq!(phone.bar.changes, 1);
    assert_eq!(
        phone.bar.cant_save[0].why,
        WhyNotSaved::ProviderDown("one".into())
    );
    assert!(!phone.bar.can_save);
    hears(&mut phone, |answers| {
        let tool = &mut answers.configuration["capabilities"][1];
        tool["state"] = "served".into();
        tool["deliveries"] = json!(["direct", "pinned", "search"]);
    });
    assert_eq!(phone.bar.changes, 1);
    assert!(phone.bar.can_save);
}

#[test]
fn a_new_list_of_skills_takes_out_all_changes_to_skills() {
    let mut phone = Phone::open(Tab::Skills);
    phone.tap(choose("notes", SkillWish::To(Use::Off), "s1"));
    phone.tap(turn("sort", true));
    assert_eq!(phone.bar.changes, 2);
    hears(&mut phone, |answers| {
        answers.configuration["skillInventory"]["revision"] = "s2".into();
    });
    assert_eq!(
        (phone.bar.changes, &phone.bar.said[..]),
        (1, &[Said::SkillsChanged][..])
    );
    // A tap on the row from before is about the old list.
    phone.tap(choose("notes", SkillWish::To(Use::Off), "s1"));
    assert_eq!(phone.bar.changes, 1);
    phone.tap(choose("notes", SkillWish::To(Use::Off), "s2"));
    assert_eq!(phone.bar.changes, 2);
}

#[test]
fn a_list_of_skills_that_cannot_be_read_closes_only_its_tab() {
    let mut answers = Answers::default();
    answers.configuration["skillInventory"] = json!({"items": 5});
    answers.configuration["skills"] = json!([{"id": "old", "checked": true}]);
    let mut phone = Phone::opens(answers, Tab::Tools);
    assert_eq!(phone.remarks(Tab::Skills), [Remark::NoSkillsNow]);
    assert!(phone.frame.as_ref().unwrap().tabs.contains(&Tab::Skills));
    phone.tap(check("code", false));
    assert!(phone.bar.can_save);
}

/// The rows of the iPhone, one for one.
#[test]
fn what_a_skill_offers_depends_on_what_was_chosen_and_what_holds_it() {
    let to = |one| SkillWish::To(one);
    let row = |chosen: Option<&str>, effective: &str, code: Option<&str>| {
        let mut row = skill("notes", chosen);
        row["effective"] = effective.into();
        row["reasonCode"] = code.into();
        let mut answers = Answers::default();
        answers.configuration["skillInventory"]["items"] = json!([row]);
        Phone::opens(answers, Tab::Skills)
    };
    // A tap on the button that is chosen changes nothing.
    let mut phone = row(None, "search", None);
    assert_eq!(phone.skill("notes").back_to, None);
    phone.tap(choose("notes", to(Use::Search), "s1"));
    assert_eq!(phone.bar.changes, 0);
    phone.tap(choose("notes", SkillWish::Default, "s1"));
    assert_eq!(phone.bar.changes, 0);

    // Back to the default is a change of its own.
    let mut phone = row(Some("off"), "off", None);
    assert_eq!(phone.skill("notes").back_to, Some(Use::Search));
    phone.tap(choose("notes", SkillWish::Default, "s1"));
    let now = phone.skill("notes");
    assert_eq!(
        (now.chosen, now.back_to, phone.bar.changes),
        (Some(Use::Search), None, 1)
    );
    phone.tap(choose("notes", to(Use::Off), "s1"));
    assert_eq!(phone.bar.changes, 0);

    // The pin is saved and doesn't count, because there are too many.
    let mut phone = row(Some("pinned"), "search", Some("pin_limit"));
    let now = phone.skill("notes");
    assert_eq!(
        (now.confirm, now.is_over_the_limit),
        (Some(Confirm::Use(Use::Search)), true)
    );
    assert_eq!(now.offered, [Use::Off, Use::Search]);
    phone.tap(choose("notes", to(Use::Search), "s1"));
    assert_eq!((phone.bar.changes, phone.skill("notes").confirm), (1, None));
    phone.tap(choose("notes", to(Use::Pinned), "s1"));
    assert_eq!(
        phone.skill("notes").chosen,
        Some(Use::Search),
        "one more pin isn't taken"
    );

    // While older choices disagree, none of them is saved.
    let mut phone = row(None, "off", Some("conflicting_choices"));
    assert_eq!(phone.skill("notes").confirm, Some(Confirm::Keep(Use::Off)));
    phone.tap(choose("notes", to(Use::Off), "s1"));
    assert_eq!(phone.bar.changes, 1);
}

#[test]
fn a_plugin_is_switched_only_while_its_row_is_the_one_on_the_screen() {
    let mut phone = Phone::open(Tab::Plugins);
    phone.tap(switch("notion", false));
    phone.tap(switch("drive", true));
    assert_eq!(phone.bar.changes, 2);
    let group = phone.row(Tab::Plugins, &Key::Group(Group::Plugins));
    assert_eq!(
        group,
        Row::Group {
            count: Some(2),
            on: Some(1)
        }
    );
    hears(&mut phone, |answers| {
        answers.plugins["plugins"][1]["permission_id"] = "plx_2".into();
    });
    assert_eq!(
        (phone.bar.changes, phone.plugin("notion").note),
        (1, Some(PluginNote::HasChanged))
    );
    assert_eq!(phone.bar.said, [Said::FellOut(vec!["notion".into()])]);
    // Another device has turned it on, and that is what the person wanted.
    hears(&mut phone, |answers| {
        answers.plugins["plugins"][0] = plugin("drive", Some("plx_3"));
    });
    assert_eq!((phone.bar.changes, phone.plugin("drive").note), (0, None));
}

#[test]
fn a_plugin_that_cannot_be_told_from_another_cannot_be_switched() {
    let mut answers = Answers::default();
    let mut broken = plugin("broken", Some("plx_4"));
    broken["permission_id"] = 5.into();
    let mut strange = plugin("strange", None);
    strange["state"] = "partly".into();
    answers.plugins = json!({"plugins": [plugin("twice", None), plugin("twice", Some("plx_1")),
        plugin("one", Some("plx_2")), plugin("other", Some("plx_2")), broken, strange, plugin("bare", None), {"state": "granted"}]});
    let mut phone = Phone::opens(answers, Tab::Plugins);
    for (name, problem) in [
        ("twice", Some(PluginProblem::Twice)),
        ("one", Some(PluginProblem::SharedPermission)),
        ("other", Some(PluginProblem::SharedPermission)),
        ("broken", Some(PluginProblem::Unreadable)),
        ("strange", None),
    ] {
        assert_eq!(
            (phone.plugin(name).problem, phone.plugin(name).can_change),
            (problem, false),
            "{name}"
        );
        phone.tap(switch(name, false));
        phone.tap(switch(name, true));
        assert_eq!(phone.bar.changes, 0, "{name}");
    }
    assert!(phone.plugin("bare").can_change);
    assert_eq!(phone.remarks(Tab::Plugins), [Remark::Unreadable(1)]);
}

#[test]
fn a_change_of_one_row_sends_that_row() {
    let mut phone = Phone::open(Tab::Tools);
    phone.tap(check("code", false));
    let [Update::Rows(rows), Update::Bar(_)] = &phone.updates[..] else {
        panic!("{:?}", phone.updates);
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].key, Key::Tool("code".into()));
    // The same reading once more changes nothing on the screen.
    hears(&mut phone, |_| {});
    assert_eq!(phone.updates, []);
    // A tap on something in a long list sends that one row, and the bar.
    let mut phone = Phone::open(Tab::Abilities);
    phone.event(Event::OpensAbility {
        id: "mail".into(),
        is_open: true,
    });
    phone.tap(pick("mail", "home"));
    let Update::Rows(rows) = &phone.updates[0] else {
        panic!("{:?}", phone.updates);
    };
    let keys: Vec<&Key> = rows.iter().map(|line| &line.key).collect();
    let choice = Key::Choice("mail".into(), "calendar".into(), "home".into());
    assert_eq!(keys, [&Key::Ability("mail".into()), &choice]);
}

#[test]
fn a_broken_row_costs_only_itself() {
    let mut answers = Answers::default();
    let now = &mut answers.configuration;
    now["capabilities"]
        .as_array_mut()
        .unwrap()
        .push(json!({"tag": "half"}));
    now["flows"].as_array_mut().unwrap().push(json!(5));
    now["skillInventory"]["items"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "half", "override": 7}));
    answers.abilities["abilities"]
        .as_array_mut()
        .unwrap()
        .push(json!([]));
    let phone = Phone::opens(answers, Tab::Abilities);
    for tab in [Tab::Tools, Tab::Skills, Tab::Abilities] {
        assert_eq!(phone.remarks(tab), [Remark::Unreadable(1)], "{tab:?}");
    }
    assert!(phone.remarks(Tab::Flows).contains(&Remark::Unreadable(1)));
    assert_eq!(phone.tool("code").checked, Some(true));
}

#[test]
fn the_flows_that_run_count_at_their_settings() {
    let mut answers = Answers::default();
    answers.configuration["flows"][0]["flow_ids"] = json!(["f1", "f2", "f9"]);
    let mut by_hand = flow("report", true);
    by_hand["runs"] = "on_demand".into();
    answers.configuration["flows"]
        .as_array_mut()
        .unwrap()
        .push(by_hand);
    let mut phone = Phone::opens(answers, Tab::Flows);
    assert_eq!(phone.flows_asked, 1);
    let copy = |id: &str, is_active, owner: &str, template: &str| RunningFlow {
        id: id.into(),
        name: id.into(),
        is_active,
        owner: Some(owner.into()),
        template: Some(template.into()),
    };
    let flows = vec![
        copy("f1", true, "agent_1", "tidy"),
        copy("f2", false, "agent_1", "tidy"),
        copy("f3", true, "agent_1", "report"),
        copy("f4", true, "agent_2", "report"),
    ];
    let runs = |is_incomplete| {
        Event::Running(RunningFlows::Read {
            flows: flows.clone(),
            is_old: false,
            is_incomplete,
        })
    };
    phone.event(runs(false));
    assert_eq!(
        (phone.flow("tidy").active, phone.flow("report").active),
        (Some(1), Some(1))
    );
    assert_eq!(phone.flow("sort").active, None);
    let active = |phone: &Phone| phone.row(Tab::Flows, &Key::Group(Group::Active));
    assert_eq!(
        active(&phone),
        Row::Group {
            count: Some(3),
            on: None
        }
    );
    // With a list that isn't whole, a number would be a guess.
    phone.event(runs(true));
    assert_eq!(phone.flow("tidy").active, None);
    assert_eq!(
        active(&phone),
        Row::Group {
            count: None,
            on: None
        }
    );
    // One of "Ready to add" stays there while it's only marked.
    let ready = |phone: &Phone| {
        let rows = phone.rows(Tab::Flows);
        rows.iter()
            .position(|line| line.key == Key::Flow("extra".into()))
    };
    let before = ready(&phone);
    phone.tap(turn("extra", true));
    assert_eq!(ready(&phone), before);
}

/// A computer that doesn't say how often the Fonso was changed takes no save at all, also not for a plugin. The page names every change.
#[test]
fn without_a_revision_every_change_is_named_as_one_that_cant_be_saved() {
    let mut phone = Phone::open(Tab::Plugins);
    phone.tap(check("code", false));
    phone.tap(switch("notion", false));
    assert!(phone.bar.can_save && phone.bar.cant_save.is_empty());
    hears(&mut phone, |answers| {
        let answer = answers.configuration.as_object_mut().unwrap();
        answer.remove("revision").expect("it had one");
    });
    assert_eq!((phone.bar.changes, phone.bar.can_save), (2, false));
    assert_eq!(phone.bar.hold, Some(Hold::NotPossible));
    let named = |phone: &Phone| -> Vec<(Tab, Key, String, WhyNotSaved)> {
        let its = phone.bar.cant_save.iter();
        its.map(|its| {
            (
                its.tab,
                its.row.clone(),
                its.name.to_string(),
                its.why.clone(),
            )
        })
        .collect()
    };
    let plugin = Key::Plugin("@example/notion".into());
    let of_plugin = (
        Tab::Plugins,
        plugin,
        "notion".to_owned(),
        WhyNotSaved::NoRevision,
    );
    let of_tool = (
        Tab::Tools,
        Key::Tool("code".into()),
        "CODE".to_owned(),
        WhyNotSaved::NoRevision,
    );
    assert_eq!(named(&phone), [of_tool, of_plugin.clone()]);
    // With only a plugin changed it's the same.
    let mut phone = Phone::open(Tab::Plugins);
    phone.tap(switch("notion", false));
    hears(&mut phone, |answers| {
        let answer = answers.configuration.as_object_mut().unwrap();
        answer.remove("revision").expect("it had one");
    });
    assert_eq!(phone.bar.hold, Some(Hold::NotPossible));
    assert_eq!(named(&phone), [of_plugin]);
}

/// The bar says it on every tab, because the question before the save comes from there.
#[test]
fn the_bar_says_when_a_save_ends_a_plugin_on_other_computers() {
    let mut answers = Answers::default();
    let rows = answers.plugins["plugins"].as_array_mut().unwrap();
    for (name, permission) in [("maps", "shared-maps"), ("music", "shared-music")] {
        let mut shared = plugin(name, Some(permission));
        shared["shared"] = true.into();
        rows.push(shared);
    }
    let mut phone = Phone::opens(answers, Tab::Plugins);
    phone.tap(switch("notion", false));
    assert_eq!(phone.bar.ends_elsewhere, 0, "that one is only on here");
    phone.tap(switch("maps", false));
    assert_eq!(phone.bar.ends_elsewhere, 1);
    phone.tap(switch("music", false));
    assert_eq!(phone.bar.ends_elsewhere, 2);
    phone.event(Event::Shows(Tab::Tools));
    phone.answer_all();
    phone.tap(check("code", false));
    assert_eq!(phone.bar.ends_elsewhere, 2);
    phone.event(Event::Shows(Tab::Plugins));
    phone.tap(switch("maps", true));
    assert_eq!(phone.bar.ends_elsewhere, 1);
}
