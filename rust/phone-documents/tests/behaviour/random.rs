//! Everything at once: random worlds, with the promises looked at after every event.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use phone_documents::*;

use crate::support::{
    DAY, HOUR, KIB, MIB, MINUTE, Random, SECOND, cases, package, png, sha, text, zip,
};
use crate::world::{Doc, Fate, Fault, Site, World, chat, computer, photo, row, sent, site};

/// What has happened in at least one world. One in which something never happens proves nothing about it.
type Seen = BTreeSet<&'static str>;

const PATHS: usize = 8;
const ARTIFACTS: usize = 8;
const SITES: usize = 3;

fn path(n: usize) -> String {
    format!("/w/{n}.{}", ["rs", "md", "apk", "png"][n % 4])
}

/// A page of the web on a computer.
fn page(n: usize) -> String {
    format!("/w/{n}.html")
}

/// What lies beside a page, and what is wrong with it. Mostly nothing is.
fn some_site(random: &mut Random) -> Site {
    let one = |random: &mut Random, n: usize| {
        let bytes = match random.below(40) {
            0 => random.below(3 * MIB),
            1 => 0,
            2 | 3 => random.below(400 * KIB),
            _ => random.below(3 * KIB),
        };
        // Some of them are the same in many pages, and some twice in one.
        let bytes = text(random.below(20), bytes);
        (format!("b/{n} c.js"), Arc::new(Doc::from(bytes)))
    };
    let faults = [
        Fault::TooLarge,
        Fault::BadPath,
        Fault::NotListed,
        Fault::TooManyFiles,
    ];
    let refusals = [
        "busy",
        "collect_mismatch",
        "session_not_bound",
        "store_busy",
    ];
    Site {
        beside: (0..random.below(9)).map(|n| one(random, n)).collect(),
        network: random.one_of(&["yes", "no", "unknown"]),
        fault: random.once_in(6).then(|| random.one_of(&faults)),
        refusal: random.once_in(6).then(|| random.one_of(&refusals)),
        ..site(&[])
    }
}

fn art(n: usize) -> String {
    format!("art_{n:08}")
}

fn anything(random: &mut Random) -> Vec<u8> {
    let seed = random.below(1_000_000);
    let bytes = match random.below(40) {
        0 => 0,
        1..20 => random.below(500),
        20..38 => random.below(150 * KIB),
        38 => random.below(3 * MIB),
        _ => 8 * MIB + random.below(3 * MIB),
    };
    match random.below(9) {
        8 => {
            let mut film = b"\0\0\0\x20ftypisom\0\0\x02\0".to_vec();
            film.resize(bytes.max(film.len()), (seed % 200) as u8);
            film
        }
        0 | 1 => package(bytes),
        2 => zip(&[("a.txt", &text(seed, bytes))]),
        3 | 4 => png(1 + seed as u32, 100, bytes),
        _ => text(seed, bytes),
    }
}

fn furnish(world: &mut World, random: &mut Random) -> Vec<String> {
    let mut media = Vec::new();
    for number in 0..world.computers.len() {
        for n in 0..PATHS {
            if !random.once_in(4) {
                world.has(number, &path(n), anything(random));
            }
        }
        let files = &mut world
            .computers
            .get_mut(&computer(number))
            .expect("there")
            .files;
        if let Some(file) = files.get_mut(&path(random.below(PATHS))) {
            file.is_secret = true;
        }
        for n in 0..SITES {
            let bytes = random.below(80 * KIB);
            world.has(number, &page(n), text(random.below(1_000), bytes));
            *world.site(number, &page(n)) = some_site(random);
        }
        for n in 0..ARTIFACTS {
            if random.once_in(3) {
                world.has_artifact(number, &art(n), &path(n), anything(random));
                let all = &mut world
                    .computers
                    .get_mut(&computer(number))
                    .expect("there")
                    .artifacts;
                let one = all.get_mut(&art(n)).expect("there");
                if random.once_in(3) {
                    one.mime = "video/mp4".to_owned();
                }
                one.is_sealed = !random.once_in(5);
                one.leads = random.once_in(9).then(|| "https://example.com".into());
            }
        }
        world
            .computers
            .get_mut(&computer(number))
            .expect("there")
            .makes_sent_smaller = random.once_in(2);
        world
            .computers
            .get_mut(&computer(number))
            .expect("there")
            .is_older = random.once_in(2);
        for _ in 0..3 {
            media.push(world.has_media(number, anything(random)));
        }
    }
    media
}

