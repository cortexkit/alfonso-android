//! The recorded replies, as whole pages in a text that a person can read through.

use std::{collections::BTreeSet, fmt::Write, fs};

use crate::support::*;

const FOLDERS: [&str; 4] = [
    "budget-fleet-v1.4",
    "budget-media-v1.7",
    "budget-owner-v1.5",
    "budget-unknown-payer-v1",
];

/// Two paired computers, which the samples call by the first two ids, and the names of whoever is in the samples.
fn reader() -> Phone {
    let mut phone = Phone::front(2);
    phone.on(Event::Fonsos(vec![
        ("example-alfonso".into(), text("Ada")),
        ("example-agent".into(), text("CMO")),
    ]));
    phone.on(Event::Projects(vec![Project {
        id: text("example-project"),
        name: text("spring-launch"),
        workspace: Some(text("Launch team")),
    }]));
    phone.on(Event::Providers(vec![(text("nano-gpt"), text("NanoGPT"))]));
    phone
}

#[test]
fn paid_extras_do_not_add_to_spending_or_change_the_page() {
    fn omit(value: &mut Value) -> usize {
        match value {
            Value::Object(object) => {
                let had = usize::from(object.remove("paid_extras").is_some());
                had + object.values_mut().map(omit).sum::<usize>()
            }
            Value::Array(values) => values.iter_mut().map(omit).sum(),
            _ => 0,
        }
    }
    for (file, spent) in [
        ("budget-status.json", 256_000_000),
        ("fleet-budget-status.json", 303_000_000),
    ] {
        let bytes = fs::read(fixtures().join("paid-extras-v1").join(file)).unwrap();
        let sample: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(sample["request"]["method"], STATUS);
        let reply = &sample["reply"]["result"];
        assert!(reply.is_object(), "{file}");
        let mut before = reply.clone();
        assert!(omit(&mut before) > 0, "{file}");
        let reads = |reply: &Value| {
            let mut phone = reader();
            phone.says(0, reply);
            let shown = phone.shown();
            let project = shown.rows.iter().find(|row| {
                matches!(&row.what, What::Project { name: Some(name), .. } if &**name == "spring-launch")
            }).expect("the status names the project");
            assert_eq!(project.amounts.unwrap().today.spent, Some(spent), "{file}");
            (shown, phone.budgets.check())
        };
        assert_eq!(reads(reply), reads(&before), "{file}");
    }
}

fn page(phone: &Phone) -> String {
    let shown = phone.shown();
    let mut out = format!(
        "read from {}, synced at {:?}\n",
        shown.computer.name, shown.synced_at
    );
    let mut section = None;
    for row in shown.rows {
        if section.replace(row.section) != Some(row.section) {
            writeln!(out, "{:?}", row.section).unwrap();
        }
        writeln!(out, "  {:?}", row.what).unwrap();
        for (name, amount) in (row.amounts.iter())
            .flat_map(|amounts| [("today", amounts.today), ("month", amounts.month)])
        {
            write!(out, "    {name} {}", nanos(amount.spent)).unwrap();
            if let Some(limit) = amount.limit {
                write!(out, " of {}", nanos(Some(limit))).unwrap();
            }
            if let Some(bar) = amount.bar {
                write!(out, ", {:?} {}", bar.tone, bar.filled).unwrap();
            }
            out.push_str(if amount.reached { ", reached\n" } else { "\n" });
        }
        if let Some(mark) = row.amounts.and_then(|amounts| amounts.mark) {
            writeln!(out, "    {mark:?}").unwrap();
        }
        for note in row.notes {
            writeln!(out, "    {note:?}").unwrap();
        }
    }
    out
}

fn nanos(amount: Option<Nanos>) -> String {
    amount.map_or("-".to_owned(), |amount| {
        format!("${}.{:09}", amount / 1_000_000_000, amount % 1_000_000_000)
    })
}

