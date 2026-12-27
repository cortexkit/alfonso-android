//! The filter of the dock: whom it lets through, what there is to choose, and what it never touches.

use std::collections::BTreeSet;

use phone_views::{
    Content, DockCommand, DockFilter, FilterFacts, FilterRow, FilterValue, Input, Part, Program,
    Reach, Saved, StoreAction, ViewId,
};

use crate::start::saved;
use crate::support::*;

fn workspace(id: &str) -> FilterValue {
    FilterValue::Workspace(id.into())
}

fn program(name: &str) -> FilterValue {
    FilterValue::Program(name.into())
}

fn label(label: &str) -> FilterValue {
    FilterValue::Label(label.into())
}

fn computer(key: &str) -> FilterValue {
    FilterValue::Computer(key.into())
}

fn project(id: &str) -> FilterValue {
    FilterValue::Project(id.into())
}

fn choose(phone: &mut Phone, value: FilterValue, is_chosen: bool) -> &mut Phone {
    phone.handle(Input::Dock(DockCommand::Filter { value, is_chosen }))
}

fn clear(phone: &mut Phone) -> &mut Phone {
    phone.handle(Input::Dock(DockCommand::ClearFilter))
}

fn pick<'a>(phone: &'a mut Phone, fonso: &str) -> &'a mut Phone {
    phone.handle(Input::Dock(DockCommand::Chosen(fonso.into())))
}

fn chosen(phone: &mut Phone) -> Option<String> {
    phone.draws();
    phone.home.facts.chosen.as_ref().map(ToString::to_string)
}

/// Who stands in the dock, by the alphabet.
fn there(phone: &mut Phone) -> Vec<String> {
    let mut dock: Vec<String> = phone.dock().iter().map(ToString::to_string).collect();
    dock.sort();
    dock
}

/// The page of the filter as it is, opened anew.
fn page(phone: &mut Phone) -> (Vec<FilterRow>, FilterFacts) {
    phone.handle(Input::ShownFilter(false));
    phone.handle(Input::ShownFilter(true));
    assert!(phone.output.changed.contains(&ViewId::Filter));
    let batch = phone.views.take(ViewId::Filter).expect("it's shown");
    let Content::Filter(news) = batch.content else {
        panic!("another page");
    };
    let phone_views::ListChange::Fresh(rows) = news.rows else {
        panic!("it begins with all rows");
    };
    (rows, news.facts)
}

/// Each row in a few words: what, its name and mark, how many, and a star when it's chosen.
fn rows(phone: &mut Phone) -> Vec<String> {
    let row = |row: FilterRow| {
        let (kind, which) = row.value.as_words();
        let name = row.name.as_deref().unwrap_or(match row.value {
            FilterValue::Program(_) => which,
            _ => "?",
        });
        let mark = row
            .mark
            .map(|mark| format!(" ({mark})"))
            .unwrap_or_default();
        let star = if row.is_chosen { "*" } else { "" };
        format!("{kind} {name}{mark} {}{star}", row.fonsos)
    };
    page(phone).0.into_iter().map(row).collect()
}

fn named(fonso: &str, labels: &[&str], project: Option<(&str, &str)>) -> Value {
    let row = with(name(fonso), value!({"labels": labels}));
    match project {
        Some((id, name)) => with(row, value!({"project": {"id": id, "name": name}})),
        None => row,
    }
}

fn in_workspace(row: Value, id: &str, name: &str) -> Value {
    with(row, value!({"workspace": {"id": id, "name": name}}))
}

fn runs_in(fonso: &str, program: &str) -> Value {
    let session = value!({"harness": program, "session": "ses-1", "state": "active"});
    with(runs(fonso), value!({"residence": session}))
}

fn all_names() -> [Value; 5] {
    [
        named("ada", &["Work", "Garden"], Some(("pj-1", "Reef"))),
        named("bo", &["Work"], Some(("pj-2", "Atlas"))),
        named("cy", &["home", "home"], Some(("pj-1", "Reef"))),
        named("dot", &[], None),
        named("eve", &["Work"], None),
    ]
}