fn some_rows(random: &mut Random, media: &[String]) -> Vec<Row> {
    let one = |random: &mut Random| {
        let n = random.below(12);
        let words = match n % 4 {
            0 => format!("[x]({}:3) [y]({})", path(n % PATHS), path((n + 1) % PATHS)),
            1 => format!("[x]({}) [w](https://example.com)", art(n % ARTIFACTS)),
            _ => String::new(),
        };
        let mut picture = match n % 4 {
            2 => vec![photo(&media[n % media.len()])],
            3 => vec![sent(&art(n % ARTIFACTS), random.once_in(2).then_some(1000))],
            _ => vec![],
        };
        for one in &mut picture {
            one.is_video = random.once_in(5);
            one.size = one.size.filter(|_| random.once_in(2));
        }
        Row {
            on_screen: random.once_in(2),
            ..row(&format!("m{n}"), &words, picture)
        }
    };
    let mut rows: Vec<_> = (0..random.below(8)).map(|_| one(random)).collect();
    let mut ids = BTreeSet::new();
    rows.retain(|row| ids.insert(row.id.clone()));
    rows
}

fn something_happens(world: &mut World, random: &mut Random, media: &[String], seen: &mut Seen) {
    let number = random.below(world.computers.len());
    let view = {
        let views: Vec<_> = world.views.keys().copied().collect();
        (!views.is_empty()).then(|| random.one_of(&views))
    };
    match random.below(56) {
        0..8 => {
            let source = match random.below(6) {
                0..3 => Source::File {
                    computer: computer(number),
                    path: path(random.below(PATHS)).into(),
                },
                3 | 4 => Source::Artifact {
                    computer: computer(number),
                    id: art(random.below(ARTIFACTS)).into(),
                },
                _ => Source::Media {
                    chat: chat(number),
                    sha256: random.one_of(media).into(),
                },
            };
            if world.views.len() < 4 {
                let line = random.once_in(3).then_some(3);
                world.open_at(source, line);
            }
        }
        8..13 => {
            if let Some(view) = view {
                world.close(view);
            }
        }
        13..16 => {
            if let Some(view) = view {
                let at = random.below(3 * MIB) as u64;
                let what = [
                    Event::Load(view),
                    Event::Again(view),
                    Event::ShowNewer(view),
                    Event::Needs(view, at, 5_000),
                ];
                world.event(random.one_of(&what));
            }
        }
        16..23 => world.rows(number, some_rows(random, media)),
        23 => world.leave(number),
        24 | 25 => {
            // While it's away, somebody may bring it up to date, or back to what it was.
            let computer = world.computers.get_mut(&computer(number)).expect("there");
            computer.is_older ^= random.once_in(4);
            world.down(number);
        }
        26..29 => world.up(number),
        29..32 => {
            // A Fonso writes a file, in the middle of whatever is being read.
            world.has(number, &path(random.below(PATHS)), anything(random));
        }
        32 => {
            let files = &mut world
                .computers
                .get_mut(&computer(number))
                .expect("there")
                .files;
            if let Some(file) = files.get_mut(&path(random.below(PATHS))) {
                file.now = None;
            }
        }
        33 => {
            world.is_full = !world.is_full;
        }
        34 => {
            // Android empties the folder, and somebody misses a file, or nobody.
            let names: Vec<_> = world
                .disk
                .keys()
                .filter(|name| !name.ends_with(".part"))
                .cloned()
                .collect();
            for name in names {
                if random.once_in(2) {
                    seen.insert("lost");
                    world.disk.remove(&name);
                    world.lost.insert(name.clone());
                    if random.once_in(2) {
                        world.event(Event::FileGone(name.as_str().into()));
                    }
                }
            }
        }
        35 => {
            let computer = world.computers.get_mut(&computer(number)).expect("there");
            computer.changes_while_read = !computer.changes_while_read;
        }
        36 => {
            let all = &mut world
                .computers
                .get_mut(&computer(number))
                .expect("there")
                .artifacts;
            for artifact in all.values_mut() {
                artifact.is_sealed = true;
            }
        }
        38 | 39 if random.once_in(2) => {
            seen.insert("cleared");
            world.event(Event::Clear);
        }
        37 if random.once_in(4) => {
            seen.insert("started anew");
            world.start_anew();
        }
        40..44 => {
            if world.views.len() < 4 {
                let view = world.open_file(number, &page(random.below(SITES)));
                if !random.once_in(4) {
                    world.show(view);
                }
            }
        }
        44 | 45 => {
            // Somebody opens the page of something that is open already, or tries again.
            if let Some(view) = view
                && world.page(view).web.is_some()
            {
                world.show(view);
            }
        }
        46..51 => {
            // Requests of a page come in any order, more than once, and some of them for nothing that it has.
            if let Some(view) = view {
                let state = world.documents.page(view).and_then(|page| page.web);
                let mut numbers = vec![random.below(5_000) as u64];
                if let Some(WebState::There(page)) = state.map(|web| web.state) {
                    numbers.extend(page.files.all().iter().map(|file| file.number));
                    if random.once_in(4) {
                        world.event(Event::RunFully(view));
                    }
                }
                for _ in 0..1 + random.below(4) {
                    let number = random.one_of(&numbers);
                    world.needs(view, number);
                }
            }
        }
        51 | 52 => {
            // The page is another one from now on, also while it's being loaded.
            *world.site(number, &page(random.below(SITES))) = some_site(random);
        }
        53 => {
            let bytes = random.below(80 * KIB);
            world.has(
                number,
                &page(random.below(SITES)),
                text(random.below(1_000), bytes),
            );
        }
        54 => {
            // The page's own file, or one of all.
            let mut last = world.served.iter().rev().filter(|_| random.once_in(2));
            let entry = last.next().map(|served| served.files[0].3.clone());
            let files: Vec<_> = (world.served.iter())
                .flat_map(|served| &served.files)
                .map(|(.., artifact)| artifact.clone())
                .collect();
            if !files.is_empty() {
                let one = entry.unwrap_or_else(|| random.one_of(&files));
                for computer in world.computers.values_mut() {
                    computer.damaged.insert(one.clone());
                }
            }
        }
        _ => {}
    }
}

