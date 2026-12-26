use std::collections::BTreeMap;
use std::path::Path;

use phone_wire::{
    OmissionReason, PAGE_BUNDLE, PageBundleReply, PageManifest, PageNetwork, PageRefusal,
    PageTarget, read_page_bundle, read_page_manifest,
};
use serde_json::{Value, json as value};

use super::{bytes, json};

const SUM: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// Every recorded sample about pages, with its marks filled in.
fn all() -> BTreeMap<String, Value> {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let mut all = BTreeMap::new();
    for folder in ["page-bundle-v1", "page-bundle-ask-v1.1"] {
        for file in std::fs::read_dir(fixtures.join(folder)).unwrap() {
            let path = file.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            if let Some(stem) = name.strip_suffix(".json") {
                let mut sample = json(&std::fs::read_to_string(&path).unwrap());
                fill_in(&mut sample);
                all.insert(format!("{folder}/{stem}"), sample);
            }
        }
    }
    all
}

/// The samples have a mark such as `<bundle>` wherever two recordings differ. In its place comes a time or an id, the same
/// one for the same mark. What reads the answers is never asked to take a mark.
fn fill_in(value: &mut Value) {
    match value {
        Value::String(text) if text.starts_with('<') && text.ends_with('>') => {
            *value = match text.as_str() {
                "<served-at>" => 1_792_915_235_000_i64.into(),
                mark => id_of(mark).into(),
            }
        }
        Value::Array(list) => list.iter_mut().for_each(fill_in),
        Value::Object(fields) => fields.values_mut().for_each(fill_in),
        _ => {}
    }
}

fn id_of(mark: &str) -> String {
    let hex: String = mark.bytes().map(|byte| format!("{byte:02x}")).collect();
    format!("art_{hex}")
}

fn refused(answer: &Value) -> PageRefusal {
    match read_page_bundle(&bytes(answer)) {
        Ok(PageBundleReply::Refused(refusal)) => refusal,
        other => panic!("{other:?}"),
    }
}

fn omissions(value: &Value) -> Vec<(String, String)> {
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    let list = value.as_array().unwrap().iter();
    list.map(|one| (text(&one["path"]), text(&one["reason"])))
        .collect()
}

#[test]
fn every_recorded_question_is_asked() {
    let mut asked = 0;
    for (name, sample) in all() {
        let Some(request) = sample.get("request") else {
            assert!(name.contains("manifest-"), "{name}");
            continue;
        };
        assert_eq!(request["method"], PAGE_BUNDLE, "{name}");
        let params = &request["params"];
        let text = |field: &str| params[field].as_str().unwrap();
        let target = if params.get("path").is_some() {
            PageTarget::File {
                harness: text("harness"),
                session: text("session"),
                path: text("path"),
            }
        } else if let Ok(index) = text("artifact").parse() {
            let ask = text("ask");
            PageTarget::Attachment { ask, index }
        } else {
            PageTarget::AttachedArtifact {
                ask: text("ask"),
                artifact: text("artifact"),
            }
        };
        let mut recorded = params.clone();
        if name == "page-bundle-ask-v1.1/refused-invalid-request" {
            // This one has a member too many, on purpose.
            recorded.as_object_mut().unwrap().remove("agent");
        }
        assert_eq!(json(&target.params()), recorded, "{name}");
        asked += 1;
    }
    assert_eq!(asked, 37);
    // There's no recording of this form.
    let listed = PageTarget::Artifact("art_1").params();
    assert_eq!(json(&listed), value!({ "artifact": "art_1" }));
}

