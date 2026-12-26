//! What the tests of the screen need from here: pictures of invented runs, as the arrangement makes them, and the two answers that the screen
//! works out by itself while a finger moves it. They lie in `for-kotlin.json`, and Kotlin reads that file.

use std::{fmt::Write as _, fs, path::Path};

use phone_run::{Card, Detail, Event, Opens, Picture, Point, Rect, Shown, WorkTime};

use crate::support::*;

/// 23 December 2026, 14:06 in Coordinated Universal Time: the moment of every picture of a screen.
const NOW: i64 = 1_798_034_760_000;
const MINUTE: i64 = 60_000;

/// A step that took so many seconds and ended just now.
fn took(id: &str, label: &str, model: &str, seconds: i64, parents: &[&str]) -> Value {
    named(
        id,
        label,
        model,
        "done",
        parents,
        json!({"startedAtMs": NOW - seconds * 1_000, "endedAtMs": NOW}),
    )
}

fn named(id: &str, label: &str, model: &str, state: &str, parents: &[&str], more: Value) -> Value {
    let model = (!model.is_empty()).then_some(model);
    let chat = json!({"runner": "broca", "harness": "broca", "session": format!("session-{id}")});
    let step = json!({"id": id, "label": label, "model": model, "variant": model.map(|_| "high"), "session": chat});
    with(with(self::step(id, state, parents), step), more)
}

fn runs(id: &str, label: &str, model: &str, minutes: i64, parents: &[&str]) -> Value {
    named(
        id,
        label,
        model,
        "running",
        parents,
        json!({"startedAtMs": NOW - minutes * MINUTE}),
    )
}

fn replaced(id: &str, label: &str, model: &str, parents: &[&str]) -> Value {
    let more = json!({"replaced": {"code": "cancel_grace_missing_run_superseded"}});
    named(id, label, model, "failed", parents, more)
}

fn later(id: &str, label: &str, model: &str, parents: &[&str]) -> Value {
    named(
        id,
        label,
        model,
        "pending",
        parents,
        json!({"session": null}),
    )
}

fn within(group: &str, step: Value) -> Value {
    with(step, json!({"group": group}))
}

/// A round or a slice. It has a card of its own, and its name stands once more on the common ground of its steps.
fn header(id: &str, kind: &str, label: &str, state: &str, parents: &[&str]) -> Value {
    with(
        step(id, state, parents),
        json!({"kind": kind, "label": label}),
    )
}

const OPUS: &str = "anthropic/claude-opus-5-6";
const GPT: &str = "openai/gpt-5-6";

/// Several models are asked which path to recommend, and one of them was asked twice.
fn consult() -> Value {
    let nodes = [
        took("classify", "Classify", "anthropic/claude-haiku-5", 4, &[]),
        took(
            "gather",
            "Gather",
            "anthropic/claude-sonnet-5-6",
            120,
            &["classify"],
        ),
        took("seat1", "Seat 1", OPUS, 300, &["gather"]),
        replaced("seat2", "Seat 2", GPT, &["gather"]),
        runs("seat2b", "Seat 2 · attempt 2", GPT, 3, &["seat2"]),
        later("synthesis", "Synthesis", OPUS, &["seat1", "seat2b"]),
    ];
    with(
        graph("v1", "running", &nodes),
        json!({"title": "Which path to recommend"}),
    )
}

/// Work on the handout for the harbour walk, in slices.
fn campaign() -> Value {
    let answered = |step| {
        with(
            step,
            json!({"detail": "answered", "startedAtMs": null, "endedAtMs": null, "variant": null}),
        )
    };
    let nodes = [
        took("gather", "Gather", "anthropic/claude-sonnet-5-6", 120, &[]),
        answered(took("ask", "Question", "", 1, &["gather"])),
        header("r1", "round", "Round 1", "done", &["ask"]),
        within("r1", took("seat1", "Seat 1", OPUS, 300, &["r1"])),
        within("r1", took("seat2", "Seat 2", GPT, 360, &["r1"])),
        within(
            "r1",
            took("aggregate", "Aggregate", OPUS, 120, &["seat1", "seat2"]),
        ),
        took("plan", "Slice plan", OPUS, 180, &["aggregate"]),
        header("s1", "slice", "Slice 1 · The map", "done", &["plan"]),
        within("s1", took("m1", "Mason", OPUS, 2_280, &["s1"])),
        within("s1", took("v1", "Verifier", GPT, 360, &["m1"])),
        header("s2", "slice", "Slice 2 · Walking times", "running", &["v1"]),
        within(
            "s2",
            replaced("m2", "Mason", "anthropic/claude-sonnet-5-6", &["s2"]),
        ),
        within("s2", answered(took("ask2", "Question", "", 1, &["s2"]))),
        within("s2", runs("m2b", "Mason · attempt 2", OPUS, 24, &["m2"])),
        within("s2", later("v2", "Verifier", GPT, &["m2b"])),
        header("s3", "slice", "Slice 3 · The leaflet", "pending", &["v2"]),
        within("s3", later("m3", "Mason", OPUS, &["s3"])),
        within("s3", later("v3", "Verifier", GPT, &["m3"])),
    ];
    let more = json!({"kind": "campaign", "title": "The harbour handout", "state": "running", "id": "ct_1"});
    let run = with(graph("v1", "running", &nodes), more);
    // The first step began an hour and a half ago.
    let mut run = run;
    run["nodes"][0]["startedAtMs"] = json!(NOW - 92 * MINUTE);
    run["nodes"][0]["endedAtMs"] = json!(NOW - 90 * MINUTE);
    run
}

