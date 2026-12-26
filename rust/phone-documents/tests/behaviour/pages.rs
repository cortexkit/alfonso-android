//! A page of the web, from the tap to its last file.

use phone_documents::*;

use crate::support::{MIB, MINUTE, SECOND, text};
use crate::world::{Asked, Fate, World, chat, computer, site};

const HOME: &str = "/w/index.html";
const PAGE: &[u8] = b"<p>Numbers</p><script src=app.js></script>";

/// A computer with a page and two files beside it.
fn world() -> World {
    let mut world = World::new(1);
    world.has(0, HOME, PAGE);
    *world.site(0, HOME) = site(&[("app.js", "draw()"), ("css/my style.css", "p {}")]);
    world
}

/// The same, with the document open and its text there.
fn opened() -> (World, ViewId) {
    let mut world = world();
    let view = world.open_file(0, HOME);
    world.all_ends();
    (world, view)
}

fn drawn() -> (World, ViewId) {
    let (mut world, view) = opened();
    world.show(view);
    world.all_ends();
    world.drawn(view);
    (world, view)
}

/// The next question about this operation gets its answer, and the storage does what follows.
fn answers(world: &mut World, operation: &str, fate: Fate) {
    let mut asked = world.asked.iter();
    let at = asked.position(|asked| asked.call.operation == operation);
    world.answer(
        at.unwrap_or_else(|| panic!("{operation} isn't asked")),
        fate,
    );
    stores(world);
}

fn stores(world: &mut World) {
    while !world.written.is_empty() || !world.read.is_empty() {
        world.one_ends();
    }
}

/// The page is asked for, and everything until its list is there. The page's own file has the bytes of the text that is
/// open, so it's there with the list, and the files beside it aren't.
fn listed(world: &mut World, view: ViewId) {
    world.show(view);
    answers(world, "page.bundle", Fate::Good);
    answers(world, "artifact.stat", Fate::Good);
    answers(world, "artifact.read_range", Fate::Good);
}

fn number(world: &World, view: ViewId, request: &str) -> u64 {
    let file = world.documents.file_of(view, request);
    file.unwrap_or_else(|| panic!("{request} isn't in the page"))
}

/// The path of the file that this question is about.
fn path_of(world: &World, asked: &Asked) -> Option<String> {
    let params: serde_json::Value = serde_json::from_str(&asked.call.params).unwrap();
    let mut files = world.served.iter().flat_map(|served| &served.files);
    let file = files.find(|(.., artifact)| *artifact == params["artifactId"])?;
    Some(file.0.clone())
}

/// The paths of the files that are asked for just now.
fn on_the_way(world: &World) -> Vec<String> {
    let asked = world.asked.iter();
    asked.filter_map(|asked| path_of(world, asked)).collect()
}

#[test]
fn a_page_is_made_only_when_somebody_wants_to_see_it() {
    let (mut world, view) = opened();
    let page = world.page(view);
    let State::Ready { kind, .. } = page.state else {
        panic!("its text is there")
    };
    assert_eq!(kind, Kind::Text);
    let web = page.web.unwrap();
    assert_eq!((web.opens, web.state), (Form::Page, WebState::NotAsked));
    assert_eq!(world.work.bundles, 0);

    world.show(view);
    assert_eq!(world.web(view), WebState::Preparing);
    world.all_ends();
    let page = world.drawn(view);
    assert_eq!(&*page.address, "/index.html");
    let paths: Vec<_> = page.files.all().iter().map(|file| &*file.path).collect();
    assert_eq!(paths, ["index.html", "app.js", "css/my style.css"]);
    assert!(page.files.all().iter().all(|file| file.is_there));
    assert_eq!((page.network, page.runs_fully), (true, false));

    // The text is still what the document itself shows, and going there and back makes nothing anew.
    assert_eq!(world.shown(view), PAGE);
    world.show(view);
    assert_eq!(world.work.bundles, 1);
    assert_eq!(world.drawn(view), page);
}

