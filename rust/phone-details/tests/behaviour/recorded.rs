//! The recorded answers, as whole pages in a text that a person can read through.

use std::{fmt::Write, fs, path::Path};

use phone_causes::{Language, Sentence, View, filed};
use phone_details::{
    Card, ClosedAsk, Details, Doing, Event, Habits, How, Next, Tab, Transcript, WholeRequest,
    WorkRow, WorkTime,
};

use crate::support::*;

const VIEW: View<'static> = View {
    module: "prefrontal",
    computer: "studio",
    computer_id: Some("computer-1"),
    clock_ahead: None,
    app_version: "1.2.3",
    language: Language::English,
    names: &(),
    fonso: None,
    may_unlock: false,
    may_install: false,
    changes: false,
    same_again: false,
};

fn text(sentence: &Sentence) -> String {
    filed::plain(&vec![filed::Paragraph {
        lines: vec![sentence.clone()],
    }])
}

#[test]
fn recorded_failed_work_carries_its_failure_in_the_list_and_card() {
    let read = |file| serde_json::from_str::<Value>(file).expect("recorded answer");
    let page = read(include_str!(
        "../../fixtures/agent-details-v2/failed-work.json"
    ));
    let phone = Phone::with(&page["reply"]);
    let rows = phone.details.work().others;
    let row = rows
        .iter()
        .find(|row| {
            row.failure
                .as_ref()
                .is_some_and(|it| it.as_str().contains("delivered nothing"))
        })
        .expect("recorded explanation");
    assert_eq!(row.doing, Doing::Ended(How::Failed));
    assert_eq!(
        row.failure.as_ref().map(|it| it.as_str()),
        Some("It ended with an error and delivered nothing.")
    );
    let rows = phone.details.work_in(Some(&VIEW)).others;
    let trouble = rows
        .iter()
        .find(|it| it.key == row.key)
        .unwrap()
        .trouble
        .as_ref()
        .unwrap();
    assert!(trouble.reason.is_none());

    let sample = read(include_str!(
        "../../fixtures/work-row-v1/worker-failed.json"
    ));
    let mut listed = sample["reply"]["result"].clone();
    listed.as_object_mut().unwrap().remove("failure");
    listed["prompt"] = Value::Null;
    let mut phone = Phone::with(&newest(&[listed], None, &[], &[]));
    let id = sample["reply"]["result"]["id"].as_str().unwrap();
    let row = phone
        .details
        .work()
        .others
        .into_iter()
        .find(|row| row.key.id.as_ref() == id)
        .unwrap();
    assert_eq!(row.failure, None);
    let request = phone
        .details
        .whole_request(&row.key)
        .expect("work.row request");
    phone.is_answered(&request, &sample["reply"]);
    let card = phone.details.card(&row.key).expect("work card");
    assert_eq!(
        card.row.failure.as_ref().map(|it| it.as_str()),
        Some(
            "The model's provider refused the request under its usage rules. provider openai: cyber_policy"
        )
    );
}

/// A project can say which providers its work may use. When that leaves no model, the row says so, and the card has it whole.
#[test]
fn recorded_work_that_its_project_leaves_no_model_says_so() {
    for (file, says) in [
        (
            include_str!(
                "../../fixtures/work-row-v1/worker-failed-project-provider-not-allowed.json"
            ),
            "No model was available for it. This project's settings don't allow the model providers that could do this work.",
        ),
        (
            include_str!(
                "../../fixtures/work-row-v1/worker-failed-project-provider-rule-unusable.json"
            ),
            "No model was available for it. This project's list of allowed model providers can't be used as it is written, so no model can be chosen for its work.",
        ),
    ] {
        let sample: Value = serde_json::from_str(file).expect("recorded answer");
        let mut listed = sample["reply"]["result"].clone();
        listed["prompt"] = Value::Null;
        let mut phone = Phone::with(&newest(&[listed], None, &[], &[]));
        let row = phone.details.work_in(Some(&VIEW)).others.remove(0);
        assert_eq!(row.doing, Doing::Ended(How::Failed));
        assert_eq!(row.failure.as_ref().map(|it| it.as_str()), Some(says));
        let request = phone.details.whole_request(&row.key).expect("a request");
        phone.is_answered(&request, &sample["reply"]);
        let card = phone
            .details
            .card_in(&row.key, Some(&VIEW))
            .expect("its card");
        assert_eq!(card.row.failure.as_ref().map(|it| it.as_str()), Some(says));
        let trouble = card.row.trouble.unwrap();
        assert_eq!(row.trouble.unwrap(), trouble);
        assert_eq!(text(&trouble.says), "No model was available for this task.");
        assert!(trouble.reason.is_some());
        assert!(trouble.help.is_some());
        assert!(trouble.step.is_none());
        assert!(trouble.details.unwrap().contains(says));

        let view = View {
            language: Language::German,
            ..VIEW
        };
        let german = phone
            .details
            .card_in(&row.key, Some(&view))
            .unwrap()
            .row
            .trouble
            .unwrap();
        assert_eq!(german.says.language, Language::German);
        assert_ne!(text(&german.says), text(&trouble.says));
    }
}

