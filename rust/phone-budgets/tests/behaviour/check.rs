//! The rules for generated media, and which of them decides for one Fonso.

use crate::support::*;

fn media_status() -> Value {
    with(
        sample("budget-media-v1.7/status.reply.json"),
        json!({"synced_at_ms": 10}),
    )
}

fn checked() -> Value {
    sample("budget-media-v1.7/media-check.reply.json")
}

/// The answer with another decision for one kind.
fn deciding(kind: &str, decision: Value) -> Value {
    let mut all = checked();
    all["media"][kind] = decision;
    all
}

fn names(phone: &mut Phone) {
    phone.on(Event::Fonsos(vec![("example-agent".into(), text("CMO"))]));
    phone.on(Event::Projects(vec![Project {
        id: text("example-project"),
        name: text("spring-launch"),
        workspace: Some(text("Launch team")),
    }]));
}

/// The page with the check of the Fonso and the project from the samples, which is on its way.
fn asking(status: &Value) -> Phone {
    let mut phone = Phone::with(status);
    names(&mut phone);
    phone.on(Event::CheckProject(Some(text("example-project"))));
    phone.on(Event::CheckFonso(Some("example-agent".into())));
    phone
}

fn kinds(phone: &Phone) -> Vec<Kind> {
    match phone.budgets.check().state {
        CheckState::Checked { kinds, .. } => kinds,
        other => panic!("{other:?}"),
    }
}

fn kind(answered: &Value, media: Media) -> Kind {
    let mut phone = asking(&media_status());
    phone.ends(0, CHECK, answer(answered));
    kinds(&phone)
        .into_iter()
        .find(|kind| kind.media == media)
        .unwrap()
}

/// A rule as one line: whose, for what, how much, and what is left.
fn line(rule: &MediaRule) -> String {
    let named = |name: &Option<std::sync::Arc<str>>| name.as_deref().unwrap_or("?").to_owned();
    let who = match &rule.who {
        Who::Fonso { name, .. } | Who::Project { name } | Who::Workspace { name } => named(name),
        other => format!("{other:?}"),
    };
    let covers = match rule.covers {
        Covers::Only(media) => format!("{media:?}"),
        other => format!("{other:?}"),
    };
    let allows = match rule.allowance {
        Allowance::Limit { limit, per, left } => {
            let left = left.map_or("?".to_owned(), |left| left.to_string());
            format!("{limit} {per:?}, {left} left")
        }
        other => format!("{other:?}"),
    };
    format!("{who} · {covers} · {allows}")
}

fn rules(status: &Value) -> Vec<String> {
    let mut phone = Phone::with(status);
    names(&mut phone);
    let lines = phone.rows(Section::Media).into_iter();
    lines
        .filter_map(|row| match row.what {
            What::MediaRule(rule) => Some(line(&rule)),
            _ => None,
        })
        .collect()
}

fn about(status: &Value) -> (Option<bool>, u32, bool) {
    match Phone::with(status).rows(Section::Media).remove(0).what {
        What::AboutMedia {
            across_computers,
            unreadable,
            is_unreadable,
        } => (across_computers, unreadable, is_unreadable),
        other => panic!("{other:?}"),
    }
}

#[test]
fn each_rule_says_for_whom_for_what_and_what_is_left() {
    assert_eq!(
        rules(&media_status()),
        [
            "CMO · Video · 2000000000 Once, 120000000 left",
            "spring-launch · Everything · 3000000000 Month, 1120000000 left",
            "? · Images · 6000000000 Day, 6000000000 left",
            "Everyone · Speech · AsksEveryTime",
            "Everyone · Transcription · AsksEveryTime",
            "Everyone · Music · AsksEveryTime",
        ]
    );
    let odd = json!([
        {"scope": "overall", "covers": "image", "mode": "limit", "period": "day", "limit_nanos": 5, "spent_nanos": 6},
        {"scope": "overall", "covers": "image", "mode": "limit", "period": "day", "limit_nanos": 5},
        {"scope": "galaxy", "id": "g", "covers": "holograms", "mode": "barter", "limit_nanos": 5, "spent_nanos": 1},
        {"scope": "overall", "covers": "image", "mode": "limit", "period": "aeon", "limit_nanos": 5, "spent_nanos": 1},
    ]);
    assert_eq!(
        rules(&with(media_status(), json!({"media": odd}))),
        [
            "Everyone · Images · 5 Day, 0 left",
            "Everyone · Images · 5 Day, ? left",
            "Some · Other · Unreadable",
            "Everyone · Images · Unreadable",
        ]
    );
}