/// What the page makes of one file.
fn shows(folder: &str, name: &str) -> String {
    let file = format!("{folder}/{name}");
    let content = sample(&file);
    let mut phone = reader();
    let is_status = folder == "budget-unknown-payer-v1" || name.contains("status");
    if name.ends_with(".request.json") {
        let mut asked = json!(null);
        if name.starts_with("status") {
            let status = phone.asked(0, STATUS).unwrap();
            asked = json!({"method": status.operation, "params": status.params});
        } else if name == "subscribe.request.json" {
            // The harness holds that the parameters are empty.
            assert_eq!(phone.watches.len(), 2);
            asked = json!({"method": "spend.limits.subscribe", "params": {}});
        } else if name == "events.request.json" {
            phone.says(0, &status(Some(1), 1, 1));
            let rows = json!([{"cursor": "c0"}]);
            phone.ends(0, EVENTS, answer(&json!({"rows": rows, "through": "c2"})));
            let events = phone.asked(0, EVENTS).unwrap();
            // The phone takes pages of whatever size the Tracker likes.
            let params = with(events.params, json!({"limit": 10}));
            asked = json!({"method": events.operation, "params": params});
        } else {
            return is_not_for_the_phone(&content);
        }
        assert_eq!(asked, content, "{file}");
        return "the phone asks this\n".to_owned();
    }
    if name.contains("media-check") {
        let status = name.replace("media-check", "status");
        phone.says(0, &sample(&format!("{folder}/{status}")));
        phone.on(Event::CheckProject(Some(text("example-project"))));
        phone.on(Event::CheckFonso(Some("example-agent".into())));
        phone.ends(0, CHECK, answer(&content));
        assert_eq!(phone.unexpected, None);
        let CheckState::Checked { kinds, .. } = phone.budgets.check().state else {
            panic!("{file}");
        };
        return kinds.iter().fold(String::new(), |mut out, kind| {
            writeln!(out, "{:?}\n  {:?}", kind.media, kind.decides).unwrap();
            for rule in &kind.also {
                writeln!(out, "  also {rule:?}").unwrap();
            }
            assert_eq!(kind.unreadable, 0);
            out
        });
    }
    if is_status {
        phone.says(0, &content);
        return page(&phone);
    }
    if name == "events.reply.json" {
        phone.says(0, &sample("budget-owner-v1.5/status-crossed.reply.json"));
        phone.on(Event::Cards(vec![(key(0), text("example-card"))]));
        phone.ends(0, EVENTS, answer(&content));
        assert!(phone.asked(0, EVENTS).is_none(), "it was the last page");
        return page(&phone);
    }
    if name == "subscribe.notice.json" {
        let revision = content["status_revision"].as_i64().unwrap();
        phone.says(
            0,
            &with(
                status(Some(1), 1, 1),
                json!({ "status_revision": revision }),
            ),
        );
        phone.waits(20 * SECOND);
        let watch = phone.watch_of(0);
        phone.on(Event::Notice(watch, content.to_string().into_bytes()));
        assert!(
            phone.asked(0, STATUS).is_none(),
            "the reply has the same revision"
        );
        phone.on(Event::Pulled);
        phone.says(0, &status(Some(1), 1, 1));
        phone.waits(20 * SECOND);
        phone.on(Event::Notice(watch, content.to_string().into_bytes()));
        assert!(phone.asked(0, STATUS).is_some());
        return format!("revision {revision} is read\n");
    }
    is_not_for_the_phone(&content)
}

/// Calls of the services that spend, their answers, and cards. None of them may ever look like an answer to this page: a reply of
/// another kind read as a status would show $0.
fn is_not_for_the_phone(content: &Value) -> String {
    let mut phone = reader();
    phone.ends(0, STATUS, answer(content));
    assert!(phone.unexpected.is_some(), "{content}");
    phone.says_anew(0, &status(Some(1), 1, 1));
    phone.on(Event::CheckFonso(Some("example-agent".into())));
    phone.ends(0, CHECK, answer(content));
    assert!(phone.unexpected.is_some(), "{content}");
    phone.ends(0, EVENTS, answer(content));
    assert!(phone.unexpected.is_some(), "{content}");
    "nothing for this page\n".to_owned()
}

