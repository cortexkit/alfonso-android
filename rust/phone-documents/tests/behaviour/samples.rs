//! The recorded answers of the computers: prefrontal's for files and artifacts, occipital's for pictures. Each folder has the
//! name of the set in its service's repository, where a README says how it was recorded.

use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use phone_documents::*;
use serde_json::Value;

use crate::support::sha;
use crate::world::{World, chat, computer, photo, row, sent};

fn sample(name: &str) -> Value {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/samples");
    let bytes = std::fs::read(folder.join(name)).expect("a sample");
    serde_json::from_slice(&bytes).expect("JSON")
}

/// A reply as the driver hands it on: a refusal has a code, and everything else is a body.
fn answer(reply: &Value) -> Answer {
    let refusal = reply.get("error").unwrap_or(reply);
    match refusal["code"].as_str() {
        Some(code) => Answer::Refused(code.to_owned()),
        None => Answer::Body(reply.to_string().into_bytes()),
    }
}

/// The operator's files stand as a text in their samples.
fn file_reply(name: &str) -> Answer {
    let sample = sample(&format!("operator-file-read-v1/{name}.json"));
    let reply = sample["reply"].as_str().expect("a text");
    answer(&serde_json::from_str(reply).expect("JSON"))
}

fn reply(world: &mut World, answer: Answer) {
    let asked = world.asked.remove(0);
    let orders = world.documents.handle(
        Event::Answered(asked.ask, Some(answer)),
        crate::world::at(world.now),
    );
    // What the storage says comes at once. The rest of the world has none of these bytes, so it doesn't look at them.
    for order in orders {
        match order {
            Order::Write(write) => {
                let file = world.disk.entry(write.file.to_string()).or_default();
                file.extend(write.bytes);
                if let Some((name, _)) = write.keep {
                    let bytes = world.disk.remove(&*write.file).expect("just written");
                    world.disk.insert(name.to_string(), bytes);
                }
                world.written.push((write.number, true));
            }
            Order::Ask {
                ask,
                computer,
                call,
                time,
                rank,
            } => world.asked.push(crate::world::Asked {
                ask,
                computer,
                call,
                until: time,
                rank,
            }),
            Order::Page(view, page) => {
                world.pages.insert(view, page);
            }
            _ => {}
        }
    }
    if let Some((write, is_there)) = world.written.pop() {
        for order in world
            .documents
            .handle(Event::Stored(write, is_there), crate::world::at(world.now))
        {
            match order {
                Order::Page(view, page) => {
                    world.pages.insert(view, page);
                }
                Order::Ask {
                    ask,
                    computer,
                    call,
                    time,
                    rank,
                } => {
                    world.asked.push(crate::world::Asked {
                        ask,
                        computer,
                        call,
                        until: time,
                        rank,
                    });
                }
                _ => {}
            }
        }
    }
}

/// Whether each parameter that the sample has is in our own call with the same value.
fn asks_like(world: &World, request: &Value) {
    assert_eq!(world.asked[0].call.operation, request["method"]);
    let ours = world.params(0);
    for (name, value) in request["params"].as_object().expect("an object") {
        assert_eq!(&ours[name], value, "{name}");
    }
}

const SEALED: &str = "art_0000000000000001";

#[test]
fn an_artifact_of_a_megabyte_and_37_bytes() {
    let mut world = World::new(1);
    let view = world.open_artifact(0, SEALED);
    let stat = sample("artifact-range-v1/stat-sealed.json");
    asks_like(&world, &stat["request"]);
    reply(&mut world, answer(&stat["reply"]));
    let whole: Vec<u8> = (0..1_048_613).map(|n| (n % 256) as u8).collect();
    let full = sample("artifact-range-v1/full-range.json");
    asks_like(&world, &full["request"]);
    assert_eq!(full["body"]["sha256"], sha(&whole[..1_048_576]));
    reply(&mut world, Answer::Body(whole[..1_048_576].to_vec()));
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/samples");
    let last = std::fs::read(folder.join("artifact-range-v1/last-range.bin")).expect("a sample");
    assert_eq!(world.params(0)["offset"], 1_048_576);
    reply(&mut world, Answer::Body(last));
    assert_eq!(world.shown(view), whole);
    let page = world.page(view);
    assert_eq!(
        (page.name.as_deref(), page.size),
        (Some("range.bin"), Some(1_048_613))
    );
    assert_eq!(
        *world.disk.keys().next().expect("a file"),
        stat["reply"]["result"]["sha256"]
    );
}