#[test]
fn what_can_be_a_page_and_in_which_form_it_opens() {
    let mut world = World::new(1);
    let mut web = |source: Source, name: &str, mime: Option<&str>, line, within| {
        let view = world.open_as(Opening {
            source,
            name: Some(name.into()),
            mime: mime.map(Into::into),
            line,
            within,
            artifact_is_page: None,
        });
        let web = world.documents.page(view).unwrap().web;
        world.close(view);
        web.map(|web| web.opens)
    };
    let file = |path: &str| Source::File {
        computer: computer(0),
        path: path.into(),
    };
    let here = || Within::Chat(chat(0));
    let mut path = |path: &str| web(file(path), "", None, None, here());
    let page = Some(Form::Page);
    assert_eq!(path("/w/index.html"), page);
    assert_eq!(path("/w/Report.HTM"), page);
    for other in [
        "/w/notes.md",
        "/w/html",
        "/w/.html",
        "/w.html/x",
        "/w/x.xhtml",
    ] {
        assert_eq!(path(other), None, "{other}");
    }
    // A link that names a line points into the text.
    let source = Some(Form::Source);
    assert_eq!(web(file(HOME), "", None, Some(3), here()), source);
    // Nobody reads the files beside it without a session, and not with that of another computer.
    assert_eq!(web(file(HOME), "", None, None, Within::Elsewhere), None);
    let strange = Within::Chat(Chat {
        computer: "key-of-another".into(),
        ..chat(0)
    });
    assert_eq!(web(file(HOME), "", None, None, strange), None);

    let artifact = || Source::Artifact {
        computer: computer(0),
        id: "art_00000001".into(),
    };
    let attached = || Source::Attachment {
        computer: computer(0),
        question: "ask_1".into(),
        index: 0,
    };
    let question = || Within::Question("ask_1".into());
    let html = Some("text/html; charset=utf-8");
    for within in [here(), question(), Within::Elsewhere] {
        // A name or MIME hint on a bare link does not know whether the file is sealed.
        assert_eq!(web(artifact(), "report", html, None, within.clone()), None);
        assert_eq!(web(artifact(), "a.html", None, None, within.clone()), None);
        assert_eq!(web(artifact(), "report", None, None, within.clone()), None);
    }
    assert_eq!(web(attached(), "report", html, None, question()), page);
    let xhtml = Some("application/xhtml+xml");
    assert_eq!(web(attached(), "report", xhtml, None, question()), page);
    // What the person has sent themselves lies beside no other file.
    let sent = Source::Media {
        chat: chat(0),
        sha256: "a".repeat(64).into(),
    };
    assert_eq!(web(sent, "a.html", html, None, here()), None);
}

/// A bare artifact id may turn out to open as a page after its stat arrives.
#[test]
fn an_artifact_can_turn_out_to_be_a_page() {
    let mut world = World::new(2);
    world.has_artifact(1, "art_00000001", "/w/report.html", PAGE);
    let view = world.open_artifact(0, "art_00000001");
    assert_eq!(world.page(view).web, None);
    world.show(view);
    assert_eq!(world.work.bundles, 0, "nobody knows yet what it is");
    world.webs.clear();
    world.all_ends();
    assert_eq!(world.page(view).web.unwrap().state, WebState::NotAsked);
    // The computer that has the artifact is asked, and not the one that was asked first.
    world.show(view);
    assert_eq!(world.asked[0].computer, computer(1));
    world.all_ends();
    world.drawn(view);

    // Reopening the downloaded artifact must not lose the way to its web view when no stat is needed.
    world.close(view);
    let reopened = world.open_artifact(0, "art_00000001");
    assert_eq!(world.page(reopened).web.unwrap().state, WebState::NotAsked);
    assert!(world.asked.is_empty());
}

#[test]
fn a_bare_html_artifact_is_not_a_page_while_still_being_written() {
    let mut world = World::new(1);
    let id = "art_00000001";
    world.has_artifact(0, id, "/w/report.html", PAGE);
    let computer = world
        .computers
        .get_mut(&computer(0))
        .expect("there is a computer");
    computer
        .artifacts
        .get_mut(id)
        .expect("there is an artifact")
        .is_sealed = false;
    let view = world.open_artifact(0, id);
    world.all_ends();
    assert!(world.page(view).web.is_none());
    world.show(view);
    assert_eq!(world.work.bundles, 0);
}