#[test]
fn recorded_work_with_missing_unreadable_or_unknown_causes_keeps_its_prose() {
    let sample: Value = serde_json::from_str(include_str!(
        "../../fixtures/work-row-v1/worker-failed-project-provider-not-allowed.json"
    ))
    .unwrap();
    let result = &sample["reply"]["result"];
    for causes in [
        None,
        Some(json!([result["causes"][0], false])),
        Some(json!([{"code": "not_in_the_words", "group": "other"}, result["causes"][1]])),
    ] {
        let mut row = result.clone();
        if let Some(causes) = causes {
            row["causes"] = causes;
        } else {
            row.as_object_mut().unwrap().remove("causes");
        }
        let phone = Phone::with(&newest(&[row], None, &[], &[]));
        let actual = phone.details.work_in(Some(&VIEW)).others.remove(0);
        assert_eq!(actual.doing, Doing::Ended(How::Failed));
        assert_eq!(
            actual.failure.as_ref().map(|words| words.as_str()),
            result["failure"].as_str()
        );
        assert!(actual.trouble.is_none());
    }
}

#[test]
fn recorded_work_failure_is_guarded_and_never_used_for_work_in_progress() {
    let mut running = runs("active", 5);
    running["failure"] = json!("This must not appear.");
    running["causes"] = json!([{"code":"no_model_available", "group":"other"}]);
    let mut failed = done("failed", 5);
    failed["status"] = json!("failed");
    failed["failure"] = json!(format!("One\nline\u{202e} {}", "ü".repeat(700)));
    let mut phone = Phone::new();
    phone.reads(&newest(&[running.clone(), failed], None, &[running], &[]));
    let page = phone.details.work_in(Some(&VIEW));
    assert_eq!(page.running[0].failure, None);
    assert!(page.running[0].trouble.is_none());
    let explanation = page
        .others
        .iter()
        .find(|row| row.key.id.as_ref() == "failed")
        .unwrap()
        .failure
        .as_ref()
        .unwrap()
        .as_str();
    assert!(explanation.starts_with("One line  "));
    assert!(explanation.ends_with('…'));
    assert_eq!(explanation.chars().count(), 600);
}

#[test]
fn recorded_running_work_carries_its_direct_transcript_target() {
    let sample: Value = serde_json::from_str(include_str!(
        "../../fixtures/agent-details-v1/broca-work.json"
    ))
    .expect("a recorded answer");
    let phone = Phone::with(&sample["reply"]);
    let page = phone.details.work_in(Some(&VIEW));
    let row = |id| {
        page.running
            .iter()
            .find(|row| row.key.id.as_ref() == id)
            .unwrap()
    };
    assert_eq!(
        row("wi_bg_broca").transcript,
        Some(Transcript {
            runner: "broca".into(),
            harness: "broca".into(),
            session: "alfonso:session-bg_broca".into(),
        })
    );
    assert_eq!(row("wi_bg_native").transcript, None);
}