#[test]
fn every_recorded_page_is_read() {
    let mut made = 0;
    let mut manifests = 0;
    let samples = all();
    for (name, sample) in &samples {
        let manifest = sample.get("manifest").map(|raw| {
            manifests += 1;
            let manifest = read_page_manifest(&bytes(raw)).unwrap();
            assert_eq!(manifest.entry, raw["entry"], "{name}");
            assert_eq!(manifest.network.as_str(), raw["network"], "{name}");
            assert!(!matches!(manifest.network, PageNetwork::Other(_)));
            assert_eq!(manifest.agent, raw["agent"], "{name}");
            assert_eq!(manifest.harness, raw["session"]["harness"], "{name}");
            assert_eq!(manifest.session, raw["session"]["session"], "{name}");
            assert_eq!(manifest.created_at, raw["created_at_ms"], "{name}");
            let files: Vec<Value> = (manifest.files.iter())
                .map(|(path, file)| {
                    value!([path, {
                        "artifact": file.artifact, "mime": file.mime, "sha256": file.sha256,
                        "size": file.size,
                    }])
                })
                .collect();
            // The order is that of the manifest.
            let recorded = raw["files"].as_object().unwrap().iter();
            let recorded: Vec<Value> = recorded.map(|(path, file)| value!([path, file])).collect();
            assert_eq!(files, recorded, "{name}");
            let left_out = manifest.omitted.iter();
            let left_out: Vec<_> = left_out
                .map(|one| (one.path.clone(), one.reason.as_str().to_owned()))
                .collect();
            assert_eq!(left_out, omissions(&raw["omitted"]), "{name}");
            for one in &manifest.omitted {
                assert!(
                    !matches!(one.reason, OmissionReason::Other(_)),
                    "{name}: {one:?}"
                );
            }
            manifest
        });
        let Some(result) = (sample.get("reply")).and_then(|reply| reply.get("result")) else {
            continue;
        };
        made += 1;
        for answer in [&sample["reply"], result] {
            let PageBundleReply::Made(page) = read_page_bundle(&bytes(answer)).unwrap() else {
                panic!("{name} is no refusal")
            };
            assert_eq!(page.bundle, result["bundle"], "{name}");
            assert_eq!(page.entry, result["entry"], "{name}");
            assert_eq!(page.files, result["files"], "{name}");
            assert_eq!(page.bytes, result["bytes"], "{name}");
            assert_eq!(page.reused, result["reused"], "{name}");
            assert_eq!(page.omitted.len(), omissions(&result["omitted"]).len());
            // Where the manifest stands beside the answer, both say the same.
            let Some(manifest) = &manifest else { continue };
            assert_eq!(page.entry, manifest.entry, "{name}");
            assert_eq!(page.files, manifest.files.len() as u64, "{name}");
            let bytes = manifest.files.iter().map(|(_, file)| file.size);
            assert_eq!(page.bytes, bytes.sum::<u64>(), "{name}");
            assert_eq!(page.omitted, manifest.omitted, "{name}");
        }
    }
    assert_eq!((made, manifests), (10, 9));
}

#[test]
fn every_recorded_refusal_is_known_by_its_code() {
    let mut count = 0;
    for (name, sample) in all() {
        let Some(code) = sample.get("reply").and_then(|reply| reply.get("code")) else {
            continue;
        };
        count += 1;
        let refusal = refused(&sample["reply"]);
        assert_eq!(refusal.as_str(), code, "{name}");
        assert!(!matches!(refusal, PageRefusal::Other(_)), "{name}");
    }
    assert_eq!(count, 27);
}

/// The words around a code are the computer's own. A code that nobody knows yet is kept as it came.
#[test]
fn a_refusal_is_its_code_and_never_its_words() {
    let refusal = |code: Value| {
        refused(
            &value!({ "code": code, "message": "4 page snapshots are already live", "detail": 7 }),
        )
    };
    assert_eq!(refusal("busy".into()), PageRefusal::Busy);
    assert_eq!(
        refusal("session_unknown".into()),
        PageRefusal::SessionUnknown
    );
    let new = PageRefusal::Other("brand_new_refusal".to_owned());
    assert_eq!(refusal("brand_new_refusal".into()), new);
    assert_eq!(refusal("over_limit".into()).as_str(), "over_limit");
}

#[test]
fn half_an_answer_is_none() {
    let whole = value!({
        "bundle": "art_1", "entry": "i.html", "files": 1, "bytes": 1,
        "omitted": [{"path": "x", "reason": "something_new"}], "reused": false, "more": {},
    });
    let Ok(PageBundleReply::Made(page)) = read_page_bundle(&bytes(&whole)) else {
        panic!("it's whole")
    };
    let new = OmissionReason::Other("something_new".to_owned());
    assert_eq!(page.omitted[0].reason, new);

    for field in ["bundle", "entry", "files", "bytes", "omitted", "reused"] {
        let mut answer = whole.clone();
        answer.as_object_mut().unwrap().remove(field);
        assert!(read_page_bundle(&bytes(&answer)).is_err(), "{field}");
    }
    for (field, broken) in [
        ("bundle", value!(1)),
        ("bundle", value!("")),
        ("bundle", value!("art 1")),
        ("bundle", value!("art_1\n")),
        ("bundle", value!("art_é")),
        ("bundle", value!("a".repeat(257))),
        ("entry", value!(null)),
        ("files", value!("1")),
        ("files", value!(-1)),
        ("files", value!(1.5)),
        ("bytes", value!(true)),
        ("omitted", value!([{ "path": "x" }])),
        ("omitted", value!([{ "path": "x", "reason": 1 }])),
        ("omitted", value!(["x"])),
        ("omitted", value!({})),
        ("reused", value!(0)),
        ("reused", value!("false")),
    ] {
        let mut answer = whole.clone();
        answer[field] = broken;
        assert!(read_page_bundle(&bytes(&answer)).is_err(), "{answer}");
    }
    for answer in ["", "[]", "null", "art_1"] {
        assert!(read_page_bundle(answer.as_bytes()).is_err(), "{answer}");
    }
}