#[test]
fn no_rules_unreadable_rules_and_a_tracker_without_rules_are_three_things() {
    let with_media = |media: Value| with(media_status(), json!({ "media": media }));
    assert!(
        Phone::with(&without(media_status(), "media"))
            .rows(Section::Media)
            .is_empty()
    );
    let empty = Phone::with(&with_media(json!([])));
    assert_eq!(empty.rows(Section::Media)[1].what, What::NoMediaRule);
    assert_eq!(about(&with_media(json!([]))), (None, 0, false));

    let broken = with_media(json!({"x": 1}));
    assert_eq!(about(&broken), (None, 0, true));
    assert_eq!(Phone::with(&broken).rows(Section::Media).len(), 1);
    let mut entries = media_status()["media"].clone();
    entries[1] = json!({"scope": 7});
    let partial = with_media(entries);
    assert_eq!(about(&partial), (None, 1, false));
    assert_eq!(rules(&partial).len(), 5);
    let only_broken = Phone::with(&with_media(json!([7])));
    assert_eq!(
        only_broken.rows(Section::Media).len(),
        1,
        "not that there are no rules"
    );
}

#[test]
fn whether_the_computers_count_together_is_said_only_when_all_rules_agree() {
    let rule = |shares: Value| {
        json!({"scope": "overall", "covers": "video", "mode": "limit", "period": "day", "limit_nanos": 5,
            "spent_nanos": 1, "by_computer": shares})
    };
    let together = rule(json!({MACHINES[0]: spend(1)}));
    let alone = rule(json!({}));
    let old = without(alone.clone(), "by_computer");
    let ask = json!({"scope": "overall", "covers": "music", "mode": "ask"});
    for (media, expected) in [
        (json!([together, ask]), Some(true)),
        (json!([alone, old]), Some(false)),
        (json!([together, alone]), None),
        (json!([rule(json!("broken"))]), None),
        (json!([ask]), None),
    ] {
        let status = with(media_status(), json!({"media": media}));
        assert_eq!(about(&status).0, expected, "{media}");
    }
    let broken = with(media_status(), json!({"media": [rule(json!("broken"))]}));
    assert_eq!(
        rules(&broken),
        ["Everyone · Video · 5 Day, 4 left"],
        "it doesn't hide the rule"
    );
}

#[test]
fn the_question_names_the_fonso_and_only_a_chosen_project() {
    let mut phone = Phone::with(&media_status());
    assert_eq!(phone.budgets.check().state, CheckState::NoFonsos);
    names(&mut phone);
    phone.on(Event::CheckProject(Some(text("example-project"))));
    phone.on(Event::CheckFonso(Some("  ".into())));
    assert!(phone.asked(0, CHECK).is_none());
    assert_eq!(phone.budgets.check().state, CheckState::NotChosen);
    phone.on(Event::CheckFonso(Some("example-agent".into())));
    let params = json!({"agent_id": "example-agent", "project_id": "example-project"});
    assert_eq!(phone.asked(0, CHECK).unwrap().params, params);
    assert_eq!(phone.budgets.check().state, CheckState::Checking);
    phone.on(Event::CheckProject(Some(text(""))));
    assert_eq!(
        phone.asked(0, CHECK).unwrap().params,
        json!({"agent_id": "example-agent"})
    );
    phone.on(Event::CheckFonso(None));
    assert!(phone.asked(0, CHECK).is_none());

    let phone = Phone::front(1);
    assert_eq!(phone.budgets.check().state, CheckState::NoComputer);
}