/// `pages.txt` has the page of each recorded answer. After a change that is meant, `PHONE_DETAILS_PAGES=write` writes the
/// file anew, and the difference is read like any other code.
#[test]
fn every_recorded_answer_shows_its_page() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = Vec::new();
    for folder in fs::read_dir(here.join("fixtures")).expect("the folder") {
        let folder = folder.expect("an entry").path();
        for file in folder
            .is_dir()
            .then(|| fs::read_dir(&folder))
            .into_iter()
            .flat_map(|files| files.expect("a folder"))
        {
            let path = file.expect("a file").path();
            let name = path.strip_prefix(here.join("fixtures")).expect("below it");
            names.push(name.to_str().expect("a name").replace('\\', "/"));
        }
    }
    names.sort();
    assert!(names.len() > 30, "the samples are missing");
    let sums = fs::read_to_string(here.join("fixtures/SHA256SUMS")).expect("the checksums");
    let listed: Vec<&str> = sums.lines().map(|line| &line[66..]).collect();
    assert_eq!(listed, names);

    let mut pages = String::new();
    for name in &names {
        let text = fs::read_to_string(here.join("fixtures").join(name)).expect("a file");
        let sample: Value = serde_json::from_str(&text).expect("JSON");
        writeln!(pages, "== {name}\n{}\n", shown(&sample)).expect("a text");
    }
    let path = here.join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_DETAILS_PAGES").is_ok_and(|what| what == "write") {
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

/// Each sample is shown as a phone would show it that has read nothing before.
fn shown(sample: &Value) -> String {
    let fonso = sample["request"]["params"]["agentId"]
        .as_str()
        .unwrap_or("ag_fay");
    let mut phone = Phone {
        details: Details::new(fonso.into()),
        habits: Habits::default(),
    };
    let reply = &sample["reply"];
    if sample["request"]["method"] == "work.row" {
        return one_work(&mut phone, reply);
    }
    let request = phone.asks_newest();
    if let Some(code) = reply["code"].as_str() {
        return match phone.details.refused(request.id, code, &phone.habits) {
            Next::Ask(next) => format!("refused, and asked again with {}", next.params),
            other => format!("refused: {other:?}"),
        };
    }
    phone.is_answered(&request, reply);
    let mut lines = Vec::new();
    let page = phone.details.work_in(Some(&VIEW));
    lines.push(format!(
        "runs {:?}, running {:?}, paused {:?}, kinds {:?}",
        page.runs,
        page.running_count,
        page.paused_count,
        page.kinds
            .iter()
            .map(|one| (&one.kind, one.running))
            .collect::<Vec<_>>()
    ));
    for (what, rows) in [
        ("RUNNING", &page.running),
        ("PAUSED", &page.paused),
        ("OTHERS", &page.others),
    ] {
        for row in rows {
            lines.push(format!("{what} {}", work(row)));
            let card = phone
                .details
                .card_in(&row.key, Some(&VIEW))
                .expect("a card");
            lines.extend(card_lines(&card));
        }
    }
    lines.push(format!(
        "older work: {:?}, unreadable {}",
        page.older, page.unreadable
    ));
    let page = phone.details.asks();
    lines.extend(page.closed.iter().map(|ask| closed(ask)));
    lines.push(format!(
        "older asks: {:?}, unreadable {}",
        page.older, page.unreadable
    ));
    let page = phone.details.timeline();
    lines.extend(page.events.iter().map(|event| happened(event)));
    lines.push(format!(
        "older events: {:?}, unreadable {}",
        page.older, page.unreadable
    ));
    lines.join("\n")
}

/// An answer about one work, for a card that has only seen its row in a list.
fn one_work(phone: &mut Phone, reply: &Value) -> String {
    let listed = match &reply["result"] {
        Value::Object(_) => reply["result"].clone(),
        _ => done("wi_missing", 5),
    };
    phone.reads(&newest(
        &[with(listed, json!({"prompt": null}))],
        None,
        &[],
        &[],
    ));
    let key = phone.details.work().others[0].key.clone();
    let request = phone.details.whole_request(&key).expect("a request");
    if let Some(code) = reply["code"].as_str() {
        let next = phone.details.refused(request.id, code, &phone.habits);
        return format!("asked for with {}, refused: {next:?}", request.params);
    }
    phone.is_answered(&request, reply);
    let card = phone.details.card_in(&key, Some(&VIEW)).expect("a card");
    let mut lines = vec![
        format!("asked for with {}", request.params),
        work(&card.row),
    ];
    lines.extend(card_lines(&card));
    lines.join("\n")
}

