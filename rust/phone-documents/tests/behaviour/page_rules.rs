//! What a page of the web may have: the rule for a path, the limits of a manifest, and the recorded pages.
//!
//! The computer here answers whatever a test gives it, so a manifest can be wrong in any way.

use std::collections::BTreeMap;
use std::path::Path;

use phone_documents::*;
use phone_merge::ComputerKey;
use serde_json::{Value, json};

use crate::support::{MIB, sha};
use crate::world::at;

const VIEW: ViewId = ViewId(1);

/// A phone with one page, and a computer that has these artifacts and gives this answer about the page.
struct Phone {
    documents: Documents,
    reply: Value,
    artifacts: BTreeMap<String, Vec<u8>>,
    disk: BTreeMap<String, Vec<u8>>,
    /// Everything that was asked: the operation and its parameters.
    asked: Vec<(String, Value)>,
}

impl Phone {
    /// Opens the page, and does everything that follows from it.
    fn opens(
        within: Within,
        source: Source,
        reply: Value,
        artifacts: BTreeMap<String, Vec<u8>>,
    ) -> Self {
        let found = Found {
            paired: vec![studio()],
            ..Found::default()
        };
        let mut phone = Self {
            documents: Documents::start(found, at(0)).0,
            reply,
            artifacts,
            disk: BTreeMap::new(),
            asked: Vec::new(),
        };
        phone.happens(Event::Answers(studio()));
        let opening = Opening {
            source,
            name: Some("index.html".into()),
            mime: Some("text/html".into()),
            line: None,
            within,
            artifact_is_page: None,
        };
        phone.happens(Event::Open(VIEW, opening));
        assert_eq!(phone.bundles(), 0, "nobody has asked for the page yet");
        phone.happens(Event::Page(VIEW));
        phone
    }

    /// The page of this manifest, which the computer has announced under this entry.
    fn with(manifest: &str, entry: &str) -> Self {
        let reply = json!({ "result": {
            "bundle": "art_manifest", "entry": entry, "files": 1, "bytes": 1, "omitted": [],
            "reused": false,
        } });
        let artifacts = BTreeMap::from([("art_manifest".to_owned(), manifest.into())]);
        Self::opens(Within::Chat(chat()), page_file(), reply, artifacts)
    }

    fn happens(&mut self, event: Event) {
        let mut events = vec![event];
        while let Some(event) = events.pop() {
            for order in self.documents.handle(event, at(0)) {
                match order {
                    Order::Ask { ask, call, .. } => {
                        let params: Value = serde_json::from_str(&call.params).unwrap();
                        let answer = self.answer(call.operation, &params);
                        self.asked.push((call.operation.to_owned(), params));
                        events.insert(0, Event::Answered(ask, Some(answer)));
                    }
                    Order::Write(write) => {
                        let file = self.disk.entry(write.file.to_string()).or_default();
                        file.extend(write.bytes);
                        if let Some((name, _)) = write.keep {
                            let bytes = self.disk.remove(&*write.file).unwrap();
                            self.disk.insert(name.to_string(), bytes);
                        }
                        events.insert(0, Event::Stored(write.number, true));
                    }
                    Order::Read(number, Stored::Folder(name)) => {
                        let bytes = self.disk.get(&*name).cloned();
                        events.insert(0, Event::Read(number, bytes.map(Contents)));
                    }
                    _ => {}
                }
            }
        }
    }

    fn answer(&self, operation: &str, params: &Value) -> Answer {
        let artifact = params["artifactId"].as_str();
        let bytes = artifact.and_then(|id| self.artifacts.get(id));
        match (operation, bytes) {
            ("page.bundle", _) => match self.reply.get("code") {
                Some(code) => Answer::Refused(code.as_str().unwrap().to_owned()),
                None => Answer::Body(self.reply.to_string().into_bytes()),
            },
            ("artifact.stat", Some(bytes)) => {
                let stat = json!({ "size": bytes.len(), "sealed": true, "sha256": sha(bytes) });
                Answer::Body(stat.to_string().into_bytes())
            }
            ("artifact.read_range", Some(bytes)) => {
                let number = |name: &str| params[name].as_u64().unwrap() as usize;
                let (at, length) = (number("offset"), number("length"));
                Answer::Body(bytes[at..bytes.len().min(at + length)].to_vec())
            }
            ("operator.file_read", _) => Answer::Refused("file_missing".to_owned()),
            _ => Answer::Refused("artifact_unknown".to_owned()),
        }
    }

    fn bundles(&self) -> usize {
        let bundles = self.asked.iter();
        bundles.filter(|(one, _)| one == "page.bundle").count()
    }