fn note_what_is_seen(world: &World, seen: &mut Seen) {
    for page in world.pages.values() {
        seen.insert(match &page.state {
            State::Loading => "loading",
            State::Large { .. } => "large",
            State::Playing { is_stuck: true, .. } => "stuck",
            State::Playing { .. } => "playing",
            State::BeingWritten => "being written",
            State::Ready {
                kind: Kind::Video, ..
            } => "video",
            State::Ready { growing: true, .. } => "growing",
            State::Ready {
                kind: Kind::AppPackage,
                ..
            } => "package",
            State::Ready { .. } => "ready",
            State::Leads { .. } => "leads",
            State::Failed { trouble, .. } => match trouble {
                Trouble::Gone => "gone",
                Trouble::Denied => "denied",
                Trouble::NotReachable => "not reachable",
                Trouble::KeepsChanging => "keeps changing",
                Trouble::NotStored => "not stored",
                other => panic!("nothing here leads to {other:?}"),
            },
        });
        if let Some(web) = &page.web {
            seen.insert(match &web.state {
                WebState::NotAsked => "a page: not asked for",
                WebState::Preparing => "a page: preparing",
                WebState::There(page) if page.runs_fully => "a page: runs fully",
                WebState::There(_) => "a page: there",
                WebState::Refused(NoPage::NotAccepted(_)) => "a page: not accepted",
                WebState::Refused(NoPage::NotConnected) => "a page: refused",
                WebState::Failed(trouble) => match trouble {
                    PageTrouble::Busy => "a page: busy",
                    PageTrouble::FilesUnreadable => "a page: files unreadable",
                    PageTrouble::NotReachable => "a page: not reachable",
                    PageTrouble::Damaged => "a page: damaged",
                    PageTrouble::NotStored => "a page: not stored",
                    PageTrouble::Other => "a page: nonsense",
                    PageTrouble::NoCopy => panic!("nothing here leads to that"),
                },
                other => panic!("nothing here leads to {other:?}"),
            });
        }
        if page.newer {
            seen.insert("newer");
        }
    }
}

