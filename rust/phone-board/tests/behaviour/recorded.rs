//! The recorded boards, as whole pages in a text that a person can read through.

use std::{fmt::Write, sync::Arc};

use phone_board::{
    ChainTarget, FonsoId, Item, Lane, Meta, Millis, Page, Reading, Running, Target, WhichFonso,
    read_board,
};

use crate::support::*;

const BOARDS: [(&str, &[u8]); 4] = [
    (
        "board-agent-v1/state.json",
        include_bytes!("../../fixtures/board-agent-v1/state.json"),
    ),
    (
        "board-versions-v3.1/state.json",
        include_bytes!("../../fixtures/board-versions-v3.1/state.json"),
    ),
    (
        "board-versions-v3.1/state-no-session.json",
        include_bytes!("../../fixtures/board-versions-v3.1/state-no-session.json"),
    ),
    (
        "board-wait-root-v1/state.json",
        include_bytes!("../../fixtures/board-wait-root-v1/state.json"),
    ),
];

fn phone(id: &FonsoId) -> Option<Arc<str>> {
    match id.as_str() {
        "ag_root_bridge" => Some("Bo".into()),
        "ag_root_leaf" => Some("Cy".into()),
        _ => None,
    }
}

/// `pages.txt` has the page of each recorded board as it was at first, without the names of the phone, and then with
/// them whenever time changes it. After a change that is meant, `PHONE_BOARD_PAGES=write` writes the file anew, and the
/// difference is read like any other code.
#[test]
fn every_recorded_board_shows_its_pages() {
    let mut pages =
        format!("Moments are counted from {NOW}, when most of the boards were recorded.\n\n");
    for (name, answer) in BOARDS {
        let Ok(Reading::Board(board)) = read_board(answer) else {
            panic!("{name} is a board");
        };
        let fonso = board.fonso().expect("a Fonso").as_str();
        let version = board.version().expect("a version");
        writeln!(pages, "== {name}\nof {fonso}, {version}\n").expect("a text");
        write_page(
            &mut pages,
            "no names",
            NOW,
            &board.page(NOW, nobody, not_parked),
        );
        let mut next = Some(NOW);
        while let Some(now) = next {
            let page = board.page(now, phone, not_parked);
            write_page(&mut pages, "with names", now, &page);
            next = page.changes_at;
        }
    }
    let path = format!("{}/tests/behaviour/pages.txt", env!("CARGO_MANIFEST_DIR"));
    if std::env::var("PHONE_BOARD_PAGES").is_ok_and(|what| what == "write") {
        std::fs::write(&path, &pages).expect("it can be written");
    }
    let expected = std::fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in pages.split("\n-- ").zip(expected.split("\n-- ")) {
        assert!(
            one == other,
            "the page is another one:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

fn moment(at: Millis) -> String {
    let (sign, left) = if at < NOW {
        ('-', NOW - at)
    } else {
        ('+', at - NOW)
    };
    let (seconds, millis) = (left / 1_000, left % 1_000);
    let (hours, minutes) = (seconds / 3_600, seconds / 60 % 60);
    format!("{sign}{hours}:{minutes:02}:{:02}.{millis:03}", seconds % 60)
}

fn since(at: Option<Millis>) -> String {
    at.map_or("since nobody knows".into(), |at| {
        format!("since {}", moment(at))
    })
}

fn write_page(to: &mut String, names: &str, now: Millis, page: &Page) {
    let mut lines = vec![format!("-- at {}, {names}", moment(now))];
    for lane in &page.lanes {
        write_lane(&mut lines, "LANE", lane);
    }
    for later in &page.later {
        write_lane(
            &mut lines,
            &format!("LATER, next {}:", moment(later.next)),
            &later.lane,
        );
    }
    if page.lanes.is_empty() && page.later.is_empty() {
        lines.push("no lanes".into());
    }
    lines.push(format!("unreadable lanes: {}", page.unreadable_lanes));
    lines.push(format!("running: {}", running(&page.running)));
    let next = page.changes_at.map_or("never".into(), moment);
    lines.push(format!("changes by itself: {next}"));
    writeln!(to, "{}\n", lines.join("\n")).expect("a text");
}

fn running(all: &[Running]) -> String {
    match all {
        [] => "nothing".into(),
        all => format!("{all:?}"),
    }
}

fn write_lane(lines: &mut Vec<String>, what: &str, lane: &Lane) {
    let open = if lane.starts_open { "open" } else { "folded" };
    let yours = if lane.waits_for_you {
        ", waits for you"
    } else {
        ""
    };
    let changed = lane.changed_at.map_or("never".into(), moment);
    lines.push(format!(
        "{what} {:?} [{}] {open}{yours}",
        lane.title.as_str(),
        lane.id
    ));
    let says = lane.status.as_ref().map_or("", |words| &words.text);
    lines.push(format!("  says {says:?}, changed {changed}"));
    lines.push(format!(
        "  overdue {}, finished {}, unreadable {}, running {}",
        lane.overdue,
        lane.finished,
        lane.unreadable_items,
        running(&lane.running)
    ));
    for item in &*lane.items {
        write_item(lines, item);
    }
}

fn write_item(lines: &mut Vec<String>, item: &Item) {
    lines.push(format!(
        "  * {:?} {:?} [{}]",
        item.bead, item.text.text, item.id
    ));
    let meta = match &item.meta {
        Meta::Waits { target, since: at } => format!("waits for {}, {}", whom(target), since(*at)),
        Meta::WaitEnded {
            target,
            since: at,
            removed,
        } => {
            let how = if *removed {
                "is over, because that was removed"
            } else {
                "is over"
            };
            format!("the wait for {} {how}, {}", whom(target), since(*at))
        }
        Meta::Due { at, overdue: false } => format!("due at {}", moment(*at)),
        Meta::Due { at, overdue: true } => format!("overdue since {}", moment(*at)),
        Meta::ChangedAt(at) => format!("changed at {}", moment(*at)),
        Meta::Nothing => "nothing".into(),
    };
    lines.push(format!("      {meta}"));
    if let Some(end) = &item.chain_end {
        let target = match &end.target {
            ChainTarget::Question { question, parked } => {
                assert_eq!(*parked, None);
                format!("the question {question}")
            }
            ChainTarget::Fonso(fonso) => which(fonso),
        };
        lines.push(format!(
            "      in the end for {target}, {}",
            since(end.since)
        ));
    }
    if let Some(words) = &item.follow_up {
        lines.push(format!("      then {:?}", words.text));
    }
}

fn whom(target: &Target) -> String {
    match target {
        Target::Fonso(fonso) => which(fonso),
        Target::Described(words) => format!("{:?}", words.as_str()),
        other => format!("{other:?}"),
    }
}

fn which(fonso: &WhichFonso) -> String {
    let name = fonso.name.as_deref().unwrap_or("another Fonso");
    let id = fonso.id.as_ref().map_or("no id", FonsoId::as_str);
    format!("{name} [{id}]")
}