    fn state(&self) -> WebState {
        let page = self.documents.page(VIEW).unwrap();
        page.web.expect("it's a page of the web").state
    }
}

fn studio() -> ComputerKey {
    "key-of-studio".into()
}

fn chat() -> Chat {
    Chat {
        computer: studio(),
        harness: "opencode".into(),
        session: "ses_1".into(),
    }
}

fn page_file() -> Source {
    Source::File {
        computer: studio(),
        path: "/w/index.html".into(),
    }
}

fn listed(path: &str, size: usize) -> String {
    let path = Value::from(path);
    let sum = sha(path.to_string().as_bytes());
    format!(
        r#"{path}: {{"artifact": "art_x", "sha256": "{sum}", "size": {size}, "mime": "text/css"}}"#
    )
}

fn manifest(files: &[String]) -> String {
    let files = files.join(", ");
    format!(
        r#"{{"entry": "index.html", "files": {{{files}}}, "omitted": [], "network": "no", "agent": "a",
            "session": {{"harness": "h", "session": "s"}}, "created_at_ms": 1, "version": 1}}"#
    )
}

/// How a page with these files is refused, or `None` if its files are asked for.
fn fault(files: &[String]) -> Option<ManifestFault> {
    let phone = Phone::with(&manifest(files), "index.html");
    let asks_for_a_file = phone
        .asked
        .iter()
        .any(|(_, params)| params["artifactId"] == "art_x");
    match phone.state() {
        WebState::Refused(NoPage::NotAccepted(fault)) => {
            assert!(!asks_for_a_file, "a refused page loads nothing");
            Some(fault)
        }
        // Nobody has these files. What counts is that they were asked for.
        WebState::Failed(PageTrouble::Other) if asks_for_a_file => None,
        other => panic!("{other:?}"),
    }
}

fn cases() -> Value {
    serde_json::from_str(include_str!("../../fixtures/page-paths.json")).unwrap()
}

/// The same cases are the test of the process that draws the page.
#[test]
fn a_request_means_exactly_one_file_or_none() {
    let cases = cases();
    let cases = cases["cases"].as_array().unwrap();
    assert!(cases.len() > 100);
    for case in cases {
        let file = |(path, number): (&String, &Value)| PageFile {
            number: number.as_u64().unwrap(),
            path: path.as_str().into(),
            mime: "text/css".into(),
            size: 1,
            is_there: true,
        };
        let files = case["files"].as_object().unwrap().iter().map(file);
        let files = PageFiles::new(files.collect::<Vec<_>>());
        let number = files.number_of(case["request"].as_str().unwrap());
        assert_eq!(number, case["number"].as_u64(), "{case}");
    }
}

/// The list and the requests follow one rule. Every path that a request can find is allowed in a list, and a single one
/// that no request could find costs the whole page.
#[test]
fn one_bad_path_costs_the_whole_page() {
    let cases = cases();
    for case in cases["refused"].as_array().unwrap() {
        let path = case["path"].as_str().unwrap();
        let files = [listed("index.html", 1), listed(path, 1)];
        assert_eq!(fault(&files), Some(ManifestFault::BadPath), "{case}");
    }
    for case in cases["cases"].as_array().unwrap() {
        let files = case["files"].as_object().unwrap();
        let found = files.iter().find(|(_, number)| **number == case["number"]);
        let Some((path, _)) = found else { continue };
        if path != "index.html" {
            let files = [listed("index.html", 1), listed(path, 1)];
            assert_eq!(fault(&files), None, "{case}");
        }
    }
}

#[test]
fn sixty_four_files_are_allowed_and_one_more_is_refused() {
    let mut files = vec![listed("index.html", 1)];
    files.extend((1..64).map(|n| listed(&format!("f{n}.js"), 1)));
    assert_eq!(fault(&files), None);
    files.push(listed("f64.js", 1));
    assert_eq!(fault(&files), Some(ManifestFault::TooManyFiles));
}