#[test]
fn the_deciding_rule_and_every_other_limit_that_applies() {
    let mut phone = asking(&media_status());
    phone.on(Event::Workspaces(vec![(
        text("example-workspace"),
        text("Launch team"),
    )]));
    phone.ends(0, CHECK, answer(&checked()));
    let lines: Vec<(Media, String, Vec<String>)> = (kinds(&phone).iter())
        .map(|kind| {
            let Decides::Rule(rule) = &kind.decides else {
                panic!("{kind:?}");
            };
            assert_eq!(kind.unreadable, 0);
            (kind.media, line(rule), kind.also.iter().map(line).collect())
        })
        .collect();
    let project = "spring-launch · Everything · 3000000000 Month, 1120000000 left".to_owned();
    let workspace = "Launch team · Images · 6000000000 Day, 6000000000 left".to_owned();
    let fonso = "CMO · Video · 2000000000 Once, 120000000 left".to_owned();
    assert_eq!(
        lines,
        [
            (Media::Images, project.clone(), vec![workspace]),
            (Media::Video, fonso, vec![project.clone()]),
            (Media::Speech, project.clone(), vec![]),
            (Media::Transcription, project.clone(), vec![]),
            (Media::Music, project, vec![]),
        ]
    );
}

/// What was left for one Fonso in one project says nothing about another Fonso, nor about the same one elsewhere.
#[test]
fn another_fonso_project_or_computer_takes_the_old_answer_away_at_once() {
    let changes: [fn(&mut Phone); 4] = [
        |phone| phone.on(Event::CheckFonso(Some("another".into()))),
        |phone| phone.on(Event::CheckProject(Some(text("another")))),
        |phone| phone.on(Event::CheckProject(None)),
        |phone| phone.says(1, &with(media_status(), json!({"synced_at_ms": 20}))),
    ];
    for (index, change) in changes.into_iter().enumerate() {
        let mut phone = Phone::front(2);
        phone.says(0, &media_status());
        names(&mut phone);
        phone.on(Event::CheckProject(Some(text("example-project"))));
        phone.on(Event::CheckFonso(Some("example-agent".into())));
        let first = phone.asked(0, CHECK).unwrap();
        phone.ends(0, CHECK, answer(&checked()));
        assert_eq!(kinds(&phone).len(), 5);
        change(&mut phone);
        assert_eq!(phone.budgets.check().state, CheckState::Checking, "{index}");
        let second = phone
            .open
            .iter()
            .find(|asked| asked.operation == CHECK)
            .unwrap();
        assert_ne!(
            (second.computer, &second.params),
            (0, &first.params),
            "{index}"
        );

        // The same while the first answer is still on its way.
        phone.on(Event::Ended(first.number, answer(&checked())));
        assert_eq!(phone.budgets.check().state, CheckState::Checking, "{index}");
    }
}

#[test]
fn a_newer_reply_of_the_same_computer_asks_nothing_anew() {
    let mut phone = asking(&media_status());
    phone.ends(0, CHECK, answer(&checked()));
    phone.waits(MINUTE);
    phone.says(0, &with(media_status(), json!({"synced_at_ms": 20})));
    assert!(phone.asked(0, CHECK).is_none());
    assert_eq!(kinds(&phone).len(), 5);
    phone.on(Event::Pulled);
    assert!(phone.asked(0, CHECK).is_some(), "the person wants it anew");
}

