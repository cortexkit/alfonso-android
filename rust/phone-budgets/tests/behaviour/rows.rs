//! What stands on the page, section by section.

use crate::support::*;

fn only(phone: &Phone, section: Section) -> Row {
    let mut rows = phone.rows(section);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    rows.remove(0)
}

fn overall(day: Value) -> Amount {
    let phone = Phone::with(&with(
        status(Some(1), 0, 0),
        json!({"overall": {"day": day, "month": period(0)}}),
    ));
    only(&phone, Section::Overall).amounts.unwrap().today
}

fn report(machine: usize, more: Value) -> Value {
    let report = json!({
        "computer": MACHINES[machine], "limits_match": true, "stale": false, "this": machine == 0, "time_zone": "UTC",
        "written_at_ms": NOW,
    });
    with(report, more)
}

/// A status with these reports and parts.
fn shared(reports: &[Value], day: Value, month: Value) -> Value {
    let part = |shares: Value| with(period(0), json!({"by_computer": shares}));
    with(
        status(Some(1), 0, 0),
        json!({"computers": reports, "overall": {"day": part(day), "month": part(month)}}),
    )
}

type ComputerRow = (WhichComputer, Reported, Vec<Difference>, Amounts, Vec<Note>);

fn computers(phone: &Phone) -> Vec<ComputerRow> {
    (phone.rows(Section::Computers).into_iter())
        .map(|row| match row.what {
            What::Computer {
                computer,
                report,
                differs,
            } => (computer, report, differs, row.amounts.unwrap(), row.notes),
            other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn the_sections_show_limits_reached_before_what_happens_at_a_limit() {
    let mut phone = Phone::with(&with(
        shared(
            &[report(0, json!({})), report(1, json!({}))],
            json!({}),
            json!({}),
        ),
        json!({
            "unknown_payer": [{"credential_id": "apikey:x", "calls_this_month": 1}],
            "alfonso_default": {"day_nanos": 1}, "alfonso": {"ada": sums(1, 1)}, "project": {"app": sums(1, 1)},
            "sign_in": {"apikey:y": sums(1, 1)},
        }),
    ));
    let limit = json!({"scope": "overall", "period": "day", "limit_nanos": 1});
    let event = json!({"at_ms": 1, "cursor": "c1", "decision": "refuse", "limit": limit});
    phone.ends(
        0,
        EVENTS,
        answer(&json!({"rows": [event], "through": "c1"})),
    );
    let mut sections: Vec<Section> = phone.shown().rows.iter().map(|row| row.section).collect();
    assert!(sections.is_sorted());
    sections.dedup();
    assert_eq!(
        sections,
        [
            Section::About,
            Section::Uncounted,
            Section::Overall,
            Section::Computers,
            Section::Fonsos,
            Section::Projects,
            Section::SignIns,
            Section::Media,
            Section::Reached,
            Section::AtLimit,
        ]
    );
    let bare = Phone::with(&without(status(Some(1), 0, 0), "media"));
    let mut sections: Vec<Section> = bare.shown().rows.iter().map(|row| row.section).collect();
    sections.dedup();
    let always = [
        Section::About,
        Section::Overall,
        Section::Fonsos,
        Section::AtLimit,
    ];
    assert_eq!(sections, always, "one computer alone has no part");
}

#[test]
fn an_amount_is_the_sum_of_its_three_parts_and_no_size_is_too_large() {
    let day = json!({
        "priced_nanos": u64::MAX, "held_nanos": u64::MAX, "estimated_nanos": u64::MAX, "reached": false,
        "limit_nanos": u64::MAX,
    });
    let amount = overall(day);
    assert_eq!(amount.spent, Some(3 * Nanos::from(u64::MAX)));
    assert_eq!(amount.bar.unwrap().filled, 1_000);
    // One more or less at the end isn't lost, as it would be in a floating number.
    let amount = overall(limited(u64::MAX - 1, u64::MAX));
    assert_eq!(amount.spent, Some(Nanos::from(u64::MAX) - 1));
    assert_eq!(amount.bar.unwrap().filled, 999);
}

#[test]
fn the_bar_is_amber_from_four_fifths_and_red_while_the_amount_fills_the_limit() {
    let bar = |day| overall(day).bar.map(|bar| (bar.filled, bar.tone));
    assert_eq!(bar(limited(79, 100)), Some((790, Tone::Green)));
    assert_eq!(bar(limited(80, 100)), Some((800, Tone::Amber)));
    assert_eq!(
        bar(limited(799_999_999, 1_000_000_000)),
        Some((799, Tone::Green))
    );
    assert_eq!(bar(limited(99, 100)), Some((990, Tone::Amber)));
    let reached = limited(100, 100);
    assert_eq!(bar(reached.clone()), Some((1_000, Tone::Red)));
    assert_eq!(bar(limited(120, 100)), Some((1_000, Tone::Red)));
    // Something was refused earlier today, and there is room again.
    let earlier = with(limited(20, 500), json!({"reached": true}));
    assert_eq!(bar(earlier.clone()), Some((40, Tone::Green)));
    assert_eq!(bar(period(1_000)), None);
    assert_eq!(bar(limited(1, 0)), Some((1_000, Tone::Red)));
    assert_eq!(bar(limited(0, 0)), Some((0, Tone::Red)));

    for (word, mark) in [
        ("refuse", AtLimit::Refuses),
        ("card", AtLimit::AsksFirst),
        ("barter", AtLimit::Refuses),
    ] {
        let status = with(
            status(Some(1), 0, 0),
            json!({"at_limit": word, "overall": {"day": reached, "month": period(0)}}),
        );
        let phone = Phone::with(&status);
        let row = only(&phone, Section::Overall);
        assert_eq!(row.amounts.unwrap().mark, Some(mark));
        let says_it =
            (phone.rows(Section::AtLimit).iter()).any(|row| matches!(row.what, What::AtLimit(_)));
        assert_eq!(says_it, word != "barter");
    }

    let status = with(
        status(Some(1), 0, 0),
        json!({"overall": {"day": earlier, "month": period(0)}}),
    );
    let phone = Phone::with(&status);
    assert_eq!(only(&phone, Section::Overall).amounts.unwrap().mark, None);
}

#[test]
fn what_is_held_and_what_has_no_price_yet_stand_below_the_sum() {
    let day = with(period(5), json!({"held_nanos": 3}));
    let phone = Phone::with(&with(
        status(Some(1), 0, 0),
        json!({"overall": {"day": day, "month": period(9)}, "unresolved_unmatched_metered_calls": 2}),
    ));
    let row = only(&phone, Section::Overall);
    assert_eq!(
        row.notes,
        [
            Note::HeldToday { nano_usd: 3 },
            Note::NotPriced { calls: 2 }
        ]
    );
}

#[test]
fn a_part_that_nobody_reported_has_no_amount_and_one_of_zero_has() {
    let phone = Phone::with(&shared(
        &[report(0, json!({})), report(1, json!({"name": "Workshop"}))],
        json!({MACHINES[0]: spend(4)}),
        json!({MACHINES[0]: spend(6), MACHINES[1]: spend(0)}),
    ));
    let rows = computers(&phone);
    assert_eq!(rows.len(), 2);
    let (computer, _, _, amounts, notes) = &rows[1];
    assert_eq!((amounts.today.spent, amounts.month.spent), (None, Some(0)));
    assert_eq!((amounts.today.bar, amounts.today.limit), (None, None));
    assert_eq!(notes[..], [Note::CountsOnlyFor(Span::Month)]);
    assert!(computer.paired.is_none(), "it isn't paired");
    assert_eq!(computer.reported.as_deref(), Some("Workshop"));
}

#[test]
fn every_computer_has_a_row_whoever_knows_of_it() {
    let mut phone = Phone::front(3);
    phone.says(
        0,
        &shared(
            &[report(0, json!({"name": "Studio Desk"}))],
            json!({MACHINES[0]: spend(4), "another": spend(5)}),
            json!({}),
        ),
    );
    let names = |phone: &Phone| -> Vec<Option<String>> {
        let name = |computer: WhichComputer| {
            let paired = computer.paired.map(|paired| paired.name.to_string());
            paired.or(computer.reported.map(|name| name.to_string()))
        };
        computers(phone)
            .into_iter()
            .map(|row| name(row.0))
            .collect()
    };
    let some = |name: &str| Some(name.to_owned());
    assert_eq!(
        names(&phone),
        [some("studio"), None, some("mbp"), some("attic")]
    );
    let rows = computers(&phone);
    for (_, report, differs, amounts, notes) in &rows[2..] {
        assert_eq!(
            (report, amounts.today.spent, amounts.month.spent),
            (&Reported::Nothing, None, None)
        );
        assert!(notes.is_empty() && differs.is_empty());
    }

    // A computer whose id isn't known may be the one that nobody has a name for, so it isn't said to have reported nothing.
    let mut phone = Phone::new(1);
    let nameless = Computer {
        machine: None,
        ..computer(1)
    };
    phone.on(Event::Computers(vec![computer(0), nameless]));
    phone.on(Event::Front(true));
    let both = shared(
        &[report(0, json!({})), report(1, json!({"name": "Workshop"}))],
        json!({MACHINES[0]: spend(4), MACHINES[1]: spend(5)}),
        json!({}),
    );
    phone.says(0, &both);
    assert_eq!(names(&phone), [some("studio"), some("Workshop")]);
    // Its own reply says who it is.
    let own = [report(1, json!({"this": true}))];
    phone.says(
        1,
        &with(
            shared(&own, json!({}), json!({})),
            json!({"synced_at_ms": 0}),
        ),
    );
    assert_eq!(names(&phone), [some("studio"), some("mbp")]);
}

/// After a restore from a backup, or when one has taken the id of the other. Its own report calls itself by a name, too, and that is of no more use.
#[test]
fn a_part_of_an_id_that_two_paired_computers_have_names_neither() {
    let mut phone = Phone::new(1);
    let twin = Computer {
        machine: Some(MACHINES[1].into()),
        ..computer(2)
    };
    phone.on(Event::Computers(vec![computer(0), computer(1), twin]));
    phone.on(Event::Front(true));
    let both = shared(
        &[report(0, json!({})), report(1, json!({"name": "Workshop"}))],
        json!({MACHINES[0]: spend(4), MACHINES[1]: spend(5)}),
        json!({}),
    );
    phone.says(0, &both);
    let rows = computers(&phone);
    let names: Vec<_> = rows.iter().map(|row| row.0.paired.is_some()).collect();
    assert_eq!(names, [true, false]);
    assert_eq!(rows[1].0.reported, None);
}

#[test]
fn a_report_gets_old_while_the_page_stands_open() {
    let mut phone = Phone::with(&shared(
        &[
            report(0, json!({})),
            report(1, json!({})),
            report(2, json!({"stale": true})),
        ],
        json!({MACHINES[0]: spend(4), MACHINES[1]: spend(5), MACHINES[2]: spend(6)}),
        json!({MACHINES[0]: spend(4), MACHINES[1]: spend(5), MACHINES[2]: spend(6)}),
    ));
    let watch = phone.watch_of(0);
    phone.on(Event::WatchStands(watch));
    let rows = computers(&phone);
    assert_eq!(
        (rows[1].1, rows[2].1),
        (Reported::At { at: NOW }, Reported::OutOfDate { at: NOW })
    );
    assert_eq!(rows[2].4, [Note::IncludesLastReport]);
    let changes_at = phone.shown().changes_at.unwrap();
    phone.waits(5 * MINUTE);
    assert_eq!(
        computers(&phone)[1].1,
        Reported::At { at: NOW },
        "exactly five minutes are still fine"
    );
    phone.waits(1);
    assert_eq!(
        (phone.now.real, phone.shown().changes_at),
        (changes_at, None)
    );
    let row = &computers(&phone)[1];
    assert_eq!(
        (row.1, &row.4[..]),
        (
            Reported::OutOfDate { at: NOW },
            &[Note::IncludesLastReport][..]
        )
    );
}

#[test]
fn a_computer_that_stops_without_the_others_says_that_it_has_not_heard_of_them() {
    let reports = [
        report(0, json!({"written_at_ms": null})),
        report(1, json!({"written_at_ms": null})),
    ];
    let all = shared(&reports, json!({MACHINES[0]: spend(1)}), json!({}));
    for (word, synced_at, report) in [
        ("stop", None, Reported::NotSynced),
        ("stop_paid_work", None, Reported::NotSynced),
        ("stop", Some(1), Reported::At { at: NOW }),
        ("keep_going", None, Reported::At { at: NOW }),
    ] {
        let more = json!({"when_unreachable": word, "synced_at_ms": synced_at});
        let rows = computers(&Phone::with(&with(all.clone(), more)));
        assert_eq!(
            (rows[0].1, rows[1].1),
            (report, Reported::Nothing),
            "{word}"
        );
    }
}

#[test]
fn the_parts_of_an_amount_are_told_when_not_all_is_charged() {
    let open = json!({"priced_nanos": 1, "held_nanos": 2, "estimated_nanos": 3});
    let phone = Phone::with(&shared(
        &[
            report(0, json!({})),
            report(1, json!({})),
            report(2, json!({})),
        ],
        json!({MACHINES[0]: open, MACHINES[1]: spend(5), MACHINES[2]: spend(5)}),
        json!({MACHINES[0]: open, MACHINES[1]: open, MACHINES[2]: spend(5)}),
    ));
    let parts = |of| Note::Parts {
        of,
        charged: 1,
        held: 2,
        estimated: 3,
    };
    let notes: Vec<Vec<Note>> = computers(&phone).into_iter().map(|row| row.4).collect();
    assert_eq!(
        notes,
        [vec![parts(Span::Day)], vec![parts(Span::Month)], vec![]]
    );
}

#[test]
fn what_is_set_differently_is_said_as_far_as_it_is_known() {
    let unknown = json!({"what": "colour", "here": "red", "there": "blue"});
    let half = json!({"what": "time_zone", "here": "UTC"});
    let limits = json!({"what": "limits"});
    for (more, expected) in [
        (json!({"limits_match": true, "differs": []}), vec![]),
        (json!({"limits_match": false}), vec![Difference::Something]),
        (
            json!({"limits_match": false, "differs": "later"}),
            vec![Difference::Something],
        ),
        (
            json!({"limits_match": false, "differs": [unknown, half, 7]}),
            vec![Difference::Something],
        ),
        (
            json!({"limits_match": false, "differs": [unknown, limits]}),
            vec![Difference::Limits],
        ),
    ] {
        let reports = [report(0, json!({})), report(1, more.clone())];
        let phone = Phone::with(&shared(&reports, json!({}), json!({})));
        assert_eq!(computers(&phone)[1].2, expected, "{more}");
        let What::About { differ, .. } = only(&phone, Section::About).what else {
            panic!("the first row");
        };
        assert_eq!(differ.len(), usize::from(!expected.is_empty()), "{more}");
    }
}

fn fonsos_status() -> Value {
    let own = |sums: Value| {
        with(
            sums,
            json!({"month": with(limited(0, 9), json!({"source": "override"}))}),
        )
    };
    let default = with(limited(900, 9), json!({"source": "default"}));
    with(
        status(Some(1), 0, 0),
        json!({"alfonso": {
            "z": sums(0, 0), "one": sums(0, 700), "own": own(sums(0, 0)), "two": sums(0, 50),
            "day": {"day": default, "month": period(0)}, "nobody": sums(0, 60),
        }}),
    )
}

#[test]
fn the_most_expensive_come_first_and_the_rest_is_one_row_that_opens_in_place() {
    let mut phone = Phone::with(&fonsos_status());
    let names = [
        ("z", "Zephyr"),
        ("one", "First"),
        ("own", "Own"),
        ("two", "Second"),
        ("day", "Day"),
        ("not-mentioned", "Élan"),
        // An id in the place of a name is none.
        ("nameless", "nameless"),
    ];
    let names = names.map(|(id, name)| (id.into(), text(name)));
    phone.on(Event::Fonsos(names.to_vec()));
    assert_eq!(phone.fonsos(), ["First", "?", "Second", "Own", "+3"]);
    let own_limits: Vec<bool> = (phone.rows(Section::Fonsos).iter())
        .filter_map(|row| match row.what {
            What::Fonso { own_limits, .. } => Some(own_limits),
            _ => None,
        })
        .collect();
    assert_eq!(own_limits, [false, false, false, true]);

    phone.on(Event::Unfold(ShortList::Projects, true));
    assert_eq!(phone.fonsos().len(), 5);
    phone.on(Event::Unfold(ShortList::Fonsos, true));
    assert_eq!(
        phone.fonsos(),
        ["First", "?", "Second", "Own", "+3", "Day", "Élan", "Zephyr"]
    );
    let rows = phone.rows(Section::Fonsos);
    let folded: Vec<&Row> = (rows.iter())
        .filter(|row| matches!(row.what, What::Fonso { folded: true, .. }))
        .collect();
    assert_eq!(folded.len(), 3);
    assert_eq!(
        folded[1].amounts, None,
        "the Tracker says nothing about this one, so it isn't $0"
    );
    assert_eq!(folded[2].amounts.unwrap().month.spent, Some(0));

    phone.on(Event::Front(false));
    assert_eq!(
        phone.fonsos().len(),
        8,
        "it's only the app that went to the back"
    );
    phone.on(Event::Left);
    assert_eq!(phone.fonsos().len(), 5);
}

#[test]
fn the_limits_for_every_fonso_stand_first_without_an_amount() {
    let phone = Phone::with(&with(
        status(Some(1), 0, 0),
        json!({"alfonso_default": {"month_nanos": 7}}),
    ));
    let row = phone.rows(Section::Fonsos).remove(0);
    assert_eq!(row.what, What::EveryFonso);
    let amounts = row.amounts.unwrap();
    assert_eq!((amounts.today.limit, amounts.month.limit), (None, Some(7)));
    assert_eq!((amounts.month.spent, amounts.month.bar), (None, None));
}

#[test]
fn projects_and_sign_ins_fold_too_and_only_the_named_sign_ins_are_there() {
    let limit = json!({"day": limited(0, 1), "month": period(0)});
    let mut phone = Phone::with(&with(
        status(Some(1), 0, 0),
        json!({
            "project": {"a": sums(0, 1), "b": limit, "c": sums(0, 0)},
            "sign_in": {"apikey:x": sums(0, 1), "apikey:y": sums(0, 0)},
        }),
    ));
    let project = |id: &str, name: &str| Project {
        id: text(id),
        name: text(name),
        workspace: Some(text("Team")),
    };
    phone.on(Event::Projects(vec![
        project("a", "App"),
        project("d", "Docs"),
    ]));
    let sign_in = |id: &str| SignIn {
        id: text(id),
        provider: text("x"),
        name: text("X Cloud"),
        label: Some(text("work")),
    };
    phone.on(Event::SignIns(vec![
        sign_in("apikey:x"),
        sign_in("apikey:z"),
    ]));
    let whats = |section| -> Vec<What> {
        phone
            .rows(section)
            .into_iter()
            .map(|row| row.what)
            .collect()
    };
    let named = What::Project {
        name: Some(text("App")),
        workspace: Some(text("Team")),
        folded: false,
    };
    let nameless = What::Project {
        name: None,
        workspace: None,
        folded: false,
    };
    let more = |list, count| What::More {
        list,
        count,
        is_open: false,
    };
    assert_eq!(
        whats(Section::Projects),
        [named, nameless, more(ShortList::Projects, 2)]
    );
    let name = SignInName {
        provider: text("x"),
        name: text("X Cloud"),
        label: Some(text("work")),
    };
    let named = What::SignIn {
        name: Some(name),
        folded: false,
    };
    assert_eq!(
        whats(Section::SignIns),
        [named, more(ShortList::SignIns, 1)]
    );
}

#[test]
fn a_key_without_a_payer_is_called_by_its_provider_if_the_app_knows_that() {
    let keys = json!([
        {"credential_id": "apikey:openrouter", "calls_this_month": 214},
        {"credential_id": "apikey:openrouter:work", "calls_this_month": 3},
        {"credential_id": "apikey:other", "calls_this_month": 2},
        {"credential_id": 7},
        {"credential_id": "oauth:openrouter", "calls_this_month": 1},
    ]);
    let mut phone = Phone::with(&with(status(Some(1), 0, 0), json!({"unknown_payer": keys})));
    phone.on(Event::Providers(vec![(
        text("openrouter"),
        text("OpenRouter"),
    )]));
    let names = |phone: &Phone| -> Vec<(Option<String>, u64)> {
        let name = |row: Row| match row.what {
            What::Uncounted { name, calls, .. } => (name.map(|name| name.name.to_string()), calls),
            other => panic!("{other:?}"),
        };
        phone
            .rows(Section::Uncounted)
            .into_iter()
            .map(name)
            .collect()
    };
    let some = |name: &str| Some(name.to_owned());
    let expected = [
        (some("OpenRouter"), 214),
        (some("OpenRouter"), 3),
        (None, 2),
        (None, 1),
    ];
    assert_eq!(names(&phone), expected);
    phone.on(Event::SignIns(vec![SignIn {
        id: text("apikey:other"),
        provider: text("other"),
        name: text("Other"),
        label: None,
    }]));
    assert_eq!(names(&phone)[2].0, some("Other"));
    let later = with(status(Some(1), 0, 0), json!({"unknown_payer": "later"}));
    assert!(Phone::with(&later).rows(Section::Uncounted).is_empty());
}

#[test]
fn whether_there_are_limits_leaves_the_rules_for_media_out() {
    let no_limits = |status: &Value| match only(&Phone::with(status), Section::About).what {
        What::About { no_limits, .. } => no_limits,
        other => panic!("{other:?}"),
    };
    let rule = json!([{"scope": "overall", "covers": "video", "mode": "limit", "period": "day", "limit_nanos": 1}]);
    assert!(no_limits(&with(
        status(Some(1), 0, 0),
        json!({"media": rule})
    )));
    let limit = json!({"day": period(0), "month": limited(0, 1)});
    for more in [
        json!({"overall": limit}),
        json!({"alfonso_default": {"day_nanos": 0}}),
        json!({"alfonso": {"ada": limit}}),
        json!({"project": {"app": limit}}),
        json!({"sign_in": {"apikey:x": limit}}),
    ] {
        assert!(
            !no_limits(&with(status(Some(1), 0, 0), more.clone())),
            "{more}"
        );
    }
}

#[test]
fn what_happens_without_the_others_has_a_word_about_media_of_its_own() {
    let rule = |shares: Value| {
        json!([{"scope": "overall", "covers": "video", "mode": "limit", "period": "day", "limit_nanos": 1,
            "by_computer": shares}])
    };
    let together = rule(json!({MACHINES[0]: spend(1)}));
    for (word, media, expected) in [
        (
            "keep_going",
            &together,
            Some((WhenUnreachable::KeepsGoing, false)),
        ),
        (
            "stop",
            &together,
            Some((WhenUnreachable::StopsPaidWork, true)),
        ),
        (
            "stop",
            &rule(json!({})),
            Some((WhenUnreachable::StopsPaidWork, false)),
        ),
        ("barter", &together, None),
    ] {
        let more = json!({"when_unreachable": word, "media": media});
        let phone = Phone::with(&with(status(Some(1), 0, 0), more));
        let found = (phone.rows(Section::AtLimit).into_iter()).find_map(|row| match row.what {
            What::WhenUnreachable {
                does,
                media_goes_on,
            } => Some((does, media_goes_on)),
            _ => None,
        });
        assert_eq!(found, expected, "{word}");
    }
}

/// A list on the screen with two rows of one key ends the app.
#[test]
fn no_two_rows_have_the_same_key() {
    let key = json!({"credential_id": "apikey:x", "calls_this_month": 1});
    let rule = json!({"scope": "overall", "covers": "video", "mode": "ask"});
    let phone = Phone::with(&with(
        status(Some(1), 0, 0),
        json!({"unknown_payer": [key, key, key], "media": [rule, rule], "alfonso": {"more": sums(0, 1)}}),
    ));
    let mut keys: Vec<RowKey> = phone.shown().rows.into_iter().map(|row| row.key).collect();
    let count = keys.len();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), count);
}