#[test]
fn an_artifact_that_grows_named_by_its_question() {
    let mut world = World::new(1);
    let stat = sample("artifact-range-v1/stat-unsealed.json");
    let view = world.open(Source::Attachment {
        computer: computer(0),
        question: "ask_range_unsealed".into(),
        index: 0,
    });
    asks_like(&world, &stat["request"]);
    reply(&mut world, answer(&stat["reply"]));
    // It's a video, and nobody can play one that isn't finished.
    assert_eq!(world.page(view).state, State::BeingWritten);
    assert!(world.asked.is_empty());
    // Something else that grows can be read.
    let mut other = stat["reply"].clone();
    other["result"]["mime"] = "text/plain".into();
    world
        .documents
        .handle(Event::Again(view), crate::world::at(0));
    world.asked.push(crate::world::Asked {
        ask: world.documents.asking()[0],
        computer: computer(0),
        call: Call {
            service: "prefrontal",
            operation: "artifact.stat",
            params: "{}".to_owned(),
        },
        until: 0,
        rank: Rank::Opened,
    });
    reply(&mut world, answer(&other));
    // The last piece was recorded for another question, with the same way to name it.
    let last = sample("artifact-range-v1/last-range.json");
    let ours = world.params(0);
    let theirs = last["request"]["params"].as_object().expect("an object");
    assert!(theirs.keys().all(|name| ours.get(name).is_some()), "{ours}");
    reply(&mut world, Answer::Body(b"growing\0\xFFfile".to_vec()));
    let State::Ready { growing, kind, .. } = world.page(view).state else {
        panic!("it's ready")
    };
    assert_eq!((growing, kind), (true, Kind::Other(Sign::Unknown)));
}

/// The largest piece that we ask for is the largest that a computer gives.
#[test]
fn no_piece_is_too_large() {
    let refusal = sample("artifact-range-v1/range-too-large.json");
    let largest = refusal["reply"]["detail"]["maxLength"].as_u64();
    let full = sample("artifact-range-v1/full-range.json");
    assert_eq!(full["request"]["params"]["length"].as_u64(), largest);
    // At its end there's nothing, and we never ask there.
    assert_eq!(
        sample("artifact-range-v1/end-range.json")["body"]["size"],
        0
    );
}

#[test]
fn an_artifact_that_isnt_for_this_phone() {
    let refused = sample("artifact-reader-v1.1/get-agent-project-sim-unbound.json");
    let reply_text = refused["reply"].as_str().expect("a text");
    let mut world = World::new(1);
    let view = world.open_artifact(0, "art_0000000000000011");
    reply(
        &mut world,
        answer(&serde_json::from_str(reply_text).expect("JSON")),
    );
    assert_eq!(world.trouble(view), Trouble::NotOffered);
    // The call that says where a link leads has the names of its parameters written differently.
    let ours = sample("artifact-reader-v1.1/get-agent-project-phone.json");
    let view = world.open_artifact(0, "art_0000000000000011");
    let asked = world.asked.remove(0);
    let only_a_link = Some(Answer::Refused("artifact_not_byte_backed".into()));
    let orders = world
        .documents
        .handle(Event::Answered(asked.ask, only_a_link), crate::world::at(0));
    let Some(Order::Ask { call, .. }) = orders.first() else {
        panic!("it asks: {orders:?}")
    };
    let params: Value = serde_json::from_str(&call.params).expect("an object");
    assert_eq!(call.operation, ours["request"]["method"]);
    assert_eq!(
        params["artifact_id"],
        ours["request"]["params"]["artifact_id"]
    );
    world.views.remove(&view);
}