/// One step for each state, and what can stand on a card beside it.
fn states() -> Value {
    let waits = |on: &str| json!({"runState": {"state": "waiting", "sinceMs": NOW - 12 * MINUTE, "waitingOn": on}});
    let mut nodes = vec![took("done", "Done", OPUS, 95, &[])];
    let mut add = |id: &str, label: &str, state: &str, more: Value| {
        let above = nodes[(nodes.len() - 1) / 2]["id"]
            .as_str()
            .expect("an id")
            .to_owned();
        nodes.push(named(id, label, OPUS, state, &[&above], more));
    };
    add(
        "runs",
        "Runs",
        "running",
        json!({"startedAtMs": NOW - 24 * MINUTE}),
    );
    add("waits", "Waits", "running", waits("research"));
    add("asks", "Asks", "running", waits("answer"));
    add(
        "paused",
        "Paused",
        "paused",
        json!({"runState": {"state": "paused", "sinceMs": NOW - 7 * MINUTE, "reason": "The printer has no paper."}}),
    );
    add(
        "review",
        "Delivered",
        "delivered",
        json!({"detail": "2 of 2 seats"}),
    );
    add(
        "failed",
        "Failed",
        "failed",
        json!({"startedAtMs": NOW - 5 * MINUTE, "endedAtMs": NOW}),
    );
    add("cancelled", "Cancelled", "cancelled", json!({}));
    add("skipped", "Skipped", "skipped", json!({"session": null}));
    add("later", "Not started", "pending", json!({"session": null}));
    add(
        "unknown",
        "Something newer",
        "dreaming",
        json!({"model": null, "variant": null}),
    );
    add(
        "long",
        "A step with a name that is far too long for one line of its card",
        "running",
        json!({"startedAtMs": NOW - 2 * MINUTE, "detail": "3 of 14 files of the harbour map"}),
    );
    with(
        graph("v1", "paused", &nodes),
        json!({"title": "Every state"}),
    )
}

/// Sixty steps: ten slices with a worker that was tried again, questions and checks.
fn sixty() -> Value {
    let mut nodes = vec![took("plan", "Slice plan", OPUS, 180, &[])];
    let mut before = "plan".to_owned();
    for slice in 0..10 {
        let [head, one, two, asks, check, last] =
            ["s", "a", "b", "q", "v", "e"].map(|sort| format!("{sort}{slice}"));
        nodes.push(header(
            &head,
            "slice",
            &format!("Slice {}", slice + 1),
            "done",
            &[&before],
        ));
        let state = if slice == 6 { "running" } else { "done" };
        nodes.push(within(&head, replaced(&one, "Mason", OPUS, &[&head])));
        let began = json!({"startedAtMs": NOW - 24 * MINUTE});
        nodes.push(within(
            &head,
            named(&two, "Mason · attempt 2", OPUS, state, &[&head], began),
        ));
        nodes.push(within(&head, took(&asks, "Question", "", 1, &[&head])));
        nodes.push(within(&head, took(&check, "Verifier", GPT, 360, &[&two])));
        nodes.push(within(
            &head,
            took(&format!("w{slice}"), "Second reader", GPT, 360, &[&two]),
        ));
        nodes.push(within(&head, took(&last, "Summary", OPUS, 60, &[&check])));
        before = last;
    }
    nodes.truncate(70);
    with(
        graph("v1", "running", &nodes),
        json!({"title": "A long one", "kind": "campaign"}),
    )
}

fn of(answer: &Value, text: u16) -> std::sync::Arc<Shown> {
    let (mut phone, _) = Phone::shows(answer);
    phone.does(Event::TextSize(text));
    phone.shown()
}

fn rect(of: Rect) -> Value {
    json!([of.left, of.top, of.width, of.height])
}

fn point(of: Point) -> Value {
    json!([of.x, of.y])
}

fn time(of: WorkTime) -> Value {
    match of {
        WorkTime::Since { since, paused_for } => json!({"since": since, "paused": paused_for}),
        WorkTime::InState(since) => json!({"in": since}),
        WorkTime::Took { time, .. } => json!({"took": time}),
        WorkTime::Unknown => json!({}),
    }
}