fn work(row: &WorkRow) -> String {
    let time = match row.time {
        WorkTime::Since {
            since,
            paused_for: 0,
        } => format!("since {since}"),
        WorkTime::Since { since, paused_for } => format!("since {since} less {paused_for}"),
        WorkTime::InState(since) => format!("like that since {since}"),
        WorkTime::Took { time, .. } => format!("took {time}"),
        WorkTime::Unknown => "no time".into(),
    };
    let doing = match &row.doing {
        Doing::Paused { reason } => {
            format!("Paused {:?}", reason.as_ref().map(|words| words.as_str()))
        }
        other => format!("{other:?}"),
    };
    let below = "> ".repeat(row.below.into());
    let of = row
        .of
        .as_ref()
        .map(|of| format!(", in {:?}", of.as_str()))
        .unwrap_or_default();
    let day = row
        .day
        .map(|day| format!(", day {day}"))
        .unwrap_or_default();
    let open = if row.can_open { ", can be opened" } else { "" };
    let title = row.title.as_ref().map(|title| title.as_str());
    let cause = row
        .trouble
        .as_ref()
        .map(|it| format!(", cause: {}", text(&it.says)))
        .unwrap_or_default();
    format!(
        "{below}{:?} [{}] {title:?}: {doing}, {time}{of}{day}{open}{cause}",
        row.key.kind, row.key.id
    )
}

fn card_lines(card: &Card) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(trouble) = &card.row.trouble {
        lines.push(format!("    says: {}", text(&trouble.says)));
        if let Some(reason) = &trouble.reason {
            lines.push(format!("    reason: {}", text(reason)));
        }
        if let Some(help) = &trouble.help {
            lines.push(format!("    help: {}", text(help)));
        }
    }
    match &card.request {
        WholeRequest::Words(words) => lines.push(format!("    asked: {:?}", words.as_str())),
        other => lines.push(format!("    asked: {other:?}")),
    }
    if let Some(model) = &card.row.model {
        lines.push(format!(
            "    by {:?} of {:?}, effort {:?}",
            model.name, model.provider, card.effort
        ));
    }
    lines.extend(card.transcript.iter().map(|one| {
        format!(
            "    transcript {}/{}/{}",
            one.runner, one.harness, one.session
        )
    }));
    for one in &card.sessions {
        let way = one
            .transcript
            .as_ref()
            .map_or("no way in", |way| &way.session);
        let model = one.model.as_ref().map(|model| &*model.name);
        lines.push(format!(
            "    session {:?}, {model:?}, {:?}: {way}",
            one.name.as_ref().map(|name| name.as_str()),
            one.effort
        ));
    }
    lines
}

fn closed(ask: &ClosedAsk) -> String {
    format!(
        "CLOSED [{}] {:?}: {:?} {:?}, at {:?}",
        ask.id,
        ask.question.as_str(),
        ask.outcome,
        ask.answer,
        ask.closed_at
    )
}

fn happened(event: &Event) -> String {
    format!("EVENT [{}] at {}: {:?}", event.id, event.at, event.what)
}

fn sample(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/agent-details-v1")
        .join(name);
    serde_json::from_str(&fs::read_to_string(path).expect("a file")).expect("JSON")
}

/// The recorded pages that belong together, one after the other.
#[test]
fn the_recorded_pages_join() {
    for (tab, first, next) in [
        (Tab::Asks, "closed-asks-first.json", "closed-asks-next.json"),
        (Tab::Timeline, "timeline-first.json", "timeline-next.json"),
    ] {
        let (first, next) = (sample(first), sample(next));
        let mut phone = Phone::with(&first["reply"]);
        let count = |phone: &Phone| {
            (
                phone.details.asks().closed.len(),
                phone.details.timeline().events.len(),
            )
        };
        let before = count(&phone);
        let request = phone.asks_older(tab);
        let (asked, recorded) = (params(&request), &next["request"]["params"]);
        for cursor in ["asksCursor", "timelineCursor", "workCursor"] {
            assert_eq!(asked.get(cursor), recorded.get(cursor));
        }
        phone.is_answered(&request, &next["reply"]);
        let after = count(&phone);
        match tab {
            Tab::Asks => assert_eq!((before.0, after.0), (2, 4)),
            _ => assert_eq!((before.1, after.1), (10, 11)),
        }
    }
}