/// Everything works again. Then each page has to come to what is right.
fn all_is_well(world: &mut World) {
    world.is_full = false;
    while let Some(name) = world.lost.first().cloned() {
        world.event(Event::FileGone(name.as_str().into()));
    }
    for number in 0..world.computers.len() {
        world
            .computers
            .get_mut(&computer(number))
            .expect("there")
            .changes_while_read = false;
        world
            .computers
            .get_mut(&computer(number))
            .expect("there")
            .damaged
            .clear();
        for n in 0..SITES {
            let site = world.site(number, &page(n));
            (site.fault, site.refusal) = (None, None);
        }
        world.up(number);
    }
    world.all_ends();
    // Nobody can want more than a try after everything is back.
    for view in world.views.keys().copied().collect::<Vec<_>>() {
        world.event(Event::Again(view));
        world.event(Event::ShowNewer(view));
        world.event(Event::Load(view));
        world.all_ends();
    }
    let end = world.now + 12 * MINUTE;
    while let Some(at) = world.documents.wake_at().filter(|at| *at <= end) {
        world.now = world.now.max(at);
        world.event(Event::Tick);
        world.all_ends();
    }
    for (view, opening) in world.views.clone() {
        let state = world.page(view).state;
        let right = match &opening.source {
            Source::File { computer, path } => {
                let file = world.computers[computer].files.get(&**path);
                match file {
                    Some(file) if file.is_secret => state == State::failed(Trouble::Denied),
                    Some(file) => match (&file.now, &state) {
                        // What was open before it vanished stays open.
                        (None, State::Ready { .. }) => true,
                        (None, state) => *state == State::failed(Trouble::Gone),
                        (Some(now), _) => world.shown(view) == &now[..] || world.page(view).newer,
                    },
                    None => state == State::failed(Trouble::Gone),
                }
            }
            Source::Artifact { id, .. } => {
                let is_somewhere = world
                    .computers
                    .values()
                    .any(|one| one.artifacts.contains_key(&**id));
                match state {
                    State::Ready { .. } | State::Leads { .. } | State::BeingWritten => is_somewhere,
                    state => !is_somewhere && state == State::failed(Trouble::Gone),
                }
            }
            Source::Attachment { .. } => true,
            Source::Media { chat, sha256 } => {
                let is_there = world.computers[&chat.computer]
                    .media
                    .contains_key(&**sha256);
                match state {
                    State::Ready { .. } => sha(world.shown(view)) == **sha256,
                    state => !is_there && state == State::failed(Trouble::Gone),
                }
            }
        };
        assert!(right, "{opening:?} ends as {:?}", world.page(view));
    }
    links_and_places_are_right(world);
    pages_are_right(world);
}

/// What was refused before stays refused, and whoever opens a page now gets all of it.
fn pages_are_right(world: &mut World) {
    for view in world.webs.iter().copied().collect::<Vec<_>>() {
        world.event(Event::Page(view));
        world.all_ends();
        let state = world.web(view);
        let is_over = matches!(state, WebState::There(_) | WebState::Refused(_));
        assert!(is_over, "it ends as {state:?}");
    }
    for number in 0..world.computers.len() {
        for n in 0..SITES {
            let view = world.open_file(number, &page(n));
            world.show(view);
            world.all_ends();
            let files = world.drawn(view).files;
            world.got.clear();
            for file in files.all() {
                assert!(file.is_there, "{} hasn't come", file.path);
                world.needs(view, file.number);
            }
            let is_there = |(_, _, stored): &(_, _, Option<Stored>)| stored.is_some();
            assert_eq!(world.got.len(), files.all().len());
            assert!(world.got.iter().all(is_there));
            world.close(view);
        }
    }
}