/// `pages.txt` has the page for each file. After a change that is meant, `PHONE_BUDGETS_PAGES=write` writes the file anew, and the
/// difference is read like any other code.
#[test]
fn every_recorded_file_shows_its_page() {
    let mut pages = String::new();
    let mut count = 0;
    for folder in FOLDERS {
        let root = fixtures().join(folder);
        let list = fs::read_to_string(root.join("SHA256SUMS")).expect("the list of the samples");
        let listed: BTreeSet<String> = list.lines().map(|line| line[66..].to_owned()).collect();
        let there = fs::read_dir(&root).expect("a folder").map(|file| {
            let name = file.expect("a file").file_name();
            name.into_string().expect("a name")
        });
        let there: BTreeSet<String> = there.filter(|name| name != "SHA256SUMS").collect();
        assert_eq!(there, listed, "{folder}");
        for name in listed.iter().filter(|name| name.ends_with(".json")) {
            count += 1;
            writeln!(pages, "== {folder}/{name}\n{}", shows(folder, name)).unwrap();
        }
    }
    assert_eq!(count, 9 + 21 + 34 + 3);
    let path = fixtures().join("../tests/behaviour/pages.txt");
    if std::env::var("PHONE_BUDGETS_PAGES").is_ok_and(|what| what == "write") {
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

/// The words of the contract, by which a person can check the text file.
#[test]
fn the_differences_are_those_that_the_contract_lists() {
    let refuses_there = |here, there| Difference::AtLimit { here, there };
    let stops_there = Difference::WhenUnreachable {
        here: WhenUnreachable::KeepsGoing,
        there: WhenUnreachable::StopsPaidWork,
    };
    let zone = Difference::TimeZone {
        here: text("Europe/Madrid"),
        there: text("Europe/London"),
    };
    let all = vec![
        Difference::Limits,
        refuses_there(AtLimit::Refuses, AtLimit::AsksFirst),
        stops_there.clone(),
        zone.clone(),
    ];
    for (name, expected) in [
        ("same", vec![]),
        ("amounts-differ", vec![Difference::Limits]),
        (
            "at-limit-differs",
            vec![refuses_there(AtLimit::AsksFirst, AtLimit::Refuses)],
        ),
        ("when-unreachable-differs", vec![stops_there]),
        ("time-zone-differs", vec![zone]),
        ("several-differ", all),
        ("unknown-choice", vec![Difference::Something]),
        ("older-tracker", vec![Difference::Something]),
    ] {
        let mut phone = reader();
        phone.says(
            0,
            &sample(&format!("budget-fleet-v1.4/status-{name}.reply.json")),
        );
        let row = phone.rows(Section::Computers).remove(1);
        let What::Computer { differs, .. } = row.what else {
            panic!("{name}");
        };
        assert_eq!(differs, expected, "{name}");
    }
}

/// The page looks the same from the smaller answers, and it asks for them as they were recorded.
#[test]
fn the_smaller_answers_make_the_same_page() {
    let bytes = fs::read(fixtures().join("budget-screen-v1/exchanges.json")).unwrap();
    let exchanges: Vec<Value> = serde_json::from_slice(&bytes).unwrap();
    let find = |params: &Value| {
        let its = exchanges
            .iter()
            .find(|one| one["request"]["params"] == *params);
        let its = its.unwrap_or_else(|| panic!("nothing is recorded for {params}"));
        (its["request"].clone(), its["reply"]["result"].clone())
    };
    let whole = {
        let mut phone = reader();
        phone.says(0, &find(&json!({})).1);
        page(&phone)
    };
    let mut phone = reader();
    let newer = |index| Computer {
        has_small_answers: true,
        ..computer(index)
    };
    phone.on(Event::Computers(vec![newer(0), newer(1)]));
    phone.on(Event::Session(key(0)));
    let asked = phone.asked(0, STATUS).unwrap();
    let (request, reply) = find(&json!({"view": "budgets"}));
    assert_eq!(
        json!({"method": asked.operation, "params": asked.params}),
        request
    );
    phone.says(0, &reply);
    assert_eq!(page(&phone), whole);
    assert!(whole.contains("Computer {"), "{whole}");

    // The recorded page has room for two.
    let asked = phone.asked(0, EVENTS).unwrap();
    let (request, reply) = find(&json!({"newest": true, "limit": 2}));
    let params = with(asked.params, json!({"limit": 2}));
    assert_eq!(
        json!({"method": asked.operation, "params": params}),
        request
    );
    phone.ends(0, EVENTS, answer(&reply));
    let rows = phone.rows(Section::Reached);
    let at = |row: &Row| match &row.what {
        What::Reached { at, .. } => *at,
        other => panic!("{other:?}"),
    };
    let times: Vec<_> = rows.iter().map(at).collect();
    // The clock of that computer went back between the two. The page goes by the time that a person reads.
    assert_eq!(times, [1_767_340_799_998, 1_767_340_799_996]);
    assert_eq!(phone.asked(0, EVENTS), None);
}
