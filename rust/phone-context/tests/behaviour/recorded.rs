//! The recorded answers, as whole pages in a text that a person can read through.

use std::{fmt::Write, fs, path::Path};

use phone_context::{Event, Fills, Older, StepRow, StepsStand, Tokens};

use crate::support::*;

fn files(folder: &Path, names: &mut Vec<String>, below: &Path) {
    for entry in fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            files(&path, names, below);
        } else if path.extension().is_some_and(|its| its == "json") {
            let name = path.strip_prefix(below).expect("below it");
            names.push(name.to_str().expect("a name").replace('\\', "/"));
        }
    }
}

/// `pages.txt` has the page of each recorded answer. After a change that is meant, `PHONE_CONTEXT_PAGES=write` writes the file
/// anew, and the difference is read like any other code.
#[test]
fn every_recorded_answer_shows_its_page() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixtures = here.join("fixtures");
    let mut names = Vec::new();
    files(&fixtures, &mut names, &fixtures);
    names.sort();
    assert!(names.len() > 70, "the samples are missing");
    let sums = fs::read_to_string(fixtures.join("SHA256SUMS")).expect("the checksums");
    let listed: Vec<&str> = sums.lines().map(|line| &line[66..]).collect();
    assert_eq!(listed, names);

    let mut pages = String::new();
    for name in &names {
        let text = fs::read_to_string(fixtures.join(name)).expect("a file");
        let sample: Value = serde_json::from_str(&text).expect("JSON");
        writeln!(pages, "== {name}\n{}\n", shown(name, &text, &sample)).expect("a text");
    }
    let path = here.join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_CONTEXT_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &pages).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in pages.split("\n== ").zip(expected.split("\n== ")) {
        assert!(
            one == other,
            "the page is another one:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

fn shown(name: &str, as_it_came: &str, sample: &Value) -> String {
    let folder = name;
    let (_, file) = name.rsplit_once('/').expect("a folder");
    if folder.starts_with("usage-steps-context-v1/") {
        return snapshots(sample);
    }
    if folder.starts_with("mc-") {
        return match sample["request"]["method"].as_str().expect("a method") {
            "context.watch" => context_notice(sample),
            WHY => reasons(sample),
            _ => section(sample),
        };
    }
    if folder.starts_with("usage-cache-steps-history") {
        return way_back(file, sample);
    }
    if file.contains("request") {
        return request(file, sample);
    }
    if file.starts_with("notice") {
        return feed_notice(sample);
    }
    let answer = sample.get("result").unwrap_or(sample);
    if let Some(code) = sample["error"]["code"].as_str() {
        let mut phone = Phone::new();
        phone.stands(FEED_WATCH);
        phone.fails(HISTORY, refused(code));
        phone.answers(FEED, &page(&[], None, "c1"));
        return format!(
            "the older steps are refused with {code}\n{}",
            steps_of(&phone)
        );
    }
    if answer.get("rows").is_some() {
        return feed(as_it_came, answer["rows"][0].clone());
    }
    if answer.get("steps").is_some() {
        return history(as_it_came, answer);
    }
    assert!(file.starts_with("row-"), "nobody reads {name}");
    let page = format!(r#"{{"rows":[{as_it_came}],"next":null,"through":"c1"}}"#);
    feed(&page, sample.clone())
}

fn snapshots(sample: &Value) -> String {
    let cases = sample.as_array().expect("recorded exchanges");
    assert_eq!(cases.len(), 7);
    let parts = |case: usize| (&cases[case]["request"], &cases[case]["reply"]);
    let (first, latest_two) = parts(0);
    assert_eq!(first["params"]["limit"], 2);
    let mut phone = snapshot_phone("chat");
    assert_eq!(phone.last(SNAPSHOT), &parts(3).0["params"]);
    phone.notice(FEED_WATCH, &json!({"through": "c3"}));
    phone.answers(SNAPSHOT, latest_two);
    assert_eq!(phone.screen.ids(), ["third", "second"]);
    assert_eq!(phone.facts().steps, StepsStand::Current);
    assert_eq!(phone.count(FEED), 0);
    assert_eq!(phone.facts().older, Older::Exist);

    phone.nears_the_end();
    let (older, first_step) = parts(1);
    assert_eq!(phone.last(SNAPSHOT), &older["params"]);
    phone.answers(SNAPSHOT, first_step);
    assert_eq!(phone.facts().older, Older::Nothing);
    assert_eq!(phone.screen.ids(), ["third", "second", "first"]);
    phone.notice(FEED_WATCH, &json!({"through": "c6"}));
    let (feed, more) = parts(2);
    let sent = with(feed["params"].clone(), json!({"limit": 200}));
    assert_eq!(
        phone.last(FEED),
        &sent,
        "the older page's through is not a live position"
    );
    phone.answers(FEED, more);
    assert_eq!(phone.screen.ids(), ["fourth", "third", "second", "first"]);

    let (request, all) = parts(3);
    let mut full = snapshot_phone("chat");
    assert_eq!(full.last(SNAPSHOT), &request["params"]);
    full.answers(SNAPSHOT, all);
    assert_eq!(phone.screen.rows, full.screen.rows);

    let (request, unmanaged) = parts(4);
    assert_eq!(request["params"]["origin"], "unmanaged");
    let mut outside = snapshot_phone("chat");
    assert!(outside.last(SNAPSHOT).get("origin").is_none());
    outside.answers(SNAPSHOT, unmanaged);
    assert_eq!(outside.screen.ids(), ["outside"]);

    let (request, empty) = parts(5);
    let quiet = quiet_snapshot(request, empty);

    let (request, failed) = parts(6);
    let mut stops = snapshot_phone("stops");
    assert_eq!(
        stops.last(SNAPSHOT)["session"],
        request["params"]["session"]
    );
    stops.answers(SNAPSHOT, failed);
    assert_eq!(stops.screen.ids(), ["failed-2", "failed-1"]);
    stops.answers(RUNNER, &runner("runs"));
    stops.answers(SECTION, &not_managed());
    assert_eq!(
        stops.facts().fills,
        Fills::NotManaged {
            provider: Some(Tokens {
                count: 64,
                is_estimate: true
            }),
        }
    );
    assert_eq!(stops.facts().cache.steps, 2);

    format!(
        "newest: {:?}\nolder: {:?}\nupdated: {:?}\nwhole: {:?}\nunmanaged: {:?}\nquiet: {:?}\nfailed: {:?}, {}",
        ["third", "second"],
        ["third", "second", "first"],
        phone.screen.ids(),
        full.screen.ids(),
        outside.screen.ids(),
        quiet.screen.ids(),
        stops.screen.ids(),
        64
    )
}

fn snapshot_phone(session: &str) -> Phone {
    let mut phone = Phone::alone();
    phone.tracker_session(Some(1), true);
    phone.opens("ag_fay", "pi", session);
    phone.stands(FEED_WATCH);
    phone
}

fn quiet_snapshot(request: &Value, answer: &Value) -> Phone {
    let mut phone = snapshot_phone("quiet");
    assert_eq!(phone.last(SNAPSHOT), &request["params"]);
    phone.answers(SNAPSHOT, answer);
    assert!(phone.screen.rows.is_empty());
    assert_eq!(phone.facts().steps, StepsStand::Current);
    let asked: Vec<_> = phone
        .asked
        .iter()
        .map(|(op, _)| *op)
        .filter(|op| [FEED_WATCH, SNAPSHOT, FEED, HISTORY].contains(op))
        .collect();
    assert_eq!(asked, [FEED_WATCH, SNAPSHOT]);
    phone
}

#[test]
fn a_quiet_chat_costs_one_watch_and_one_question() {
    let text = include_str!("../../fixtures/usage-steps-context-v1/cases.json");
    let cases: Value = serde_json::from_str(text).expect("recorded exchanges");
    quiet_snapshot(&cases[5]["request"], &cases[5]["reply"]);
}

fn text(value: &Value, or: &str) -> String {
    value.as_str().unwrap_or(or).to_owned()
}

/// A tab whose chat is this one.
fn tab(harness: &str, session: &str) -> Phone {
    let mut phone = Phone::alone();
    phone.session(Some(1));
    phone.opens("ag_fay", harness, session);
    phone
}

fn feed(body: &str, first: Value) -> String {
    let mut phone = tab(
        &text(&first["harness"], "pi"),
        &text(&first["session"], "s1"),
    );
    phone.stands(FEED_WATCH);
    phone.answers(HISTORY, &older(&[], false));
    phone.answers_exactly(FEED, body);
    steps_of(&phone)
}

fn history(body: &str, answer: &Value) -> String {
    let named = |name: &str| text(&answer[name], "");
    let mut phone = tab(&named("harness"), &named("session"));
    phone.stands(FEED_WATCH);
    phone.answers_exactly(HISTORY, body);
    phone.answers(FEED, &page(&[], None, "c1"));
    steps_of(&phone)
}

/// The recorded chats back to their first step, as far as this file goes, and how a page is refused.
fn way_back(file: &str, sample: &Value) -> String {
    let read = |name: &str| {
        let folder = "fixtures/usage-cache-steps-history-v1";
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(folder)
            .join(name);
        fs::read_to_string(path).expect("a page")
    };
    let runner = ("broca", "ses_ck_runner_chat");
    let its = [
        ("reply-model-runner-1-newest.json", None),
        ("reply-model-runner-2-middle.json", Some(8)),
        ("reply-model-runner-3-oldest.json", Some(4)),
    ];
    let omp = ("omp", "ses_ck_omp_chat");
    let omps = [
        ("reply-omp-1-newest.json", None),
        ("reply-omp-2-oldest.json", Some(11)),
    ];
    let goes = |(harness, session): (&str, &str), pages: &[(&str, Option<u64>)]| {
        let mut phone = tab(harness, session);
        phone.stands(FEED_WATCH);
        for (name, before) in pages {
            if let Some(before) = before {
                phone.nears_the_end();
                assert_eq!(phone.last(HISTORY)["before_cursor"], *before);
            }
            phone.answers_exactly(HISTORY, &read(name));
            if before.is_none() {
                phone.answers(FEED, &page(&[], None, "c1"));
            }
        }
        phone
    };
    if let Some(end) = its.iter().position(|(name, _)| *name == file) {
        return steps_of(&goes(runner, &its[..=end]));
    }
    if let Some(end) = omps.iter().position(|(name, _)| *name == file) {
        return steps_of(&goes(omp, &omps[..=end]));
    }
    if file == "request-before-cursor.json" {
        let mut phone = goes(runner, &its[..1]);
        phone.nears_the_end();
        // The service has recorded it with two steps for each page.
        let recorded = with(sample["params"].clone(), json!({"limit": 500}));
        assert_eq!(*phone.last(HISTORY), recorded);
        assert_eq!(
            phone.open[&phone.number(HISTORY)].operation,
            sample["method"]
        );
        return "the app asks the same for a page, for 500 steps".to_owned();
    }
    let code = sample["error"]["code"].as_str().expect("a refusal");
    let mut phone = goes(omp, &omps[..1]);
    phone.nears_the_end();
    phone.fails(HISTORY, refused(code));
    let first = phone.facts().older;
    // The newest ones are read again, and bring a place to go back from.
    assert_eq!(phone.last(HISTORY).get("before_cursor"), None);
    phone.answers_exactly(HISTORY, &read("reply-omp-1-newest.json"));
    phone.nears_the_end();
    phone.fails(HISTORY, refused(code));
    format!(
        "a page is refused with {code}, older {first:?}, and once more:\n{}",
        steps_of(&phone)
    )
}

fn feed_notice(body: &Value) -> String {
    let mut phone = Phone::with(&[]);
    let before = phone.count(FEED);
    phone.notice(FEED_WATCH, body);
    assert_eq!(phone.count(FEED), before + 1);
    let asked = format!("the feed is read after {}", phone.last(FEED)["after"]);
    // It names how far the answer goes then, and nothing more is read.
    phone.answers(FEED, &page(&[], None, &text(&body["through"], "")));
    assert_eq!(phone.find(FEED), None);
    asked
}

/// What the app asks itself is held against the recorded questions, which the service has read.
fn request(file: &str, sample: &Value) -> String {
    let mut phone = tab("opencode", "ses_demo01");
    phone.stands(FEED_WATCH);
    phone.answers(HISTORY, &older(&[], false));
    let first = phone.last(FEED).clone();
    phone.answers(FEED, &page(&[], Some("c0000100"), "c0000110"));
    let ours = [
        ("the first page", first),
        ("the next page", phone.last(FEED).clone()),
        ("the watch", phone.last(FEED_WATCH).clone()),
    ];
    if let Some((what, _)) = ours.iter().find(|(_, ours)| ours == sample) {
        return format!("the app asks the same for {what}");
    }
    // The next page of one chat is the recorded one with the recorded filter.
    if file.ends_with("request-after.json") {
        let filter = json!({"harness": "opencode", "session": "ses_demo01"});
        assert_eq!(with(sample.clone(), filter), ours[1].1);
        return "the app asks the same for the next page, for one chat".to_owned();
    }
    format!("the app never asks like that: {sample}")
}

fn chat(sample: &Value) -> Phone {
    let params = &sample["request"]["params"];
    let one = params.get("session").unwrap_or(&params["sessions"][0]);
    let mut phone = tab(
        &text(&one["harness"], "opencode2"),
        &text(&one["session"], "s"),
    );
    if phone.find(RUNNER).is_some() {
        phone.answers(RUNNER, &runner(&text(&one["runner"], "thalamus-harness")));
    }
    phone
}

fn section(sample: &Value) -> String {
    let mut phone = chat(sample);
    let params = &sample["request"]["params"];
    if params["section"] == "meta" {
        return "the app doesn't ask for it".to_owned();
    }
    let is_it = |(name, asked): &(&str, Value)| *name == SECTION && asked == params;
    assert!(
        phone.asked.iter().any(is_it),
        "the app asks otherwise: {params}"
    );
    if params["section"] == "summarizer" {
        phone.answers_summary(sample["response"]["result"]["row"]["summarizer"].clone());
        return format!("{:?}", phone.facts().summary);
    }
    let error = &sample["response"]["error"];
    if let Some(code) = error["code"].as_str() {
        phone.fails(SECTION, refused_with(code, &error["detail"]));
        phone.waits(500 * SECOND);
        assert_eq!(phone.find(SECTION), None);
        return format!("{:?}, and not asked again", phone.facts().fills);
    }
    phone.answers(SECTION, &sample["response"]);
    let phone_context::Fills::Measured(breakdown) = &phone.facts().fills else {
        panic!("it isn't measured");
    };
    let mut lines = vec![format!(
        "total {:?}, window {:?} {:?}, used {:?}, past it {}, measured at {:?}, estimates {}",
        breakdown.total,
        breakdown.window,
        breakdown.window_from,
        breakdown.used,
        breakdown.is_past_the_window,
        breakdown.measured_at,
        breakdown.has_estimates
    )];
    let parts = breakdown.parts.iter();
    lines.extend(parts.map(|part| {
        format!(
            "{:?}: {:?}, things {:?}",
            part.part, part.tokens, part.things
        )
    }));
    lines.push(format!("left over: {:?}", breakdown.rest));
    let stretches = &breakdown.stretches;
    lines.extend(
        stretches
            .iter()
            .map(|one| format!("bar {:?} {:.4}", one.part, one.share)),
    );
    lines.join("\n")
}

/// A chat with a step for each view that the recorded question names.
fn reasons(sample: &Value) -> String {
    let params = &sample["request"]["params"];
    let views = params["views"].as_array().cloned().unwrap_or_default();
    let mut phone = chat(sample);
    phone.stands(FEED_WATCH);
    // An older question names something else than views, and only its answer is read.
    let numbers: Vec<u64> = match views.is_empty() {
        true => vec![1],
        false => views
            .iter()
            .map(|view| view.as_u64().expect("a number"))
            .collect(),
    };
    // The first one of the question is that of the newest step.
    let at = |index: usize| (numbers.len() - index) as i64;
    let steps: Vec<Value> = (numbers.iter().enumerate())
        .map(|(index, view)| {
            let ours = json!({"harness": null, "session": null});
            with(rebuilt(&format!("view {view}"), at(index), *view), ours)
        })
        .collect();
    phone.answers(HISTORY, &older(&steps, false));
    phone.answers(FEED, &page(&[], None, "c1"));
    if numbers.len() <= 100 && !views.is_empty() {
        assert_eq!(phone.last(WHY), params);
    }
    let error = &sample["response"]["error"];
    match error["code"].as_str() {
        Some(code) => {
            phone.fails(WHY, refused_with(code, &error["detail"]));
            phone.waits(100 * SECOND);
            assert_eq!(phone.find(WHY), None);
            if !error["detail"]["reason"].is_null() {
                return format!("refused with {code} and a reason, and not asked again");
            }
            return format!(
                "refused with {code}, and not asked again. The app never asks for more than 100."
            );
        }
        None => phone.answers(WHY, &sample["response"]),
    }
    let line = |row: &StepRow| format!("{}: {:?}", row.key.0, row.rebuilt);
    phone
        .screen
        .rows
        .iter()
        .map(line)
        .collect::<Vec<_>>()
        .join("\n")
}

fn context_notice(sample: &Value) -> String {
    let mut phone = tab("opencode2", "s");
    phone.answers(RUNNER, &runner("thalamus-harness"));
    let params = &sample["request"]["params"];
    if params.get("sessions").is_some() {
        assert_eq!(phone.last(CONTEXT_WATCH), params);
    }
    phone.stands(CONTEXT_WATCH);
    let idle = || json!({"state": "idle"});
    phone.answers_summary(idle());
    phone.answers_summary(idle());
    let before = phone.count(SECTION);
    let number = phone.number(CONTEXT_WATCH);
    phone.happens(Event::Notice {
        number,
        body: sample["response"].to_string().into_bytes(),
    });
    match phone.count(SECTION) - before {
        0 => "nothing is read".to_owned(),
        _ => format!("read: {}", phone.last(SECTION)),
    }
}

fn steps_of(phone: &Phone) -> String {
    let facts = phone.facts();
    let mut lines = vec![format!(
        "{:?}, older {:?}, undated {}, unreadable {}, whole down to {:?}, {:?}",
        facts.steps, facts.older, facts.undated, facts.unreadable, facts.whole_down_to, facts.cache
    )];
    lines.extend(phone.screen.rows.iter().map(row));
    lines.join("\n")
}

fn row(row: &StepRow) -> String {
    let tokens = |name: &str, tokens: Option<phone_context::Tokens>| {
        let tokens = tokens?;
        let sign = if tokens.is_estimate { "≈" } else { "" };
        Some(format!("{name} {sign}{}", tokens.count))
    };
    let numbers = [
        tokens("Read", row.read),
        tokens("Wrote", row.wrote),
        tokens("New", row.new),
        tokens("Out", row.out),
    ];
    let mut line = format!("[{}] at {}: {:?}", row.key.0, row.at, row.verdict);
    if let Some(kept) = row.kept {
        write!(line, ", kept {kept}").expect("a text");
    }
    for number in numbers.into_iter().flatten() {
        write!(line, " · {number}").expect("a text");
    }
    for (is_so, what) in [
        (
            row.is_estimated_from_the_answer,
            "estimated from the answer",
        ),
        (
            row.is_estimated_from_the_request,
            "estimated from the request",
        ),
        (row.prompt_got_smaller, "prompt got smaller"),
    ] {
        if is_so {
            write!(line, ", {what}").expect("a text");
        }
    }
    if let Some(cause) = &row.cause {
        write!(line, ", because {cause:?}").expect("a text");
    }
    line
}
