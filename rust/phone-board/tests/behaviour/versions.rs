//! What a notice says about a board.

use phone_board::{FonsoId, Told, read_versions};

fn told(notice: &[u8], fonso: &str) -> Told {
    read_versions(notice, &FonsoId::from(fonso)).expect("a notice")
}

fn version(text: &str) -> Told {
    Told::Version(text.into())
}

#[test]
fn every_recorded_notice_says_what_is_there() {
    let full = include_bytes!("../../fixtures/board-versions-watch-v2/full.json");
    let its = version("bv2-3ca108584d5a95af30b7be568740a978");
    assert_eq!(told(full, "ag_board_sample"), its);
    assert_eq!(told(full, "ag_missing"), Told::NoBoard);
    assert_eq!(told(full, "ag_somebody_else"), Told::Nothing);

    let changes = include_bytes!("../../fixtures/board-versions-watch-v2/changes.json");
    let its = version("bv2-16aac6505ce1c050c7daa6d70283a981");
    assert_eq!(told(changes, "ag_board_sample"), its);

    let error = include_bytes!("../../fixtures/board-versions-watch-v2/error-entry.json");
    assert_eq!(told(error, "ag_missing"), Told::NoBoard);
    let refused = include_bytes!("../../fixtures/board-versions-watch-v2/refused-entry.json");
    assert_eq!(told(refused, "ag_board_sample"), Told::Refused);

    let with_session = include_bytes!("../../fixtures/board-versions-v3.1/watch.json");
    let its = version("bv2-55509be738342c10f53d098c91c92c88");
    assert_eq!(told(with_session, "ag_live_sample"), its);

    let root = include_bytes!("../../fixtures/board-wait-root-v1/versions-watch.json");
    let its = version("bv2-a6ae8cbec832145533f78c4c5fa2da11");
    assert_eq!(told(root, "ag_root_waiter"), its);
}

/// Then the board is read, which is always right and costs little.
#[test]
fn a_notice_that_names_no_version_says_nothing() {
    for notice in [
        r#"{"kind":"changes","boards":[]}"#,
        r#"{"kind":"changes","boards":[7,{"agentId":"ada"}]}"#,
        r#"{"kind":"changes","boards":[{"agentId":"ada","version":7}]}"#,
        r#"{"kind":"changes","boards":[{"agentId":"ada","version":"v1"},{"agentId":"ada","version":"v2"}]}"#,
        r#"{"kind":"a word of tomorrow"}"#,
        "{}",
    ] {
        assert_eq!(told(notice.as_bytes(), "ada"), Told::Nothing, "{notice}");
    }
}

#[test]
fn what_is_no_notice_is_refused_without_a_word_of_it() {
    for notice in ["", "[1", "[]", r#"{"kind":"changes","boards":"secret"}"#] {
        let refused = read_versions(notice.as_bytes(), &FonsoId::from("ada"));
        let reason = refused.expect_err("it's none").to_string();
        assert!(!reason.contains("secret"), "{reason}");
    }
}