fn on_studio() -> [Value; 3] {
    [
        in_workspace(runs_in("ada", "pi"), "ws-1", "Harbour"),
        in_workspace(runs_in("bo", "opencode"), "ws-2", "harbour view"),
        in_workspace(runs_in("cy", "opencode2"), "ws-1", "Harbour"),
    ]
}

/// Two computers with five Fonsos: ada, bo and cy on the first, dot and eve on the second.
fn world() -> Phone {
    let mut phone = Phone::with(&["studio", "attic"]);
    for computer in ["studio", "attic"] {
        phone.reads(computer, Part::Names, &names(1, &all_names()));
        let place = |(fonso, its): (&str, &str)| {
            if its == computer {
                here(fonso, 1)
            } else {
                on(fonso, 1, its)
            }
        };
        let all = [
            ("ada", "studio"),
            ("bo", "studio"),
            ("cy", "studio"),
            ("dot", "attic"),
            ("eve", "attic"),
        ];
        phone.reads(computer, Part::Places, &places(&all.map(place)));
    }
    phone
        .reads("studio", Part::Fleet, &fleet(&on_studio()))
        .reads(
            "attic",
            Part::Fleet,
            &fleet(&[runs_in("dot", "claude-code"), runs_in("eve", "pi")]),
        );
    for computer in ["studio", "attic"] {
        phone.reads(computer, Part::Questions, &value!([])).reads(
            computer,
            Part::Approvals,
            &cards(&[]),
        );
    }
    phone.draws();
    phone
}

#[test]
fn values_of_one_sort_are_alternatives_and_the_sorts_narrow_each_other() {
    let mut phone = world();
    let all = ["ada", "bo", "cy", "dot", "eve"];
    assert_eq!(there(&mut phone), all);
    assert_eq!(phone.home.facts.filter, DockFilter::Off);
    choose(&mut phone, label("Work"), true);
    assert_eq!(there(&mut phone), ["ada", "bo", "eve"]);
    assert_eq!(phone.home.facts.filter, DockFilter::On);
    choose(&mut phone, label("home"), true);
    assert_eq!(
        there(&mut phone),
        ["ada", "bo", "cy", "eve"],
        "dot has no label"
    );
    choose(&mut phone, program("pi"), true);
    assert_eq!(there(&mut phone), ["ada", "eve"]);
    choose(&mut phone, program("opencode2"), true);
    assert_eq!(
        there(&mut phone),
        ["ada", "bo", "cy", "eve"],
        "OpenCode has two words"
    );
    choose(&mut phone, computer("studio"), true);
    choose(&mut phone, project("pj-1"), true);
    assert_eq!(there(&mut phone), ["ada", "cy"]);
    choose(&mut phone, workspace("ws-1"), true);
    choose(&mut phone, label("home"), false);
    assert_eq!(there(&mut phone), ["ada"]);
    // Saying it again changes nothing, and neither does taking out what isn't chosen.
    let stored = phone.stored.len();
    choose(&mut phone, workspace("ws-1"), true);
    choose(&mut phone, workspace("ws-9"), false);
    assert_eq!((phone.draws(), phone.stored.len()), (0, stored));
    clear(&mut phone);
    assert_eq!(there(&mut phone), all);
    assert_eq!(phone.home.facts.filter, DockFilter::Off);
}

/// The screen has the names, and `broca` is called Model Runner there.
#[test]
fn programs_stand_in_the_order_of_their_names() {
    let mut phone = world();
    let attic = [runs_in("dot", "claude-code"), runs_in("eve", "broca")];
    phone.reads("attic", Part::Fleet, &fleet(&attic));
    let mut rows = rows(&mut phone);
    rows.retain(|row| row.starts_with("program"));
    let expected = ["claude-code 1", "broca 1", "opencode2 2", "pi 1"];
    assert_eq!(rows, expected.map(|row| format!("program {row}")));
    // The screen gets the program itself, and needn't know a word.
    let programs = page(&mut phone).0.into_iter().filter_map(|row| row.program);
    let programs: Vec<Program> = programs.collect();
    let expected = [
        Program::ClaudeCode,
        Program::ModelRunner,
        Program::OpenCode,
        Program::Pi,
    ];
    assert_eq!(programs, expected);
}