/// The status was read before midnight and the check after it, or the rule was changed in between.
#[test]
fn a_balance_of_another_period_does_not_stand_beside_the_limit() {
    let changes = [
        json!({"period": "day"}),
        json!({"resets_at_ms": 1}),
        json!({"mode": "ask"}),
    ];
    for change in changes {
        let mut old = media_status();
        old["media"][1] = with(old["media"][1].clone(), change.clone());
        let mut phone = asking(&old);
        phone.ends(0, CHECK, answer(&checked()));
        assert_eq!(
            phone.budgets.check().state,
            CheckState::Checking,
            "it's asked anew"
        );
        phone.ends(0, CHECK, answer(&checked()));
        assert!(phone.asked(0, CHECK).is_none(), "once");
        let speech = kinds(&phone).remove(2);
        let Decides::Rule(rule) = &speech.decides else {
            panic!("{speech:?}");
        };
        let limit = "spring-launch · Everything · 3000000000 Month, ? left";
        assert_eq!(line(rule), limit, "{change}");
        // The other rules are the same in both.
        let Decides::Rule(video) = &kinds(&phone)[1].decides else {
            panic!("a rule");
        };
        assert_eq!(line(video), "CMO · Video · 2000000000 Once, 120000000 left");

        phone.waits(MINUTE);
        phone.says(0, &media_status());
        assert!(phone.asked(0, CHECK).is_none());
        let Decides::Rule(rule) = &kinds(&phone)[2].decides else {
            panic!("a rule");
        };
        assert!(
            line(rule).ends_with("1120000000 left"),
            "now both say the same"
        );
    }
    // An allowance for once has a beginning in the place of an end.
    let mut old = media_status();
    old["media"][0]["since_ms"] = json!(1);
    let mut phone = asking(&old);
    phone.ends(0, CHECK, answer(&checked()));
    phone.ends(0, CHECK, answer(&checked()));
    let Decides::Rule(rule) = &kinds(&phone)[1].decides else {
        panic!("a rule");
    };
    assert!(line(rule).ends_with("? left"));
}

#[test]
fn what_does_not_fit_together_is_never_an_allowance() {
    let video = checked()["media"]["video"]["limits"][0].clone();
    for (media, word, decision) in [
        // A default that names a rule.
        (
            Media::Speech,
            "speech",
            json!({"mode": "ask", "default": true, "rule_id": "speech", "limits": []}),
        ),
        // A default beside a limit.
        (
            Media::Speech,
            "speech",
            json!({"mode": "ask", "default": true, "limits": [video]}),
        ),
        (
            Media::Speech,
            "speech",
            json!({"mode": "barter", "rule_id": "speech", "limits": []}),
        ),
        (
            Media::Music,
            "music",
            json!({"mode": "limit", "default": true, "limits": []}),
        ),
        (
            Media::Music,
            "music",
            json!({"mode": "limit", "limits": []}),
        ),
        // A rule for video that decides about images.
        (
            Media::Images,
            "image",
            json!({"mode": "limit", "rule_id": "agent-videos", "limits": [video]}),
        ),
        (Media::Images, "image", json!({"mode": 7})),
        (
            Media::Images,
            "image",
            json!({"mode": "ask", "default": true, "limits": "broken"}),
        ),
    ] {
        let kind = kind(&deciding(word, decision.clone()), media);
        assert_eq!(kind.decides, Decides::Unreadable, "{decision}");
        assert!(kind.also.is_empty());
    }
    let nothing = json!({"mode": "ask", "default": true, "limits": []});
    assert_eq!(
        kind(&deciding("speech", nothing), Media::Speech).decides,
        Decides::Nothing
    );
    let mut missing = checked();
    missing["media"].as_object_mut().unwrap().remove("image");
    assert_eq!(kind(&missing, Media::Images).decides, Decides::Unreadable);
}

#[test]
fn a_limit_of_somebody_else_is_counted_and_not_shown() {
    let mut phone = Phone::with(&media_status());
    names(&mut phone);
    phone.on(Event::CheckFonso(Some("another".into())));
    phone.ends(0, CHECK, answer(&checked()));
    for kind in kinds(&phone) {
        assert_eq!(kind.decides, Decides::Unreadable);
        assert!(
            kind.also.is_empty(),
            "without a project no limit of one can apply"
        );
    }
    let mut more = checked();
    let limits = more["media"]["speech"]["limits"].as_array_mut().unwrap();
    let foreign = with(
        limits[0].clone(),
        json!({"rule_id": "other", "id": "another-project"}),
    );
    limits.extend([foreign, json!(7)]);
    let speech = kind(&more, Media::Speech);
    assert_eq!((speech.also.len(), speech.unreadable), (0, 2));
}