#[test]
fn a_file_of_two_pages() {
    let whole: Vec<u8> = (0..32_781).map(|n| (n % 251) as u8).collect();
    let mut world = World::new(1);
    let view = world.open_file(0, "$FIXTURE_ROOT/paged.bin");
    reply(&mut world, file_reply("read-paged-1"));
    assert_eq!(world.page(view).size, Some(32_781));
    // An older computer doesn't know the call for large pieces.
    assert_eq!(world.asked[0].call.operation, "operator.file_read_range");
    reply(&mut world, Answer::Refused("unknown_method".into()));
    let second = sample("operator-file-read-v1/read-paged-2.json");
    asks_like(&world, &second["request"]);
    reply(&mut world, file_reply("read-paged-2"));
    assert_eq!(world.shown(view), whole);
    assert_eq!(
        world.disk.keys().next().map(String::as_str),
        Some("3fe475798905e03b2669f173041446d7fdec06e99afed4735d6c928ab0d9d302")
    );
}

/// The rest of the file comes in one piece that is nothing but its bytes.
#[test]
fn a_file_of_a_page_and_a_large_piece() {
    let whole: Vec<u8> = (0..32_781).map(|n| (n % 251) as u8).collect();
    let mut world = World::new(1);
    let view = world.open_file(0, "$FIXTURE_ROOT/paged.bin");
    reply(&mut world, file_reply("read-paged-1"));
    let last = sample("operator-file-read-v1/range-last-short-piece.json");
    let mut request = last["request"].clone();
    // The recorded question is for more bytes than the file has left, and the answer has only those. The phone asks for
    // just them.
    request["params"]["length"] = last["body"]["size"].clone();
    asks_like(&world, &request);
    assert_eq!(
        world.params(0).as_object().map(|params| params.len()),
        Some(4)
    );
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/samples");
    let bytes = std::fs::read(folder.join("operator-file-read-v1/range-last-short-piece.bin"));
    reply(&mut world, Answer::Body(bytes.expect("a sample")));
    assert_eq!(world.shown(view), whole);
}

#[test]
fn each_refusal_of_a_large_piece() {
    let after = |name: &str| {
        let mut world = World::new(1);
        let view = world.open_file(0, "$FIXTURE_ROOT/paged.bin");
        reply(&mut world, file_reply("read-paged-1"));
        let refusal = sample(&format!("operator-file-read-v1/{name}.json"));
        assert_eq!(refusal["request"]["method"], "operator.file_read_range");
        reply(&mut world, answer(&refusal["reply"]));
        (world, view)
    };
    for (name, trouble) in [
        ("range-refusal-file-missing", Trouble::Gone),
        ("range-refusal-file-too-large", Trouble::TooLarge),
        ("range-refusal-not-a-regular-file", Trouble::Gone),
        ("range-refusal-path-not-absolute", Trouble::Gone),
        (
            "range-refusal-range-too-large",
            Trouble::Refused("range_too_large".into()),
        ),
        (
            "range-refusal-unknown-field",
            Trouble::Refused("invalid_params".into()),
        ),
    ] {
        let (world, view) = after(name);
        assert_eq!(world.trouble(view), trouble, "{name}");
    }
    // It's another file by now, so it begins again.
    for name in ["range-refusal-file-changed", "range-refusal-range-invalid"] {
        let (mut world, view) = after(name);
        assert_eq!(
            world.asked[0].call.operation, "operator.file_read",
            "{name}"
        );
        assert_eq!(world.params(0)["offset"], 0);
        reply(&mut world, file_reply("read-small"));
        assert_eq!(world.shown(view), b"abc");
    }
    // The same after a moment: the file was there just before, so it was only written just then.
    let (world, view) = after("range-refusal-path-denied");
    assert_eq!(
        (world.asked.len(), &world.page(view).state),
        (0, &State::Loading)
    );
    // The phone could read the first 32 KB, so it goes on with the call that it did this with.
    let (mut world, _) = after("range-refusal-caller-not-phone");
    assert_eq!(world.asked[0].call.operation, "operator.file_read");
    assert_eq!(world.params(0)["offset"], 32_768);
    world.asked.clear();
}