#[test]
fn everything_that_can_be_chosen_has_its_name_and_its_number_and_twins_stay_apart() {
    let mut phone = world();
    choose(&mut phone, label("Work"), true);
    let expected = [
        "workspace Harbour 2",
        "workspace harbour view 1",
        "program claude-code 1",
        "program opencode2 2",
        "program pi 2",
        "label Garden 1",
        "label home 1",
        "label Work 3*",
        "computer attic's name 2",
        "computer studio's name 3",
        "project Atlas 1",
        "project Reef 2",
    ];
    assert_eq!(rows(&mut phone), expected);
    assert_eq!(page(&mut phone).1, FilterFacts { fits: 3, of: 5 });

    // A tap on the open page changes only its own row.
    choose(&mut phone, label("home"), true);
    let batch = phone.views.take(ViewId::Filter).expect("something is new");
    let Content::Filter(news) = batch.content else {
        panic!("another page");
    };
    let phone_views::ListChange::Changes(steps) = &news.rows else {
        panic!("it leads on");
    };
    assert_eq!((steps.len(), news.facts.fits), (1, 4));

    // Two of the same name, one without any, and one that rests in the archive and stands in no dock.
    let mut others = all_names();
    others[0] = named("ada", &["Work"], Some(("pj-3f21", "Atlas")));
    others[1] = named("bo", &["Work"], Some(("pj-3fa0", "Atlas")));
    others[2] = named("cy", &[], Some(("pj-9", "")));
    phone.reads("studio", Part::Names, &names(2, &others));
    phone.reads("attic", Part::Names, &names(2, &others));
    let rested = [
        here("ada", 1),
        here("bo", 1),
        here("cy", 1),
        place("dot", "archived", 2),
        on("eve", 1, "attic"),
    ];
    phone.reads("studio", Part::Places, &places(&rested));
    let rows = rows(&mut phone);
    let projects: Vec<&str> = rows
        .iter()
        .map(String::as_str)
        .filter(|row| row.starts_with("project"))
        .collect();
    assert_eq!(
        projects,
        [
            "project Atlas (3f21) 1",
            "project Atlas (3fa0) 1",
            "project ? 1"
        ]
    );
    assert!(
        rows.contains(&"computer attic's name 1".to_owned()),
        "{rows:?}"
    );
}

#[test]
fn nobody_hears_of_the_page_while_it_isnt_shown() {
    let mut phone = world();
    choose(&mut phone, label("Work"), true);
    assert!(!phone.output.changed.contains(&ViewId::Filter));
    assert_eq!(phone.views.take(ViewId::Filter), None);
}

/// A question is never hidden, and neither is its number.
#[test]
fn the_bell_and_the_neighbours_of_the_page() {
    let mut phone = world();
    phone.reads("studio", Part::Questions, &value!([ask("q", "cy", 1)]));
    phone.reads("studio", Part::Approvals, &cards(&[card("el_1", "bo")]));
    let _ = phone.needs();
    let bell = phone.bell.clone();
    pick(&mut phone, "ada");
    choose(&mut phone, program("pi"), true);
    assert_eq!(there(&mut phone), ["ada", "eve"]);
    phone.draws();
    assert_eq!(
        (&bell.rows, &bell.facts),
        (&phone.bell.rows, &phone.bell.facts)
    );
    let beside = phone.views.beside(&"ada".into());
    assert_eq!(beside, ["eve".into()], "the dock goes on to eve");
    // Whoever shares something finds everybody.
    assert_eq!(phone.views.share_targets(&[], &[]).fonsos.len(), 5);
}

#[test]
fn when_the_chosen_one_falls_out_the_next_one_takes_the_middle() {
    let mut phone = world();
    pick(&mut phone, "cy");
    let dock: Vec<String> = phone.dock().iter().map(ToString::to_string).collect();
    let place = dock.iter().position(|its| its == "cy").unwrap();
    let is_there = |its: &&String| ["ada", "bo", "eve"].contains(&its.as_str());
    let next = dock[place + 1..].iter().find(is_there);
    let next = next.or_else(|| dock[..place].iter().rev().find(is_there));
    choose(&mut phone, label("Work"), true);
    assert_eq!(chosen(&mut phone).as_ref(), next);
}