fn card(of: &Card) -> Value {
    json!({
        "id": &*of.id, "name": of.name.as_str(), "model": of.model.as_ref().map(|model| model.name.to_string()), "effort": of.effort.as_deref(),
        "state": format!("{:?}", of.state), "time": time(of.time), "why": of.paused_reason.as_ref().map(|why| why.as_str().to_owned()),
        "replaced": matches!(of.detail, Some(Detail::Replaced(_))),
        "detail": match &of.detail { Some(Detail::Words(words)) => Some(words.as_str().to_owned()), _ => None },
        "opens": of.opens.is_some(), "after": of.after, "ground": of.ground, "place": rect(of.place),
    })
}

fn picture(shown: &Shown) -> Value {
    let of = &shown.picture;
    json!({
        "title": shown.title.as_str(), "state": format!("{:?}", shown.whole.state), "time": time(shown.whole.time),
        "done": shown.whole.done, "paused": shown.whole.paused, "width": of.width, "height": of.height,
        "opens": match of.opens { Opens::Card { card } => json!({"card": card}), Opens::Top { middle } => json!({"middle": middle}) },
        "running": of.whats_running.iter().copied().map(point).collect::<Vec<_>>(),
        "cards": of.cards.iter().map(card).collect::<Vec<_>>(),
        "lines": (of.lines.iter())
            .map(|line| json!({"from": line.from, "to": line.to, "dashed": line.is_dashed, "points": line.points.map(point)}))
            .collect::<Vec<_>>(),
        "grounds": of.grounds.iter().map(|ground| json!({"name": ground.name.as_str(), "place": rect(ground.place)})).collect::<Vec<_>>(),
    })
}

/// Only what the two answers depend on.
fn bare(of: &Picture) -> Value {
    let cards: Vec<Value> = (of.cards.iter())
        .map(|card| json!([&*card.id, rect(card.place)]))
        .collect();
    json!({"cards": cards, "running": of.whats_running.iter().copied().map(point).collect::<Vec<_>>()})
}

fn some_run(random: &mut Random, more: usize) -> Value {
    let count = 1 + random.below(9) + more;
    let nodes: Vec<Value> = (0..count)
        .map(|at| {
            let parents: Vec<String> = (0..at)
                .filter(|_| random.once_in(3))
                .map(|one| format!("n{one}"))
                .collect();
            let parents: Vec<&str> = parents.iter().map(String::as_str).collect();
            // Some of them have gone since, and others are new.
            let id = if random.once_in(5) {
                format!("other{at}")
            } else {
                format!("n{at}")
            };
            step(
                &id,
                random.one_of(&["done", "running", "pending"]),
                &parents,
            )
        })
        .collect();
    graph("v1", "running", &nodes)
}

fn cases_of_moves() -> Vec<Value> {
    let mut all = Vec::new();
    cases(40, |random| {
        let before = of(&some_run(random, 0), 100);
        let after = of(&some_run(random, 3), 100);
        let middle = Point {
            x: random.below(600) as f32 - 50.0,
            y: random.below(900) as f32 - 50.0,
        };
        let sees = Rect {
            left: middle.x - 90.0,
            top: middle.y - 160.0,
            width: 180.0,
            height: 320.0,
        };
        let scale = [0.2, 0.33, Picture::WORDS_FROM, 1.0, 1.0][random.below(5)];
        all.push(json!({
            "before": bare(&before.picture), "after": bare(&after.picture), "middle": point(middle),
            "moved": point(after.picture.moved_since(&before.picture, middle)),
            "sees": rect(sees), "scale": scale, "offers": after.picture.offers_whats_running(sees, scale),
        }));
    });
    all
}

/// After a change that is meant, `PHONE_RUN_PAGES=write` writes the file anew. The tests of the screen (`flows/`) read it then, and their
/// pictures show the difference.
#[test]
fn the_screen_is_tested_with_these_pictures() {
    let pictures = json!({
        "consult": picture(&of(&consult(), 100)), "consult-large": picture(&of(&consult(), 200)), "campaign": picture(&of(&campaign(), 100)),
        "states": picture(&of(&states(), 100)), "sixty": picture(&of(&sixty(), 100)),
    });
    let mut text = String::from("{\"pictures\": {\n");
    let named = pictures.as_object().expect("pictures");
    for (at, (name, one)) in named.iter().enumerate() {
        let end = if at + 1 < named.len() { "," } else { "" };
        writeln!(text, "\"{name}\": {one}{end}").expect("a text");
    }
    text.push_str("}, \"moves\": [\n");
    let moves = cases_of_moves();
    let lines: Vec<String> = moves.iter().map(Value::to_string).collect();
    text.push_str(&lines.join(",\n"));
    text.push_str("\n]}\n");

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/behaviour/for-kotlin.json");
    if std::env::var("PHONE_RUN_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &text).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).expect("for-kotlin.json");
    assert!(
        text == expected,
        "the screen is tested with other pictures than these"
    );
}
