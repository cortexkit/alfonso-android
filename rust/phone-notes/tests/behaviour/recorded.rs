//! Everything that the service has recorded, whole: what the phone asks has to look the same, and what comes back has to be
//! understood.
//!
//! The recordings have words in place of times. They're replaced by one and the same moment.

use std::collections::BTreeSet;

use phone_notes::*;
use serde_json::{Value, json};

use crate::computer::Computer;
use crate::support::{Phone, count, end, text};

const AT: Millis = 1_700_000_000_000;

fn sample(path: &str) -> Value {
    let path = format!("{}/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    let sample = std::fs::read_to_string(&path).expect(&path);
    let sample = sample.replace("\"<served-at>\"", &AT.to_string());
    serde_json::from_str(&sample).expect(&path)
}

/// A refusal that stands in a recording.
fn refusal(error: &Value) -> Refusal {
    Refusal {
        code: error["code"].as_str().expect("a code").to_owned(),
        detail: (error.get("detail"))
            .filter(|detail| !detail.is_null())
            .map(Value::to_string),
    }
}

fn params(call: &Call) -> Value {
    serde_json::from_str(call.request.params()).expect("JSON")
}

/// The recorded request, without the places and lines of invented passages: they belong to texts that nobody has.
fn without_places(mut request: Value) -> Value {
    for note in request["notes"].as_array_mut().into_iter().flatten() {
        if let Some(anchor) = note.get_mut("anchor") {
            *anchor = anchor["exact"].clone();
        }
    }
    request
}

fn text_of(version: &str, words: &str) -> Text {
    Text::new(version, words)
}

/// A phone that shows this document, with its computer there. Nothing is answered by itself.
fn phone(document: Document, shown: Text) -> Phone {
    let mut phone = Phone::new(document, Computer::new());
    phone.does(Event::Open { review: None });
    phone.does(Event::Text(shown));
    phone.is(Standing::Here);
    phone
}

fn asked(phone: &mut Phone, recorded: &Value) -> Call {
    let call = phone.call();
    let request = without_places(params(&call));
    assert_eq!(call.request.operation(), recorded["method"], "{request}");
    assert_eq!(request, without_places(recorded["params"].clone()));
    call
}

fn plan(agent: &str, path: &str) -> Document {
    Document::File {
        fonso: agent.into(),
        path: path.to_owned(),
    }
}

/// The same sheet as in the recordings: ids that were given there.
fn note(phone: &mut Phone, id: &str, kind: Writes, on: Option<&str>, words: &str, shown: &Text) {
    let on = match on {
        Some(on) => {
            let start = shown.text().find(on).expect("the passage");
            On::Passage(start..start + on.len())
        }
        None => On::Whole,
    };
    phone.does(Event::Begin {
        id: id.into(),
        kind,
        on,
        version: shown.version().clone(),
    });
    let key = NoteKey::of(&id.into());
    let field = match kind {
        Writes::Change => Field::Wording(key),
        _ => Field::Words(key),
    };
    phone.types(field, words);
}

fn sends(phone: &mut Phone, number: &str) {
    phone.does(Event::Send(number.into()));
}

/// Nothing earlier is there.
fn no_review(phone: &mut Phone) {
    let list = phone.call();
    assert_eq!(list.request.operation(), "review.list");
    phone.ends(&list, Ok(json!({ "reviews": [], "nextCursor": null })));
}

#[test]
fn every_recording_has_its_test() {
    // Each name stands in one of the tests below, or here with the reason why the phone never sees it.
    let not_for_the_phone = [
        // The bytes of a kept copy are loaded by the caller. `versions` checks and shows them.
        "review-snapshots-v1/artifact-read-range.json",
        "review-snapshots-v1/artifact-stat.json",
        "review-snapshots-v1/snapshot.bin",
    ];
    let source = include_str!("recorded.rs");
    let mut files = BTreeSet::new();
    let root = format!("{}/fixtures", env!("CARGO_MANIFEST_DIR"));
    for folder in std::fs::read_dir(&root).expect("fixtures") {
        let folder = folder.expect("a folder").path();
        for file in std::fs::read_dir(&folder).into_iter().flatten() {
            let path = file.expect("a file").path();
            let name = path.strip_prefix(&root).expect("a name");
            files.insert(name.to_string_lossy().replace('\\', "/"));
        }
    }
    files.retain(|name| !name.ends_with(".md") && !name.ends_with("SHA256SUMS"));
    assert_eq!(files.len(), 40);
    for name in files {
        let is_read = source.contains(&format!("sample(\"{name}\")"));
        assert!(is_read || not_for_the_phone.contains(&&*name), "{name}");
    }
}

// ---- Files.

#[test]
fn a_review_begins_with_three_notes_and_is_answered() {
    let whole = sample("reviews-v1/open-with-three-notes.json");
    let request = &whole["open"]["request"];
    let subject = &request["params"]["subject"];
    let version = subject["sha256"].as_str().expect("a checksum");
    let shown = text_of(
        version,
        "# Plan\n\nWe ship in three phases.\n\nIt was teh plan.\n",
    );
    let document = plan("<head-agent-id>", "<project-root>/plan.md");
    let mut phone = phone(document, shown.clone());
    no_review(&mut phone);
    note(
        &mut phone,
        "c1",
        Writes::Comment,
        None,
        "Good overview.",
        &shown,
    );
    note(
        &mut phone,
        "c2",
        Writes::Question,
        Some("three phases"),
        "Why three?",
        &shown,
    );
    note(&mut phone, "c3", Writes::Change, Some("teh"), "the", &shown);
    sends(&mut phone, "send-open-1");
    let create = asked(&mut phone, request);

    // The answer was lost, and the same goes once more.
    phone.does(Event::Ended(create.number, CallEnd::Unknown));
    let again = phone.waits_alone(6_000);
    let again = again
        .iter()
        .find(|call| call.request.is_change())
        .expect("a repeat");
    assert_eq!(again.request, create.request);
    phone.ends(again, Ok(whole["repeat"]["reply"].clone()));
    assert_eq!(phone.words(), ["Why three?", "", "Good overview."]);
    assert!(phone.page().notes().all(|row| row.stands == Stands::Sent));
    assert_eq!(phone.notes.review(), Some(&"<review-1>".into()));

    // The Fonso answers.
    let answered = sample("reviews-v1/agent-reply.json");
    let calls = phone.stores_all();
    let watch = calls.first().expect("the events are followed").clone();
    assert_eq!(params(&watch), json!({ "review": "<review-1>" }));
    let before =
        json!({ "review": "<review-1>", "cursor": "<review-1>:1", "events": [], "more": false });
    phone.ends(&watch, Ok(before));
    phone.does(Event::Alert);
    let watch = asked(&mut phone, &answered["watch"]["request"]);
    phone.ends(&watch, Ok(answered["watch"]["reply"].clone()));
    let row = phone.row(&"c:c2".into());
    assert_eq!(&*row.answers[0].text, "Three is the minimum we need.");
    assert_eq!(
        row.answers[0].author,
        Author::Fonso(Some("<head-agent-id>".into()))
    );
    assert!(row.is_new && row.answers[0].is_new);
    assert_eq!(phone.bar().new_answers, 1);

    // A whole reading of the same shows the same.
    let marked = sample("reviews-v1/state-set-and-cleared.json");
    for (step, state, reason) in [
        (
            "set",
            State::WontFix,
            Some("The spelling is a quoted name."),
        ),
        ("cleared", State::Open, None),
    ] {
        let its = &marked[step]["reply"]["note"];
        let mut review = whole["open"]["reply"]["review"].clone();
        review["notes"][2] = its.clone();
        let phone = shows(&review);
        let mark = &phone.row(&"c:c3".into()).mark;
        assert_eq!(mark.state, state);
        assert_eq!(mark.reason.as_deref(), reason);
        assert_eq!(mark.by, Some(Author::Person));
        assert_eq!(mark.at, Some(AT));
    }
}

/// The page of a review that was read whole.
fn shows(review: &Value) -> Phone {
    let id = ReviewId::from(review["id"].as_str().expect("an id"));
    let end = end(Ok(review.clone()));
    let from = FromReview::read(&id, &end).expect("a document");
    let mut phone = Phone::new(from.document().clone(), Computer::new());
    phone.does(Event::Open { review: Some(from) });
    phone
}

#[test]
fn a_second_round_goes_into_the_same_review() {
    let round = &sample("reviews-v1/second-round.json")["round"];
    let after = &round["reply"]["review"];
    // The review as it was before: without the last note and its round.
    let mut before = after.clone();
    before["notes"].as_array_mut().expect("notes").pop();
    before["rounds"].as_array_mut().expect("rounds").pop();
    let mut phone = shows(&before);
    let version = round["request"]["params"]["version"].as_str().expect("one");
    let shown = text_of(version, "in three phases.");
    phone.does(Event::Text(shown.clone()));
    note(
        &mut phone,
        "c4",
        Writes::Comment,
        None,
        "Clearer now.",
        &shown,
    );
    phone.is(Standing::Here);
    let watch = phone.call();
    sends(&mut phone, "send-round-2");
    let call = asked(&mut phone, &round["request"]);
    phone.ends(&call, Ok(round["reply"].clone()));
    assert_eq!(
        phone.words(),
        ["Why three?", "Good overview.", "Clearer now.", ""]
    );
    assert_eq!(phone.row(&"c:c4".into()).stands, Stands::Sent);
    // The answer to the older question changes nothing any more.
    phone.ends(
        &watch,
        Ok(json!({ "review": "<review-1>", "cursor": "x", "events": [], "more": false })),
    );
    assert_eq!(phone.page().order.len(), 4);
}

#[test]
fn the_newest_review_of_a_path_is_taken() {
    let listed = sample("reviews-v1/list-by-path.json");
    let list = &listed["list"];
    let shown = text_of("other", "words");
    let document = plan("<head-agent-id>", "<project-root>/plan.md");
    let mut phone = phone(document, shown);
    let call = phone.call();
    // The recorded question names no Fonso. Ours does: another Fonso's review of the same file is another conversation.
    let mut request = list["request"]["params"].clone();
    request["agent"] = "<head-agent-id>".into();
    assert_eq!(params(&call), request);
    phone.ends(&call, Ok(list["reply"].clone()));
    assert_eq!(phone.notes.review(), Some(&"<review-2>".into()));
    let get = phone.call();
    phone.ends(&get, Ok(listed["secondReview"]["reply"]["review"].clone()));
    assert_eq!(phone.words(), ["Is this the final version?"]);
}

#[test]
fn a_list_goes_on_from_page_to_page() {
    let first = sample("review-list-v1/first-page.json");
    let second = sample("review-list-v1/second-page.json");
    // Both pages have reviews of another file only, so the check ends with "none".
    let mut phone = phone(
        plan("documents-agent", "/documents/other.md"),
        text("words"),
    );
    let call = phone.call();
    phone.ends(&call, Ok(first["reply"].clone()));
    let call = phone.call();
    assert_eq!(
        params(&call)["cursor"],
        second["request"]["params"]["cursor"]
    );
    phone.ends(&call, Ok(second["reply"].clone()));
    assert_eq!(phone.page().earlier, Earlier::Known);
    assert_eq!(phone.notes.review(), None);
}

#[test]
fn a_cursor_of_the_list_that_is_refused_begins_once_more() {
    let refused = sample("review-list-v1/cursor-filter-refusal.json");
    let first = sample("review-list-v1/first-page.json");
    let files = sample("review-list-v1/file-row.json");
    let mut phone = phone(plan("documents-agent", "/documents/plan.md"), text("words"));
    let call = asked(&mut phone, &files["request"]);
    let mut others = first["reply"].clone();
    others["reviews"][0]["subject"]["path"] = "/documents/other.md".into();
    phone.ends(&call, Ok(others));
    let call = phone.call();
    assert!(params(&call)["cursor"].is_string());
    phone.ends(&call, Err(refusal(&refused["error"])));
    assert_eq!(phone.page().earlier, Earlier::Failed);
    let calls = phone.waits_alone(6_000);
    assert_eq!(params(&calls[0]), files["request"]["params"]);
    phone.ends(&calls[0], Ok(files["reply"].clone()));
    assert_eq!(phone.notes.review(), Some(&"rv_documents_newer".into()));
}

// ---- Changes of code.

#[test]
fn a_change_of_code_cannot_be_opened() {
    let review = &sample("reviews-v1/diff-review.json")["create"]["reply"]["review"];
    let read = FromReview::read(&"<review-3>".into(), &end(Ok(review.clone())));
    assert_eq!(read.err(), Some(CannotOpen::NotOnThePhone));
    // A list never leads to one either.
    let listed = &sample("review-list-v1/diff-row.json")["reply"];
    let mut phone = phone(
        plan("documents-agent", "<repository>/repository"),
        text("words"),
    );
    let call = phone.call();
    phone.ends(&call, Ok(listed.clone()));
    assert_eq!(phone.notes.review(), None);
}

// ---- Attachments.

fn design(question: &str) -> Document {
    Document::Attachment {
        question: question.into(),
        artifact: "<artifact-1>".to_owned(),
    }
}

#[test]
fn an_attachment_of_a_question_takes_notes() {
    let first = &sample("reviews-v1/artifact-create.json")["create"];
    let version = |request: &Value| {
        request["params"]["subject"]["sha256"]
            .as_str()
            .map(str::to_owned)
    };
    let shown = text_of(
        &version(&first["request"]).expect("one"),
        "# Design\nFirst phase.\n",
    );
    let mut phone = phone(design("ask_attachment_design"), shown.clone());
    no_review(&mut phone);
    let words = "How long does the first phase take?";
    note(
        &mut phone,
        "a1",
        Writes::Question,
        Some("First phase."),
        words,
        &shown,
    );
    sends(&mut phone, "send-artifact-1");
    let call = asked(&mut phone, &first["request"]);
    // The lines are the recorded ones, too.
    let recorded = &first["request"]["params"]["notes"][0]["anchor"];
    let anchor = &params(&call)["notes"][0]["anchor"];
    for line in ["startLine", "endLine"] {
        assert_eq!(anchor[line], recorded[line]);
    }
    phone.ends(&call, Ok(first["reply"].clone()));
    assert_eq!(phone.bar().notes, 1);
    let watch = phone.call();

    // The attachment has grown, and the second note goes with the new version.
    let second = &sample("reviews-v1/artifact-second-round.json")["round"];
    let version = second["request"]["params"]["version"]
        .as_str()
        .expect("one");
    let shown = text_of(version, "# Design\nFirst phase.\nSecond phase.\n");
    phone.does(Event::Text(shown.clone()));
    note(
        &mut phone,
        "a2",
        Writes::Comment,
        None,
        "The second phase is clear.",
        &shown,
    );
    sends(&mut phone, "send-artifact-round-2");
    let call = asked(&mut phone, &second["request"]);
    phone.ends(&call, Ok(second["reply"].clone()));
    phone.does(Event::Ended(watch.number, CallEnd::DidNotRun));
    let after = phone.page().clone();
    assert_eq!(after.order.len(), 2);

    // A phone that has never seen it reads the same.
    let whole = sample("reviews-v1/artifact-get.json");
    let request = FromReview::request(&"<artifact-review-1>".into());
    assert_eq!(request.operation(), whole["request"]["method"]);
    let sent: Value = serde_json::from_str(request.params()).expect("JSON");
    assert_eq!(sent, whole["request"]["params"]);
    let mut other = shows(&whole["reply"]);
    other.does(Event::Text(shown));
    assert_eq!(other.page().order, after.order);
    let copy = after.last_copy.expect("a copy");
    assert_eq!(&*copy.version, version);
    assert!(matches!(copy.copy, Copy::Stored { bytes: 47_628, .. }));
}

#[test]
fn only_the_reviews_of_this_question_count() {
    // Without the question in the filter two reviews come back, and the newer one is another question's.
    let both = sample("reviews-v1/list-by-artifact.json");
    let one = sample("reviews-v1/list-by-artifact-ask.json");
    for reply in [&both["list"]["reply"], &one["reply"]] {
        let mut phone = phone(design("ask_attachment_design"), text("words"));
        let call = asked(&mut phone, &one["request"]);
        phone.ends(&call, Ok(reply.clone()));
        assert_eq!(phone.notes.review(), Some(&"<artifact-review-1>".into()));
    }
    let second = &both["secondReview"]["reply"]["review"];
    assert_eq!(
        shows(second).notes.document(),
        &design("ask_attachment_design_again")
    );
}

#[test]
fn both_versions_of_a_replaced_attachment_take_notes() {
    let whole = sample("reviews-v1/artifact-earlier-ask-revision.json");
    for (name, artifact) in [
        ("earlierVersion", "<old-artifact>"),
        ("currentVersion", "<current-artifact>"),
    ] {
        let reply = &whole[name]["create"]["reply"];
        let phone = shows(&reply["review"]);
        let document = Document::Attachment {
            question: "ask_replaced_attachment".into(),
            artifact: artifact.to_owned(),
        };
        assert_eq!(phone.notes.document(), &document);
        assert_eq!(phone.words(), ["Sample review note on this version."]);
    }
    // One that never hung on the question is refused, and the note stays.
    let refused = refusal(&whole["neverAttached"]["error"]);
    let phone = refused_at_first(refused);
    let problem = Problem::Refused("invalid_request".to_owned());
    assert_eq!(
        phone.bar().not_sent.as_ref().map(|its| &its.problem),
        Some(&problem)
    );
    assert_eq!(phone.bar().to_send, count(1, 0, 0));
}

/// An attachment with one note, whose first set is refused.
fn refused_at_first(refusal: Refusal) -> Phone {
    let shown = text("words");
    let mut phone = phone(design("ask_attachment_design"), shown.clone());
    no_review(&mut phone);
    note(&mut phone, "a1", Writes::Comment, None, "Good.", &shown);
    sends(&mut phone, "s1");
    let call = phone.call();
    phone.ends(&call, Err(refusal));
    phone
}

#[test]
fn a_picture_takes_no_notes() {
    let refused = refusal(&sample("reviews-v1/artifact-non-text-refusal.json")["error"]);
    // The check for earlier notes may say so,
    let mut phone = phone(design("ask_attachment_design"), text("words"));
    let list = phone.call();
    phone.ends(&list, Err(refused.clone()));
    assert_eq!(phone.page().takes, Takes::NotText);
    // or the first set. What was written stays readable, and the next opening knows it.
    let phone = refused_at_first(refused);
    assert_eq!(phone.page().takes, Takes::NotText);
    assert_eq!(phone.words(), ["Good."]);
    let mut phone = phone;
    phone.stores_all();
    let phone = phone.restarts();
    assert_eq!(phone.page().takes, Takes::NotText);
    assert_eq!(phone.words(), ["Good."]);
}

#[test]
fn an_attachment_of_several_questions_always_names_its_own() {
    let refused = sample("reviews-v1/artifact-ambiguous-ask-refusal.json");
    assert!(refused["request"]["params"]["subject"]["ask"].is_null());
    let phone = refused_at_first(refusal(&refused["error"]));
    let problem = phone.bar().not_sent.as_ref().map(|its| &its.problem);
    assert_eq!(problem, Some(&Problem::WhichQuestion));
}

// ---- A question's answer.

#[test]
fn notes_go_with_a_question_s_answer() {
    let whole = sample("reviews-v1/review-request-answered.json");
    let request = &whole["answer"]["request"]["params"];
    let review = json!({
        "id": "<review-4>", "agentId": "<head-agent-id>", "createdAtMs": AT, "updatedAtMs": AT, "notes": [],
        "subject": { "kind": "file", "path": "<project-root>/design.md", "sha256": "v" },
        "rounds": [{ "number": 1, "version": "v", "sendId": "x" }],
    });
    // Here the recorded place can be had: the sample's text stands whole in its passage.
    let shown = text_of("v", "# Design\n\nWe ship in three phases.\n");
    let mut phone = shows(&review);
    phone.does(Event::Text(shown.clone()));
    note(
        &mut phone,
        "c1",
        Writes::Change,
        Some("three"),
        "two",
        &shown,
    );
    note(
        &mut phone,
        "c2",
        Writes::Comment,
        None,
        "Otherwise fine.",
        &shown,
    );
    let review = phone.notes.review().expect("the question's").clone();
    phone.does(Event::Verdict {
        number: "v1".into(),
        question: "ask_harbor".into(),
        review,
    });
    phone.stores_all();
    let [
        Action::HandOver {
            number,
            review_round: Some(round),
        },
    ] = &phone.said[..]
    else {
        panic!("{:?}", phone.said);
    };
    assert_eq!(number, &"v1".into());
    let round: Value = serde_json::from_str(round).expect("JSON");
    assert_eq!(
        without_places(round),
        without_places(request["reviewRound"].clone())
    );
}

// ---- Answers and marks.

/// The recordings of one review, one after the other, as a phone would make them.
#[test]
fn notes_answers_and_marks_go_as_recorded() {
    let first = sample("reviews-round-send-v1/notes-only.json");
    let mut before = first["reply"]["review"].clone();
    before["notes"].as_array_mut().expect("notes").pop();
    before["rounds"].as_array_mut().expect("rounds").pop();
    let version = first["request"]["params"]["version"].as_str().expect("one");
    let shown = text_of(version, "words");
    let mut phone = shows(&before);
    phone.does(Event::Text(shown.clone()));
    phone.does(Event::Computer {
        computer: "studio".into(),
        standing: Standing::Here,
    });
    // The readings are of no interest here.
    let asks = |phone: &mut Phone, sample: &Value| {
        let calls = phone.stores_all();
        let call = calls.iter().find(|call| call.request.is_change());
        let call = call.expect("a set").clone();
        let request = &sample["request"];
        assert_eq!(call.request.operation(), request["method"]);
        assert_eq!(params(&call), request["params"]);
        call
    };
    let (n1, n2) = (NoteKey::from("c:c1"), NoteKey::from("c:c2"));

    note(
        &mut phone,
        "c2",
        Writes::Comment,
        None,
        "Keep the checklist short.",
        &shown,
    );
    sends(&mut phone, "notes-only");
    let call = asks(&mut phone, &first);
    phone.ends(&call, Ok(first["reply"].clone()));
    assert_eq!(phone.row(&n2).stands, Stands::Sent);

    let replies = sample("reviews-round-send-v1/replies-only.json");
    phone.answers(&n1, "I meant the first step after approval.");
    sends(&mut phone, "replies-only");
    let call = asks(&mut phone, &replies);
    phone.ends(&call, Ok(replies["reply"].clone()));
    assert_eq!(phone.row(&n1).answers.len(), 1);

    let states = sample("reviews-round-send-v1/states-only.json");
    phone.marks(&n2, Marks::Done);
    sends(&mut phone, "states-only");
    let call = asks(&mut phone, &states);
    phone.ends(&call, Ok(states["reply"].clone()));
    assert_eq!(phone.row(&n2).mark.state, State::Done);
    assert_eq!(phone.row(&n2).own_mark, None);

    let both = sample("reviews-round-send-v1/replies-and-states.json");
    phone.answers(&n2, "The first checklist item needs a link.");
    phone.marks(&n2, Marks::Open);
    sends(&mut phone, "replies-and-states");
    let call = asks(&mut phone, &both);
    phone.ends(&call, Ok(both["reply"].clone()));
    assert_eq!(phone.row(&n2).mark.state, State::Open);

    let write_mixed = |phone: &mut Phone| {
        note(
            phone,
            "c3",
            Writes::Comment,
            None,
            "Add a heading above the checklist.",
            &shown,
        );
        phone.answers(&n1, "Thanks for clarifying.");
        phone.marks(&n1, Marks::Done);
        phone.marks(&n2, Marks::Done);
    };

    // Two sets that were refused. Each marks its one item, and everything can be changed again.
    write_mixed(&mut phone);
    for (name, sample) in [
        (
            "refused-state",
            sample("reviews-round-send-v1/refused-state.json"),
        ),
        (
            "refused-reply",
            sample("reviews-round-send-v1/refused-reply.json"),
        ),
    ] {
        sends(&mut phone, name);
        let calls = phone.stores_all();
        let call = calls.iter().find(|call| call.request.is_change());
        let error = &sample["error"];
        phone.ends(call.expect("a set"), Err(refusal(error)));
        let not_sent = phone.bar().not_sent.clone().expect("a refusal");
        assert!(not_sent.is_marked);
        assert_eq!(phone.bar().to_send, count(1, 1, 2));
        let answer = phone.row(&n1).answers.last().expect("ours");
        let mark = phone.row(&n2).own_mark.as_ref().expect("ours");
        if name == "refused-state" {
            assert_eq!(not_sent.problem, Problem::MarkUnknown);
            assert_eq!(
                (&mark.problem, &answer.problem),
                (&Some(Problem::MarkUnknown), &None)
            );
        } else {
            assert_eq!(not_sent.problem, Problem::NoteGone);
            assert_eq!(
                (&mark.problem, &answer.problem),
                (&None, &Some(Problem::NoteGone))
            );
        }
    }

    // The recorded set marks n2 as "won't fix". On a phone nobody can choose that, so it's "done" in ours. The answer is the
    // recorded one, and what it says of n2 is shown.
    let without_wont_fix = |mut sample: Value| {
        sample["request"]["params"]["states"][1] = json!({ "note": "n2", "state": "done" });
        sample
    };
    let mixed = without_wont_fix(sample("reviews-round-send-v1/mixed.json"));
    let repeat = without_wont_fix(sample("reviews-round-send-v1/repeat.json"));
    sends(&mut phone, "mixed");
    let call = asks(&mut phone, &mixed);
    phone.does(Event::Ended(call.number, CallEnd::Unknown));
    let calls = phone.waits_alone(6_000);
    let again = calls
        .iter()
        .find(|call| call.request.is_change())
        .expect("a repeat");
    assert_eq!(params(again), repeat["request"]["params"]);
    assert_eq!(again.request, call.request);
    // In the recordings every moment is the same. A real one is later than what the phone has, and says so.
    let mut reply = repeat["reply"].clone();
    reply["review"]["updatedAtMs"] = (AT + 1).into();
    phone.ends(again, Ok(reply));
    assert_eq!(phone.bar().notes, 3);
    assert_eq!(phone.row(&n1).answers.len(), 2);
    assert_eq!(phone.row(&n1).mark.state, State::Done);
    let mark = &phone.row(&n2).mark;
    assert_eq!(mark.state, State::WontFix);
    assert_eq!(
        mark.reason.as_deref(),
        Some("The link is in the introduction.")
    );
    assert!(phone.bar().is_sent);
    assert_eq!(phone.bar().to_send, count(0, 0, 0));
}

// ---- Refusals, and versions.

/// Every refusal of a set is shown as what it is, and what was written can be changed again.
#[test]
fn every_recorded_refusal_has_its_meaning() {
    let all = sample("reviews-v1/refusals.json");
    let expected = [
        (
            "app_too_large",
            Problem::TooLong {
                what: Some(TooLong::Words),
                limit: Some(8_192),
            },
        ),
        (
            "too_large",
            Problem::TooLong {
                what: Some(TooLong::Words),
                limit: Some(8_192),
            },
        ),
        ("review_not_found", Problem::ReviewGone),
        ("note_not_found", Problem::NoteGone),
        (
            "reason_required",
            Problem::Refused("reason_required".to_owned()),
        ),
        ("invalid_state", Problem::MarkUnknown),
        ("invalid_subject", Problem::NotText),
        (
            "file_unreadable",
            Problem::Refused("file_unreadable".to_owned()),
        ),
        (
            "diff_range_unknown",
            Problem::Refused("diff_range_unknown".to_owned()),
        ),
        (
            "invalid_default",
            Problem::Refused("invalid_default".to_owned()),
        ),
        ("not_party", Problem::Refused("not_party".to_owned())),
        (
            "operator_route_required",
            Problem::Refused("operator_route_required".to_owned()),
        ),
        (
            "send_id_conflict",
            Problem::Refused("send_id_conflict".to_owned()),
        ),
    ];
    assert_eq!(all.as_object().expect("refusals").len(), expected.len());
    for (name, problem) in expected {
        let its = &all[name];
        let error = its.get("error").unwrap_or(&its["outcome"]["error"]);
        let mut phone = refused_at_first(refusal(error));
        // "Not found" counts when it's known that the Fonso has been there since before the request, so the same goes a second
        // time. Nothing else has to wait for that.
        for call in phone.stores_all() {
            assert_eq!(name, "review_not_found", "once is enough");
            phone.does(Event::Ended(call.number, CallEnd::Refused(refusal(error))));
        }
        assert_eq!(phone.stores_all(), []);
        assert_eq!(phone.places > 0, name == "review_not_found", "{name}");
        let not_sent = phone.bar().not_sent.as_ref().expect(name);
        assert_eq!(not_sent.problem, problem, "{name}");
        assert_eq!(phone.bar().on_their_way, count(0, 0, 0), "{name}");
        assert_eq!(phone.words(), ["Good."], "{name}");
        assert_eq!(phone.row(&"c:a1".into()).stands, Stands::Draft, "{name}");
    }
}

/// The page of the recorded review as it was before its third round and before its first note was marked, and a document in
/// this version.
fn before_the_third_round(version: &str) -> (Phone, Text) {
    let round = sample("reviews-v1/watch-round-event.json");
    let mut review = round["round"]["reply"]["review"].clone();
    review["notes"].as_array_mut().expect("notes").pop();
    review["rounds"].as_array_mut().expect("rounds").pop();
    let first = &mut review["notes"][0];
    first["state"] = "open".into();
    first["stateBy"] = Value::Null;
    first["stateAtMs"] = Value::Null;
    let mut phone = shows(&review);
    let shown = text_of(version, "in three phases.");
    phone.does(Event::Text(shown.clone()));
    phone.is(Standing::Here);
    (phone, shown)
}

/// Another device marks a note and sends a round. An event has the whole mark, but of a round only the numbers of its notes,
/// so the review is read once.
#[test]
fn a_mark_and_a_round_of_another_device_come_as_events() {
    let state = sample("reviews-v1/watch-state-event.json");
    let round = sample("reviews-v1/watch-round-event.json");
    let (mut phone, _) = before_the_third_round("b");
    let watch = phone.call();
    let cursor = &state["watch"]["request"]["params"]["cursor"];
    let page = json!({ "review": "<review-1>", "cursor": cursor, "events": [], "more": false });
    phone.ends(&watch, Ok(page));

    let first = NoteKey::from("c:c1");
    assert_eq!(phone.row(&first).mark.state, State::Open);
    phone.does(Event::Alert);
    let watch = asked(&mut phone, &state["watch"]["request"]);
    phone.ends(&watch, Ok(state["watch"]["reply"].clone()));
    let mark = phone.row(&first).mark.clone();
    let expected = Mark {
        state: State::Done,
        reason: None,
        by: Some(Author::Person),
        at: Some(AT),
    };
    assert_eq!(mark, expected);
    // A whole reading of the note says the same.
    let its = &state["set"]["reply"]["note"];
    assert_eq!(
        (&its["state"], &its["stateAtMs"]),
        (&"done".into(), &AT.into())
    );

    phone.does(Event::Alert);
    let watch = asked(&mut phone, &round["watch"]["request"]);
    phone.ends(&watch, Ok(round["watch"]["reply"].clone()));
    let get = phone.call();
    assert_eq!(get.request, FromReview::request(&"<review-1>".into()));
    phone.ends(&get, Ok(round["round"]["reply"]["review"].clone()));
    let row = phone.row(&"c:cw1".into());
    assert_eq!(&*row.text, "Add a closing note to the checklist.");
    assert_eq!(phone.row(&first).mark, expected);
}

/// While the Fonso moves, the same set goes to the same computer again. Afterwards the old computer doesn't know the review,
/// or says that the Fonso has left, and then the same set goes to the computer that runs it now.
#[test]
fn a_set_that_meets_a_move_goes_again_as_it_was() {
    let moving = sample("reviews-v1/moving-refusal.json");
    let moved = sample("reviews-v1/moved-refusal.json");
    let moved_and_kept = sample("reviews-v1/moved-kept-refusal.json");
    for (recorded, has_moved) in [(moving, false), (moved, true), (moved_and_kept, true)] {
        let request = &recorded["request"];
        let set = &request["params"];
        let text = |name: &str| set[name].as_str().expect("a text").to_owned();
        let (mut phone, shown) = before_the_third_round(&text("version"));
        // The events are followed meanwhile. Nobody answers that.
        phone.call();
        let written = &set["notes"][0];
        let id = written["clientNoteId"].as_str().expect("an id");
        let words = written["text"].as_str().expect("words");
        note(&mut phone, id, Writes::Comment, None, words, &shown);
        sends(&mut phone, &text("sendId"));
        let first = asked(&mut phone, request);
        if has_moved {
            phone.computer.moves();
        }
        phone.ends(&first, Err(refusal(&recorded["error"])));
        assert_eq!(phone.bar().on_their_way, count(1, 0, 0));
        assert_eq!(phone.bar().not_sent, None);
        let calls = phone.waits_alone(6_000);
        let mut again = calls.iter().filter(|call| call.request.is_change());
        let again = again.next().expect("a repeat");
        assert_eq!(again.request, first.request);
        assert_eq!(again.computer != first.computer, has_moved);
        assert_eq!(phone.places > 0, has_moved, "only then it's asked");
    }
}

/// The refusal names the note, so the page can point at it, and the other one isn't blamed.
#[test]
fn the_note_that_is_too_long_is_named() {
    let recorded = sample("reviews-v1/note-too-large-refusal.json");
    let request = &recorded["request"];
    let set = &request["params"];
    let version = set["version"].as_str().expect("a version");
    let (mut phone, shown) = before_the_third_round(version);
    phone.call();
    for written in set["notes"].as_array().expect("notes") {
        let id = written["clientNoteId"].as_str().expect("an id");
        let words = written["text"].as_str().expect("words");
        note(&mut phone, id, Writes::Comment, None, words, &shown);
    }
    sends(&mut phone, "send-note-too-large");
    let call = asked(&mut phone, request);
    phone.ends(&call, Err(refusal(&recorded["error"])));
    let problem = Problem::TooLong {
        what: Some(TooLong::Words),
        limit: Some(8_192),
    };
    assert_eq!(phone.row(&"c:big1".into()).problem, None);
    assert_eq!(phone.row(&"c:big2".into()).problem, Some(problem.clone()));
    let is_marked = true;
    assert_eq!(phone.bar().not_sent, Some(NotSent { problem, is_marked }));
    assert_eq!(phone.bar().to_send, count(2, 0, 0));
}

/// Whatever the reason is that a cursor is refused with, the whole review is read, once.
#[test]
fn every_refused_cursor_leads_to_one_whole_reading() {
    let all = sample("reviews-v1/watch-cursor-refusals.json");
    let review = sample("reviews-v1/open-with-three-notes.json")["open"]["reply"]["review"].clone();
    for name in ["ahead", "legacy", "malformed", "otherReview"] {
        let mut phone = shows(&review);
        phone.is(Standing::Here);
        let watch = phone.call();
        let cursor = &all[name]["request"]["params"]["cursor"];
        let page = json!({ "review": "<review-1>", "cursor": cursor, "events": [], "more": false });
        phone.ends(&watch, Ok(page));
        phone.does(Event::Alert);
        let watch = asked(&mut phone, &all[name]["request"]);
        phone.ends(&watch, Err(refusal(&all[name]["error"])));
        let get = phone.call();
        assert_eq!(
            get.request,
            FromReview::request(&"<review-1>".into()),
            "{name}"
        );
        phone.ends(&get, Ok(review.clone()));
        let calls = phone.waits_alone(16_000);
        assert_eq!(calls.len(), 1, "{name}");
        assert_eq!(
            params(&calls[0]),
            json!({ "review": "<review-1>" }),
            "{name}"
        );
    }
    let current = &all["currentCursor"];
    let mut phone = shows(&review);
    phone.is(Standing::Here);
    let watch = phone.call();
    phone.ends(&watch, Ok(current["reply"].clone()));
    phone.does(Event::Alert);
    let watch = asked(&mut phone, &current["request"]);
    let output = phone.does(Event::Ended(
        watch.number,
        end(Ok(current["reply"].clone())),
    ));
    assert_eq!(output, Output::default(), "nothing is new");
}

/// Five versions: kept, unchanged, kept, too large, and gone before anybody could read it.
#[test]
fn each_version_says_what_was_kept_of_it() {
    let whole = sample("review-snapshots-v1/review-get.json");
    let mut review = whole["reply"].clone();
    let request = FromReview::request(&"<review-id>".into());
    assert_eq!(request.params(), whole["request"]["params"].to_string());
    // The recording has no notes. Each round gets one on a passage that is nowhere any more.
    let notes: Vec<Value> = (1..=5)
        .map(|round| json!({ "id": format!("n{round}"), "round": round, "kind": "comment", "anchor": { "exact": "Exact" } }))
        .collect();
    review["notes"] = notes.into();
    let mut phone = shows(&review);
    phone.does(Event::Text(text("Something else.")));
    let copies: Vec<Copy> = (phone.page().notes())
        .map(|row| row.before.clone().expect("a version").copy)
        .collect();
    let stored = |artifact: &str| matches!(&copies[0], Copy::Stored { .. }) && !artifact.is_empty();
    assert!(stored("<snapshot-artifact-1>"));
    assert_eq!(copies[0], copies[1]);
    let Copy::Stored {
        artifact, bytes, ..
    } = &copies[2]
    else {
        panic!("it's stored");
    };
    assert_eq!((&**artifact, *bytes), ("<snapshot-artifact-2>", 46));
    assert_eq!(copies[3], Copy::TooLarge);
    assert_eq!(copies[4], Copy::None(Some("file_unreadable".into())));
}