#[test]
fn the_artifact_list_can_offer_or_rule_out_a_web_page() {
    let mut world = World::new(1);
    let artifact = "art_00000001";
    world.has_artifact(0, artifact, "report.html", PAGE);
    for offered in [false, true] {
        let view = world.open_as(Opening {
            source: Source::Artifact {
                computer: computer(0),
                id: artifact.into(),
            },
            name: None,
            mime: None,
            line: None,
            within: Within::Elsewhere,
            artifact_is_page: Some(offered),
        });
        assert_eq!(world.page(view).web.is_some(), offered);
        world.all_ends();
        assert_eq!(world.page(view).web.is_some(), offered);
        if !offered {
            world.show(view);
            assert_eq!(world.work.bundles, 0);
        }
        world.close(view);
    }
}

/// The page is asked for before it's known where the artifact is.
#[test]
fn a_page_follows_its_document_to_another_computer() {
    let mut world = World::new(3);
    world.has_artifact(2, "art_00000001", "report", PAGE);
    let open = |world: &mut World, id: &str| {
        world.open_as(Opening {
            source: Source::Artifact {
                computer: computer(0),
                id: id.into(),
            },
            name: None,
            mime: Some("text/html".into()),
            line: None,
            within: Within::Elsewhere,
            artifact_is_page: Some(true),
        })
    };
    let view = open(&mut world, "art_00000001");
    world.show(view);
    answers(&mut world, "page.bundle", Fate::Good);
    assert_eq!(world.web(view), WebState::Preparing);
    world.all_ends();
    world.drawn(view);

    let view = open(&mut world, "art_00000002");
    world.show(view);
    world.all_ends();
    assert_eq!(world.web(view), WebState::Refused(NoPage::ArtifactGone));
}

#[test]
fn a_page_opens_as_soon_as_its_own_file_is_there() {
    let (mut world, view) = opened();
    let page = "<p>".repeat(1000);
    world.has(0, HOME, page.clone());
    listed(&mut world, view);
    assert_eq!(
        on_the_way(&world),
        ["index.html", "app.js", "css/my style.css"]
    );
    assert_eq!(world.web(view), WebState::Preparing);
    // Another file that comes before it changes nothing.
    world.answer(1, Fate::Good);
    stores(&mut world);
    assert_eq!(world.web(view), WebState::Preparing);
    world.answer(0, Fate::Good);
    stores(&mut world);
    let page = world.drawn(view);
    let there: Vec<_> = page.files.all().iter().map(|file| file.is_there).collect();
    assert_eq!(there, [true, true, false]);
}

/// Each file of a page is more than a megabyte, so they come one after the other, and what the page
/// asks for goes to the front.
#[test]
fn what_the_page_needs_comes_first_and_then_the_order_of_the_list() {
    let mut world = World::new(1);
    world.has(0, HOME, PAGE);
    let names = ["a.js", "b.js", "c.js", "d.js"];
    let large: Vec<_> = (0..4)
        .map(|n| String::from_utf8(text(n, MIB + 5)).unwrap())
        .collect();
    let beside: Vec<_> = names
        .iter()
        .zip(&large)
        .map(|(name, text)| (*name, &**text))
        .collect();
    *world.site(0, HOME) = site(&beside);
    let view = world.open_file(0, HOME);
    world.all_ends();
    world.show(view);
    let mut order = Vec::new();
    let mut last = None;
    loop {
        for asked in &world.asked {
            if Some(asked.ask) > last {
                last = Some(asked.ask);
                order.extend(path_of(&world, asked));
            }
        }
        // The page asks for two files while the first one is only half there.
        if order == ["a.js"] && world.waits.is_empty() {
            for request in ["/d.js", "/c.js"] {
                let number = number(&world, view, request);
                world.needs(view, number);
            }
        }
        if !world.one_ends() {
            break;
        }
    }
    order.dedup();
    assert_eq!(order, ["a.js", "d.js", "c.js", "a.js", "b.js"]);
    let files = [number(&world, view, "/d.js"), number(&world, view, "/c.js")];
    let got: Vec<_> = world.got.iter().map(|(_, file, _)| *file).collect();
    assert_eq!(got, files);
}