#[test]
fn a_rule_that_asks_has_its_name_from_the_status_only_while_it_is_the_same() {
    let rule = |id: &str, more: Value| with(json!({"rule_id": id, "mode": "ask"}), more);
    let media = json!([
        rule(
            "mine",
            json!({"scope": "alfonso", "id": "example-agent", "covers": "music"})
        ),
        rule(
            "everything",
            json!({"scope": "project", "id": "example-project", "covers": "media"})
        ),
        rule(
            "workspace",
            json!({"scope": "workspace", "id": "example-workspace", "covers": "music"})
        ),
        rule(
            "others",
            json!({"scope": "alfonso", "id": "another", "covers": "music"})
        ),
        rule("speech", json!({"scope": "overall", "covers": "speech"})),
        rule(
            "limit",
            json!({"scope": "overall", "covers": "music", "mode": "limit"})
        ),
    ]);
    let status = with(media_status(), json!({ "media": media }));
    let decides = |id: &str| {
        let mut phone = asking(&status);
        let decision = json!({"mode": "ask", "rule_id": id, "limits": []});
        let answered = deciding("music", decision);
        phone.ends(0, CHECK, answer(&answered));
        kinds(&phone).remove(4).decides
    };
    for (id, expected) in [
        ("mine", "CMO · Music · AsksEveryTime"),
        ("everything", "spring-launch · Everything · AsksEveryTime"),
        ("workspace", "? · Music · AsksEveryTime"),
    ] {
        let Decides::Rule(rule) = decides(id) else {
            panic!("{id}");
        };
        assert_eq!(line(&rule), expected);
    }
    for id in ["others", "speech", "limit", "missing"] {
        assert_eq!(decides(id), Decides::SomeRuleThatAsks, "{id}");
    }
}

#[test]
fn an_answer_that_does_not_come_says_why_and_is_tried_again_with_the_next_reply() {
    let mut phone = asking(&media_status());
    phone.ends(0, CHECK, End::Refused("unknown_method".into()));
    assert_eq!(
        phone.budgets.check().state,
        CheckState::CannotRead(Why::Older)
    );
    phone.waits(MINUTE);
    phone.says(0, &media_status());
    phone.ends(0, CHECK, End::Answer(br#"{"media": 4}"#.to_vec()));
    assert_eq!(phone.budgets.check().state, CheckState::Unreadable);
    assert!(phone.unexpected.is_some());
}

#[test]
fn a_balance_does_not_wait_for_the_person_to_come_back() {
    let mut phone = asking(&media_status());
    phone.ends(0, CHECK, answer(&checked()));
    phone.on(Event::Front(false));
    phone.on(Event::Front(true));
    assert!(phone.asked(0, CHECK).is_some());
    phone.on(Event::Left);
    phone.on(Event::Front(true));
    let page = phone.budgets.check();
    assert!(page.fonso.is_none() && page.project.is_none() && phone.asked(0, CHECK).is_none());
}

#[test]
fn everyone_who_can_be_chosen_stands_there_by_name() {
    let mut phone = Phone::front(1);
    let fonsos = [
        ("a", "Zoe"),
        ("b", "Élan"),
        ("c", "emma"),
        ("d", "d"),
        ("e", " "),
    ];
    phone.on(Event::Fonsos(
        fonsos.map(|(id, name)| (id.into(), text(name))).to_vec(),
    ));
    let names: Vec<String> = (phone.budgets.check().fonsos.iter())
        .map(|(_, name)| name.to_string())
        .collect();
    assert_eq!(names, ["Élan", "emma", "Zoe"]);
}