/// The folder is as its owner has recorded it.
#[test]
fn the_files_samples_are_those_of_their_owner() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = folder.join("tests/samples/operator-file-read-v1");
    let sums = std::fs::read_to_string(folder.join("SHA256SUMS")).expect("the list");
    assert!(sums.lines().count() > 30);
    for line in sums.lines() {
        let (sum, name) = line.split_once("  ").expect("a sum and a name");
        let bytes = std::fs::read(folder.join(name)).expect("a sample");
        assert_eq!(sha(&bytes), sum, "{name}");
    }
}

#[test]
fn a_file_that_is_still_the_same_and_one_that_isnt() {
    let mut world = World::new(1);
    let view = world.open_file(0, "$FIXTURE_ROOT/small.txt");
    reply(&mut world, file_reply("read-small"));
    assert_eq!(world.shown(view), b"abc");
    world
        .documents
        .handle(Event::Close(view), crate::world::at(0));
    world.views.clear();
    let again = world.open_file(0, "$FIXTURE_ROOT/small.txt");
    asks_like(
        &world,
        &sample("operator-file-read-v1/read-unchanged.json")["request"],
    );
    reply(&mut world, file_reply("read-unchanged"));
    assert_eq!(world.shown(again), b"abc");
    // For the other one, the phone has named a version that the computer doesn't have any more.
    world.documents.handle(
        Event::FileGone(world.disk.keys().next().expect("a file").as_str().into()),
        crate::world::at(0),
    );
    world.disk.clear();
    world.asked.clear();
    world
        .documents
        .handle(Event::Close(again), crate::world::at(0));
    world.views.clear();
    let other = world.open_file(0, "$FIXTURE_ROOT/small.txt");
    reply(&mut world, file_reply("read-changed"));
    assert_eq!(world.shown(other), b"abc");
}

#[test]
fn each_refusal_of_a_file() {
    for (name, trouble) in [
        ("refusal-caller-not-phone", Trouble::NotOffered),
        ("sim-refused", Trouble::NotOffered),
        ("refusal-file-missing", Trouble::Gone),
        ("refusal-file-too-large", Trouble::TooLarge),
        ("refusal-not-a-regular-file", Trouble::Gone),
        ("refusal-path-denied", Trouble::Denied),
        ("refusal-path-not-absolute", Trouble::Gone),
        (
            "refusal-unknown-field",
            Trouble::Refused("invalid_params".into()),
        ),
    ] {
        let mut world = World::new(1);
        let view = world.open_file(0, "/w/x");
        reply(&mut world, file_reply(name));
        assert_eq!(world.trouble(view), trouble, "{name}");
    }
    // A place that isn't there any more means that the file has become shorter.
    let mut world = World::new(1);
    let view = world.open_file(0, "$FIXTURE_ROOT/paged.bin");
    reply(&mut world, file_reply("read-paged-1"));
    reply(&mut world, Answer::Refused("unknown_method".into()));
    reply(&mut world, file_reply("refusal-range-invalid"));
    assert_eq!(world.params(0)["offset"], 0);
    reply(&mut world, file_reply("read-small"));
    assert_eq!(world.shown(view), b"abc");
}