fn links_and_places_are_right(world: &World) {
    for (chat, rows) in &world.chats {
        let computer = &world.computers[&chat.computer];
        for row in rows.iter().filter(|row| row.on_screen) {
            for link in row.links.iter() {
                let opens = world.documents.opens(chat, &link.target);
                match &link.target {
                    Target::File { path, .. } => {
                        let is_there = computer
                            .files
                            .get(&**path)
                            .is_some_and(|file| file.now.is_some() && !file.is_secret);
                        // A yes holds as long as the chat is open, so a file that has gone is still a chip.
                        assert!(!is_there || opens != Opens::Not, "{path} is there");
                    }
                    Target::Artifact { id, .. } => {
                        let somewhere = world
                            .computers
                            .values()
                            .any(|one| one.artifacts.contains_key(&**id));
                        assert_eq!(opens != Opens::Not, somewhere, "{id}");
                    }
                    _ => assert_ne!(opens, Opens::Not),
                }
            }
            for picture in row.pictures.iter() {
                let small = world.documents.small(chat, &row.id, picture);
                assert_ne!(small.shows, Shows::Nothing, "{picture:?} is still open");
            }
        }
    }
}

fn any_time(random: &mut Random) -> i64 {
    match random.below(20) {
        0..11 => 0,
        11..16 => random.between(0, 3 * SECOND),
        16..18 => random.between(0, 40 * SECOND),
        18 => random.between(0, HOUR),
        _ => random.between(0, 2 * DAY).min(3 * HOUR),
    }
}

#[test]
fn whatever_happens_the_promises_hold() {
    let all = Mutex::new(Seen::new());
    cases("whatever_happens", 200, |case| {
        let mut seen = Seen::new();
        let mut random = Random::new(case);
        let mut world = World::new(1 + case as usize % 3);
        let media = furnish(&mut world, &mut random);
        // In some worlds almost everything goes wrong, and in some almost nothing.
        let luck = random.one_of(&[3, 10, 40]);
        for _ in 0..120 {
            something_happens(&mut world, &mut random, &media, &mut seen);
            for _ in 0..random.below(12) {
                if !world.written.is_empty() && random.once_in(2) {
                    let (write, is_there) = world.written.remove(0);
                    world.event(Event::Stored(write, is_there));
                } else if !world.looked.is_empty() && random.once_in(2) {
                    let (look, seen) = world.looked.remove(0);
                    world.event(Event::Looked(look, seen));
                } else if !world.read.is_empty() && random.once_in(2) {
                    let (read, contents) = world.read.remove(0);
                    world.event(Event::Read(read, contents));
                } else if !world.asked.is_empty() {
                    let at = random.below(world.asked.len());
                    let bad = [Fate::Lost, Fate::Nonsense, Fate::NotNow];
                    let raw = ["artifact.read_range", "operator.file_read_range"];
                    let is_raw = raw.contains(&world.asked[at].call.operation);
                    let fate = if random.once_in(luck) {
                        random.one_of(&bad)
                    } else {
                        Fate::Good
                    };
                    // Nobody can tell nonsense from bytes there. The checksum does, and that has a test of its own.
                    let fate = if is_raw && fate == Fate::Nonsense {
                        Fate::Lost
                    } else {
                        fate
                    };
                    world.answer(at, fate);
                }
            }
            note_what_is_seen(&world, &mut seen);
            let time = any_time(&mut random);
            let end = world.now + time;
            // An answer that takes longer than its question may is lost.
            while let Some(at) = (world.asked.iter()).position(|asked| asked.until <= end) {
                let until = world.asked[at].until;
                world.now = world.now.max(until);
                world.answer(at, Fate::Lost);
            }
            let left = end.saturating_sub(world.now).max(0);
            world.wait_with_answers(left);
        }
        all_is_well(&mut world);
        for view in world.views.keys().copied().collect::<Vec<_>>() {
            world.close(view);
        }
        for number in 0..world.computers.len() {
            world.leave(number);
        }
        world.all_ends();
        assert!(world.asked.is_empty(), "something is loaded for nobody");
        assert!(world.waits.is_empty(), "somebody waits for ever");
        assert_eq!(world.documents.wake_at(), None);
        assert!(
            world.disk.keys().all(|name| !name.ends_with(".part")),
            "something half is left"
        );
        assert!(world.disk.values().map(Vec::len).sum::<usize>() <= 50 * MIB);
        all.lock().expect("no other thread panicked").extend(seen);
    });
    if std::env::var("PHONE_DOCUMENTS_CASE").is_err() {
        let seen = all.into_inner().expect("no thread panicked");
        assert_eq!(seen.len(), 31, "{seen:?}");
    }
}