#[test]
fn small_files_come_four_at_once_and_never_more() {
    let (mut world, view) = opened();
    let names: Vec<_> = (0..21).map(|n| format!("f{n}.txt")).collect();
    let beside: Vec<_> = names.iter().map(|name| (&**name, &**name)).collect();
    *world.site(0, HOME) = site(&beside);
    listed(&mut world, view);
    assert_eq!(on_the_way(&world), ["f0.txt", "f1.txt", "f2.txt", "f3.txt"]);
    // What has come and isn't stored yet takes a place, too.
    world.answer(0, Fate::Good);
    assert_eq!(on_the_way(&world).len(), 3);
    stores(&mut world);
    assert_eq!(on_the_way(&world).len(), 4);
    let before = world.work.pieces;
    world.all_ends();
    assert!(
        world
            .drawn(view)
            .files
            .all()
            .iter()
            .all(|file| file.is_there)
    );
    assert_eq!(
        world.work.pieces - before,
        21 - 5,
        "each one was asked for once"
    );
    // The size and the checksum of a file stand in the list, so nobody is asked for them.
    assert_eq!(world.work.stats, 1);
}

#[test]
fn every_request_for_a_file_has_one_end() {
    let (mut world, view) = opened();
    // There's no page yet, so there's no number that means anything.
    world.show(view);
    world.needs(view, 7);
    assert_eq!(world.got.pop(), Some((view, 7, None)));
    listed(&mut world, view);
    let style = number(&world, view, "/css/my%20style.css");
    world.needs(view, style);
    world.needs(view, style);
    assert_eq!(world.got, []);
    world.all_ends();
    assert_eq!(world.got.len(), 1, "one end for both");
    assert!(matches!(world.got.pop(), Some((_, file, Some(_))) if file == style));
    // It's there, so it comes at once, as often as somebody wants it.
    world.needs(view, style);
    assert!(matches!(world.got.pop(), Some((_, _, Some(_)))));
    for unknown in [0, u64::MAX] {
        world.needs(view, unknown);
        assert_eq!(world.got.pop(), Some((view, unknown, None)));
    }
    world.needs(ViewId(99), style);
    assert_eq!(world.got.pop(), Some((ViewId(99), style, None)));
}

#[test]
fn a_page_waits_thirty_seconds_for_a_file_and_no_longer() {
    let (mut world, view) = opened();
    listed(&mut world, view);
    let app = number(&world, view, "/app.js");
    world.down(0);
    world.needs(view, app);
    world.wait(29 * SECOND);
    assert_eq!(world.got, []);
    world.wait(SECOND);
    assert_eq!(world.got.pop(), Some((view, app, None)));
    // The page stays as it is, and the file comes when the computer is back, for whoever asks next.
    assert!(!world.drawn(view).files.all()[1].is_there);
    world.up(0);
    world.all_ends();
    world.needs(view, app);
    assert!(matches!(world.got.pop(), Some((_, _, Some(_)))));

    // A computer that is back within the 30 seconds still brings the file.
    let (mut world, view) = opened();
    listed(&mut world, view);
    let app = number(&world, view, "/app.js");
    world.down(0);
    world.needs(view, app);
    world.wait(25 * SECOND);
    world.up(0);
    world.all_ends();
    assert!(matches!(world.got.pop(), Some((_, _, Some(_)))));
}