#[test]
fn a_filter_that_fits_nobody_says_so_and_after_it_the_person_is_where_they_were() {
    let mut phone = world();
    pick(&mut phone, "bo");
    choose(&mut phone, program("claude-code"), true);
    choose(&mut phone, label("home"), true);
    assert_eq!(there(&mut phone), [""; 0]);
    assert_eq!(phone.home.facts.filter, DockFilter::FitsNobody);
    assert_eq!(chosen(&mut phone), None);
    assert_eq!(page(&mut phone).1, FilterFacts { fits: 0, of: 5 });
    // dot was chosen before, because it's the only one that runs in Claude Code.
    clear(&mut phone);
    assert_eq!(chosen(&mut phone).as_deref(), Some("dot"));
    // Without any Fonso it isn't the filter's fault.
    let mut nobody = studio(&[]);
    choose(&mut nobody, label("Work"), true);
    nobody.draws();
    assert_eq!(nobody.home.facts.filter, DockFilter::On);
}

#[test]
fn a_tap_on_an_alert_shows_a_hidden_one_for_as_long_as_its_chosen() {
    let mut phone = world();
    choose(&mut phone, program("pi"), true);
    pick(&mut phone, "bo");
    assert_eq!(there(&mut phone), ["ada", "bo", "eve"]);
    assert_eq!(chosen(&mut phone).as_deref(), Some("bo"));
    // It stays whatever else is chosen in the filter.
    choose(&mut phone, label("home"), true);
    assert_eq!(there(&mut phone), ["bo"]);
    assert_eq!(phone.home.facts.filter, DockFilter::On);
    choose(&mut phone, label("home"), false);
    pick(&mut phone, "eve");
    assert_eq!(there(&mut phone), ["ada", "eve"]);

    // One that fits by itself is no guest any more, and falls out like all others.
    pick(&mut phone, "bo");
    choose(&mut phone, program("opencode2"), true);
    choose(&mut phone, program("opencode2"), false);
    assert_eq!(there(&mut phone), ["ada", "eve"]);
    // Nobody can choose one that rests in the archive, and the one that is chosen stays.
    pick(&mut phone, "bo");
    phone.reads(
        "attic",
        Part::Places,
        &places(&[place("dot", "archived", 2)]),
    );
    pick(&mut phone, "dot");
    assert_eq!(chosen(&mut phone).as_deref(), Some("bo"));
    assert_eq!(there(&mut phone), ["ada", "bo", "eve"]);
}

#[test]
fn a_value_that_nobody_has_any_more_falls_out_by_itself() {
    let mut phone = world();
    choose(&mut phone, label("home"), true);
    choose(&mut phone, label("Garden"), true);
    choose(&mut phone, computer("attic"), true);
    phone.stored.clear();
    let mut others = all_names();
    others[2] = named("cy", &["Garden"], None);
    phone.reads("studio", Part::Names, &names(2, &others));
    assert_eq!(
        filters(&phone),
        [set(&[label("Garden"), computer("attic")])]
    );
    // With one computer left there's nothing to tell apart, and what was on the other one is gone, too.
    phone.pairs(&["studio"]);
    assert_eq!(filters(&phone).last(), Some(&set(&[label("Garden")])));
    assert_eq!(there(&mut phone), ["ada", "cy"]);
    assert!(
        rows(&mut phone)
            .iter()
            .all(|row| !row.starts_with("computer"))
    );
}

fn set(values: &[FilterValue]) -> BTreeSet<FilterValue> {
    values.iter().cloned().collect()
}

/// What was to be stored of the filter.
fn filters(phone: &Phone) -> Vec<BTreeSet<FilterValue>> {
    let filters = phone.stored.iter().filter_map(|action| match action {
        StoreAction::DockFilter(filter) => Some(filter.clone()),
        _ => None,
    });
    filters.collect()
}