#[test]
fn eight_megabytes_are_allowed_for_one_file_and_twenty_for_all() {
    let with = |sizes: &[usize]| {
        let names = ["index.html", "a.bin", "b.bin"];
        let files = names.iter().zip(sizes);
        fault(
            &files
                .map(|(name, size)| listed(name, *size))
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(with(&[8 * MIB]), None);
    assert_eq!(with(&[8 * MIB + 1]), Some(ManifestFault::FileTooLarge));
    assert_eq!(
        with(&[usize::MAX >> 1, usize::MAX >> 1, 9]),
        Some(ManifestFault::FileTooLarge)
    );
    assert_eq!(with(&[8 * MIB, 8 * MIB, 4 * MIB]), None);
    let over = Some(ManifestFault::TooLargeInAll);
    assert_eq!(with(&[8 * MIB, 8 * MIB, 4 * MIB + 1]), over);
}

#[test]
fn a_manifest_that_is_too_large_isnt_loaded() {
    let mut text = manifest(&[listed("index.html", 1)]);
    text += &" ".repeat(MIB - text.len());
    let phone = Phone::with(&text, "index.html");
    assert_eq!(
        phone.state(),
        WebState::Failed(PageTrouble::Other),
        "it's accepted"
    );
    text.push(' ');
    let phone = Phone::with(&text, "index.html");
    let too_large = NoPage::NotAccepted(ManifestFault::TooLarge);
    assert_eq!(phone.state(), WebState::Refused(too_large));
    assert!(
        phone
            .asked
            .iter()
            .all(|(one, _)| one != "artifact.read_range")
    );
}

#[test]
fn a_manifest_has_its_entry_and_is_the_one_that_was_announced() {
    let refused = |text: &str, entry: &str| Phone::with(text, entry).state();
    let because = |fault| WebState::Refused(NoPage::NotAccepted(fault));
    let of_another = manifest(&[listed("other.html", 1)]);
    let state = refused(&of_another, "index.html");
    assert_eq!(state, because(ManifestFault::EntryNotListed));
    // Both are in the list, but the computer has announced the other one.
    let both = manifest(&[listed("index.html", 1), listed("other.html", 1)]);
    let state = refused(&both, "other.html");
    assert_eq!(state, because(ManifestFault::AnotherPage));
    for broken in [r#"{"entry": "index.html"}"#, "", "[]", "<p>words</p>"] {
        let state = refused(broken, "index.html");
        assert_eq!(state, because(ManifestFault::Unreadable), "{broken}");
    }
}

/// The recorded pages, from the question to a page that can be drawn. The bytes of their files aren't recorded, so the
/// files here are others, and their checksums in the manifest are theirs.
#[test]
fn every_recorded_page_is_drawn_or_refused() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../phone-wire/fixtures");
    let (mut drawn, mut refused) = (0, BTreeMap::new());
    for folder in ["page-bundle-v1", "page-bundle-ask-v1.1"] {
        let folder = fixtures.join(folder);
        let sums = std::fs::read_to_string(folder.join("SHA256SUMS")).unwrap();
        for line in sums.lines() {
            let (sum, name) = line.split_once("  ").unwrap();
            let bytes = std::fs::read(folder.join(name)).unwrap();
            assert_eq!(sha(&bytes), sum, "{name} isn't as it was recorded");
            let text = String::from_utf8(bytes).unwrap();
            if !name.ends_with(".json") {
                continue;
            }
            // A mark such as `<bundle:over-limits>` stands for an id.
            let mut sample: Value = serde_json::from_str(&text).unwrap();
            fill_in(&mut sample);
            let Some(params) = sample.get("request").map(|request| &request["params"]) else {
                continue;
            };
            let named = |name: &str| params[name].as_str().unwrap().to_owned();
            let mut artifacts = BTreeMap::new();
            let (within, source) = if params.get("path").is_some() {
                let chat = Chat {
                    computer: studio(),
                    harness: named("harness").into(),
                    session: named("session").into(),
                };
                let source = Source::File {
                    computer: studio(),
                    path: named("path").into(),
                };
                (Within::Chat(chat), source)
            } else {
                let question: std::sync::Arc<str> = named("ask").into();
                // The page itself isn't recorded. The phone looks at it first, because only a finished one can be a page of the web.
                if named("artifact").parse::<u32>().is_err() {
                    artifacts.insert(named("artifact"), b"<p>The tide table.</p>".to_vec());
                }
                let source = match named("artifact").parse() {
                    Ok(index) => Source::Attachment {
                        computer: studio(),
                        question: question.clone(),
                        index,
                    },
                    Err(_) => Source::Artifact {
                        computer: studio(),
                        id: named("artifact").into(),
                    },
                };
                (Within::Question(question), source)
            };
            let reply = sample["reply"].clone();
            let mut manifest = sample.get("manifest").cloned();
            if let Some(manifest) = &mut manifest {
                for (path, file) in manifest["files"].as_object_mut().unwrap() {
                    let bytes = vec![b'x'; file["size"].as_u64().unwrap() as usize];
                    let bytes = [path.as_bytes(), &bytes].concat()[..bytes.len()].to_vec();
                    file["sha256"] = sha(&bytes).into();
                    artifacts.insert(file["artifact"].as_str().unwrap().to_owned(), bytes);
                }
                let bundle = reply["result"]["bundle"].as_str().unwrap();
                artifacts.insert(bundle.to_owned(), manifest.to_string().into_bytes());
            }
            let phone = Phone::opens(within, source, reply.clone(), artifacts);
            let mut asked = phone.asked.iter();
            let asked = asked.find(|(one, _)| one == "page.bundle").unwrap();
            let mut recorded = params.clone();
            recorded.as_object_mut().unwrap().remove("agent");
            assert_eq!(asked.1, recorded, "{name}");

            match (reply.get("code"), manifest) {
                (Some(_), _) => drop(refused.insert(name.to_owned(), phone.state())),
                (None, Some(manifest)) => {
                    let WebState::There(page) = phone.state() else {
                        panic!("{name}: {:?}", phone.state())
                    };
                    let files = page.files.all();
                    let paths: Vec<_> = files.iter().map(|file| &*file.path).collect();
                    let recorded = manifest["files"].as_object().unwrap();
                    assert_eq!(paths, recorded.keys().collect::<Vec<_>>(), "{name}");
                    assert!(files.iter().all(|file| file.is_there), "{name}");
                    assert_eq!(page.files.number_of(&page.address), Some(page.entry));
                    assert_eq!(page.network, manifest["network"] != "no", "{name}");
                    let is_remote = |one: &PageOmission| one.reason == OmissionReason::Remote;
                    let remote = page.left_out.iter().filter(|one| is_remote(one)).count();
                    assert_eq!(remote, if page.network { 0 } else { 3 }, "{name}");
                    drawn += 1;
                }
                // Its manifest is recorded in a file of its own.
                (None, None) => assert_eq!(phone.state(), WebState::Failed(PageTrouble::Other)),
            }
        }
    }
    assert_eq!(drawn, 7);
    let because = WebState::Refused;
    let expected = [
        ("refused-ask-not-found.json", because(NoPage::QuestionGone)),
        ("refused-busy.json", WebState::Failed(PageTrouble::Busy)),
        (
            "refused-collect-mismatch.json",
            WebState::Failed(PageTrouble::FilesUnreadable),
        ),
        (
            "refused-entry-not-byte-backed.json",
            because(NoPage::OnlyALink {
                on_a_question: true,
            }),
        ),
        ("refused-entry-not-html.json", because(NoPage::NotAPage)),
        ("refused-entry-too-large.json", because(NoPage::TooLarge)),
        (
            "refused-entry-unreadable-denied.json",
            because(NoPage::NotReadable),
        ),
        (
            "refused-entry-unreadable-missing.json",
            because(NoPage::NotReadable),
        ),
        (
            "refused-foreign-artifact.json",
            because(NoPage::NotOnTheQuestion),
        ),
        (
            "refused-index-out-of-range.json",
            because(NoPage::NotOnTheQuestion),
        ),
        (
            "refused-invalid-request.json",
            because(NoPage::NotUnderstood),
        ),
        ("refused-no-page-provider.json", because(NoPage::NotOffered)),
        ("refused-non-operator.json", because(NoPage::NotPaired)),
        ("refused-not-core.json", because(NoPage::ReaderRefused)),
        (
            "refused-read-bad-range.json",
            WebState::Failed(PageTrouble::FilesUnreadable),
        ),
        (
            "refused-read-invalid-request.json",
            WebState::Failed(PageTrouble::FilesUnreadable),
        ),
        (
            "refused-read-not-in-snapshot.json",
            WebState::Failed(PageTrouble::FilesUnreadable),
        ),
        (
            "refused-read-snapshot-expired.json",
            WebState::Failed(PageTrouble::FilesUnreadable),
        ),
        (
            "refused-session-not-bound.json",
            because(NoPage::NotConnected),
        ),
        (
            "refused-session-route-ambiguous.json",
            because(NoPage::WhichSession),
        ),
        (
            "refused-session-unknown.json",
            because(NoPage::SessionUnknown),
        ),
        (
            "refused-snapshot-unavailable.json",
            WebState::Failed(PageTrouble::NoCopy),
        ),
    ];
    let expected = expected.map(|(name, state)| (name.to_owned(), state));
    assert_eq!(refused, expected.into());
}

fn fill_in(value: &mut Value) {
    match value {
        Value::String(text) if text.starts_with('<') && text.ends_with('>') => {
            *value = match text.as_str() {
                "<served-at>" => 1.into(),
                mark => format!("art_{}", &sha(mark.as_bytes())[..24]).into(),
            }
        }
        Value::Array(list) => list.iter_mut().for_each(fill_in),
        Value::Object(fields) => fields.values_mut().for_each(fill_in),
        _ => {}
    }
}