#[test]
fn a_file_with_wrong_bytes_is_loaded_twice_and_never_given_out() {
    let (mut world, view) = opened();
    world.show(view);
    answers(&mut world, "page.bundle", Fate::Good);
    let served = world.served[0].files.iter();
    let ids: Vec<_> = served.map(|(.., artifact)| artifact.clone()).collect();
    let studio = world.computers.get_mut(&computer(0)).unwrap();
    studio.damaged.insert(ids[1].clone());
    let before = world.work.pieces;
    world.all_ends();
    // The manifest, a good file, and the bad one twice.
    assert_eq!(world.work.pieces - before, 4);
    let app = number(&world, view, "/app.js");
    for _ in 0..3 {
        world.needs(view, app);
        assert_eq!(world.got.pop(), Some((view, app, None)));
    }
    assert!(
        world.asked.is_empty(),
        "a page can't have it loaded for ever"
    );
    let style = number(&world, view, "/css/my%20style.css");
    world.needs(view, style);
    assert!(matches!(world.got.pop(), Some((_, _, Some(_)))));

    // Without its own file there's no page. The other one is right again when somebody tries again.
    let view = world.open_file(0, HOME);
    world.all_ends();
    world.has(0, HOME, b"<p>new</p>".to_vec());
    world.show(view);
    answers(&mut world, "page.bundle", Fate::Good);
    let page = world.served[1].files[0].3.clone();
    let studio = world.computers.get_mut(&computer(0)).unwrap();
    studio.damaged.insert(page.clone());
    world.all_ends();
    assert_eq!(world.web(view), WebState::Failed(PageTrouble::Damaged));
    world
        .computers
        .get_mut(&computer(0))
        .unwrap()
        .damaged
        .remove(&page);
    world.show(view);
    world.all_ends();
    world.drawn(view);
}

#[test]
fn a_file_that_is_gone_isnt_to_be_had() {
    let (mut world, view) = opened();
    world.show(view);
    answers(&mut world, "page.bundle", Fate::Good);
    let gone = world.served[0].files[1].3.clone();
    world
        .computers
        .get_mut(&computer(0))
        .unwrap()
        .artifacts
        .remove(&gone);
    world.all_ends();
    let app = number(&world, view, "/app.js");
    world.needs(view, app);
    assert_eq!(world.got.pop(), Some((view, app, None)));
}

/// Four paths, two of them with the same content.
#[test]
fn the_same_content_is_loaded_once() {
    let (mut world, view) = opened();
    *world.site(0, HOME) = site(&[("a.js", "same"), ("b/a.js", "same")]);
    let before = world.work.pieces;
    world.show(view);
    world.all_ends();
    // The manifest and "same". The page itself has the bytes of the file whose text is there already.
    assert_eq!(world.work.pieces - before, 2);
    for request in ["/a.js", "/b/a.js", "/index.html"] {
        let number = number(&world, view, request);
        world.needs(view, number);
        assert!(matches!(world.got.pop(), Some((_, file, Some(_))) if file == number));
    }
}

#[test]
fn an_unchanged_page_comes_from_the_phone() {
    let (mut world, view) = drawn();
    let first = world.drawn(view);
    world.close(view);
    let pieces = world.work.pieces;
    let view = world.open_file(0, HOME);
    world.all_ends();
    let before = world.work.pieces;
    assert!(
        before - pieces <= 1,
        "only the question whether the text is another one"
    );
    world.show(view);
    world.all_ends();
    assert_eq!(world.work.pieces, before);
    assert_eq!(world.work.stats, 1);
    let again = world.drawn(view);
    // A number never means two things, so a late request of the first page finds nothing here.
    let numbers =
        |page: &WebPage| -> Vec<_> { page.files.all().iter().map(|file| file.number).collect() };
    assert!(
        numbers(&again)
            .iter()
            .all(|one| !numbers(&first).contains(one))
    );
    world.needs(view, first.entry);
    assert_eq!(world.got.pop(), Some((view, first.entry, None)));
}

#[test]
fn a_changed_page_is_another_one_and_shown_when_the_person_wants_it() {
    let (mut world, view) = drawn();
    let first = world.drawn(view);
    world.has(0, HOME, b"<p>New numbers</p>".to_vec());
    world.wait(MINUTE);
    world.all_ends();
    assert!(world.page(view).newer);
    assert_eq!(world.drawn(view), first, "what somebody looks at stays");
    let app = number(&world, view, "/app.js");

    world.event(Event::ShowNewer(view));
    assert_eq!(world.web(view), WebState::Preparing);
    assert_eq!(world.documents.file_of(view, "/app.js"), None);
    world.needs(view, app);
    assert_eq!(world.got.pop(), Some((view, app, None)));
    world.all_ends();
    assert_ne!(world.drawn(view).entry, first.entry);
    assert_eq!(world.served.len(), 2);
}

