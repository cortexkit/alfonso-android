//! Small helpers for the tests: the recorded samples, templates of the tests' own, and random numbers.

use std::collections::BTreeMap;
use std::sync::Arc;

use occipital_registry::Template;
use occipital_registry::view::tool_catalog_digest;
use phone_display::{Call, End, Media, Part, Shows};
use serde_json::{Map, Value, json};

/// The time of day at the beginning of each test.
pub const REAL: i64 = 1_800_000_000_000;

fn path(set: &str, file: &str) -> String {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures");
    format!("{folder}/phone-reader-{set}/{file}")
}

/// A recorded file, byte for byte.
pub fn bytes(set: &str, file: &str) -> Vec<u8> {
    let path = path(set, &format!("{file}.json"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// What a recorded answer says, without what's around it.
pub fn result(set: &str, file: &str) -> Value {
    let body: Value = serde_json::from_slice(&bytes(set, file)).expect("JSON");
    body["result"].clone()
}

/// The names of all files of a set that begin like this, without their endings.
pub fn files(set: &str, start: &str) -> Vec<String> {
    let folder = std::fs::read_dir(path(set, "")).expect("the set is there");
    let names = folder.map(|file| file.unwrap().file_name().into_string().unwrap());
    let mut names: Vec<String> = names
        .filter(|name| name.starts_with(start) && !name.ends_with(".request.json"))
        .filter_map(|name| Some(name.strip_suffix(".json")?.to_owned()))
        .collect();
    names.sort_unstable();
    names
}

/// Everything that a set says about its calls.
#[derive(Clone, Default)]
pub struct Set {
    /// The answers about each pin.
    pub views: BTreeMap<String, Value>,
    /// The answers with the templates, by their digests.
    pub templates: BTreeMap<String, Vec<u8>>,
    /// The calls in the order of the chat: their keys, their pins and what is known of them.
    pub calls: Vec<(String, Option<String>, Call)>,
    pub details: BTreeMap<String, Value>,
    /// The answers of the makers' modules to what a page needs, by the call and the name.
    pub reads: BTreeMap<String, (String, Value)>,
    pub outputs: BTreeMap<String, String>,
}

impl Set {
    /// Reads one of the sets by the names of its files: the chat, the views, and the records.
    pub fn read(set: &str, page: &str, views: &str, records: &str) -> Self {
        let mut out = Self::default();
        let answers = result(set, views)["views"].clone();
        for (pin, view) in answers.as_object().expect("views") {
            out.views.insert(pin.clone(), view.clone());
        }
        for start in [
            "04-template",
            "05-template",
            "06-template",
            "12-template",
            "13-template",
        ] {
            for file in files(set, start) {
                let body = bytes(set, &file);
                let template = result(set, &file)["template"].clone();
                out.add_template(&template, body);
            }
        }
        let records = result(set, records)["calls"].clone();
        for part in parts_of(&result(set, page)) {
            let text = |name: &str| part[name].as_str().map(str::to_owned);
            let Some(key) = text("callKey").or_else(|| text("callId")) else {
                continue;
            };
            let call = call_of(&part, &records[&key]);
            out.calls.push((key, text("schemaPin"), call));
        }
        for file in files(set, "04-detail-") {
            let key = file["04-detail-".len()..].to_owned();
            out.details
                .insert(key, result(set, &file)["detail"].clone());
        }
        for file in files(set, "05-read-") {
            let (key, name) = file["05-read-".len()..].rsplit_once('-').expect("a name");
            out.reads
                .insert(key.into(), (name.into(), result(set, &file)));
        }
        for file in files(set, "07-call-") {
            let key = &file["07-call-".len()..];
            for part in parts_of(&result(set, &file)) {
                if let (Some(its), Some(text)) =
                    (part["callKey"].as_str(), part["content"].as_str())
                    && its == key
                {
                    out.outputs.insert(key.into(), text.into());
                }
            }
        }
        out
    }

    fn add_template(&mut self, template: &Value, body: Vec<u8>) {
        if template.is_object() {
            self.templates.insert(digest_of(template), body);
        }
    }
}

pub fn digest_of(template: &Value) -> String {
    let bytes = serde_json::to_vec(template).unwrap();
    Template::parse(&bytes).unwrap().digest().unwrap()
}

/// All parts of all messages that are calls.
fn parts_of(page: &Value) -> Vec<Value> {
    let messages = page["messages"].as_array().expect("messages");
    let parts = messages
        .iter()
        .flat_map(|message| message["parts"].as_array().into_iter().flatten());
    let calls = parts.filter(|part| part["type"] == "tool");
    calls.cloned().collect()
}

/// A call of a page with its record, as the chat's list would say it. The page doesn't say that a call runs: what isn't
/// there is its end.
pub fn call_of(part: &Value, record: &Value) -> Call {
    let object = |value: &Value| value.is_object().then(|| Arc::new(value.clone()));
    let cut = part["inputTruncatedFields"].as_array();
    let has_ended = part["finishedAtMs"].is_number() || part["content"].is_string();
    Call {
        is_notice: false,
        input: object(&part["input"]),
        shortened: (cut.into_iter().flatten())
            .filter_map(|field| Some(field.as_str()?.to_owned()))
            .collect(),
        runs: !has_ended,
        end: has_ended.then(|| End::Answered {
            failed: part["isError"] == true,
        }),
        began: part["startedAtMs"].as_i64(),
        ended: part["finishedAtMs"].as_i64(),
        output_bytes: part["outputBytes"].as_u64(),
        start: object(&record["start"]),
        record: object(&record["record"]),
        completion: object(&record["completion"]),
        plain_below: 0,
    }
}

pub fn aft() -> Set {
    Set::read("aft-read-side-v2", "01-page", "02-views", "03-records")
}

pub fn providers() -> Set {
    Set::read("provider-views-v1", "01-page", "02-views", "03-records")
}

pub fn magic_context() -> Set {
    Set::read("mc-tool-views-v1", "01-page", "02-views", "03-records")
}

/// The words of a list of parts, one after the other.
pub fn words(parts: &[Part]) -> String {
    let words = parts.iter().filter_map(|part| match &part.shows {
        Shows::Text(text) => Some(text.source.text.clone()),
        Shows::Badge { text, .. } => Some(text.clone()),
        Shows::Words(words) => {
            let pieces = words.pieces.iter().map(|piece| match piece {
                phone_display::Piece::Words { text, .. }
                | phone_display::Piece::Badge { text, .. } => text.clone(),
                other => format!("{other:?}"),
            });
            Some(pieces.collect())
        }
        _ => None,
    });
    words.collect::<Vec<_>>().join(" ")
}

/// A template of a test: its digest, and the answer that brings it.
pub fn template(profile: &str, source: &str) -> (String, Vec<u8>) {
    template_with(profile, source, |_| {})
}

/// The same with a change to the document. Its digest is always the right one, so the check has to find what's wrong.
pub fn template_with(
    profile: &str,
    source: &str,
    change: impl FnOnce(&mut Map<String, Value>),
) -> (String, Vec<u8>) {
    let mut document = json!({
        "schema": "occipital.template/1",
        "profile": profile,
        "executionDialect": "1.0",
        "catalog": { "version": "1.1", "digest": tool_catalog_digest() },
        "reads": [],
        "source": source,
    });
    change(document.as_object_mut().unwrap());
    let bytes = serde_json::to_vec(&document).unwrap();
    let canonical = occipital_registry::canonicalize(&bytes).unwrap();
    let digest = occipital_registry::sha256_digest(&canonical);
    let body = json!({ "result": { "template": document } });
    (digest, serde_json::to_vec(&body).unwrap())
}

/// What a computer says about a pin.
pub fn view(revision: u64, row: Option<&str>, page: Option<&str>) -> Value {
    let mut view = json!({
        "provider": "aft",
        "recordSchema": {
            "name": "aft.test",
            "revision": 1,
            "fields": { "exitCode": "integer", "description": "label", "path": "project_path" },
        },
        "reads": [],
        "templateRevision": revision,
    });
    for (name, digest) in [("row", row), ("page", page)] {
        if let Some(digest) = digest {
            view[name] = json!(digest);
        }
    }
    view
}

/// A command that has ended.
pub fn command(input: Value) -> Call {
    Call {
        input: Some(Arc::new(input)),
        end: Some(End::Answered { failed: false }),
        began: Some(REAL - 5_000),
        ended: Some(REAL - 1_000),
        output_bytes: Some(12),
        ..Call::default()
    }
}

pub fn recorded(mut call: Call, record: Value) -> Call {
    call.record = Some(Arc::new(record));
    call
}

pub fn picture(id: &str) -> Media {
    Media {
        id: id.into(),
        mime: "image/png".into(),
        bytes: Some(2_048),
        size: Some((640, 480)),
    }
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    /// True once in `times`.
    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `PHONE_DISPLAY_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_DISPLAY_CASE={} cargo test -p phone-display {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_DISPLAY_CASE") {
        return run(only);
    }
    let count = number("PHONE_DISPLAY_CASES").unwrap_or(count);
    const THREADS: u64 = 4;
    std::thread::scope(|scope| {
        for first in 0..THREADS {
            let run = &run;
            scope.spawn(move || {
                for case in (first..count).step_by(THREADS as usize) {
                    let _repeat = Repeat(test, case);
                    run(case);
                }
            });
        }
    });
}