#[test]
fn which_files_are_there() {
    let sample = sample("operator-file-read-v1/status-mixed.json");
    let mut world = World::new(1);
    let words = "[a](/w/small.txt) [b](/w/missing) [c](/w) [d](/w/relative.txt)";
    let rows = vec![row("m1", words, vec![])];
    world
        .documents
        .handle(Event::Rows(chat(0), rows.clone()), crate::world::at(0));
    world
        .documents
        .handle(Event::Left(chat(0)), crate::world::at(0));
    let Some(Order::Ask { ask, call, .. }) = world
        .documents
        .handle(Event::Rows(chat(0), rows), crate::world::at(0))
        .into_iter()
        .next()
    else {
        panic!("it asks")
    };
    let params: Value = serde_json::from_str(&call.params).expect("an object");
    let theirs = &sample["request"]["params"]["paths"];
    assert_eq!(
        params["paths"].as_array().map(Vec::len),
        theirs.as_array().map(Vec::len)
    );
    let orders = world.documents.handle(
        Event::Answered(ask, Some(file_reply("status-mixed"))),
        crate::world::at(0),
    );
    assert_eq!(orders, [Order::Rows(chat(0), vec!["m1".into()])]);
    assert!(world.is_chip(0, "/w/small.txt"));
    assert!(
        !["/w/missing", "/w", "/w/relative.txt"]
            .iter()
            .any(|path| world.is_chip(0, path))
    );
}

/// What the place of a picture shows after this recorded answer, and what is written for it.
fn small_after(folder: &str, name: &str) -> (Small, Option<Vec<u8>>) {
    let request = sample(&format!("{folder}/{name}.request.json"));
    let params = &request["params"];
    let text = |name: &str| params[name].as_str().map(str::to_owned);
    let picture = match text("sha256") {
        Some(sum) => photo(&sum),
        None => {
            let mut picture = sent(&text("artifact").expect("an artifact"), Some(5_000_000));
            picture.key = PictureKey::Sent {
                artifact: text("artifact").expect("an artifact").into(),
                message: text("messageId").expect("a message").into(),
            };
            picture.is_video = true;
            picture
        }
    };
    let picture = Picture {
        size: None,
        ..picture
    };
    let place = Chat {
        computer: computer(0),
        harness: text("harness").unwrap_or_default().into(),
        session: text("session").expect("a session").into(),
    };
    let mut world = World::new(1);
    let rows = vec![Row {
        on_screen: false,
        ..row("m1", "", vec![picture.clone()])
    }];
    let orders = world
        .documents
        .handle(Event::Rows(place.clone(), rows), crate::world::at(0));
    let [Order::Ask { ask, call, .. }] = &orders[..] else {
        panic!("it asks: {orders:?}")
    };
    let ours: Value = serde_json::from_str(&call.params).expect("an object");
    assert_eq!(call.operation, request["method"]);
    for (name, value) in params.as_object().expect("an object") {
        assert_eq!(&ours[name], value, "{name}");
    }
    let answer = answer(&sample(&format!("{folder}/{name}.json")));
    let orders = world
        .documents
        .handle(Event::Answered(*ask, Some(answer)), crate::world::at(0));
    let mut bytes = None;
    for order in orders {
        if let Order::Write(write) = order {
            bytes = Some(write.bytes);
            world
                .documents
                .handle(Event::Stored(write.number, true), crate::world::at(0));
        }
    }
    (world.documents.small(&place, &"m1".into(), &picture), bytes)
}

#[test]
fn each_small_picture() {
    for (folder, name, shape, length) in [
        ("phone-reader-files-v2", "02-thumb", (4, 8), None),
        (
            "phone-reader-tool-picture-v1",
            "08-media-thumb",
            (48, 24),
            None,
        ),
        (
            "phone-reader-media-video-v3",
            "02-thumb-iphone-portrait",
            (32, 64),
            Some(1_000),
        ),
        (
            "phone-reader-media-video-v3",
            "03-thumb-h264",
            (64, 64),
            Some(1_000),
        ),
        (
            "phone-reader-media-video-v3",
            "04-thumb-turned",
            (32, 64),
            Some(1_000),
        ),
        (
            "phone-reader-say-video-v1",
            "02-thumb-h264",
            (64, 64),
            Some(1_000),
        ),
        (
            "phone-reader-say-picture-v1",
            "02-thumb-large",
            (1024, 512),
            None,
        ),
        (
            "phone-reader-say-picture-v1",
            "03-thumb-see-through",
            (120, 80),
            None,
        ),
    ] {
        let (small, bytes) = small_after(folder, name);
        assert!(
            matches!(small.shows, Shows::Picture(_)),
            "{name}: {small:?}"
        );
        assert_eq!(small.shape, Shape::Of(shape.0, shape.1), "{name}");
        assert_eq!(small.video.and_then(|video| video.length), length, "{name}");
        let data = sample(&format!("{folder}/{name}.json"))["result"]["data"].clone();
        assert_eq!(
            bytes,
            STANDARD.decode(data.as_str().expect("a text")).ok(),
            "{name}"
        );
    }
}