#[test]
fn closing_a_page_ends_everything_that_it_has_asked_for() {
    let steps = |world: &mut World, view: ViewId, count: usize| {
        world.show(view);
        for _ in 0..count {
            world.one_ends();
        }
    };
    for count in 0..12 {
        let (mut world, view) = opened();
        steps(&mut world, view, count);
        if let WebState::There(page) = world.web(view) {
            for file in page.files.all() {
                world.needs(view, file.number);
            }
        }
        world.close(view);
        assert!(world.asked.is_empty(), "{count}");
        assert!(world.waits.is_empty(), "{count}");
        world.all_ends();
        assert!(world.disk.keys().all(|name| !name.ends_with(".part")));
        assert_eq!(world.documents.wake_at(), None);
    }
}

/// Android ends the app whenever it likes. What was whole is kept, and nothing half is taken for a file.
#[test]
fn a_page_survives_the_end_of_the_app_at_every_step() {
    for count in 0..14 {
        let (mut world, view) = opened();
        world.show(view);
        for _ in 0..count {
            world.one_ends();
        }
        world.start_anew();
        let view = world.open_file(0, HOME);
        world.show(view);
        world.all_ends();
        let page = world.drawn(view);
        for file in page.files.all() {
            world.needs(view, file.number);
        }
        assert_eq!(world.got.len(), 3);
        assert!(world.got.iter().all(|(_, _, stored)| stored.is_some()));
    }
}

/// `busy` can be over in a moment. The person tries again, and never the phone by itself.
#[test]
fn a_refusal_isnt_repeated_and_says_whether_trying_again_can_help() {
    for (code, state) in [
        ("busy", WebState::Failed(PageTrouble::Busy)),
        (
            "collect_mismatch",
            WebState::Failed(PageTrouble::FilesUnreadable),
        ),
        (
            "snapshot_unavailable",
            WebState::Failed(PageTrouble::NoCopy),
        ),
        ("entry_unreadable", WebState::Refused(NoPage::NotReadable)),
        ("no_page_provider", WebState::Refused(NoPage::NotOffered)),
        ("operator_required", WebState::Refused(NoPage::NotPaired)),
        (
            "over_limit",
            WebState::Refused(NoPage::Other("over_limit".into())),
        ),
        (
            "unknown_method",
            WebState::Refused(NoPage::Other("unknown_method".into())),
        ),
    ] {
        let (mut world, view) = opened();
        world.site(0, HOME).refusal = Some(code);
        world.show(view);
        world.all_ends();
        assert_eq!(world.web(view), state, "{code}");
        world.wait_with_answers(5 * MINUTE);
        world.up(0);
        world.all_ends();
        assert_eq!(
            (world.work.bundles, world.web(view)),
            (1, state.clone()),
            "{code}"
        );

        world.site(0, HOME).refusal = None;
        world.show(view);
        world.all_ends();
        let helps = matches!(state, WebState::Failed(_));
        assert_eq!(world.work.bundles, 1 + usize::from(helps), "{code}");
        assert_eq!(
            matches!(world.web(view), WebState::There(_)),
            helps,
            "{code}"
        );
    }
}

/// A link in the list of artifacts and one on a question have different words on the screen.
#[test]
fn a_link_says_where_it_hangs() {
    for (within, on_a_question) in [
        (Within::Elsewhere, false),
        (Within::Question("ask_1".into()), true),
    ] {
        let mut world = World::new(1);
        world.has_artifact(0, "art_00000001", "a.html", PAGE);
        world.site(0, "art_00000001").refusal = Some("artifact_not_byte_backed");
        let view = world.open_as(Opening {
            source: Source::Artifact {
                computer: computer(0),
                id: "art_00000001".into(),
            },
            name: Some("a.html".into()),
            mime: None,
            line: None,
            within,
            artifact_is_page: None,
        });
        world.all_ends();
        world.show(view);
        world.all_ends();
        let link = NoPage::OnlyALink { on_a_question };
        assert_eq!(world.web(view), WebState::Refused(link));
    }
}