fn manifest() -> Value {
    value!({
        "entry": "index.html",
        "files": {
            "index.html": { "artifact": "art_x", "sha256": SUM, "size": 1, "mime": "text/html", "new": 1 },
        },
        "omitted": [], "network": "no", "agent": "a",
        "session": { "harness": "h", "session": "s" },
        "created_at_ms": 1, "version": 1,
    })
}

fn read(manifest: &Value) -> Result<PageManifest, phone_wire::Unexpected> {
    read_page_manifest(&bytes(manifest))
}

#[test]
fn a_manifest_is_read_as_a_whole_or_not_at_all() {
    assert_eq!(read(&manifest()).unwrap().files[0].0, "index.html");
    for field in [
        "entry",
        "files",
        "omitted",
        "network",
        "agent",
        "session",
        "created_at_ms",
    ] {
        let mut broken = manifest();
        broken.as_object_mut().unwrap().remove(field);
        let wrong = read(&broken).unwrap_err();
        assert!(wrong.reason().contains(field), "{wrong}");
    }
    for field in ["harness", "session"] {
        let mut broken = manifest();
        broken["session"].as_object_mut().unwrap().remove(field);
        assert!(read(&broken).is_err(), "{field}");
    }
    for (field, other) in [
        ("entry", value!(5)),
        ("files", value!([])),
        ("omitted", value!({})),
        ("omitted", value!([{ "path": "x" }])),
        ("network", value!(true)),
        ("agent", value!(1)),
        ("session", value!("s")),
        ("session", value!({ "harness": "h", "session": 1 })),
        ("session", value!({ "harness": 1, "session": "s" })),
        ("created_at_ms", value!("1")),
        ("created_at_ms", value!(1.5)),
        ("created_at_ms", value!(true)),
    ] {
        let mut broken = manifest();
        broken[field] = other;
        assert!(read(&broken).is_err(), "{broken}");
    }
    for bytes in ["", "[]", "{", "null", "{\"result\": {}}"] {
        assert!(read_page_manifest(bytes.as_bytes()).is_err(), "{bytes}");
    }
}

#[test]
fn a_broken_file_costs_the_whole_manifest() {
    for (field, other) in [
        ("artifact", value!(1)),
        ("artifact", value!("")),
        ("artifact", value!("art x")),
        ("sha256", value!("A".repeat(64))),
        ("sha256", value!("abc")),
        ("size", value!("1")),
        ("size", value!(true)),
        ("size", value!(1.5)),
        ("size", value!(-1)),
        ("mime", value!("text/html\r\nX: y")),
        ("mime", value!("")),
        ("mime", value!("text/é")),
        ("mime", value!("a".repeat(256))),
    ] {
        let mut broken = manifest();
        broken["files"]["index.html"][field] = other;
        assert!(read(&broken).is_err(), "{broken}");
    }
    for field in ["artifact", "sha256", "size", "mime"] {
        let mut broken = manifest();
        let file = broken["files"]["index.html"].as_object_mut().unwrap();
        file.remove(field);
        assert!(read(&broken).is_err(), "{field}");
    }
    let mut broken = manifest();
    broken["files"]["index.html"] = "art_x".into();
    assert!(read(&broken).is_err());
}

/// Two readers can take a different one of two members with the same name, so neither is taken here. Two spellings of one
/// letter are two names, and a file without a name is still in the list.
#[test]
fn nothing_stands_twice_in_a_manifest_and_nothing_is_dropped() {
    let whole = manifest().to_string();
    let again = whole.replacen("{\"entry\":", "{\"entry\":\"other.html\",\"entry\":", 1);
    assert!(read_page_manifest(again.as_bytes()).is_err());
    let file = format!(r#"{{"artifact":"art_y","sha256":"{SUM}","size":1,"mime":"text/css"}}"#);
    let with = |files: &str| {
        let text = whole.replacen("\"files\":{", &format!("\"files\":{{{files},"), 1);
        read_page_manifest(text.as_bytes())
    };
    assert!(with(&format!(r#""a.css":{file},"a.css":{file}"#)).is_err());
    assert!(with(&format!(r#""a.css":{file},"\u0061.css":{file}"#)).is_err());
    let two = with(&format!(r#""\u00e9.css":{file},"e\u0301.css":{file}"#)).unwrap();
    let paths: Vec<_> = two.files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(paths, ["\u{e9}.css", "e\u{301}.css", "index.html"]);
    assert_eq!(with(&format!(r#""":{file}"#)).unwrap().files.len(), 2);
}

#[test]
fn a_new_word_costs_nothing() {
    let mut new = manifest();
    new["network"] = "maybe".into();
    new["omitted"] = value!([{ "path": "x", "reason": "brand_new" }]);
    let read = read(&new).unwrap();
    assert_eq!(read.network, PageNetwork::Other("maybe".to_owned()));
    assert_eq!(read.omitted[0].reason.as_str(), "brand_new");
}