#[test]
fn a_video_without_a_picture_and_each_refusal() {
    for (folder, name, has_facts) in [
        ("phone-reader-media-video-v3", "05-thumb-no-decoder", true),
        ("phone-reader-media-video-v3", "07-thumb-other-codec", true),
        ("phone-reader-say-video-v1", "03-thumb-no-decoder", true),
        (
            "phone-reader-media-video-v3",
            "06-thumb-webm-refused",
            false,
        ),
        ("phone-reader-say-video-v1", "04-thumb-webm-refused", false),
        ("phone-reader-say-video-v1", "05-thumb-pdf-refused", false),
        (
            "phone-reader-say-video-v1",
            "06-thumb-other-message-refused",
            false,
        ),
        ("phone-reader-files-v2", "refusal-media_not_image", false),
        ("phone-reader-files-v2", "refusal-unknown_media", false),
    ] {
        let (small, bytes) = small_after(folder, name);
        assert_eq!((small.shows, bytes), (Shows::NotThere, None), "{name}");
        assert_eq!(small.video.is_some(), has_facts, "{name}");
    }
}

#[test]
fn each_whole_picture_and_a_video() {
    for (folder, name, kind) in [
        (
            "phone-reader-files-v2",
            "03-full",
            Kind::Picture {
                format: Format::Png,
                width: 1,
                height: 1,
            },
        ),
        (
            "phone-reader-tool-picture-v1",
            "09-media-full",
            Kind::Picture {
                format: Format::Png,
                width: 48,
                height: 24,
            },
        ),
        ("phone-reader-media-video-v3", "08-full", Kind::Video),
    ] {
        let request = sample(&format!("{folder}/{name}.request.json"));
        let sum = request["params"]["sha256"].as_str().expect("a text");
        let mut world = World::new(1);
        let view = world.open(Source::Media {
            chat: Chat {
                computer: computer(0),
                harness: request["params"]["harness"]
                    .as_str()
                    .expect("a text")
                    .into(),
                session: request["params"]["session"]
                    .as_str()
                    .expect("a text")
                    .into(),
            },
            sha256: sum.into(),
        });
        asks_like(&world, &request);
        reply(
            &mut world,
            answer(&sample(&format!("{folder}/{name}.json"))),
        );
        assert_eq!(sha(world.shown(view)), sum);
        assert!(matches!(world.page(view).state, State::Ready { kind: is, .. } if is == kind));
    }
}

/// The rule for an older service, which refuses every picture of a Fonso like this one.
#[test]
fn a_sent_picture_that_is_refused_comes_whole() {
    let (small, bytes) = small_after(
        "phone-reader-say-picture-v1",
        "05-thumb-other-message-refused",
    );
    assert_eq!((small.shows, bytes), (Shows::NotThere, None));
    let refused = answer(&sample(
        "phone-reader-say-picture-v1/04-thumb-svg-refused.json",
    ));
    let mut world = World::new(1);
    let picture = sent("art_00000000000000b3", Some(42));
    let rows = vec![row("m1", "", vec![picture.clone()])];
    world.has_artifact(
        0,
        "art_00000000000000b3",
        "drawing.svg",
        "<svg xmlns='x' width='9' height='9'/>",
    );
    world.rows(0, rows);
    let asked = world.asked.remove(0);
    world.event(Event::Answered(asked.ask, Some(refused)));
    assert_eq!(world.asked[0].call.operation, "artifact.stat");
    world.all_ends();
    // It's a drawing in text, which nobody here can draw.
    assert_eq!(world.small(0, "m1", &picture).shows, Shows::NotThere);
}