#[test]
fn a_lost_answer_is_no_answer() {
    let (mut world, view) = opened();
    world.show(view);
    for fate in [Fate::Lost, Fate::NotNow] {
        answers(&mut world, "page.bundle", fate);
        assert_eq!(world.web(view), WebState::Preparing);
        assert!(world.asked.is_empty());
        world.wait(2 * SECOND);
    }
    world.all_ends();
    world.drawn(view);

    // The computer is away for longer, and it goes on by itself when it's back.
    let (mut world, view) = opened();
    world.show(view);
    world.down(0);
    world.wait(19 * SECOND);
    assert_eq!(world.web(view), WebState::Preparing);
    world.wait(SECOND);
    let unreachable = WebState::Failed(PageTrouble::NotReachable);
    assert_eq!(world.web(view), unreachable);
    world.up(0);
    assert_eq!(world.web(view), WebState::Preparing);
    // Away once more while the list is on its way, and while the page's own file is.
    for operation in ["page.bundle", "artifact.stat"] {
        answers(&mut world, operation, Fate::Good);
        world.down(0);
        world.wait(MINUTE);
        assert_eq!(world.web(view), unreachable);
        world.up(0);
    }
    world.all_ends();
    world.drawn(view);
    assert_eq!(world.work.bundles, 2);

    // Something that can't be read is an answer, and the next one would be no better.
    let (mut world, view) = opened();
    world.show(view);
    answers(&mut world, "page.bundle", Fate::Nonsense);
    assert_eq!(world.web(view), WebState::Failed(PageTrouble::Other));
    assert_eq!(
        (world.asked.len(), world.documents.wake_at().is_some()),
        (0, true)
    );
}

#[test]
fn a_full_storage_says_so() {
    let (mut world, view) = opened();
    world.is_full = true;
    world.show(view);
    world.all_ends();
    assert_eq!(world.web(view), WebState::Failed(PageTrouble::NotStored));
    world.is_full = false;
    world.show(view);
    world.all_ends();
    world.drawn(view);
}

/// Android empties the folder while the page is open. It stays, and its files come again when it needs them.
#[test]
fn files_that_vanish_are_loaded_again() {
    let (mut world, view) = drawn();
    let page = world.drawn(view);
    for name in world.disk.keys().cloned().collect::<Vec<_>>() {
        world.disk.remove(&name);
        world.lost.insert(name.clone());
        world.event(Event::FileGone(name.as_str().into()));
    }
    let now = world.drawn(view);
    assert!(now.files.all().iter().all(|file| !file.is_there));
    let app = number(&world, view, "/app.js");
    world.needs(view, app);
    world.all_ends();
    assert!(matches!(world.got.pop(), Some((_, _, Some(_)))));
    assert_eq!(world.drawn(view), page);

    // The list itself vanishes between its last byte and the look at it.
    let (mut world, view) = opened();
    world.show(view);
    answers(&mut world, "page.bundle", Fate::Good);
    answers(&mut world, "artifact.stat", Fate::Good);
    let at = world
        .asked
        .iter()
        .position(|asked| asked.call.operation == "artifact.read_range");
    world.answer(at.unwrap(), Fate::Good);
    let (write, is_there) = world.written.remove(0);
    world.event(Event::Stored(write, is_there));
    let (read, contents) = world.read.remove(0);
    let mut bytes = contents.unwrap().0;
    bytes[0] ^= 1;
    world.event(Event::Read(read, Some(Contents(bytes))));
    assert_eq!(world.web(view), WebState::Preparing);
    world.all_ends();
    world.drawn(view);
}

#[test]
fn an_unpaired_computer_takes_its_page_with_it() {
    let (mut world, view) = drawn();
    let app = number(&world, view, "/app.js");
    world.event(Event::RunFully(view));
    assert_ne!(world.run_fully, Confirmed::default());
    world.paired.clear();
    world.event(Event::Unpaired(computer(0)));
    assert_eq!(world.web(view), WebState::Refused(NoPage::Unpaired));
    assert_eq!(world.documents.file_of(view, "/app.js"), None);
    world.needs(view, app);
    assert_eq!(world.got.pop(), Some((view, app, None)));
    assert_eq!(world.run_fully.bytes(), b"[]");
    world.close(view);
    assert_eq!(world.disk.len(), 0);
}