/// A program that is restarted ends the session of each Fonso in it for a moment, and one that moves is nowhere for a moment. The dock
/// doesn't pull the page away for that.
#[test]
fn a_fonso_that_has_no_program_or_place_for_a_moment_stays_where_it_is() {
    let mut phone = world();
    choose(&mut phone, program("pi"), true);
    choose(&mut phone, computer("studio"), true);
    choose(&mut phone, workspace("ws-1"), true);
    let dock = there(&mut phone);
    assert_eq!(dock, ["ada"]);
    phone.stored.clear();
    let stopped = value!({"agentId": "ada", "activity": "unknown", "residence": null});
    phone.reads("studio", Part::Fleet, &fleet(&[stopped]));
    assert_eq!(there(&mut phone), dock);
    // Both computers say that they don't have it, and none says who does.
    phone.reads(
        "studio",
        Part::Places,
        &places(&[place("ada", "nobody knows", 2)]),
    );
    assert_eq!(there(&mut phone), dock);
    assert_eq!(filters(&phone), []);
    // In another program it's another matter.
    phone.reads("studio", Part::Places, &places(&[here("ada", 3)]));
    let moved = in_workspace(runs_in("ada", "opencode"), "ws-1", "Harbour");
    phone.reads("studio", Part::Fleet, &fleet(&[moved]));
    assert_eq!(there(&mut phone), [""; 0]);
}

/// The disk gives one part after the other, and the computers answer one after the other. Until everything is there, nobody is thrown
/// out of the dock and nothing out of the filter.
#[test]
fn after_a_start_the_filter_and_the_dock_are_as_they_were() {
    let mut before = world();
    choose(&mut before, workspace("ws-1"), true);
    choose(&mut before, label("Garden"), true);
    choose(&mut before, label("home"), true);
    pick(&mut before, "cy");
    before.handle(Input::Leaving);
    let dock: Vec<String> = before.dock().iter().map(ToString::to_string).collect();
    assert_eq!(dock.len(), 2);
    let saved = saved(&before.stored);
    assert_eq!(saved.filter.len(), 3);

    let mut phone = Phone::starts(saved.clone(), &["studio", "attic"]);
    for computer in ["studio", "attic"] {
        for part in [Part::Names, Part::Places, Part::Fleet] {
            let body = before.stored_part(computer, part).1;
            phone.restores(computer, part, &body, START);
            assert_eq!(phone.dock(), dock, "{computer} {part:?}");
            assert_eq!(chosen(&mut phone).as_deref(), Some("cy"));
        }
    }
    assert_eq!(filters(&phone), []);

    // The same without a disk: only the choices of the person are there.
    let mut phone = Phone::starts(saved, &["studio", "attic"]);
    phone.reach("studio", Reach::Answering);
    phone.reads("studio", Part::Names, &names(1, &all_names()));
    assert_eq!(phone.dock(), dock);
    let all = [
        here("ada", 1),
        here("bo", 1),
        here("cy", 1),
        on("dot", 1, "attic"),
        on("eve", 1, "attic"),
    ];
    phone.reads("studio", Part::Places, &places(&all));
    phone.reads("studio", Part::Fleet, &fleet(&on_studio()));
    assert_eq!(phone.dock(), dock);
    assert_eq!(filters(&phone), [], "attic hasn't said anything yet");
}

#[test]
fn the_one_that_was_chosen_last_is_there_after_a_start_although_it_doesnt_fit() {
    let mut before = world();
    choose(&mut before, program("pi"), true);
    pick(&mut before, "bo");
    before.handle(Input::Leaving);
    let mut phone = Phone::starts(saved(&before.stored), &["studio", "attic"]);
    for computer in ["studio", "attic"] {
        for part in [Part::Names, Part::Places, Part::Fleet] {
            let body = before.stored_part(computer, part).1;
            phone.restores(computer, part, &body, START);
        }
    }
    assert_eq!(chosen(&mut phone).as_deref(), Some("bo"));
    pick(&mut phone, "ada");
    assert_eq!(there(&mut phone), ["ada", "eve"]);
}

#[test]
fn a_filter_is_written_at_once_and_only_when_its_another_one() {
    let mut phone = Phone::starts(Saved::default(), &["studio"]);
    for name in ["a", "b"] {
        choose(&mut phone, label(name), true);
    }
    clear(&mut phone);
    clear(&mut phone);
    let a = set(&[label("a")]);
    let both = set(&[label("a"), label("b")]);
    assert_eq!(filters(&phone), [a, both, BTreeSet::new()]);
}