#[test]
fn signing_out_ends_every_page() {
    let (mut world, view) = opened();
    listed(&mut world, view);
    world.event(Event::RunFully(view));
    let app = number(&world, view, "/app.js");
    world.needs(view, app);
    world.views.clear();
    world.pages.clear();
    world.webs.clear();
    world.waits.retain(|(one, _), _| *one == view);
    world.event(Event::SignedOut);
    assert_eq!(world.got.pop(), Some((view, app, None)));
    assert_eq!(world.run_fully.bytes(), b"[]");
    assert!(world.disk.is_empty() && world.asked.is_empty());
}

#[test]
fn running_fully_is_remembered_for_an_unchanged_page() {
    let (mut world, view) = drawn();
    world.event(Event::RunFully(view));
    assert!(world.drawn(view).runs_fully);
    world.start_anew();
    let view = world.open_file(0, HOME);
    world.show(view);
    world.all_ends();
    assert!(world.drawn(view).runs_fully);
    world.close(view);

    // Another file beside it is enough to ask again.
    *world.site(0, HOME) = site(&[("app.js", "draw(2)")]);
    let view = world.open_file(0, HOME);
    world.show(view);
    world.all_ends();
    assert!(!world.drawn(view).runs_fully);
}

/// Its scripts don't run, so there's nothing that could run fully. `yes` and `unknown` alone mean the network.
#[test]
fn a_page_without_the_network_never_runs_fully() {
    for (network, may) in [
        ("yes", true),
        ("unknown", true),
        ("no", false),
        ("YES", false),
        ("maybe", false),
        ("", false),
    ] {
        let mut world = world();
        world.site(0, HOME).network = network;
        world.site(0, HOME).omitted = vec![
            ("https://example.com/x.css", "remote"),
            ("../secret.txt", "denied"),
            ("x", "brand_new"),
        ];
        let view = world.open_file(0, HOME);
        world.show(view);
        world.all_ends();
        world.event(Event::RunFully(view));
        let page = world.drawn(view);
        assert_eq!((page.network, page.runs_fully), (may, may), "{network}");
        // What is on the web isn't missing for a page that can load it by itself.
        let left_out: Vec<_> = page
            .left_out
            .iter()
            .map(|one| one.reason.as_str())
            .collect();
        let expected = ["remote", "denied", "brand_new"];
        assert_eq!(left_out, expected[usize::from(may)..], "{network}");
    }
}

#[test]
fn two_hundred_pages_are_remembered_and_the_oldest_goes_first() {
    let mut world = World::new(1);
    let show = |world: &mut World, n: usize| {
        let path = format!("/w/{n}.html");
        world.has(0, &path, format!("<p>{n}</p>"));
        let view = world.open_file(0, &path);
        world.show(view);
        world.all_ends();
        view
    };
    for n in 0..=200 {
        let view = show(&mut world, n);
        world.event(Event::RunFully(view));
        world.close(view);
    }
    for (n, runs_fully) in [(0, false), (1, true), (200, true)] {
        let view = show(&mut world, n);
        assert_eq!(world.drawn(view).runs_fully, runs_fully, "{n}");
        world.close(view);
    }
    // Something that nobody can read is nothing.
    let found = Found {
        paired: vec![computer(0)],
        run_fully: Confirmed::new(b"nonsense".to_vec()),
        ..Found::default()
    };
    Documents::start(found, crate::world::at(0));
}

/// A page has a PDF, a picture or a video beside it. For the page it's a file like any other: it's there as a whole.
#[test]
fn a_film_in_a_page_doesnt_play_before_it_was_checked() {
    let (mut world, view) = opened();
    let mut film = b"\0\0\0\x20ftypisom\0\0\x02\0".to_vec();
    film.resize(3 * MIB, 7);
    let film = String::from_utf8(film).unwrap();
    *world.site(0, HOME) = site(&[("film.mp4", &film)]);
    world.show(view);
    world.all_ends();
    let number = number(&world, view, "/film.mp4");
    world.needs(view, number);
    assert!(matches!(world.got.pop(), Some((_, _, Some(_)))));
}
